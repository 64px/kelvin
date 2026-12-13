use std::collections::BTreeSet;
use std::path::PathBuf;

use crate::kiid::Kiid;

use super::commit::Picker;
use super::design::{Design, DocId, Held, Item};
use super::{Applied, Author, BatchError, Call, Checkpoint, CommandError, Diff, Engine, Named, pcb_zone_damage, typed_items};

#[derive(Debug)]
pub struct Draft {
    pickers: Vec<Picker>,
    held_routes: Vec<super::pcb_route_contract::Held>,
    dirty_zones: BTreeSet<Kiid>,
    modified: BTreeSet<DocId>,
    project_modified: bool,
    drc_rules_modified: bool,
    revision: u64,
    named: Named,
    design_files: BTreeSet<PathBuf>,
    checkpoints: Vec<(DraftMark, String, Checkpoint)>,
    run: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DraftMark(usize, usize, bool, usize);

#[derive(Debug)]
pub struct Parked {
    draft: Draft,
    routes: Option<super::pcb_route_contract::Held>,
    revision: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stale;

impl std::fmt::Display for Stale {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the design changed after these changes were prepared; run them again")
    }
}

impl std::error::Error for Stale {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Busy;

impl std::fmt::Display for Busy {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(BUSY)
    }
}

impl std::error::Error for Busy {}

pub(super) const BUSY: &str = "a plugin run is in progress; wait for it or cancel it";

impl Draft {
    pub fn mark(&self) -> DraftMark {
        DraftMark(
            self.pickers.len(),
            self.named.ids.len(),
            self.named.renets_connected,
            self.held_routes.len(),
        )
    }

    pub fn has_route_changes(&self) -> bool {
        !self.held_routes.is_empty()
    }

    pub fn has_checkpoints(&self) -> bool {
        !self.checkpoints.is_empty()
    }

    pub(super) fn checkpoint(&self, name: &str) -> Option<&Checkpoint> {
        self.checkpoints.iter().rev().find(|(_, known, _)| known == name).map(|(_, _, checkpoint)| checkpoint)
    }
}

impl Engine {
    pub fn drafting(&self) -> bool {
        self.drafting.is_some()
    }

    pub fn is_current(&self, parked: &Parked) -> bool {
        parked.revision == self.revision
    }

    pub fn begin_draft(&mut self) -> Result<Draft, Busy> {
        if self.drafting.is_some() {
            return Err(Busy);
        }
        self.end_route();
        self.drafting = Some(BTreeSet::new());
        Ok(Draft {
            pickers: Vec::new(),
            held_routes: Vec::new(),
            dirty_zones: self.dirty_zones.clone(),
            modified: self.modified.clone(),
            project_modified: self.project_modified,
            drc_rules_modified: self.drc_rules_modified,
            revision: self.revision,
            named: Named::default(),
            design_files: self.design_files(),
            checkpoints: Vec::new(),
            run: self.agent_run,
        })
    }

    pub fn checkpoint_draft(&self, draft: &mut Draft, name: &str) {
        draft.checkpoints.retain(|(_, known, _)| known != name);
        let mark = draft.mark();
        draft.checkpoints.push((mark, name.to_owned(), self.checkpoint_now()));
    }

    pub fn draft_targets(&self, draft: &Draft) -> Vec<PathBuf> {
        self.write_targets(&draft.pickers, &draft.design_files)
    }

    pub fn extend_draft(&mut self, draft: &mut Draft, calls: &[Call]) -> Result<Applied, BatchError> {
        self.extend_draft_until(draft, calls, &|| false)
    }

    pub fn extend_draft_until(&mut self, draft: &mut Draft, calls: &[Call], stop: &dyn Fn() -> bool) -> Result<Applied, BatchError> {
        let mut calls = calls.to_vec();
        let fills_dirty = calls.iter().any(|call| call.command == "zone.fill_dirty");
        if fills_dirty && !draft.dirty_zones.is_empty() {
            let dirty: Vec<String> = draft.dirty_zones.iter().map(Kiid::to_string).collect();
            for call in calls.iter_mut().filter(|call| call.command == "zone.fill_dirty") {
                if call.args.get("zones").is_none() {
                    call.args = serde_json::json!({ "zones": dirty });
                }
            }
        }
        let route = calls.len() == 1
            && matches!(
                calls[0].command.as_str(),
                "board.autoroute" | "board.autoroute_accept" | "board.merge_autorouted"
            );
        let previous = (route || !self.autoroute_reports.is_empty()).then(|| self.held_routes());
        let (pickers, output, files) = self.run_stopping(&calls, typed_items::Typed::default(), stop)?;
        if !files.is_empty() {
            self.put_back(pickers);
            let index = calls.len().saturating_sub(1);
            let command = calls.get(index).map_or_else(String::new, |call| call.command.clone());
            return Err(BatchError { index, command, error: CommandError::Refused("the command writes files outside the design".to_string()) });
        }
        if let Some(previous) = previous
            && (route || !pickers.is_empty())
        {
            draft.held_routes.push(previous);
        }
        let description = super::describe(&calls);
        draft.named.join(Named::of(&calls));
        if pickers.is_empty() {
            if route && calls[0].command!="board.autoroute_accept" && let Some(report)=output.first(){self.remember_route(report);}
            return Ok(Applied { revision: self.revision, description, diff: Diff::default(), output });
        }
        let diff = self.diff(&pickers);
        self.record(&pickers, &diff);
        if route
            && calls[0].command != "board.autoroute_accept"
            && let Some(report) = output.first()
        {
            self.remember_route(report);
        }
        if fills_dirty {
            draft.dirty_zones.clear();
        }
        if !calls.iter().all(|call| pcb_zone_damage::FILL_COMMANDS.contains(&call.command.as_str())) {
            pcb_zone_damage::mark_dirty(&self.design, &pickers, &mut draft.dirty_zones);
        }
        draft.pickers.extend(pickers);
        Ok(Applied { revision: self.revision, description, diff, output })
    }

    pub fn draft_diff(&self, draft: &Draft) -> Diff {
        let mut diff = self.diff(&draft.pickers);
        let mut first: Vec<(DocId, &Held)> = Vec::new();
        for picker in &draft.pickers {
            if let Picker::Changed { doc, item, .. } = picker
                && !first.iter().any(|(seen, held)| *seen == *doc && held.uuid() == item.uuid())
            {
                first.push((*doc, item));
            }
        }
        let unchanged = |change: &super::ItemChange| {
            first.iter().any(|(doc, held)| {
                held.uuid().to_string() == change.id
                    && self.design.name(*doc) == change.document
                    && self.design.locate(*doc, held.uuid()).is_some_and(|slot| same(held, &self.design.get(*doc, slot)))
            })
        };
        diff.modified.retain(|change| !unchanged(change));
        diff
    }

    pub fn rewind_draft(&mut self, draft: &mut Draft, mark: DraftMark) {
        if mark.3 < draft.held_routes.len() {
            self.restore_routes(draft.held_routes[mark.3].clone());
            draft.held_routes.truncate(mark.3);
        }
        draft.named.ids.truncate(mark.1);
        draft.named.renets_connected = mark.2;
        if mark.0 >= draft.pickers.len() {
            return;
        }
        let tail = draft.pickers.split_off(mark.0);
        draft.checkpoints.retain(|(taken, ..)| taken.0 <= mark.0);
        self.put_back(tail);
        self.next_revision();
    }

    pub fn commit_draft(&mut self, draft: Draft, label: &str, author: Author) -> Applied {
        if draft.pickers.is_empty() {
            let checkpoints = draft.checkpoints.clone();
            self.take_back(draft);
            for (_, name, checkpoint) in checkpoints {
                self.keep_checkpoint(name, checkpoint);
            }
            return Applied { revision: self.revision, description: label.to_string(), diff: Diff::default(), output: Vec::new() };
        }
        self.drafting = None;
        self.project_marked_in_draft = false;
        let Draft { pickers, dirty_zones, mut named, checkpoints, run, .. } = draft;
        let current = std::mem::replace(&mut self.agent_run, run);
        let diff = self.diff(&pickers);
        self.dirty_zones = dirty_zones;
        let mut head = pickers;
        let mut segments = Vec::new();
        for (mark, name, checkpoint) in checkpoints.into_iter().rev() {
            let tail = head.split_off(mark.0.min(head.len()));
            let tail_named = Named { ids: named.ids.split_off(mark.1.min(named.ids.len())), renets_connected: named.renets_connected };
            segments.push((Some((name, checkpoint)), tail, tail_named));
        }
        segments.push((None, head, named));
        for (mark, pickers, named) in segments.into_iter().rev() {
            if let Some((name, checkpoint)) = mark {
                self.keep_checkpoint(name, checkpoint);
            }
            if !pickers.is_empty() {
                self.push_entry(label.to_string(), author.clone(), pickers, named);
            }
        }
        self.agent_run = current;
        Applied { revision: self.revision, description: label.to_string(), diff, output: Vec::new() }
    }

    pub fn abort_draft(&mut self, draft: Draft) {
        if let Some(previous) = draft.held_routes.first() {
            self.restore_routes(previous.clone());
        }
        self.take_back(draft);
    }

    pub fn park_draft(&mut self, draft: Draft) -> Parked {
        let routes = (!draft.held_routes.is_empty()).then(|| self.held_routes());
        if let Some(previous) = draft.held_routes.first() {
            self.restore_routes(previous.clone());
        }
        let draft = self.take_back(draft);
        Parked {
            draft,
            routes,
            revision: self.revision,
        }
    }

    fn take_back(&mut self, mut draft: Draft) -> Draft {
        let marked = self.drafting.take().unwrap_or_default();
        let marked_project = std::mem::take(&mut self.project_marked_in_draft);
        if !draft.pickers.is_empty() {
            draft.pickers = self.put_back(std::mem::take(&mut draft.pickers));
        }
        if self.revision == draft.revision {
            return draft;
        }
        self.modified = draft.modified.iter().chain(&marked).copied().collect();
        self.project_modified = draft.project_modified || marked_project;
        self.drc_rules_modified = draft.drc_rules_modified;
        self.pending_fill = None;
        self.revision = draft.revision;
        self.board_items.forget_after(self.revision);
        self.snap_index.forget_after(self.revision);
        self.board_children.forget_after(self.revision);
        draft
    }

    pub fn inspect_parked<R>(&mut self, parked: &mut Parked, look: impl FnOnce(&Design, &Diff) -> R) -> Result<R, Stale> {
        if parked.revision != self.revision {
            return Err(Stale);
        }
        if parked.draft.pickers.is_empty() {
            return Ok(look(&self.design, &Diff::default()));
        }
        let pickers = self.put_back(std::mem::take(&mut parked.draft.pickers));
        let diff = self.diff(&pickers);
        let seen = look(&self.design, &diff);
        parked.draft.pickers = self.put_back(pickers);
        Ok(seen)
    }

    pub fn commit_parked(&mut self, parked: Parked, label: &str, author: Author) -> Result<Applied, Stale> {
        if parked.revision != self.revision {
            return Err(Stale);
        }
        let mut draft = parked.draft;
        draft.run = self.agent_run;
        if !draft.pickers.is_empty() {
            draft.pickers = self.put_back(std::mem::take(&mut draft.pickers));
            let diff = self.diff(&draft.pickers);
            self.record(&draft.pickers, &diff);
        }
        if let Some(routes) = parked.routes {
            self.restore_routes(routes);
        }
        Ok(self.commit_draft(draft, label, author))
    }
}

fn same(held: &Held, now: &Item) -> bool {
    match (held, now) {
        (Held::Item(before), now) => before == now,
        (Held::Footprint(before), Item::Board(crate::core::pcb_item::BoardItem::Footprint(now))) => **before == *now,
        (Held::Footprint(_), _) => false,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::{Author, Call, CommandError, Engine, TextKind, board_item_map, pcb_snap};
    use crate::kiid::Kiid;
    use crate::pcb::expr::item::ItemId;

    const TRACKS: [&str; 3] = ["cccccccc-0000-4000-8000-000000000001", "cccccccc-0000-4000-8000-000000000002", "cccccccc-0000-4000-8000-000000000003"];

    fn engine(name: &str) -> Engine {
        let dir = crate::test_ref::scratch(&format!("draft-{name}"));
        let file = dir.join("t.kicad_pcb");
        let tracks: String = TRACKS.iter().zip([10, 20, 30]).map(|(id, y)| format!("(segment (start 10 {y}) (end 20 {y}) (width 0.25) (layer \"F.Cu\") (uuid \"{id}\")) ")).collect();
        let board = format!("(kicad_pcb (version 20260206) (generator \"pcbnew\") (generator_version \"10.0\") (general (thickness 1.6)) (paper \"A4\") (layers (0 \"F.Cu\" signal) (2 \"B.Cu\" signal) (25 \"Edge.Cuts\" user)) {tracks})");
        std::fs::write(&file, board).unwrap();
        Engine::open(&file).unwrap()
    }

    fn call(command: &str, args: Value) -> Call {
        Call { command: command.to_string(), args }
    }

    fn edit() -> [Call; 2] {
        [call("item.delete", json!({ "ids": [TRACKS[0]] })), call("item.move", json!({ "ids": [TRACKS[2]], "dx": 5_000_000 }))]
    }

    fn probe() -> Value {
        json!({ "point": [20_000_000, 30_000_000], "layers": ["F.Cu"], "pixel": 10_000.0, "grid": [7_000_000, 7_000_000], "magnetic_tracks": true })
    }

    type Lookups = (Vec<Option<ItemId>>, Value);

    fn cached(engine: &Engine) -> Lookups {
        let items = engine.board_items();
        (TRACKS.iter().map(|id| items.get(&Kiid::parse(id).unwrap()).copied()).collect(), engine.query("board.snap", &probe()).unwrap())
    }

    fn fresh(engine: &Engine) -> Lookups {
        let items = board_item_map(engine.design().pcb());
        (TRACKS.iter().map(|id| items.get(&Kiid::parse(id).unwrap()).copied()).collect(), pcb_snap::snap_board(engine.design().pcb(), &probe()).unwrap())
    }

    #[test]
    fn revision_cache_is_not_stale_after_draft_abort_or_park() {
        for (park, read_before_next_edit) in [(false, false), (false, true), (true, false), (true, true)] {
            let mut engine = engine(&format!("abort-{park}-{read_before_next_edit}"));
            let original = cached(&engine);
            let before = engine.revision();

            let mut draft = engine.begin_draft().unwrap();
            engine.extend_draft(&mut draft, &edit()).unwrap();
            let drafted_revision = engine.revision();
            let drafted = cached(&engine);
            assert!(drafted_revision > before);
            assert_eq!(drafted, fresh(&engine));
            assert_ne!(drafted.0, original.0);
            assert_ne!(drafted.1, original.1);

            match park {
                true => drop(engine.park_draft(draft)),
                false => engine.abort_draft(draft),
            }
            assert_eq!(engine.revision(), before);
            if read_before_next_edit {
                assert_eq!(cached(&engine), original);
                assert_eq!(fresh(&engine), original);
            }

            engine.apply_batch(&[call("item.move", json!({ "ids": [TRACKS[1]], "dy": 1_000_000 }))]).unwrap();
            assert_eq!(cached(&engine), fresh(&engine));
            assert!(engine.revision() > drafted_revision);
        }
    }

    #[test]
    fn the_warm_up_after_an_aborted_draft_rebuilds_the_lookups_of_the_restored_board() {
        let mut engine = engine("warm-after-abort");
        let mut draft = engine.begin_draft().unwrap();
        engine.extend_draft(&mut draft, &edit()).unwrap();
        engine.board_children.prepare(engine.revision(), Default::default);
        engine.abort_draft(draft);
        engine.board_children.prepare(engine.revision(), Default::default);
        assert!(engine.board_children.peek(engine.revision()).is_some(), "the background warm-up is not skipped for a board that is older than the draft");
    }

    #[test]
    fn revision_caches_hold_around_inspect_parked() {
        let mut engine = engine("inspect");
        let original = cached(&engine);
        let mut draft = engine.begin_draft().unwrap();
        engine.extend_draft(&mut draft, &edit()).unwrap();
        cached(&engine);
        let mut parked = engine.park_draft(draft);
        assert_eq!(cached(&engine), original);

        assert_eq!(engine.inspect_parked(&mut parked, |design, _| design.pcb().tracks.len()), Ok(2));
        assert_eq!(cached(&engine), original);
        assert_eq!(fresh(&engine), original);

        engine.commit_parked(parked, "Edit", Author::Human).unwrap();
        assert_eq!(cached(&engine), fresh(&engine));
        assert_ne!(cached(&engine), original);

        engine.undo().unwrap();
        assert_eq!(cached(&engine), fresh(&engine));
        assert_eq!(cached(&engine).0, original.0);
    }

    #[test]
    fn a_draft_rewound_to_nothing_leaves_the_design_unmodified() {
        for commit in [false, true] {
            let mut engine = engine(&format!("rewound-{commit}"));
            let before = engine.revision();
            let mut draft = engine.begin_draft().unwrap();
            let mark = draft.mark();
            engine.extend_draft(&mut draft, &edit()).unwrap();
            engine.rewind_draft(&mut draft, mark);
            match commit {
                true => drop(engine.commit_draft(draft, "Edit", Author::Human)),
                false => engine.abort_draft(draft),
            }
            assert!(engine.modified().is_empty(), "commit {commit}: {:?}", engine.modified());
            assert_eq!(engine.revision(), before, "commit {commit}");
            assert!(engine.undo().is_none());
        }
    }

    #[test]
    fn a_batch_stops_between_commands() {
        let mut engine = engine("batch-stop");
        let before = engine.revision();
        let mut draft = engine.begin_draft().unwrap();
        let calls: Vec<Call> = (0..1_000).map(|_| call("item.move", json!({ "ids": [TRACKS[0]], "dx": 1 }))).collect();
        let seen = std::sync::atomic::AtomicUsize::new(0);
        let error = engine.extend_draft_until(&mut draft, &calls, &|| seen.fetch_add(1, std::sync::atomic::Ordering::SeqCst) >= 10).unwrap_err();
        assert_eq!(error.index, 10, "{error}");
        assert_eq!(error.error, CommandError::Interrupted, "{error}");
        assert!(engine.draft_diff(&draft).is_empty(), "the stopped batch left changes in the draft");
        engine.abort_draft(draft);
        assert_eq!(engine.revision(), before);
        assert!(engine.undo().is_none());
        assert_eq!(cached(&engine), fresh(&engine));
    }

    #[test]
    fn a_draft_that_only_sets_variants_is_listed_parked_and_applied() {
        let mut engine = engine("variants");
        let mut draft = engine.begin_draft().unwrap();
        engine.extend_draft(&mut draft, &[call("board.set_variants", json!({ "variants": [{ "name": "Lite", "description": "" }], "current": "Lite" }))]).unwrap();
        let listed = engine.draft_diff(&draft);
        assert_eq!(listed.modified.iter().map(|change| (change.id.as_str(), change.kind)).collect::<Vec<_>>(), [("variants", "settings")]);
        let parked = engine.park_draft(draft);
        assert_eq!(engine.design().pcb().current_variant, "");
        engine.commit_parked(parked, "variants", Author::Human).unwrap();
        assert_eq!(engine.design().pcb().current_variant, "Lite");
    }

    #[test]
    fn a_project_mark_made_while_a_draft_is_open_survives_abort_and_park() {
        for park in [false, true] {
            let mut engine = engine(&format!("mark-{park}"));
            assert!(!engine.project_modified());
            let mut draft = engine.begin_draft().unwrap();
            engine.extend_draft(&mut draft, &edit()).unwrap();
            engine.mark_text_unsaved(TextKind::Project);
            match park {
                true => drop(engine.park_draft(draft)),
                false => engine.abort_draft(draft),
            }
            assert!(engine.project_modified(), "park {park}");
        }
    }
}
