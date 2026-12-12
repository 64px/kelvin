use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use kelvin_engine::core::{Autorouted, Call};
use kelvin_engine::core::job::{Job, Stop};
use kelvin_engine::geom::V2;
use kelvin_engine::kiid::Kiid;
use serde_json::{Value, json};

use super::super::Active;
use super::super::autoroute_card;
use super::super::super::State;
use super::{Route, advance};
use crate::shell::feedback::Kind;

const ROUTER_STACK: usize = 8 << 20;

pub struct AutorouteRun {
    pub(in crate::shell::tools) job: Arc<Job>,
    items: Vec<Kiid>,
    shove: bool,
    result: Receiver<Result<Autorouted, String>>,
    finished: Arc<AtomicBool>,
}

impl AutorouteRun {
    pub(super) fn shown(job: Arc<Job>) -> AutorouteRun {
        let (send, result) = channel();
        std::mem::forget(send);
        AutorouteRun { job, items: Vec::new(), shove: false, result, finished: Arc::default() }
    }

    pub(in crate::shell::tools) fn ready(&self) -> bool {
        self.finished.load(Ordering::Acquire)
    }
}

pub fn autoroute_selected(s: &mut State) {
    if s.tools.active.is_some() {
        return s.say(Kind::Refusal { near: None }, "Autoroute", "Finish the current tool, then route.");
    }
    let selected = s.shown_selection();
    start(s, &selected, false);
}

pub fn route_again(s: &mut State, items: Vec<Kiid>, shove: bool) {
    if matches!(s.tools.active, Some(Active::Route(_))) {
        super::super::cancel(s);
    }
    if s.tools.active.is_some() {
        return s.say(Kind::Refusal { near: None }, "Autoroute", "Finish the current tool, then route again.");
    }
    start(s, &items, shove);
}

fn arguments(items: &[Kiid], shove: bool) -> Value {
    let mut args = json!({ "items": items.iter().map(Kiid::to_string).collect::<Vec<_>>() });
    if shove {
        args["shove"] = Value::Bool(true);
    }
    args
}

fn start(s: &mut State, selected: &[Kiid], shove: bool) {
    if !matches!(s.ui.view, crate::shell::View::Board) {
        return s.say(Kind::Refusal { near: None }, "Autoroute", "The board editor routes.");
    }
    if s.tools.autoroute_run.is_some() {
        return s.say(Kind::Refusal { near: None }, "Autoroute", "An autoroute is already running.");
    }
    let Some(items) = s.engine.as_ref().map(|engine| engine.routable_items(selected)) else { return };
    if items.is_empty() {
        return s.say(Kind::Refusal { near: None }, "Autoroute", "Select pads, footprints, tracks or vias to route.");
    }
    autoroute_card::close(s);
    s.last_output = Value::Null;
    let args = arguments(&items, shove);
    if s.waker.is_none() {
        return apply(s, Call { command: "board.autoroute".into(), args }, items, shove);
    }
    let input = match s.engine.as_ref().map(|engine| engine.autoroute_input(&args)) {
        Some(Ok(input)) => input,
        Some(Err(error)) => return s.say(Kind::Refusal { near: None }, "Not done", error.to_string()),
        None => return,
    };
    let job = Arc::new(Job::default());
    let (send, result) = channel();
    let finished = Arc::new(AtomicBool::new(false));
    let (running, waker, ended) = (job.clone(), s.waker.clone(), finished.clone());
    let started = std::thread::Builder::new().name("kelvin-autoroute".into()).stack_size(ROUTER_STACK).spawn(move || {
        let _ = send.send(input.run(&running).map_err(|error| error.to_string()));
        ended.store(true, Ordering::Release);
        if let Some(waker) = waker {
            waker();
        }
    });
    match started {
        Ok(_) => s.tools.autoroute_run = Some(AutorouteRun { job, items, shove, result, finished }),
        Err(error) => s.say(Kind::Refusal { near: None }, "Not done", error.to_string()),
    }
}

pub fn stop(s: &mut State) -> bool {
    let Some(run) = s.tools.autoroute_run.as_ref() else { return false };
    if run.job.stop() == Stop::Run {
        run.job.cancel();
    } else {
        run.job.discard();
    }
    true
}

pub fn forget(s: &mut State) {
    autoroute_card::close(s);
    if let Some(run) = s.tools.autoroute_run.take() {
        run.job.cancel();
    }
}

pub fn take(s: &mut State) -> bool {
    if s.away.is_some() || s.tools.active.is_some() || !s.tools.select.at_rest() || s.engine.as_ref().is_none_or(|engine| engine.drafting()) {
        return false;
    }
    let Some(run) = &s.tools.autoroute_run else { return false };
    let (items, shove) = (run.items.clone(), run.shove);
    let done = match run.result.try_recv() {
        Ok(done) => done,
        Err(TryRecvError::Empty) => return false,
        Err(TryRecvError::Disconnected) => Err("The autoroute stopped before it finished.".to_string()),
    };
    s.tools.autoroute_run = None;
    match done {
        Ok(done) => {
            if s.engine.as_mut().is_some_and(|engine| engine.hand_over_autorouted(done)) {
                apply(s, Call { command: "board.merge_autorouted".into(), args: json!({}) }, items, shove);
            } else {
                s.say(Kind::Refusal { near: None }, "Autoroute", "The board changed while it routed, so the routes were not kept. Run it again.");
            }
        }
        Err(error) => s.say(Kind::Refusal { near: None }, "Not done", error),
    }
    true
}

fn apply(s: &mut State, call: Call, items: Vec<Kiid>, shove: bool) {
    match s.engine_apply(call) {
        Ok(_) => finished(s, items, shove),
        Err(error) => s.say(Kind::Refusal { near: None }, "Not done", error),
    }
}

fn finished(s: &mut State, items: Vec<Kiid>, shove: bool) {
    let output = std::mem::take(&mut s.last_output);
    let routed = output["routed"].as_u64().unwrap_or(0);
    let failed: Vec<Value> = output["failed"].as_array().cloned().unwrap_or_default();
    let skipped: Vec<Value> = output["skipped"].as_array().cloned().unwrap_or_default();
    let skipped_count = skipped.len();
    let stopped = output["cancelled"].as_bool().unwrap_or(false);
    let not_tried = output["not_tried_count"].as_u64().unwrap_or(0);
    s.last_output = output;
    let mut card_rows = failed.clone();
    for entry in &skipped {
        card_rows.push(json!({ "net": entry["net"], "reason": entry["reason"], "at": entry["from"], "to": entry["to"] }));
    }
    autoroute_card::report(s, routed, &card_rows);
    autoroute_card::offer_again(s, items, shove);
    if stopped {
        s.say(Kind::Info, "Autoroute", format!("Stopped: {routed} routed, {not_tried} not tried."));
        return;
    }
    if !failed.is_empty() {
        let queue: VecDeque<V2> = failed.iter().filter_map(|entry| Some(V2::new(i32::try_from(entry["at"][0].as_i64()?).ok()?, i32::try_from(entry["at"][1].as_i64()?).ok()?))).collect();
        if s.ui.view == crate::shell::View::Board {
            hand_over(s, queue);
        }
        return;
    }
    let text = match (routed, skipped_count) {
        (0, 0) => "Nothing to route for the selection.".to_string(),
        (0, count) => format!("{count} connections end in a copper zone: add a via or a track to the pour."),
        (routed, 0) => format!("{routed} connections routed."),
        (routed, count) => format!("{routed} connections routed. {count} end in a copper zone."),
    };
    s.say(Kind::Info, "Autoroute", text);
}

pub fn finish_by_hand(s: &mut State) {
    let queue: VecDeque<V2> = s.last_output["failed"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| Some(V2::new(i32::try_from(entry["at"][0].as_i64()?).ok()?, i32::try_from(entry["at"][1].as_i64()?).ok()?)))
        .collect();
    hand_over(s, queue);
}

pub fn hand_over(s: &mut State, queue: VecDeque<V2>) {
    if queue.is_empty() {
        return;
    }
    s.tools.select.cancel();
    s.set_selection(Default::default());
    s.tools.active = Some(Active::Route(Route { queue, looping: true, original_layer: Some(s.doc.active_layer), ..Route::default() }));
    advance(s);
}

#[cfg(test)]
mod tests {
    use kelvin_engine::pcb::track::BoardTrack;

    use super::*;
    use crate::shell::open;

    use crate::test_ref::pic_project as pic_path;

    #[test]
    #[ignore = "release: two real autoroute runs on the demo board; one-undo atomicity is real but the runs cost far too much per edit"]
    fn the_connections_that_a_run_autoroutes_without_a_failure_are_one_undo_step() {
        let path = std::path::Path::new(pic_path());
        let mut s = State::blank();
        s.install(open::open(path, s.look(), None).unwrap());
        s.ui.view = crate::shell::View::Board;
        let horizontal: Vec<Kiid> = {
            let board = s.engine.as_ref().unwrap().design().pcb();
            board
                .tracks
                .iter()
                .filter_map(|t| match t {
                    BoardTrack::Track(t) if t.mid.is_none() && t.start.y == t.end.y && (t.end.x - t.start.x).abs() > 3_000_000 => Some(t.uuid),
                    _ => None,
                })
                .take(2)
                .collect()
        };
        let ids: Vec<String> = horizontal.iter().map(Kiid::to_string).collect();
        s.engine_apply(Call { command: "board_item.delete".into(), args: json!({ "ids": ids }) }).unwrap();
        let pads: Vec<Kiid> = {
            let design = s.engine.as_ref().unwrap().design();
            let board = design.board.as_ref().map(|(_, board)| &**board).unwrap();
            let edges = design.connectivity().unwrap().unconnected_edges();
            let first = edges.first().expect("the deleted tracks left connections");
            let second = edges.iter().find(|edge| edge.source != first.source && edge.source != first.target && edge.target != first.source && edge.target != first.target).expect("a second connection on other pads");
            vec![board.item_uuid(first.source), board.item_uuid(second.source)]
        };
        let before = s.engine.as_ref().unwrap().design().pcb().tracks.len();
        s.set_selection(pads.into_iter().collect());
        autoroute_selected(&mut s);
        assert!(s.tools.active.is_none(), "both connections routed without a hand over: {}", s.last_output);
        assert_eq!(s.last_output["routed"].as_u64(), Some(2), "{}", s.last_output);
        assert!(s.engine.as_ref().unwrap().design().pcb().tracks.len() > before);
        s.history_apply(false).unwrap();
        assert_eq!(s.engine.as_ref().unwrap().design().pcb().tracks.len(), before, "one undo takes the tracks of both connections back");
    }


    #[test]
    fn a_selection_with_nothing_to_route_gets_a_toast() {
        let (mut s, _) = one_open_connection();
        let drawing = s.engine.as_ref().unwrap().design().pcb().drawings[0].uuid();
        s.set_selection(std::iter::once(drawing).collect());
        autoroute_selected(&mut s);
        let said: Vec<&str> = s.ui.toasts.iter().map(|toast| toast.detail.as_str()).collect();
        assert!(said.contains(&"Select pads, footprints, tracks or vias to route."), "{said:?}");
        assert!(s.tools.autoroute_run.is_none());
    }

    #[test]
    fn an_edit_while_an_autoroute_runs_is_refused_and_the_result_is_kept() {
        let (mut s, pad) = one_open_connection();
        let before = s.engine.as_ref().unwrap().design().pcb().tracks.len();
        s.set_selection(std::iter::once(pad).collect());
        autoroute_selected(&mut s);
        assert!(s.tools.autoroute_run.is_some(), "the run started");
        let drawing = s.engine.as_ref().unwrap().design().pcb().drawings[0].uuid();
        let refused = s.engine_apply(Call { command: "board_item.delete".into(), args: json!({ "ids": [drawing.to_string()] }) });
        assert!(refused.unwrap_err().contains("locked"), "the edit is refused while the board is locked");
        wait(&mut s);
        let board = s.engine.as_ref().unwrap().design().pcb();
        assert!(board.drawings.iter().any(|item| item.uuid() == drawing), "the refused delete did not happen");
        assert!(board.tracks.len() > before, "the routes of the run are on the board: {} tracks, was {before}", board.tracks.len());
        assert_eq!(s.last_output["routed"].as_u64(), Some(1), "{}", s.last_output);
    }

    #[test]
    fn undo_while_an_autoroute_runs_is_refused() {
        let (mut s, pad) = one_open_connection();
        s.set_selection(std::iter::once(pad).collect());
        autoroute_selected(&mut s);
        assert!(s.tools.autoroute_run.is_some(), "the run started");
        assert!(s.history_apply(false).unwrap_err().contains("locked"), "undo is refused while the board is locked");
        wait(&mut s);
    }

    #[test]
    fn a_run_whose_connections_end_in_a_zone_says_so() {
        let (mut s, _pad) = one_open_connection();
        s.last_output = json!({
            "routed": 0, "failed": [], "cancelled": false, "not_tried_count": 0,
            "skipped": [{ "net": "GND", "from": [0, 0], "to": [1_000_000, 0], "from_name": "U1.1", "to_name": "zone F.Cu", "reason": "the connection ends in a copper zone: add a via or a track to the pour" }],
        });
        finished(&mut s, Vec::new(), false);
        let said: Vec<&str> = s.ui.toasts.iter().map(|toast| toast.detail.as_str()).collect();
        assert!(said.iter().any(|detail| detail.contains("end in a copper zone")), "{said:?}");
        assert!(s.tools.autoroute_card.is_some(), "the card opens for the skipped connection");
    }

    #[test]
    fn leaving_the_project_stops_the_run_and_takes_no_result_of_it() {
        let (mut s, pad) = one_open_connection();
        s.set_selection(std::iter::once(pad).collect());
        autoroute_selected(&mut s);
        let job = s.tools.autoroute_run.as_ref().unwrap().job.clone();
        s.forget_work_beside_the_frame();
        assert!(job.cancelled());
        assert!(s.tools.autoroute_run.is_none() && !take(&mut s));
    }


    #[test]
    #[ignore = "release: real long autoroute beside live frames cancelled by Escape; interaction is real but the run dominates test time"]
    fn esc_stops_while_an_autoroute_routes_beside_them() {
        let (mut rt, _) = crate::shell::right_drag_tests::board();
        let mut tracks = 0;
        rt.update(|s: &mut State, _| {
            s.first_frame = true;
            s.waker = Some(Arc::new(|| {}));
            let ids: Vec<String> = s.engine.as_ref().unwrap().design().pcb().tracks.iter().map(|track| track.uuid().to_string()).collect();
            s.engine_apply(Call { command: "board_item.delete".into(), args: json!({ "ids": ids }) }).unwrap();
            let footprints = s.engine.as_ref().unwrap().design().pcb().footprints.iter().map(|footprint| footprint.uuid).collect();
            s.set_selection(footprints);
        });
        for frame in 0.. {
            rt.frame(1.0 / 120.0);
            if frame >= 120 && rt.state.away.is_none() && rt.state.engine.is_some() {
                break;
            }
        }
        rt.update(|s: &mut State, _| {
            tracks = s.engine.as_ref().unwrap().design().pcb().tracks.len();
            autoroute_selected(s);
        });
        let s = &rt.state;
        let job = s.tools.autoroute_run.as_ref().unwrap_or_else(|| panic!("the run started: engine {} away {} tool {} selected {}", s.engine.is_some(), s.away.is_some(), s.tools.active.is_some(), s.shown_selection().len())).job.clone();
        for _ in 0..40 {
            rt.frame(1.0 / 120.0);
        }
        assert!(rt.state.tools.autoroute_run.is_some(), "the run lasts longer than the frames measured");
        assert!(rt.state.away.is_none() && rt.state.engine.is_some(), "the engine stays with the frame");
        rt.key(rune::KeyEvent { key: rune::Key::Escape, mods: rune::Mods::default() });
        rt.frame(1.0 / 120.0);
        assert!(job.cancelled(), "Esc reaches the app while it routes");
        while rt.state.tools.autoroute_run.is_some() {
            std::thread::sleep(std::time::Duration::from_millis(5));
            rt.frame(1.0 / 120.0);
        }
        let (done, total) = job.progress();
        assert!(total == 0 || done < total, "stopped early: {done} of {total}");
        assert!(rt.state.engine.as_ref().unwrap().design().pcb().tracks.len() >= tracks);
    }

    fn one_open_connection() -> (State, Kiid) {
        let mut s = State::blank();
        s.install(open::open(std::path::Path::new(pic_path()), s.look(), None).unwrap());
        s.ui.view = crate::shell::View::Board;
        let track = s
            .engine
            .as_ref()
            .unwrap()
            .design()
            .pcb()
            .tracks
            .iter()
            .find_map(|t| match t {
                BoardTrack::Track(t) if t.mid.is_none() && t.start.y == t.end.y && (t.end.x - t.start.x).abs() > 3_000_000 => Some(t.uuid),
                _ => None,
            })
            .unwrap();
        s.engine_apply(Call { command: "board_item.delete".into(), args: json!({ "ids": [track.to_string()] }) }).unwrap();
        let design = s.engine.as_ref().unwrap().design();
        let pad = design.pcb().item_uuid(design.connectivity().unwrap().unconnected_edges()[0].source);
        s.waker = Some(Arc::new(|| {}));
        (s, pad)
    }

    fn wait(s: &mut State) {
        let began = std::time::Instant::now();
        while s.tools.autoroute_run.is_some() {
            take(s);
            assert!(began.elapsed() < std::time::Duration::from_secs(120), "the run ends");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    #[test]
    fn a_run_that_ends_while_another_view_shows_starts_no_router_there() {
        let (mut s, pad) = one_open_connection();
        s.set_selection(std::iter::once(pad).collect());
        autoroute_selected(&mut s);
        assert!(s.tools.autoroute_run.is_some());
        s.set_view(crate::shell::View::Schematic);
        wait(&mut s);
        assert!(s.tools.active.is_none(), "{}", s.last_output);
    }

    #[test]
    fn a_graphic_in_the_selection_does_not_stop_the_autoroute() {
        let (mut s, pad) = one_open_connection();
        let graphic = {
            let board = s.engine.as_ref().unwrap().design().pcb();
            board.drawings.iter().map(|drawing| drawing.uuid()).next().expect("the board has a drawing")
        };
        s.set_selection([pad, graphic].into_iter().collect());
        assert_eq!(s.shown_selection().len(), 2);
        autoroute_selected(&mut s);
        assert!(s.tools.autoroute_run.is_some(), "the run started");
        wait(&mut s);
    }
}
