use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{Kind, State, default_user_projects_path, form_export};

fn copies() -> Option<PathBuf> {
    if crate::dialogs::session_only() {
        return Some(crate::test_ref::demo_copies());
    }
    Some(default_user_projects_path()?.join("Kelvin demos"))
}

pub(crate) fn is_copy(file: &Path) -> bool {
    copies().is_some_and(|root| file.starts_with(root))
}

fn installed(s: &State, file: &Path) -> bool {
    let Some(root) = &s.manager.welcome.demo_root else { return false };
    if file.starts_with(root) {
        return true;
    }
    let Ok(path) = std::path::absolute(file) else { return false };
    let mut parts = path.components();
    root.components().all(|component| parts.next().is_some_and(|part| {
        part == component || (cfg!(windows) && part.as_os_str().eq_ignore_ascii_case(component.as_os_str()))
    }))
}

fn copy_files(from: &Path, to: &Path) -> io::Result<()> {
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            fs::create_dir(&target)?;
            copy_files(&entry.path(), &target)?;
        } else if kind.is_file() {
            let mut source = fs::File::open(entry.path())?;
            let mut dest = fs::File::create_new(target)?;
            io::copy(&mut source, &mut dest)?;
        } else {
            return Err(io::Error::other(format!("Unsupported demo file: {}", entry.path().display())));
        }
    }
    Ok(())
}

pub(super) fn copy_into(file: &Path, root: &Path) -> io::Result<PathBuf> {
    let source = file.parent().ok_or_else(|| io::Error::other("Missing demo folder"))?;
    let filename = file.file_name().ok_or_else(|| io::Error::other("Missing demo filename"))?;
    let name = file.file_stem().ok_or_else(|| io::Error::other("Missing demo name"))?.to_string_lossy();
    if root.starts_with(source) {
        return Err(io::Error::other("The projects folder is inside the installed demo."));
    }
    fs::create_dir_all(root)?;
    if root.canonicalize()?.starts_with(source.canonicalize()?) {
        return Err(io::Error::other("The projects folder resolves inside the installed demo."));
    }
    let mut folder = root.join(&*name);
    let mut number = 1;
    while let Err(error) = fs::create_dir(&folder) {
        if error.kind() != io::ErrorKind::AlreadyExists {
            return Err(error);
        }
        number += 1;
        folder = root.join(format!("{name} {number}"));
    }
    copy_files(source, &folder)?;
    Ok(folder.join(filename))
}

fn copy(file: &Path) -> io::Result<PathBuf> {
    let root = copies().ok_or_else(|| io::Error::other("The projects folder is unavailable."))?;
    copy_into(file, &root)
}

pub(crate) fn prepare(s: &mut State, file: PathBuf, ready: impl FnOnce(&mut State, PathBuf) + 'static) {
    if !installed(s, &file) {
        return ready(s, file);
    }
    let source = file.clone();
    let finish = move |s: &mut State, result: io::Result<PathBuf>| match result {
        Ok(path) => ready(s, path),
        Err(error) => s.say(Kind::Refusal { near: None }, "Could not copy the demo", error.to_string()),
    };
    if let Err(error) = form_export::off_the_frame(s, "Copy demo", file, move || copy(&source), finish) {
        s.say(Kind::Refusal { near: None }, "Could not copy the demo", error);
    }
}

pub(crate) fn launch_file(s: &mut State, path: PathBuf) -> Option<PathBuf> {
    let path = if installed(s, &path) {
        match copy(&super::project_of(&path)) {
            Ok(copy) => copy,
            Err(error) => {
                s.opening = crate::shell::open::Opening::Failed { path, message: error.to_string() };
                return None;
            }
        }
    } else {
        path
    };
    super::claim_at_launch(s, &path).then_some(path)
}
