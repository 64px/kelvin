use super::*;

fn stale_autosave_copy(name: &str) -> PathBuf {
    let directory = copied_pic(name);
    let text = std::fs::read_to_string(directory.join(SCHEMATIC)).unwrap();
    std::fs::write(directory.join("_autosave-pic_programmer.kicad_sch"), format!("{text} ")).unwrap();
    std::fs::remove_file(directory.join(SCHEMATIC)).unwrap();
    directory
}

#[test]
fn cancel_open_ends_on_the_welcome_screen_with_no_lock_held() {
    crate::project_manager::TEST_LOCKING.set(true);
    let directory = stale_autosave_copy("cancel-open-launch");
    let project = directory.join("pic_programmer.kicad_pro");
    let lock = directory.join("~pic_programmer.kicad_pro.lck");
    let mut s = State::blank();
    assert!(crate::project_manager::claim_at_launch(&mut s, &project), "the launch claims the project it was started with");
    assert!(lock.is_file(), "the lock of the asked project is held");
    s.open_project(project, std::sync::Arc::new(|| {}));
    assert!(s.confirm.is_open(), "the recovery dialog comes before the editor loads");
    answer(&mut s, Reply::Cancel);
    assert!(!lock.exists(), "no lock stays on the project that was not opened");
    assert!(s.manager.files.is_none(), "the project that was not opened is not the current one");
    assert!(crate::project_manager::welcome_shown(&s), "the welcome screen shows");
    crate::project_manager::TEST_LOCKING.set(false);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn cancelling_an_open_from_the_project_manager_ends_on_the_welcome_screen_with_no_lock_on_the_new_project() {
    crate::project_manager::TEST_LOCKING.set(true);
    let first = copied_pic("cancel-open-first");
    let directory = stale_autosave_copy("cancel-open-second");
    let project = directory.join("pic_programmer.kicad_pro");
    let lock = directory.join("~pic_programmer.kicad_pro.lck");
    let mut s = opened(&first);
    crate::project_manager::open_in_place(&mut s, project.clone(), false);
    assert!(lock.is_file(), "opening the second project took its lock");
    s.open_project(project, std::sync::Arc::new(|| {}));
    assert!(s.confirm.is_open(), "the recovery dialog comes before the editor loads");
    answer(&mut s, Reply::Cancel);
    assert!(!lock.exists(), "no lock stays on the project that was not opened");
    assert!(s.manager.files.is_none(), "the project that was not opened is not the current one");
    assert!(crate::project_manager::welcome_shown(&s), "the welcome screen shows");
    crate::project_manager::TEST_LOCKING.set(false);
    let _ = std::fs::remove_dir_all(&directory);
    let _ = std::fs::remove_dir_all(&first);
}
