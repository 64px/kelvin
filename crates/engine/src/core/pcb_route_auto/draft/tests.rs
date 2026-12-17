use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};

use crate::core::Engine;
use crate::core::job::{Job, Stop};
use crate::core::pcb_tests::call;
use crate::core::route_critic_tests::on_disk;
use crate::core::route_run_tests::fuzz_board;
use crate::vcs::{HistoryConfig, LocalHistory};

fn history_of(file: &Path) -> LocalHistory {
    LocalHistory::with_config(file.parent().unwrap(), HistoryConfig::load())
}

fn routed(engine: &mut Engine, args: Value) -> (Arc<Job>, Value) {
    crate::project::protect_user_settings();
    let job = Arc::new(Job::default());
    job.keep_drafts();
    engine.set_run_job(job.clone());
    let output = engine.apply_batch(&[call("board.autoroute", args)]).unwrap().output.remove(0);
    (job, output)
}

fn offered(file: &Path) -> bool {
    history_of(file).checked_recovery_offer().is_some()
}

#[test]
fn a_checked_route_survives_the_process_without_touching_the_board_and_a_discard_drops_it() {
    let (mut engine, file) = on_disk("draft-kept", &fuzz_board(1), "", "{}");
    let disk = std::fs::read(&file).unwrap();
    let (job, output) = routed(&mut engine, json!({}));
    assert!(output["routed"].as_u64() > Some(0), "{output}");
    assert_eq!(std::fs::read(&file).unwrap(), disk);
    let tracks = engine.design().pcb().tracks.len();
    drop(engine);
    let history = history_of(&file);
    let (offer, expected) = history.checked_recovery_offer().expect("a later process is offered the route");
    let (state, files) = history.draft_files(&offer, &expected).unwrap();
    assert!(state.route_candidate, "{state:?}");
    assert_eq!(Engine::open_draft(&file, &files).unwrap().design().pcb().tracks.len(), tracks);

    job.discard();
    job.retract_draft();
    assert!(!offered(&file));
    assert_eq!(std::fs::read(&file).unwrap(), disk);
}

#[test]
fn a_route_over_a_board_that_changed_on_disk_stores_no_draft() {
    let (mut engine, file) = on_disk("draft-moved", &fuzz_board(1), "", "{}");
    let mut outside = std::fs::read(&file).unwrap();
    outside.push(b'\n');
    std::fs::write(&file, &outside).unwrap();
    let (job, output) = routed(&mut engine, json!({}));
    assert!(output["routed"].as_u64() > Some(0), "{output}");
    assert!(!offered(&file));
    assert!(job.draft_note().is_some_and(|note| note.contains("changed on disk")), "{:?}", job.draft_note());
    assert_eq!(std::fs::read(&file).unwrap(), outside);
}

#[test]
fn a_dry_run_and_a_preview_store_no_draft() {
    for (name, args, preview) in [("draft-dry", json!({ "dry_run": true }), false), ("draft-preview", json!({}), true)] {
        let (mut engine, file) = on_disk(name, &fuzz_board(1), "", "{}");
        crate::project::protect_user_settings();
        let job = Arc::new(Job::default());
        job.keep_drafts();
        job.set_previewing(preview);
        engine.set_run_job(job.clone());
        engine.apply_batch(&[call("board.autoroute", args)]).unwrap();
        assert!(!offered(&file), "{name}");
        assert_eq!(job.draft_note(), None, "{name}");
    }
}

#[test]
fn a_route_stops_searching_before_the_callers_limit_and_stops_checking_at_it() {
    let job = Job::default();
    job.bound(Duration::from_secs(100));
    job.restart(None);
    assert!(!job.cancelled());
    job.note_check(Duration::from_secs(31));
    assert!(job.cancelled(), "10 s plus three checks of 31 s do not fit in what is left");
    assert_eq!((job.stop(), job.stopped_because()), (Stop::Run, Some("time_limit")));
    job.note_check(Duration::from_secs(100));
    assert_eq!(job.stop(), Stop::Finish, "no time is left to check anything more");
    job.route_ended();
    assert_eq!(job.stop(), Stop::Run, "the reserve belongs to the route alone");
}
