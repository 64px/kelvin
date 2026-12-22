use super::*;
use kelvin_engine::project::lockfile::lock_path;

const RESERVED: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5", "lpt6", "lpt7", "lpt8", "lpt9",
];
const NAME_BYTES: usize = 100;

pub(super) fn target(project: &Path, name: &str) -> io::Result<PathBuf> {
    let name = name.trim();
    let refuse = |message: &str| Err(io::Error::other(message.to_owned()));
    if name.is_empty() {
        return refuse("Enter a name.");
    }
    if name.starts_with(['.', '~']) || name.ends_with('.') || name.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        || name.chars().any(char::is_control) || name.to_ascii_lowercase().contains(".kicad_") {
        return refuse("Use a plain name, without slashes, : * ? \" < > | or a file extension.");
    }
    if RESERVED.contains(&name.split('.').next().unwrap_or_default().trim_end().to_ascii_lowercase().as_str()) {
        return refuse("Windows keeps that name for itself. Choose another name.");
    }
    if name.len() > NAME_BYTES {
        return refuse("Use a shorter name.");
    }
    let wanted = name.to_lowercase();
    let taken = project.parent().and_then(|dir| fs::read_dir(dir).ok()).into_iter().flatten().flatten().any(|entry| {
        let path = entry.path();
        path.extension().is_some_and(|ext| ["kicad_pcb", "kicad_pro", "kicad_sch", "kicad_prl", "kicad_dru"].iter().any(|own| ext.eq_ignore_ascii_case(own)))
            && menu::name(&path).to_lowercase() == wanted
    });
    if taken {
        return refuse("That name is already in use. Choose another name.");
    }
    Ok(project.with_file_name(format!("{name}.kicad_pcb")))
}

fn archive(project: &Path, root: &Path) -> io::Result<PathBuf> {
    let folder = project.with_file_name(RECOVERY_FOLDER);
    if folder.is_symlink() {
        return Err(io::Error::other("The recovery folder is a symbolic link."));
    }
    fs::create_dir_all(&folder)?;
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let dest = folder.join(format!("{}-{stamp}", menu::name(project)));
    fs::create_dir(&dest)?;
    let mut moved = Vec::new();
    let result = (|| {
        for ext in ["kicad_pro", "kicad_pcb", "kicad_dru", "kicad_prl"] {
            if ext == "kicad_pro" && project.with_extension("kicad_sch") == root {
                continue;
            }
            let old = project.with_extension(ext);
            if ext != "kicad_pro" && !old.try_exists()? {
                continue;
            }
            if !old.symlink_metadata()?.is_file() {
                return Err(io::Error::other("Only regular layout files can be moved."));
            }
            let new = dest.join(old.file_name().unwrap_or_default());
            fs::rename(&old, &new)?;
            moved.push((old, new));
        }
        Ok(dest.clone())
    })();
    if result.is_err() {
        for (old, new) in moved.into_iter().rev() {
            if !old.try_exists()? { fs::rename(new, old)?; }
        }
        let _ = fs::remove_dir(dest);
    }
    result
}

pub(super) fn locked(file: &Path) -> bool {
    [file.to_owned(), file.with_extension("kicad_pcb")].iter().any(|path| lock_path(path).exists())
}

pub(super) fn run(s: &mut State, action: Action, project: &Path, new_name: &str) -> io::Result<()> {
    let fail = |message: &str| Err(io::Error::other(message.to_owned()));
    if let Some(reason) = busy(s) {
        return fail(reason);
    }
    s.finish_saving();
    if s.unsaved_project() && !(s.save_now() && !s.unsaved_project()) {
        return fail("Kelvin could not save your changes, so nothing was changed.");
    }
    let Some((current, root)) = source(s).map(|(current, root)| (current.to_owned(), root.to_owned())) else { return fail("Open a saved board and schematic first.") };
    let active = current == project;
    if !s.engine.as_ref().is_some_and(|engine| engine.disk_changes().is_empty()) {
        return fail("The project changed on disk. Reload it first.");
    }
    if project.parent() != current.parent() || !shares_sheets(&current, project) {
        return fail("This layout no longer points at the shared schematic. Reopen the project.");
    }
    if !active && (workspace::tab_of(s, project).is_some() || locked(project)) {
        return fail("Close that layout in its other tab or window first.");
    }
    let next = if action == Action::Delete {
        let other = siblings(s).into_iter().find(|p| p != project && has_board(p) && (*p == current || (!locked(p) && workspace::tab_of(s, p).is_none())));
        let Some(other) = other else { return fail("This is the only layout with a board that Kelvin can open. Close other windows of this project, or create another layout first.") };
        if active {
            kelvin_engine::core::Engine::open(&other).map_err(|error| io::Error::other(error.to_string()))?;
        }
        other
    } else {
        let board = target(project, new_name)?;
        if locked(&board.with_extension("kicad_pro")) {
            return fail("That name is locked by another window.");
        }
        create(&current, project, &board, action)?
    };
    if action == Action::Rename {
        crate::shell::agentbar::carry_conversation(s, project, &next);
    }
    if matches!(action, Action::Delete | Action::Rename)
        && let Err(error) = archive(project, &root) {
        if action == Action::Rename {
            let _ = archive(&next, &root);
        }
        return Err(error);
    }
    if active && matches!(action, Action::Delete | Action::Rename) {
        s.forget_work_beside_the_frame();
        s.close_autosave(false);
        s.keep_view = Some(View::Board);
        crate::project_manager::open_in_place(s, next, false);
    } else {
        s.pcb_layouts = siblings(s);
        if matches!(action, Action::Blank | Action::Duplicate) {
            switch(s, next);
        } else {
            menu::manage(s);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::{open, plot_board_tests::board_copy};

    fn load(s: &mut State) {
        let path = s.pending.take().unwrap();
        s.install(open::open(&path, s.look(), None).unwrap());
        s.set_view(View::Board);
    }

    #[test]
    fn blank_board_has_no_footprints_and_still_loads_the_original_sheet() {
        let (dir, mut s) = board_copy("blank-layout");
        let project = dir.join("pic_programmer.kicad_pro");
        let original = fs::read(project.with_extension("kicad_pcb")).unwrap();
        run(&mut s, Action::Blank, &project, "Debug").unwrap();
        load(&mut s);
        assert!(s.engine.as_ref().unwrap().design().pcb().footprints.is_empty());
        assert_eq!(source(&s).unwrap().1, project.with_extension("kicad_sch"));
        crate::dialogs::open(&mut s, &crate::dialogs::pcb::UPDATE_PCB);
        (crate::dialogs::pcb::UPDATE_PCB.buttons[0].press)(&mut s);
        assert!(!s.palette.form.as_ref().unwrap().messages.is_empty());
        assert_eq!(fs::read(project.with_extension("kicad_pcb")).unwrap(), original);
        drop(s);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn manager_renames_and_recovers_layout_files_without_removing_the_root() {
        let (dir, mut s) = board_copy("manage-layout");
        let project = dir.join("pic_programmer.kicad_pro");
        let root = project.with_extension("kicad_sch");
        let original = fs::read(&root).unwrap();
        let board = fs::read(project.with_extension("kicad_pcb")).unwrap();
        assert!(run(&mut s, Action::Delete, &project, "").is_err());
        for name in ["", "..", "../test", "a/b", "Debug.kicad_pro", "pic_programmer"] {
            assert!(run(&mut s, Action::Rename, &project, name).is_err());
        }
        run(&mut s, Action::Duplicate, &project, "Debug").unwrap();
        load(&mut s);
        let debug = dir.join("Debug.kicad_pro");
        let next = dir.join("Rev.2.kicad_pro");
        run(&mut s, Action::Rename, &debug, "Rev.2").unwrap();
        load(&mut s);
        assert!(!debug.exists());
        assert_eq!(fs::read(next.with_extension("kicad_pcb")).unwrap(), board);
        assert_eq!(source(&s), Some((next.as_path(), root.as_path())));
        manage(&mut s);
        confirm::pick_list_row(&mut s, 1);
        confirm::answer(&mut s, Reply::No);
        confirm::answer(&mut s, Reply::Cancel);
        assert!(project.with_extension("kicad_pcb").exists());
        manage(&mut s);
        confirm::pick_list_row(&mut s, 1);
        confirm::answer(&mut s, Reply::No);
        confirm::answer(&mut s, Reply::Yes);
        assert!(!project.with_extension("kicad_pcb").exists());
        assert!(project.is_file());
        assert_eq!(fs::read(root).unwrap(), original);
        assert!(fs::read_dir(dir.join(".kelvin-deleted-layouts")).unwrap().flatten()
            .any(|entry| fs::read(entry.path().join("pic_programmer.kicad_pcb")).ok().as_ref() == Some(&board)));
        assert_eq!(siblings(&s), vec![next]);
        drop(s);
        fs::remove_dir_all(dir).unwrap();
    }
}
