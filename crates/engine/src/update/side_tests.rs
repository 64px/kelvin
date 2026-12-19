use std::path::PathBuf;

use kelvin_launcher::layout::{self, Standing};

use super::super::tests::{NEW, OLD, build};
use super::*;

fn prepared(name: &str) -> (super::super::tests::Fixture, Ready) {
    let fixture = build(name, NEW);
    let ready = fixture.prepare(&fixture.key).unwrap();
    (fixture, ready)
}

fn add(install: &Install, version: &str, standing: Standing) -> PathBuf {
    let unit = install.root.join(layout::app_folder_name(version));
    super::super::target::fake_unit(&unit, version);
    match standing {
        Standing::Confirmed => layout::confirm(&install.state, version).unwrap(),
        Standing::Pending => layout::write_mark(&install.state, version, "pending", "").unwrap(),
        Standing::Bad => layout::mark_bad(&install.state, version, "it did not open").unwrap(),
        Standing::Trusted => {}
    }
    unit
}

fn versions(install: &Install) -> Vec<String> {
    layout::candidates(&install.root).into_iter().map(|candidate| candidate.version).collect()
}

#[test]
fn installing_puts_the_new_version_beside_the_old_one_marks_it_pending_and_leaves_the_old_one_byte_for_byte_alone() {
    let (fixture, ready) = prepared("side-install");
    install(&fixture.install, &fixture.work, OLD, &ready, None).unwrap();
    let placed = fixture.install.root.join(layout::app_folder_name(NEW));
    assert_eq!(super::super::target::installed_version(&placed).unwrap(), NEW);
    assert_eq!(super::super::target::differences(&placed, true).unwrap(), Vec::<String>::new());
    assert_eq!(layout::standing(&fixture.install.state, NEW), Standing::Pending, "the new version is not trusted until it opens");
    assert_eq!(versions(&fixture.install), [NEW, OLD]);
    assert!(!fixture.downloaded().exists(), "the unpacked copy was moved and the rest of the download is deleted");
    assert_eq!(super::super::target::installed_version(&fixture.install.unit).unwrap(), OLD);
    assert_eq!(super::super::target::differences(&fixture.install.unit, true).unwrap(), Vec::<String>::new(), "no file of the running version was touched");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn an_update_that_is_not_newer_than_the_newest_folder_or_the_running_version_is_refused_under_the_lock_even_when_the_download_was_made_before() {
    let (fixture, ready) = prepared("side-order");
    add(&fixture.install, "9.9.10", Standing::Confirmed);
    let Failure::Interrupted(reason) = install(&fixture.install, &fixture.work, OLD, &ready, None).unwrap_err() else { panic!("an older release is not installed over a newer one") };
    assert!(reason.contains("not newer than the installed 9.9.10"), "{reason}");
    assert!(!fixture.install.root.join(layout::app_folder_name(NEW)).exists());
    std::fs::remove_dir_all(fixture.install.root.join(layout::app_folder_name("9.9.10"))).unwrap();
    let Failure::Interrupted(reason) = install(&fixture.install, &fixture.work, "9.9.9", &ready, None).unwrap_err() else { panic!("the running version counts too") };
    assert!(reason.contains("not newer"), "{reason}");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn the_version_that_holds_the_place_is_the_newest_folder_when_it_is_newer_than_the_running_copy_and_the_running_copy_when_it_is_not() {
    let (fixture, _) = prepared("side-held");
    assert_eq!(held(&fixture.install, OLD), OLD, "only the running version is installed");
    add(&fixture.install, "9.9.10", Standing::Pending);
    assert_eq!(held(&fixture.install, OLD), "9.9.10", "a version that was installed after this copy started");
    assert_eq!(held(&fixture.install, "9.9.11"), "9.9.11", "an older folder is not what holds the place");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn two_copies_that_install_at_once_do_not_both_run_and_a_busy_lock_is_not_waited_for() {
    let (fixture, ready) = prepared("side-lock");
    let held = journal::lock(&fixture.work).unwrap().expect("the lock is free");
    let Failure::Interrupted(reason) = install(&fixture.install, &fixture.work, OLD, &ready, None).unwrap_err() else { panic!("a busy lock stops the install") };
    assert!(reason.contains("another Kelvin"), "{reason}");
    assert!(!fixture.install.root.join(layout::app_folder_name(NEW)).exists());
    drop(held);
    install(&fixture.install, &fixture.work, OLD, &ready, None).unwrap();
    let Failure::Interrupted(reason) = install(&fixture.install, &fixture.work, OLD, &ready, None).unwrap_err() else { panic!("the second install of the same version is refused") };
    assert!(reason.contains("not newer"), "{reason}");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn files_that_changed_after_unpacking_or_a_version_that_was_found_bad_are_not_installed() {
    let (fixture, ready) = prepared("side-changed");
    let staged = fixture.downloaded().join("unit").join("share").join("stock.txt");
    std::fs::write(&staged, b"changed to another size").unwrap();
    let Failure::Interrupted(reason) = install(&fixture.install, &fixture.work, OLD, &ready, None).unwrap_err() else { panic!("changed files are not installed") };
    assert!(reason.contains("changed") && reason.contains("downloaded again"), "{reason}");
    assert!(!fixture.install.root.join(layout::app_folder_name(NEW)).exists() && !fixture.downloaded().exists(), "the unpacked copy that changed is deleted");
    let _ = std::fs::remove_dir_all(&fixture.directory);

    let (fixture, ready) = prepared("side-bad");
    layout::mark_bad(&fixture.install.state, NEW, "it did not open on this computer").unwrap();
    let Failure::Interrupted(reason) = install(&fixture.install, &fixture.work, OLD, &ready, None).unwrap_err() else { panic!("a version that did not open is not installed again") };
    assert!(reason.contains("did not open"), "{reason}");
    assert!(!fixture.install.root.join(layout::app_folder_name(NEW)).exists());
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_crash_between_the_steps_of_an_install_leaves_the_old_version_whole_and_the_next_install_and_tidy_repair_the_rest() {
    let (fixture, ready) = prepared("side-crash");
    layout::write_mark(&fixture.install.state, NEW, "pending", "").unwrap();
    assert_eq!(versions(&fixture.install), [OLD], "a pending marker without a folder starts nothing");
    tidy(&fixture.install, &fixture.work, OLD);
    assert!(!layout::mark(&fixture.install.state, NEW, "pending").exists(), "the marker of an install that never happened is dropped");
    layout::write_mark(&fixture.install.state, NEW, "pending", "").unwrap();
    install(&fixture.install, &fixture.work, OLD, &ready, None).unwrap();
    assert_eq!((versions(&fixture.install), layout::standing(&fixture.install.state, NEW)), (vec![NEW.to_owned(), OLD.to_owned()], Standing::Pending), "an install after a crash after the marker completes");

    let leftover = fixture.downloaded();
    std::fs::create_dir_all(&leftover).unwrap();
    std::fs::write(leftover.join("ready.json"), b"{}").unwrap();
    tidy(&fixture.install, &fixture.work, NEW);
    assert!(!leftover.exists(), "the leftover of a download that was installed is deleted");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[cfg(unix)]
#[test]
fn a_restart_starts_the_launcher_from_the_install_folder_with_the_arguments_the_folder_and_the_version_to_wait_for() {
    use std::os::unix::fs::PermissionsExt;
    let (fixture, ready) = prepared("side-relaunch");
    let report = fixture.directory.join("report");
    let launcher = layout::gui_launcher(&fixture.install.root);
    std::fs::write(&launcher, format!("#!/bin/sh\necho \"$KELVIN_UPDATE_AFTER|$1|$2|$(pwd)\" > '{}'\n", report.display())).unwrap();
    std::fs::set_permissions(&launcher, std::fs::Permissions::from_mode(0o755)).unwrap();
    install(&fixture.install, &fixture.work, OLD, &ready, Some(vec!["a.kicad_pro".to_owned(), "b b".to_owned()])).unwrap();
    let started = std::time::Instant::now();
    while !report.exists() && started.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    let said = std::fs::read_to_string(&report).unwrap();
    let here = std::env::current_dir().unwrap().canonicalize().unwrap();
    assert_eq!(said.trim(), format!("{OLD}|a.kicad_pro|b b|{}", here.display()));
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_new_version_that_was_not_started_by_the_launcher_for_it_does_not_confirm_itself() {
    let (fixture, _) = prepared("side-confirm");
    let marked = || layout::mark(&fixture.install.state, NEW, "ok").exists();
    assert!(!confirm_for(&fixture.install, NEW, None) && !marked(), "a start without the launcher's variable confirms nothing");
    assert!(!confirm_for(&fixture.install, NEW, Some("9.9.8")) && !marked(), "the variable of another version confirms nothing");
    assert!(confirm_for(&fixture.install, NEW, Some(NEW)) && marked());
    assert_eq!(layout::standing(&fixture.install.state, NEW), Standing::Confirmed);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn tidying_keeps_the_running_version_the_nearest_older_good_one_and_anything_newer_and_deletes_the_rest_only_when_it_matches_its_file_list() {
    let (fixture, _) = prepared("side-tidy");
    let install = &fixture.install;
    let oldest = add(install, "0.1.0", Standing::Confirmed);
    let older_bad = add(install, "0.1.5", Standing::Bad);
    let older = add(install, "0.2.0", Standing::Confirmed);
    let pending = add(install, "0.4.0", Standing::Pending);
    let running = install.root.join(layout::app_folder_name("0.3.0"));
    super::super::target::fake_unit(&running, "0.3.0");
    layout::confirm(&install.state, "0.3.0").unwrap();
    tidy(install, &fixture.work, "0.3.0");
    for gone in [&oldest, &older_bad, &older] {
        assert!(!gone.exists(), "{} is deleted", gone.display());
    }
    for kept in [&pending, &running, &install.unit] {
        assert!(kept.exists(), "{} stays", kept.display());
    }
    assert!(install.root.join(layout::STATE).join("0.1.5.bad").exists(), "the record that a version did not open stays");
    assert!(std::fs::read_dir(&install.state).unwrap().flatten().all(|entry| !entry.file_name().to_string_lossy().starts_with("trash-")));
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_folder_with_a_users_file_a_changed_file_or_no_readable_list_is_kept_and_the_user_is_told_once() {
    let (fixture, _) = prepared("side-keep");
    let install = &fixture.install;
    let with_file = add(install, "0.1.0", Standing::Confirmed);
    std::fs::write(with_file.join("my-notes.txt"), "a user's file").unwrap();
    let changed = add(install, "0.1.1", Standing::Confirmed);
    let mut bytes = std::fs::read(changed.join("share").join("stock.txt")).unwrap();
    bytes[0] ^= 1;
    std::fs::write(changed.join("share").join("stock.txt"), bytes).unwrap();
    let unlisted = add(install, "0.1.2", Standing::Confirmed);
    std::fs::remove_file(unlisted.join(super::super::target::INVENTORY)).unwrap();
    let python = add(install, "0.1.3", Standing::Confirmed);
    std::fs::create_dir_all(python.join("share").join("__pycache__")).unwrap();
    std::fs::write(python.join("share").join("__pycache__").join("a.cpython-313.pyc"), b"python's own cache").unwrap();
    let newest = add(install, "0.3.0", Standing::Confirmed);
    layout::confirm(&install.state, "0.3.0").unwrap();
    tidy(install, &fixture.work, "0.3.0");
    for kept in [&with_file, &changed, &unlisted] {
        assert!(kept.exists(), "{} is kept", kept.display());
    }
    assert!(!python.exists(), "a python cache that the program made is not a user's file");
    assert_eq!(std::fs::read_to_string(with_file.join("my-notes.txt")).unwrap(), "a user's file", "the file is not lost");
    let told = notices(install);
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(told.iter().any(|text| text.contains("my-notes.txt") && text.contains("0.1.0")), "{told:?}");
    assert!(told.iter().any(|text| text.contains("stock.txt") && text.contains("0.1.1")), "{told:?}");
    assert!(notices(install).is_empty(), "each note is shown once");
    tidy(install, &fixture.work, "0.3.0");
    assert!(notices(install).is_empty(), "and is not written again");
    assert!(newest.exists());
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_version_that_runs_is_never_deleted_and_a_busy_lock_stops_the_tidy() {
    let (fixture, _) = prepared("side-running");
    let install = &fixture.install;
    let old = add(install, "0.1.0", Standing::Confirmed);
    let newest = add(install, "0.3.0", Standing::Confirmed);
    layout::confirm(&install.state, "0.3.0").unwrap();
    let _runs = layout::hold(&install.state, "0.1.0", Duration::from_millis(200)).unwrap();
    tidy(install, &fixture.work, "0.3.0");
    assert!(old.exists(), "a copy of that version is open");
    drop(_runs);
    let held = journal::lock(&fixture.work).unwrap().unwrap();
    tidy(install, &fixture.work, "0.3.0");
    assert!(old.exists(), "another copy holds the lock");
    drop(held);
    tidy(install, &fixture.work, "0.3.0");
    assert!(!old.exists() && newest.exists());
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn leftovers_of_a_deleted_or_failed_cleanup_are_removed_and_only_what_the_updater_made() {
    let (fixture, _) = prepared("side-stale");
    let install = &fixture.install;
    let state = &install.state;
    std::fs::create_dir_all(state.join("trash-0123456789abcdef").join("inner")).unwrap();
    layout::confirm(state, "0.1.0").unwrap();
    layout::write_mark(state, "0.1.1", "pending", "").unwrap();
    layout::write_mark(state, "0.1.2", "bad", "no").unwrap();
    std::fs::create_dir_all(state.join("0.0.9")).unwrap();
    std::fs::write(state.join("notes.txt"), b"keep").unwrap();
    layout::confirm(state, OLD).unwrap();
    tidy(install, &fixture.work, OLD);
    for gone in ["trash-0123456789abcdef", "0.1.0.ok", "0.1.1.pending", "0.0.9"] {
        assert!(!state.join(gone).exists(), "{gone} is removed");
    }
    for kept in ["0.1.2.bad", "notes.txt", &format!("{OLD}.ok")] {
        assert!(state.join(kept).exists(), "{kept} stays");
    }
    let _ = std::fs::remove_dir_all(&fixture.directory);
}
