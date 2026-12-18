use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const TEAM: &str = "DV6NC6KRYL";

#[cfg(target_os = "macos")]
pub(super) const ASSET: Option<&str> = if cfg!(target_arch = "aarch64") { Some("Kelvin-macos-arm64.dmg") } else { None };
#[cfg(target_os = "windows")]
pub(super) const ASSET: Option<&str> = if cfg!(target_arch = "x86_64") { Some("Kelvin-windows-x64.exe") } else { None };
#[cfg(target_os = "linux")]
pub(super) const ASSET: Option<&str> = if cfg!(target_arch = "x86_64") { Some("Kelvin-linux-x86_64.tar.xz") } else { None };

fn run(command: &mut Command, what: &str) -> Result<String, String> {
    let output = command.stdin(Stdio::null()).output().map_err(|error| format!("{what} could not start: {error}"))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).into_owned());
    }
    let said = String::from_utf8_lossy(&output.stderr);
    Err(format!("{what} failed ({}): {}", output.status, said.trim().lines().last().unwrap_or("")))
}

fn top_folder(stage: &Path) -> Result<PathBuf, String> {
    let mut folders = Vec::new();
    for entry in std::fs::read_dir(stage).map_err(|error| format!("{}: {error}", stage.display()))? {
        let entry = entry.map_err(|error| error.to_string())?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || name == "mnt" {
            continue;
        }
        if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            return Err(format!("the package holds a loose file: {name}"));
        }
        folders.push(entry.path());
    }
    match folders.as_slice() {
        [only] => Ok(only.clone()),
        _ => Err("the package does not hold exactly one program folder".to_owned()),
    }
}

#[cfg(target_os = "macos")]
pub(super) fn unpack(archive: &Path, stage: &Path, scratch: &Path) -> Result<PathBuf, String> {
    let mount = scratch.join(format!("mount-{}", std::process::id()));
    std::fs::create_dir_all(&mount).map_err(|error| format!("{}: {error}", mount.display()))?;
    std::fs::create_dir_all(stage).map_err(|error| format!("{}: {error}", stage.display()))?;
    run(Command::new("hdiutil").args(["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint"]).arg(&mount).arg(archive), "attaching the disk image")?;
    let copied = copy_app(&mount, stage);
    let detached = run(Command::new("hdiutil").arg("detach").arg(&mount), "detaching the disk image").or_else(|_| run(Command::new("hdiutil").args(["detach", "-force"]).arg(&mount), "detaching the disk image"));
    let _ = std::fs::remove_dir(&mount);
    let app = copied?;
    detached?;
    Ok(app)
}

#[cfg(target_os = "macos")]
fn copy_app(mount: &Path, stage: &Path) -> Result<PathBuf, String> {
    let apps: Vec<PathBuf> = std::fs::read_dir(mount).map_err(|error| error.to_string())?.filter_map(Result::ok).map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|extension| extension == "app")).collect();
    let [app] = apps.as_slice() else { return Err("the disk image does not hold exactly one app".to_owned()) };
    let target = stage.join(app.file_name().ok_or("the app has no name")?);
    run(Command::new("ditto").arg(app).arg(&target), "copying the app")?;
    Ok(target)
}

#[cfg(target_os = "windows")]
pub(super) fn unpack(archive: &Path, stage: &Path, _scratch: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(stage).map_err(|error| format!("{}: {error}", stage.display()))?;
    let system = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("C:\\Windows"), PathBuf::from);
    run(Command::new(system.join("System32").join("tar.exe")).arg("-xf").arg(archive).arg("-C").arg(stage), "unpacking the archive")?;
    top_folder(stage)
}

#[cfg(target_os = "linux")]
pub(super) fn unpack(archive: &Path, stage: &Path, _scratch: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(stage).map_err(|error| format!("{}: {error}", stage.display()))?;
    run(Command::new("tar").arg("-xJf").arg(archive).arg("-C").arg(stage), "unpacking the archive")?;
    top_folder(stage)
}

#[cfg(target_os = "macos")]
pub(super) fn staged_version(app: &Path) -> Result<String, String> {
    let plist = app.join("Contents").join("Info.plist");
    let read = |key: &str| run(Command::new("/usr/libexec/PlistBuddy").arg("-c").arg(format!("Print :{key}")).arg(&plist), "reading Info.plist").map(|text| text.trim().to_owned());
    let identifier = read("CFBundleIdentifier")?;
    if identifier != super::target::BUNDLE_ID {
        return Err(format!("the app is {identifier}, not Kelvin"));
    }
    read("CFBundleShortVersionString")
}

#[cfg(not(target_os = "macos"))]
pub(super) fn staged_version(root: &Path) -> Result<String, String> {
    std::fs::read_to_string(root.join("VERSION")).map(|text| text.trim().to_owned()).map_err(|_| "the package does not say which version it is".to_owned())
}

fn requirement() -> String {
    format!("anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] /* exists */ and certificate leaf[field.1.2.840.113635.100.6.1.13] /* exists */ and certificate leaf[subject.OU] = \"{TEAM}\"")
}

#[cfg(target_os = "macos")]
pub(super) fn check_signature(app: &Path) -> Result<(), String> {
    run(Command::new("codesign").args(["--verify", "--deep", "--strict"]).arg(app), "the code signature check")?;
    run(Command::new("codesign").args(["--verify", "--strict"]).arg(format!("-R={}", requirement())).arg(app), "the check for Kelvin's team")
        .map(|_| ())
        .map_err(|error| format!("the app is not signed by Kelvin's developer team {TEAM}: {error}"))
}

#[cfg(not(target_os = "macos"))]
pub(super) fn check_signature(_root: &Path) -> Result<(), String> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("kelvin-unpack-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn the_requirement_names_the_team_and_the_developer_id_certificates_and_nothing_looser() {
        let text = requirement();
        assert!(text.starts_with("anchor apple generic and "), "{text}");
        assert!(text.contains("certificate leaf[subject.OU] = \"DV6NC6KRYL\""), "{text}");
        assert!(text.contains("1.2.840.113635.100.6.2.6") && text.contains("1.2.840.113635.100.6.1.13"), "{text}");
    }

    #[cfg(any(target_os = "linux", target_os = "windows"))]
    #[test]
    fn an_archive_with_one_program_folder_is_unpacked_to_that_folder_and_one_with_loose_files_is_refused() {
        let directory = folder("archive");
        let tar = if cfg!(windows) { PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32").join("tar.exe") } else { PathBuf::from("tar") };
        let source = directory.join("source");
        std::fs::create_dir_all(source.join("Kelvin").join("bin")).unwrap();
        std::fs::write(source.join("Kelvin").join("bin").join("kelvin-app"), b"program").unwrap();
        std::fs::write(source.join("Kelvin").join("VERSION"), b"9.9.9\n").unwrap();
        std::fs::write(source.join("loose.txt"), b"x").unwrap();
        let archive = directory.join("good.tar.xz");
        assert!(Command::new(&tar).args(["-cJf"]).arg(&archive).arg("-C").arg(&source).arg("Kelvin").status().unwrap().success());
        let staged = unpack(&archive, &directory.join("stage"), &directory).unwrap();
        assert_eq!(staged, directory.join("stage").join("Kelvin"));
        assert_eq!(std::fs::read(staged.join("bin").join("kelvin-app")).unwrap(), b"program");
        assert_eq!(staged_version(&staged).unwrap(), "9.9.9");

        let loose = directory.join("loose.tar.xz");
        assert!(Command::new(&tar).args(["-cJf"]).arg(&loose).arg("-C").arg(&source).args(["Kelvin", "loose.txt"]).status().unwrap().success());
        assert!(unpack(&loose, &directory.join("stage2"), &directory).unwrap_err().contains("loose file"));
        assert!(unpack(&directory.join("missing.tar.xz"), &directory.join("stage3"), &directory).is_err());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(target_os = "macos")]
    fn app(directory: &Path, version: &str, identifier: &str) -> PathBuf {
        let app = directory.join("Kelvin.app");
        let contents = app.join("Contents");
        std::fs::create_dir_all(contents.join("MacOS")).unwrap();
        std::fs::write(contents.join("Info.plist"), format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n<plist version=\"1.0\"><dict><key>CFBundleIdentifier</key><string>{identifier}</string><key>CFBundleExecutable</key><string>kelvin-app</string><key>CFBundleShortVersionString</key><string>{version}</string><key>CFBundlePackageType</key><string>APPL</string></dict></plist>\n")).unwrap();
        std::fs::copy("/usr/bin/true", contents.join("MacOS").join("kelvin-app")).unwrap();
        app
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_disk_image_is_unpacked_to_the_app_and_the_version_and_identity_are_read_from_it() {
        let directory = folder("dmg");
        let source = directory.join("source");
        app(&source, "9.9.9", super::super::target::BUNDLE_ID);
        let image = directory.join("Kelvin.dmg");
        assert!(Command::new("hdiutil").args(["create", "-quiet", "-volname", "Kelvin", "-format", "UDZO", "-srcfolder"]).arg(&source).arg(&image).status().unwrap().success());
        let staged = unpack(&image, &directory.join("stage"), &directory).unwrap();
        assert_eq!(staged, directory.join("stage").join("Kelvin.app"));
        assert_eq!(staged_version(&staged).unwrap(), "9.9.9");
        assert!(!directory.join(format!("mount-{}", std::process::id())).exists(), "the image is detached and its mount folder removed");
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn an_app_of_another_identity_has_no_version_and_an_ad_hoc_signed_app_is_refused() {
        let directory = folder("adhoc");
        let other = app(&directory.join("other"), "9.9.9", "com.example.Other");
        assert!(staged_version(&other).unwrap_err().contains("not Kelvin"));
        let kelvin = app(&directory.join("kelvin"), "9.9.9", super::super::target::BUNDLE_ID);
        assert!(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&kelvin).status().unwrap().success());
        let error = check_signature(&kelvin).unwrap_err();
        assert!(error.contains("DV6NC6KRYL"), "{error}");
        let unsigned = app(&directory.join("unsigned"), "9.9.9", super::super::target::BUNDLE_ID);
        assert!(check_signature(&unsigned).is_err());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "release: needs the signed disk image of a release in KELVIN_UPDATE_REAL_DMG"]
    fn the_signed_and_notarized_disk_image_of_a_release_passes_the_team_check() {
        let image = PathBuf::from(std::env::var_os("KELVIN_UPDATE_REAL_DMG").expect("KELVIN_UPDATE_REAL_DMG names the release disk image"));
        let directory = folder("real");
        let staged = unpack(&image, &directory.join("stage"), &directory).unwrap();
        check_signature(&staged).unwrap();
        eprintln!("version {}", staged_version(&staged).unwrap());
        let _ = std::fs::remove_dir_all(&directory);
    }
}
