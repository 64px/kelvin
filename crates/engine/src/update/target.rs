use std::path::{Path, PathBuf};

pub(super) const BUNDLE_ID: &str = "dev.kelvin.Kelvin";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Install {
    pub root: PathBuf,
}

pub(super) fn app_program(root: &Path) -> PathBuf {
    program_folder(root).join(if cfg!(windows) { "kelvin-app.exe" } else { "kelvin-app" })
}

pub(super) fn cli_program(root: &Path) -> PathBuf {
    program_folder(root).join(if cfg!(windows) { "kelvin.exe" } else { "kelvin" })
}

fn program_folder(root: &Path) -> PathBuf {
    if cfg!(target_os = "macos") { root.join("Contents").join("MacOS") } else { root.join("bin") }
}

pub(super) fn detect(exe: &Path) -> Result<Install, String> {
    let program_folder = exe.parent().ok_or("the program has no folder")?;
    let root = if cfg!(target_os = "macos") {
        let root = program_folder.parent().and_then(Path::parent).ok_or("the program is not inside an app bundle")?;
        if !root.extension().is_some_and(|extension| extension == "app") || program_folder.file_name().is_none_or(|name| name != "MacOS") {
            return Err("this copy of Kelvin does not run from an app bundle".to_owned());
        }
        if root.components().any(|part| part.as_os_str() == "AppTranslocation") {
            return Err("macOS opened this copy of Kelvin from a read-only place; move Kelvin to the Applications folder and open it from there".to_owned());
        }
        root
    } else {
        if program_folder.file_name().is_none_or(|name| name != "bin") {
            return Err("this copy of Kelvin does not run from an installed package".to_owned());
        }
        program_folder.parent().ok_or("the package has no folder")?
    };
    let install = Install { root: root.to_path_buf() };
    if !app_program(root).is_file() || !cli_program(root).is_file() {
        return Err("this copy of Kelvin does not run from an installed package".to_owned());
    }
    Ok(install)
}

pub(super) fn sibling(root: &Path, prefix: &str, suffix: &str) -> Result<PathBuf, String> {
    let parent = root.parent().ok_or("the install folder has no parent")?;
    let name = root.file_name().ok_or("the install folder has no name")?.to_string_lossy();
    Ok(parent.join(format!("{prefix}{name}{suffix}")))
}

pub(super) fn writable(root: &Path) -> Result<(), String> {
    let parent = root.parent().ok_or("the install folder has no parent")?;
    let probe = parent.join(format!(".kelvin-write-test-{}", std::process::id()));
    std::fs::write(&probe, b"").map_err(|error| format!("{} is not writable ({error})", parent.display()))?;
    std::fs::remove_file(&probe).map_err(|error| format!("{} is not writable ({error})", parent.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(parent: &Path, folders: &[&str]) -> PathBuf {
        let root = parent.join(folders[0]);
        let programs = if cfg!(target_os = "macos") { root.join("Contents").join("MacOS") } else { root.join("bin") };
        std::fs::create_dir_all(&programs).unwrap();
        std::fs::write(app_program(&root), b"app").unwrap();
        std::fs::write(cli_program(&root), b"cli").unwrap();
        root
    }

    #[test]
    fn only_a_package_layout_is_an_install_and_a_build_folder_is_not() {
        let parent = std::env::temp_dir().join(format!("kelvin-target-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&parent);
        let name = if cfg!(target_os = "macos") { "Kelvin.app" } else { "Kelvin" };
        let root = package(&parent, &[name]);
        assert_eq!(detect(&app_program(&root)).unwrap(), Install { root: root.clone() });

        let build = parent.join("target").join("debug");
        std::fs::create_dir_all(&build).unwrap();
        std::fs::write(build.join(if cfg!(windows) { "kelvin-app.exe" } else { "kelvin-app" }), b"app").unwrap();
        assert!(detect(&build.join(if cfg!(windows) { "kelvin-app.exe" } else { "kelvin-app" })).is_err());

        let decoy_folder = if cfg!(target_os = "macos") { root.join("Contents").join("Frameworks") } else { root.join("tools") };
        std::fs::create_dir_all(&decoy_folder).unwrap();
        let decoy = decoy_folder.join(if cfg!(windows) { "kelvin-app.exe" } else { "kelvin-app" });
        std::fs::write(&decoy, b"app").unwrap();
        assert!(detect(&decoy).is_err(), "a program that is not in the program folder of a package does not update that package");

        std::fs::remove_file(cli_program(&root)).unwrap();
        assert!(detect(&app_program(&root)).is_err(), "a package without its command line program is not an install");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_translocated_app_is_refused_with_the_reason() {
        let parent = std::env::temp_dir().join(format!("kelvin-translocated-{}", std::process::id())).join("AppTranslocation").join("ABC").join("d");
        let _ = std::fs::remove_dir_all(&parent);
        let root = package(&parent, &["Kelvin.app"]);
        let error = detect(&app_program(&root)).unwrap_err();
        assert!(error.contains("read-only"), "{error}");
        let _ = std::fs::remove_dir_all(parent.ancestors().nth(3).unwrap());
    }

    #[test]
    fn a_folder_that_cannot_take_new_files_is_not_writable_and_says_which() {
        let parent = std::env::temp_dir().join(format!("kelvin-readonly-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&parent);
        std::fs::create_dir_all(&parent).unwrap();
        let root = parent.join("Kelvin");
        std::fs::create_dir_all(&root).unwrap();
        assert!(writable(&root).is_ok());
        let mut permissions = std::fs::metadata(&parent).unwrap().permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&parent, permissions.clone()).unwrap();
        let outcome = writable(&root);
        #[allow(clippy::permissions_set_readonly_false)]
        permissions.set_readonly(false);
        std::fs::set_permissions(&parent, permissions).unwrap();
        if cfg!(unix) && !is_root() {
            let error = outcome.unwrap_err();
            assert!(error.contains(&parent.display().to_string()) && error.contains("not writable"), "{error}");
        }
        let _ = std::fs::remove_dir_all(&parent);
    }

    fn is_root() -> bool {
        std::env::var("USER").is_ok_and(|user| user == "root")
    }
}
