use std::path::{Component, Path, PathBuf};
use std::process::Command;

use super::version::valid_version;

pub const BUNDLE_ID: &str = "dev.kelvin.Kelvin";
pub const MARKER: &str = "KELVIN-PACKAGE";
pub const INVENTORY: &str = "KELVIN-FILES";
const SHARED: [&str; 19] = [".local", "usr", "local", "opt", "bin", "sbin", "lib", "etc", "var", "home", "Users", "Applications", "Library", "AppData", "Program Files", "Program Files (x86)", "ProgramData", "Windows", "System32"];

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

fn home() -> Option<PathBuf> {
    ["HOME", "USERPROFILE"].iter().find_map(|name| std::env::var_os(name).filter(|value| !value.is_empty())).map(PathBuf::from)
}

pub(super) fn shape(root: &Path, home: Option<&Path>) -> Result<(), String> {
    if !root.is_absolute() || root.components().count() < 3 || root.components().any(|part| matches!(part, Component::ParentDir | Component::CurDir)) {
        return Err("it does not run from an installed package".to_owned());
    }
    let name = root.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    if SHARED.iter().any(|shared| shared.eq_ignore_ascii_case(&name)) || home.is_some_and(|home| home.starts_with(root)) {
        return Err(format!("it sits in a folder that other programs use ({})", root.display()));
    }
    Ok(())
}

fn bundle_text(root: &Path, key: &str) -> Result<String, String> {
    let plist = root.join("Contents").join("Info.plist");
    let output = Command::new("/usr/libexec/PlistBuddy").arg("-c").arg(format!("Print :{key}")).arg(&plist).output().map_err(|error| format!("reading Info.plist: {error}"))?;
    if !output.status.success() {
        return Err(format!("{} has no {key}", plist.display()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

pub(super) fn bundle_identifier(root: &Path) -> Result<String, String> {
    bundle_text(root, "CFBundleIdentifier")
}

pub(super) fn installed_version(root: &Path) -> Result<String, String> {
    let version = if cfg!(target_os = "macos") {
        bundle_text(root, "CFBundleShortVersionString")?
    } else {
        std::fs::read_to_string(root.join("VERSION")).map(|text| text.trim().to_owned()).map_err(|_| "the package does not say which version it is".to_owned())?
    };
    if valid_version(&version) { Ok(version) } else { Err(format!("{version:?} is not a version")) }
}

fn is_regular(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file())
}

pub(super) fn validate_root(root: &Path) -> Result<(), String> {
    shape(root, home().as_deref())?;
    let not_a_package = || "it does not run from an installed package".to_owned();
    if cfg!(target_os = "macos") {
        if !root.extension().is_some_and(|extension| extension == "app") {
            return Err("it does not run from an app bundle".to_owned());
        }
        if !bundle_identifier(root).is_ok_and(|identifier| identifier == BUNDLE_ID) {
            return Err(not_a_package());
        }
    } else {
        let marker = std::fs::read_to_string(root.join(MARKER)).map_err(|_| not_a_package())?;
        if marker.trim() != BUNDLE_ID || !is_regular(&root.join("VERSION")) || !is_regular(&root.join(INVENTORY)) {
            return Err(not_a_package());
        }
    }
    if is_regular(&app_program(root)) && is_regular(&cli_program(root)) { Ok(()) } else { Err(not_a_package()) }
}

pub(super) fn detect(exe: &Path) -> Result<Install, String> {
    let program_folder = exe.parent().ok_or("the program has no folder")?;
    let root = if cfg!(target_os = "macos") {
        let root = program_folder.parent().and_then(Path::parent).ok_or("the program is not inside an app bundle")?;
        if !root.extension().is_some_and(|extension| extension == "app") || program_folder.file_name().is_none_or(|name| name != "MacOS") {
            return Err("it does not run from an app bundle".to_owned());
        }
        if root.components().any(|part| part.as_os_str() == "AppTranslocation") {
            return Err("macOS opened it from a read-only place; move Kelvin to the Applications folder and open it from there".to_owned());
        }
        root
    } else {
        if program_folder.file_name().is_none_or(|name| name != "bin") {
            return Err("it does not run from an installed package".to_owned());
        }
        program_folder.parent().ok_or("the package has no folder")?
    };
    validate_root(root)?;
    Ok(Install { root: root.to_path_buf() })
}

pub(super) fn sibling(root: &Path, prefix: &str, suffix: &str) -> Result<PathBuf, String> {
    let parent = root.parent().ok_or("the install folder has no parent")?;
    let name = root.file_name().ok_or("the install folder has no name")?.to_string_lossy();
    Ok(parent.join(format!("{prefix}{name}{suffix}")))
}

pub(super) fn writable(root: &Path) -> Result<(), String> {
    let parent = root.parent().ok_or("the install folder has no parent")?;
    let unwritable = |_| format!("the folder {} is not writable", parent.display());
    let probe = parent.join(format!(".kelvin-write-test-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_nanos())));
    std::fs::OpenOptions::new().write(true).create_new(true).open(&probe).map_err(unwritable)?;
    std::fs::remove_file(&probe).map_err(unwritable)
}

fn entries(root: &Path) -> std::io::Result<Vec<String>> {
    let (mut found, mut stack) = (Vec::new(), vec![root.to_path_buf()]);
    while let Some(directory) = stack.pop() {
        for entry in std::fs::read_dir(&directory)? {
            let entry = entry?;
            if entry.file_name() == "__pycache__" {
                continue;
            }
            let relative: Vec<String> = entry.path().strip_prefix(root).unwrap_or(&entry.path()).components().map(|part| part.as_os_str().to_string_lossy().into_owned()).collect();
            let is_dir = entry.file_type()?.is_dir();
            found.push(format!("{}{}", relative.join("/"), if is_dir { "/" } else { "" }));
            if is_dir {
                stack.push(entry.path());
            }
        }
    }
    found.sort();
    Ok(found)
}

pub fn write_inventory(root: &Path) -> std::io::Result<()> {
    let mut listed = entries(root)?;
    if !listed.iter().any(|name| name == INVENTORY) {
        listed.push(INVENTORY.to_owned());
        listed.sort();
    }
    std::fs::write(root.join(INVENTORY), listed.join("\n") + "\n")
}

pub fn foreign(root: &Path) -> Result<Vec<String>, String> {
    if cfg!(target_os = "macos") {
        return Ok(Vec::new());
    }
    let path = root.join(INVENTORY);
    let text = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let listed: std::collections::HashSet<&str> = text.lines().collect();
    let found = entries(root).map_err(|error| format!("{}: {error}", root.display()))?;
    Ok(found.into_iter().filter(|name| !listed.contains(name.as_str())).collect())
}

#[cfg(test)]
pub(super) fn fake_package(root: &Path, version: &str) {
    fake_package_of(root, version, BUNDLE_ID);
}

#[cfg(test)]
fn fake_package_of(root: &Path, version: &str, identifier: &str) {
    std::fs::create_dir_all(program_folder(root)).unwrap();
    std::fs::write(app_program(root), b"app").unwrap();
    std::fs::write(cli_program(root), b"cli").unwrap();
    if cfg!(target_os = "macos") {
        std::fs::write(root.join("Contents").join("Info.plist"), format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>CFBundleIdentifier</key><string>{identifier}</string><key>CFBundleShortVersionString</key><string>{version}</string><key>CFBundleExecutable</key><string>kelvin-app</string><key>CFBundlePackageType</key><string>APPL</string></dict></plist>\n")).unwrap();
    } else {
        std::fs::write(root.join(MARKER), format!("{identifier}\n")).unwrap();
        std::fs::write(root.join("VERSION"), format!("{version}\n")).unwrap();
        write_inventory(root).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parent(name: &str) -> PathBuf {
        let parent = std::env::temp_dir().join(format!("kelvin-target-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&parent);
        std::fs::create_dir_all(&parent).unwrap();
        parent
    }

    #[test]
    fn only_a_marked_package_layout_is_an_install_and_a_build_folder_or_a_decoy_is_not() {
        let parent = parent("layout");
        let root = parent.join(if cfg!(target_os = "macos") { "Kelvin.app" } else { "Kelvin" });
        fake_package(&root, "0.2.1");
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

        let stranger = parent.join("stranger").join(root.file_name().unwrap());
        fake_package_of(&stranger, "0.2.1", "com.example.Other");
        assert!(detect(&app_program(&stranger)).is_err(), "a package that names another program is not Kelvin's install");

        #[cfg(not(target_os = "macos"))]
        {
            let unlisted = parent.join("unlisted").join("Kelvin");
            fake_package(&unlisted, "0.2.1");
            std::fs::remove_file(unlisted.join(INVENTORY)).unwrap();
            assert!(detect(&app_program(&unlisted)).is_err(), "a package without its file list cannot tell a user's file from Kelvin's, so it is not an install");
        }
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn two_programs_in_a_bin_folder_without_the_package_marker_are_not_an_install_and_a_shared_prefix_never_is() {
        let parent = parent("shared");
        let local = parent.join(".local");
        for program in [app_program(&local), cli_program(&local)] {
            std::fs::create_dir_all(program.parent().unwrap()).unwrap();
            std::fs::write(program, b"program").unwrap();
        }
        std::fs::write(local.join("VERSION"), "0.2.1\n").unwrap();
        let error = detect(&app_program(&local)).unwrap_err();
        assert!(error.contains("installed package") || error.contains("other programs"), "{error}");
        std::fs::write(local.join(MARKER), format!("{BUNDLE_ID}\n")).unwrap();
        assert!(validate_root(&local).unwrap_err().contains("other programs"), "even a marked package is refused in a folder named like a shared prefix");

        let plain = parent.join("Kelvin");
        for program in [app_program(&plain), cli_program(&plain)] {
            std::fs::create_dir_all(program.parent().unwrap()).unwrap();
            std::fs::write(program, b"program").unwrap();
        }
        std::fs::write(plain.join("VERSION"), "0.2.1\n").unwrap();
        assert!(validate_root(&plain).unwrap_err().contains("installed package"), "programs and a VERSION file without the marker are not an install");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_shared_prefix_the_home_folder_and_its_parents_are_refused_and_a_folder_of_its_own_is_not() {
        let home = Path::new(if cfg!(windows) { "C:\\Users\\me" } else { "/home/me" });
        let base = if cfg!(windows) { "C:\\" } else { "/" };
        for shared in ["usr", "usr/local", "opt", ".local", "home", "bin"] {
            let root = Path::new(base).join(shared.replace('/', std::path::MAIN_SEPARATOR_STR));
            assert!(shape(&root, Some(home)).is_err(), "{}", root.display());
        }
        assert!(shape(home, Some(home)).is_err());
        assert!(shape(Path::new(base), Some(home)).is_err());
        assert!(shape(&home.join(".local"), Some(home)).is_err());
        assert!(shape(&home.join("apps").join("Kelvin"), Some(home)).is_ok());
        assert!(shape(&Path::new(base).join("opt").join("kelvin"), Some(home)).is_ok());
        assert!(shape(Path::new("Kelvin"), None).is_err(), "a relative folder is not an install");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_translocated_app_is_refused_with_the_reason() {
        let parent = std::env::temp_dir().join(format!("kelvin-translocated-{}", std::process::id())).join("AppTranslocation").join("ABC").join("d");
        let _ = std::fs::remove_dir_all(&parent);
        let root = parent.join("Kelvin.app");
        fake_package(&root, "0.2.1");
        let error = detect(&app_program(&root)).unwrap_err();
        assert!(error.contains("read-only"), "{error}");
        let _ = std::fs::remove_dir_all(parent.ancestors().nth(3).unwrap());
    }

    #[test]
    fn the_installed_version_is_read_from_the_package_and_nothing_else_counts() {
        let parent = parent("version");
        let root = parent.join(if cfg!(target_os = "macos") { "Kelvin.app" } else { "Kelvin" });
        fake_package(&root, "0.2.1");
        assert_eq!(installed_version(&root).unwrap(), "0.2.1");
        fake_package(&root, "../../etc");
        assert!(installed_version(&root).is_err());
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_folder_that_cannot_take_new_files_is_not_writable_and_says_which() {
        let parent = parent("readonly");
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
