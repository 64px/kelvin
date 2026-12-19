use super::*;
use crate::update::target::fake_unit;

fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("kelvin-swap-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    folder
}

fn root_of(parent: &Path) -> PathBuf {
    parent.join("apps").join(if cfg!(target_os = "macos") { "Kelvin.app" } else { "Kelvin" })
}

fn seen_version(root: &Path) -> String {
    installed_version(root).unwrap_or_else(|_| "nothing".to_owned())
}

fn break_version(root: &Path) {
    let file = if cfg!(target_os = "macos") { root.join("Contents").join("Info.plist") } else { root.join("VERSION") };
    std::fs::write(file, "not a version\n").unwrap();
}

fn made_stage(txn: &Txn) {
    std::fs::create_dir_all(txn.stage()).unwrap();
}

fn fixture(name: &str) -> (PathBuf, Txn) {
    let parent = folder(name);
    let mut txn = Txn::new("0.3.0", "0.2.1", &root_of(&parent), None);
    fake_unit(&txn.root, "0.2.1");
    made_stage(&txn);
    fake_unit(&txn.staged(), "0.3.0");
    txn.phase = Phase::Staging;
    (parent, txn)
}

fn work_of(parent: &Path) -> (Work, Guard) {
    let work = Work(parent.join("cache"));
    let guard = journal::lock(&work).unwrap().unwrap();
    (work, guard)
}

#[test]
fn the_staged_version_takes_the_place_of_the_install_and_the_old_one_is_kept_in_the_update_folder_by_an_atomic_exchange_where_the_system_has_one() {
    let (parent, txn) = fixture("exchange");
    swap_in(&txn).unwrap();
    assert_eq!(seen_version(&txn.root), "0.3.0");
    assert!(backup_of(&txn).is_some_and(|backup| backup.starts_with(txn.stage())), "the old version is inside the folder that this transaction made");
    let _ = std::fs::remove_dir_all(&parent);
}

#[test]
fn without_an_atomic_exchange_two_renames_do_the_same_and_the_old_version_is_kept_in_the_same_folder() {
    let (parent, txn) = fixture("renames");
    swap_through(&txn, |_, _| Ok(false), |from, to, limit| rename_within(from, to, limit)).unwrap();
    assert_eq!((seen_version(&txn.root), seen_version(&txn.old())), ("0.3.0".to_owned(), "0.2.1".to_owned()));
    let _ = std::fs::remove_dir_all(&parent);
}

#[cfg(unix)]
#[test]
fn two_folders_change_places_in_one_step_and_the_old_one_is_never_missing() {
    let parent = folder("atomic");
    let (one, two) = (parent.join("one"), parent.join("two"));
    std::fs::create_dir_all(&one).unwrap();
    std::fs::create_dir_all(&two).unwrap();
    std::fs::write(one.join("name"), "one").unwrap();
    std::fs::write(two.join("name"), "two").unwrap();
    match exchange_atomically(&one, &two) {
        Ok(true) => assert_eq!((std::fs::read_to_string(one.join("name")).unwrap(), std::fs::read_to_string(two.join("name")).unwrap()), ("two".to_owned(), "one".to_owned())),
        other => panic!("this system has no atomic exchange for folders: {other:?}"),
    }
    assert!(exchange_atomically(&one, &parent.join("absent")).is_err(), "a real failure of the exchange is an error and not a quiet fall back to two renames");
    let _ = std::fs::remove_dir_all(&parent);
}

#[test]
fn a_swap_that_fails_leaves_the_install_as_it_was_and_never_touches_what_was_in_the_way() {
    let (parent, txn) = fixture("absent");
    std::fs::create_dir_all(txn.old()).unwrap();
    std::fs::write(txn.old().join("mine"), "x").unwrap();
    assert!(swap_in(&txn).unwrap_err().contains("in the way"));
    assert_eq!((seen_version(&txn.root), txn.old().join("mine").exists()), ("0.2.1".to_owned(), true));
    std::fs::remove_dir_all(txn.old()).unwrap();
    let failing = swap_through(&txn, |_, _| Err(std::io::Error::other("the disk said no")), rename_within);
    assert!(failing.unwrap_err().contains("the disk said no"));
    assert_eq!((seen_version(&txn.root), seen_version(&txn.staged())), ("0.2.1".to_owned(), "0.3.0".to_owned()));
    std::fs::remove_dir_all(txn.staged()).unwrap();
    let mut moved = Vec::new();
    let missing = swap_through(&txn, |_, _| Ok(false), |from, to, _| {
        moved.push((from.to_owned(), to.to_owned()));
        Ok(())
    });
    assert!(missing.unwrap_err().contains("is missing") && moved.is_empty(), "a missing new version is found before the install is moved aside: {moved:?}");
    let _ = std::fs::remove_dir_all(&parent);
}

#[test]
fn a_swap_that_fails_after_the_old_version_moved_aside_puts_it_back() {
    let (parent, txn) = fixture("half");
    let (root, staged) = (txn.root.clone(), txn.staged());
    let refused = swap_through(&txn, |_, _| Ok(false), |from, to, limit| if from == staged && to == root { Err("the disk said no".to_owned()) } else { rename_within(from, to, limit) });
    assert_eq!(refused.unwrap_err(), "the disk said no");
    assert_eq!((seen_version(&txn.root), seen_version(&txn.staged()), txn.old().exists()), ("0.2.1".to_owned(), "0.3.0".to_owned(), false));
    let _ = std::fs::remove_dir_all(&parent);
}

fn after_exchange(name: &str, phase: Phase) -> (PathBuf, Txn) {
    let (parent, mut txn) = fixture(name);
    swap_in(&txn).unwrap();
    txn.phase = phase;
    (parent, txn)
}

fn after_renames(name: &str, phase: Phase) -> (PathBuf, Txn) {
    let (parent, mut txn) = fixture(name);
    swap_through(&txn, |_, _| Ok(false), rename_within).unwrap();
    txn.phase = phase;
    (parent, txn)
}

#[test]
fn a_swap_is_undone_from_every_state_that_a_crash_can_leave_and_the_folder_that_the_transaction_made_goes_with_it() {
    for (label, build) in [("exchanged", after_exchange as fn(&str, Phase) -> (PathBuf, Txn)), ("renamed", after_renames)] {
        let (parent, txn) = build(label, Phase::Swapping);
        let (_work, guard) = work_of(&parent);
        restore(&guard, &txn).unwrap();
        assert_eq!((seen_version(&txn.root), txn.stage().exists()), ("0.2.1".to_owned(), false), "{label}");
        let _ = std::fs::remove_dir_all(&parent);
    }
    let (parent, txn) = fixture("nothing-moved");
    let (_work, guard) = work_of(&parent);
    restore(&guard, &txn).unwrap();
    assert_eq!((seen_version(&txn.root), txn.stage().exists()), ("0.2.1".to_owned(), false), "a crash while staging");
    let _ = std::fs::remove_dir_all(&parent);

    let (parent, mut txn) = fixture("gap");
    std::fs::create_dir_all(txn.stage()).unwrap();
    std::fs::rename(&txn.root, txn.old()).unwrap();
    txn.phase = Phase::Swapping;
    let (_work, guard) = work_of(&parent);
    assert!(!txn.root.exists());
    restore(&guard, &txn).unwrap();
    assert_eq!((seen_version(&txn.root), txn.stage().exists()), ("0.2.1".to_owned(), false), "a crash between the two renames of the fall back");
    let _ = std::fs::remove_dir_all(&parent);
}

#[test]
fn a_state_that_is_not_one_of_those_stops_and_keeps_every_folder_and_the_record() {
    let (parent, mut txn) = after_renames("unknown", Phase::Swapped);
    break_version(&txn.root);
    let (work, guard) = work_of(&parent);
    journal::write(&guard, &txn).unwrap();
    let error = restore(&guard, &txn).unwrap_err();
    assert!(error.contains("does not recognise") && error.contains("kept"), "{error}");
    assert!(txn.old().exists() && txn.stage().exists() && work.journal().exists(), "an unreadable version of the install deletes nothing");

    txn.phase = Phase::Staging;
    fake_unit(&txn.root, "0.2.1");
    fake_unit(&txn.old(), "0.2.1");
    fake_unit(&txn.staged(), "0.3.0");
    let error = restore(&guard, &txn).unwrap_err();
    assert!(error.contains("does not recognise"), "an old version in two places is not a state that Kelvin made: {error}");
    assert!(txn.stage().exists(), "{error}");
    let _ = std::fs::remove_dir_all(&parent);

    let (parent, txn) = after_exchange("third-version", Phase::Swapping);
    fake_unit(&txn.staged(), "0.9.9");
    let (_work, guard) = work_of(&parent);
    let error = restore(&guard, &txn).unwrap_err();
    assert!(error.contains("does not recognise"), "{error}");
    assert_eq!((seen_version(&txn.root), seen_version(&txn.staged())), ("0.3.0".to_owned(), "0.9.9".to_owned()), "a folder that is not the old version is never exchanged into the install");
    let _ = std::fs::remove_dir_all(&parent);
}

#[test]
fn a_pending_record_has_nothing_to_undo_and_removing_it_touches_no_folder_beside_the_install() {
    let parent = folder("pending");
    let txn = Txn::new("0.3.0", "0.2.1", &root_of(&parent), None);
    fake_unit(&txn.root, "0.2.1");
    std::fs::create_dir_all(txn.stage()).unwrap();
    std::fs::write(txn.stage().join("mine"), "not made by this transaction").unwrap();
    let (_work, guard) = work_of(&parent);
    restore(&guard, &txn).unwrap();
    assert!(txn.stage().join("mine").exists(), "a folder with this name that the record does not say it made is not deleted");
    let _ = std::fs::remove_dir_all(&parent);
}

#[test]
fn committing_deletes_the_folder_that_held_the_old_version_and_the_download_and_keeps_an_old_install_that_holds_a_users_file() {
    let (parent, txn) = after_exchange("commit", Phase::Swapped);
    let (work, guard) = work_of(&parent);
    std::fs::create_dir_all(work.0.join(&txn.version)).unwrap();
    std::fs::write(work.0.join(&txn.version).join("SHA256SUMS"), "kept for the install").unwrap();
    journal::write(&guard, &txn).unwrap();
    assert!(commit_with(&guard, &txn, &|_| Ok(())).is_empty());
    assert!(!txn.stage().exists() && !work.0.join(&txn.version).exists() && !work.journal().exists());
    assert_eq!(seen_version(&txn.root), "0.3.0");
    let _ = std::fs::remove_dir_all(&parent);

    let (parent, txn) = after_exchange("commit-user-file", Phase::Swapped);
    let backup = backup_of(&txn).unwrap();
    std::fs::write(backup.join("notes.txt"), "a user's file added after the check").unwrap();
    let (_work, guard) = work_of(&parent);
    let problems = commit_with(&guard, &txn, &|_| Err("it holds a file that is not Kelvin's".to_owned()));
    assert!(problems.iter().any(|problem| problem.contains("could not be checked") && problem.contains("stays in")), "{problems:?}");
    assert_eq!(std::fs::read_to_string(backup.join("notes.txt")).unwrap(), "a user's file added after the check", "the file is not lost");
    assert!(txn.stage().exists());
    let _ = std::fs::remove_dir_all(&parent);
}

#[cfg(not(target_os = "macos"))]
#[test]
fn the_check_of_an_old_install_before_it_is_deleted_names_a_users_file_where_there_is_no_signature_to_check() {
    let (parent, txn) = after_exchange("intact", Phase::Swapped);
    let backup = backup_of(&txn).unwrap();
    assert_eq!(intact(&backup), Ok(()));
    std::fs::write(backup.join("notes.txt"), "a user's file").unwrap();
    assert!(intact(&backup).unwrap_err().contains("notes.txt"));
    let _ = std::fs::remove_dir_all(&parent);
}

#[test]
fn an_old_version_that_cannot_be_identified_is_kept_with_everything_else_in_its_folder_and_never_deleted_on_a_guess() {
    let (parent, txn) = after_exchange("unidentified", Phase::Swapped);
    let (work, guard) = work_of(&parent);
    std::fs::remove_file(txn.old().join("VERSION")).ok();
    std::fs::remove_file(app_program(&txn.old())).ok();
    std::fs::remove_file(app_program(&txn.staged())).ok();
    let problems = commit_with(&guard, &txn, &|_| Ok(()));
    assert!(problems.iter().any(|problem| problem.contains("could not be identified")), "{problems:?}");
    assert!(txn.stage().exists(), "the folder that may hold the old version stays");
    assert!(!work.journal().exists(), "the record is cleared, and what was kept is named in the message");
    let _ = std::fs::remove_dir_all(&parent);
}

#[test]
fn an_old_folder_without_its_program_is_not_taken_for_the_old_version_and_a_folder_that_cannot_be_read_is_unreadable_and_not_missing() {
    let parent = folder("seen");
    let root = root_of(&parent);
    assert_eq!(seen(&root), Seen::Missing);
    fake_unit(&root, "0.2.1");
    assert_eq!(seen(&root), Seen::Version("0.2.1".to_owned()));
    std::fs::remove_file(app_program(&root)).unwrap();
    assert_eq!(seen(&root), Seen::Unreadable, "a version file without its program is not a version that can run");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::create_dir_all(parent.join("locked").join("inner")).unwrap();
        std::fs::set_permissions(parent.join("locked"), std::fs::Permissions::from_mode(0o000)).unwrap();
        let outcome = seen(&parent.join("locked").join("inner"));
        std::fs::set_permissions(parent.join("locked"), std::fs::Permissions::from_mode(0o755)).unwrap();
        if !std::env::var("USER").is_ok_and(|user| user == "root") {
            assert_eq!(outcome, Seen::Unreadable, "a folder that cannot be read is not a folder that is gone");
        }
    }
    let _ = std::fs::remove_dir_all(&parent);
}

#[cfg(unix)]
mod scripted {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    const LIMITS: Limits = Limits { exit: Duration::from_secs(2), start: Duration::from_secs(3), verify: trusting };
    fn trusting(_: &Path) -> Result<(), String> {
        Ok(())
    }
    const NEW_APP_OK: &str = "if [ \"$1\" = --version ]; then exit 0; fi; touch 'ACK'";
    const NEW_APP_QUITS: &str = "exit 0";

    fn program(root: &Path, which: &str, script: &str) {
        let path = if which == "cli" { cli_program(root) } else { app_program(root) };
        std::fs::write(&path, format!("#!/bin/sh\n{script}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    struct Setup {
        parent: PathBuf,
        work: Work,
        txn: Txn,
    }

    fn setup(name: &str, relaunch: bool) -> Setup {
        let parent = folder(name);
        let work = Work(parent.join("cache"));
        let txn = Txn::new("0.3.0", "0.2.1", &root_of(&parent), relaunch.then(Vec::new));
        fake_unit(&txn.root, "0.2.1");
        program(&txn.root, "cli", "exit 0");
        program(&txn.root, "app", &format!("touch '{}'", parent.join("old-started").display()));
        Setup { parent, work, txn }
    }

    fn wait_for(path: &Path) -> bool {
        let started = Instant::now();
        while !path.exists() && started.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        path.exists()
    }

    fn fill(new_cli: &str, new_app: &str, ack: &Path) -> impl FnOnce(&Txn) -> Result<(), Stop> {
        let (cli, app) = (new_cli.to_owned(), new_app.replace("ACK", &ack.display().to_string()));
        move |txn| {
            fake_unit(&txn.staged(), "0.3.0");
            program(&txn.staged(), "cli", &cli);
            program(&txn.staged(), "app", &app);
            Ok(())
        }
    }

    fn install(setup: &Setup, new_cli: &str, new_app: &str, limits: &Limits) -> Result<(), String> {
        let guard = journal::lock(&setup.work).unwrap().expect("the lock is free");
        run(&guard, setup.txn.clone(), limits, fill(new_cli, new_app, &setup.work.ack(&setup.txn.id)))
    }

    fn phase_of(work: &Work) -> Option<Phase> {
        let guard = journal::lock(work).unwrap().unwrap();
        journal::read(&guard).unwrap().map(|txn| txn.phase)
    }

    #[test]
    fn the_old_version_is_started_again_only_from_a_folder_that_is_still_a_package() {
        let Setup { parent, work, txn } = setup("not-a-package", true);
        let started = parent.join("old-started");
        launch_old(&txn, &work.log());
        assert!(wait_for(&started), "an old install that is whole is started again");
        if cfg!(target_os = "macos") {
            break_version(&txn.root);
        } else {
            std::fs::remove_file(txn.root.join(crate::update::target::MARKER)).unwrap();
        }
        launch_old(&txn, &work.log());
        let log = std::fs::read_to_string(work.log()).unwrap();
        assert!(log.contains("was not started again"), "{log}");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn the_old_version_is_started_again_in_the_folder_that_the_failed_start_was_made_in() {
        let Setup { parent, work, mut txn } = setup("cwd", true);
        let here = parent.join("project folder");
        std::fs::create_dir_all(&here).unwrap();
        txn.cwd = Some(here.clone());
        let record = parent.join("cwd-record");
        program(&txn.root, "app", &format!("pwd > '{}'", record.display()));
        launch_old(&txn, &work.log());
        let started = Instant::now();
        while std::fs::read_to_string(&record).unwrap_or_default().trim().is_empty() && started.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(20));
        }
        let seen = std::fs::read_to_string(&record).unwrap();
        assert_eq!(std::fs::canonicalize(seen.trim()).unwrap(), std::fs::canonicalize(&here).unwrap(), "a relative project argument means what it meant when it was typed");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_new_version_that_runs_and_confirms_the_first_frame_replaces_the_old_one_and_the_old_one_is_deleted() {
        let setup = setup("opens", true);
        install(&setup, "exit 0", NEW_APP_OK, &LIMITS).unwrap();
        let Setup { parent, work, txn } = setup;
        assert_eq!((seen_version(&txn.root), txn.stage().exists(), work.journal().exists(), work.refused().exists()), ("0.3.0".to_owned(), false, false, false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_new_version_whose_command_line_program_or_whose_window_program_does_not_even_answer_is_rolled_back_and_its_number_is_refused() {
        for (label, cli, app) in [("cli", "exit 3", NEW_APP_OK), ("app", "exit 0", "exit 5")] {
            let setup = setup(&format!("silent-{label}"), false);
            let error = install(&setup, cli, app, &LIMITS).unwrap_err();
            assert!(error.contains("stopped at once"), "{label}: {error}");
            let Setup { parent, work, txn } = setup;
            assert_eq!((seen_version(&txn.root), txn.stage().exists(), work.journal().exists()), ("0.2.1".to_owned(), false, false), "{label}");
            assert!(std::fs::read_to_string(work.refused()).unwrap().starts_with("0.3.0\t"), "{label}");
            assert!(!parent.join("old-started").exists(), "a plain quit does not start Kelvin again");
            let _ = std::fs::remove_dir_all(&parent);
        }
    }

    #[test]
    fn a_new_version_that_stops_before_the_first_frame_even_with_exit_code_zero_is_rolled_back_and_the_old_one_is_started_again() {
        let setup = setup("crashes", true);
        let error = install(&setup, "exit 0", NEW_APP_QUITS, &LIMITS).unwrap_err();
        assert!(error.contains("stopped before it opened"), "{error}");
        let Setup { parent, work, txn } = setup;
        assert_eq!((seen_version(&txn.root), txn.stage().exists()), ("0.2.1".to_owned(), false));
        assert!(wait_for(&parent.join("old-started")), "the old version is started again");
        assert!(std::fs::read_to_string(work.refused()).unwrap().starts_with("0.3.0\t"));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_new_version_that_hands_its_start_to_a_copy_that_is_already_open_is_a_success_and_not_a_crash() {
        let setup = setup("handoff", true);
        let (work, root) = (setup.work.clone(), setup.txn.root.clone());
        let winner = std::thread::spawn(move || {
            while seen_version(&root) != "0.3.0" {
                std::thread::sleep(Duration::from_millis(20));
            }
            let presence = journal::join(&work, Duration::from_secs(3)).unwrap();
            std::thread::sleep(Duration::from_secs(2));
            drop(presence);
        });
        install(&setup, "exit 0", "if [ \"$1\" = --version ]; then exit 0; fi; sleep 1; exit 0", &LIMITS).unwrap();
        winner.join().unwrap();
        let Setup { parent, work, txn } = setup;
        assert_eq!((phase_of(&work), seen_version(&txn.root), work.refused().exists()), (Some(Phase::Swapped), "0.3.0".to_owned(), false), "the update stays and is not refused; the copy that opened confirms it");
        assert!(!work.launch(&txn.id).exists(), "a start that was handed over is not a start that failed, so the next launch is not judged by it");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_state_folder_that_cannot_take_the_record_of_the_start_is_the_machines_fault_and_not_the_releases() {
        let Setup { parent, work, txn } = setup("record-fails", true);
        std::fs::create_dir_all(&work.0).unwrap();
        std::fs::set_permissions(&work.0, std::fs::Permissions::from_mode(0o555)).unwrap();
        let watched = supervise(&work, &txn, &[], Duration::from_secs(1));
        std::fs::set_permissions(&work.0, std::fs::Permissions::from_mode(0o755)).unwrap();
        if !std::env::var("USER").is_ok_and(|user| user == "root") {
            assert!(matches!(watched, Watched::Environment(_)), "a full disk or a locked folder is not a verdict on the version");
        }
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn an_install_waits_while_a_copy_of_kelvin_runs_and_changes_nothing() {
        let setup = setup("open-copy", true);
        let open_copy = journal::join(&setup.work, Duration::from_millis(100)).unwrap();
        let error = install(&setup, "exit 0", NEW_APP_OK, &Limits { exit: Duration::from_millis(300), start: Duration::from_secs(3), verify: trusting }).unwrap_err();
        assert!(error.contains("still open"), "{error}");
        let Setup { parent, work, txn } = setup;
        assert_eq!((seen_version(&txn.root), txn.stage().exists(), work.refused().exists(), work.journal().exists()), ("0.2.1".to_owned(), false, false, false), "nothing is left and the release is not refused");
        assert!(wait_for(&parent.join("old-started")), "the user who asked to restart gets Kelvin back");
        drop(open_copy);
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_new_version_that_runs_but_never_confirms_is_not_killed_and_the_old_one_is_kept_until_it_does() {
        let setup = setup("hangs", true);
        let started = Instant::now();
        install(&setup, "exit 0", "if [ \"$1\" = --version ]; then exit 0; fi; sleep 6", &Limits { exit: Duration::from_secs(5), start: Duration::from_secs(1), verify: trusting }).unwrap();
        assert!(started.elapsed() < Duration::from_secs(5), "the helper gives up watching");
        let Setup { parent, work, txn } = setup;
        assert_eq!((seen_version(&txn.root), phase_of(&work), backup_of(&txn).is_some()), ("0.3.0".to_owned(), Some(Phase::Swapped), true));
        assert!(work.launch(&txn.id).exists(), "the start is on record, so a start that never opens is judged at the next one");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_plain_quit_installs_without_starting_anything_and_keeps_the_old_version_until_the_new_one_opened() {
        let setup = setup("quiet", false);
        install(&setup, "exit 0", NEW_APP_OK, &LIMITS).unwrap();
        let Setup { parent, work, txn } = setup;
        assert_eq!((seen_version(&txn.root), phase_of(&work), backup_of(&txn).is_some()), ("0.3.0".to_owned(), Some(Phase::Swapped), true));
        assert!(!work.ack(&txn.id).exists() && !work.launch(&txn.id).exists() && !parent.join("old-started").exists());
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_stage_that_fails_changes_nothing_records_a_permanent_refusal_only_for_a_bad_package_and_leaves_no_folder() {
        for (refuse_it, label) in [(true, "bad"), (false, "disk")] {
            let setup = setup(&format!("rejected-{label}"), false);
            let guard = journal::lock(&setup.work).unwrap().unwrap();
            let error = run(&guard, setup.txn.clone(), &LIMITS, |_| Err(Stop { refuse: refuse_it, reason: "the archive was changed".to_owned() })).unwrap_err();
            assert_eq!(error, "the archive was changed");
            assert_eq!((seen_version(&setup.txn.root), setup.txn.stage().exists(), setup.work.journal().exists()), ("0.2.1".to_owned(), false, false));
            assert_eq!(setup.work.refused().exists(), refuse_it, "{label}: a full disk or a read error must not blacklist a release");
            let _ = std::fs::remove_dir_all(&setup.parent);
        }
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn an_install_folder_with_a_file_that_is_not_in_the_package_is_never_replaced_and_the_file_stays() {
        let setup = setup("foreign", false);
        std::fs::write(setup.txn.root.join("my-notes.txt"), "a user's file").unwrap();
        let error = install(&setup, "exit 0", NEW_APP_OK, &LIMITS).unwrap_err();
        assert!(error.contains("my-notes.txt") && error.contains("release page"), "{error}");
        let Setup { parent, work, txn } = setup;
        assert_eq!((seen_version(&txn.root), txn.stage().exists(), std::fs::read_to_string(txn.root.join("my-notes.txt")).unwrap()), ("0.2.1".to_owned(), false, "a user's file".to_owned()));
        assert!(!work.refused().exists(), "the release is fine; this install is the reason");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_second_helper_while_one_runs_cannot_start_and_a_record_in_another_phase_is_not_installed_again() {
        let setup = setup("twice", false);
        let first = journal::lock(&setup.work).unwrap().unwrap();
        assert!(journal::lock(&setup.work).unwrap().is_none(), "the second helper does not get the install lock");
        drop(first);
        let guard = journal::lock_within(&setup.work, Duration::from_secs(3)).unwrap().unwrap();
        let mut swapped = setup.txn.clone();
        swapped.phase = Phase::Swapped;
        assert_eq!(run(&guard, swapped, &LIMITS, |_| Ok(())).unwrap_err(), "there is no update waiting");
        let _ = std::fs::remove_dir_all(&setup.parent);
    }
}
