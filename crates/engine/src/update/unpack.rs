use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};

use super::target::{BUNDLE_ID, MARKER, app_program, cli_program, installed_version};

const TEAM: &str = "DV6NC6KRYL";
const MAX_ENTRIES: usize = 200_000;
const MAX_DEPTH: usize = 64;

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

pub(super) fn entry_name_is_safe(name: &str) -> bool {
    let name = name.strip_prefix("./").unwrap_or(name);
    !name.is_empty() && !name.starts_with(['/', '\\']) && !name.contains(['\\', ':', '\0']) && name.trim_end_matches('/').split('/').all(|part| !part.is_empty() && part != "." && part != "..")
}

fn check_listing(names: &str, long: &str) -> Result<String, String> {
    let names: Vec<&str> = names.lines().collect();
    let kinds: Vec<char> = long.lines().filter_map(|line| line.chars().next()).collect();
    if names.is_empty() || names.len() > MAX_ENTRIES || names.len() != kinds.len() {
        return Err("the package listing is not understood".to_owned());
    }
    let mut top: Option<&str> = None;
    for (name, kind) in names.iter().zip(&kinds) {
        if *kind != '-' && *kind != 'd' {
            return Err(format!("the package holds a link or a special file: {name}"));
        }
        if !entry_name_is_safe(name) {
            return Err(format!("the package holds a path that leaves its folder: {name}"));
        }
        let first = name.strip_prefix("./").unwrap_or(name).split('/').next().unwrap_or("");
        if top.is_some_and(|top| top != first) {
            return Err("the package does not hold exactly one program folder".to_owned());
        }
        top = Some(first);
    }
    top.map(str::to_owned).ok_or_else(|| "the package is empty".to_owned())
}

fn lexical_inside(root: &Path, link: &Path, target: &Path) -> bool {
    if target.is_absolute() {
        return false;
    }
    let mut at: Vec<_> = link.parent().unwrap_or(root).strip_prefix(root).map(|relative| relative.components().collect()).unwrap_or_default();
    for part in target.components() {
        match part {
            Component::Normal(name) => at.push(Component::Normal(name)),
            Component::ParentDir => {
                if at.pop().is_none() {
                    return false;
                }
            }
            Component::CurDir => {}
            _ => return false,
        }
    }
    true
}

pub(super) fn check_tree(root: &Path, links_inside: bool) -> Result<(), String> {
    let (mut stack, mut seen) = (vec![(root.to_path_buf(), 0usize)], 0usize);
    while let Some((directory, depth)) = stack.pop() {
        if depth > MAX_DEPTH {
            return Err("the package nests folders too deep".to_owned());
        }
        for entry in std::fs::read_dir(&directory).map_err(|error| format!("{}: {error}", directory.display()))? {
            let path = entry.map_err(|error| error.to_string())?.path();
            seen += 1;
            if seen > MAX_ENTRIES {
                return Err("the package holds too many files".to_owned());
            }
            let meta = std::fs::symlink_metadata(&path).map_err(|error| format!("{}: {error}", path.display()))?;
            let name = path.strip_prefix(root).unwrap_or(&path).display().to_string();
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0 {
                    return Err(format!("the package holds a link: {name}"));
                }
            }
            let kind = meta.file_type();
            if kind.is_symlink() {
                let target = std::fs::read_link(&path).map_err(|error| format!("{}: {error}", path.display()))?;
                if !links_inside || !lexical_inside(root, &path, &target) {
                    return Err(format!("the package holds a link that leads out of it: {name}"));
                }
            } else if kind.is_dir() {
                stack.push((path, depth + 1));
            } else if kind.is_file() {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if !links_inside && meta.nlink() > 1 {
                        return Err(format!("the package holds a hard link: {name}"));
                    }
                }
            } else {
                return Err(format!("the package holds a special file: {name}"));
            }
        }
    }
    Ok(())
}

fn is_regular(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file())
}

pub(super) fn check_package(root: &Path) -> Result<(), String> {
    let mut needed = vec![app_program(root), cli_program(root)];
    if cfg!(target_os = "macos") {
        needed.push(root.join("Contents").join("Info.plist"));
    } else {
        needed.extend([root.join("VERSION"), root.join(MARKER)]);
    }
    if let Some(missing) = needed.iter().find(|path| !is_regular(path)) {
        return Err(format!("the package lacks {}", missing.strip_prefix(root).unwrap_or(missing).display()));
    }
    if !cfg!(target_os = "macos") && std::fs::read_to_string(root.join(MARKER)).is_ok_and(|text| text.trim() != BUNDLE_ID) {
        return Err("the package is not Kelvin's".to_owned());
    }
    Ok(())
}

fn fresh_folder(folder: &Path) -> Result<(), String> {
    if let Some(parent) = folder.parent() {
        std::fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    std::fs::create_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))
}

#[cfg(any(not(target_os = "macos"), test))]
fn tar() -> PathBuf {
    if cfg!(windows) {
        std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("C:\\Windows"), PathBuf::from).join("System32").join("tar.exe")
    } else {
        PathBuf::from("tar")
    }
}

#[cfg(any(not(target_os = "macos"), test))]
fn list(archive: &Path) -> Result<String, String> {
    let names = run(Command::new(tar()).arg("-tf").arg(archive), "listing the archive")?;
    let long = run(Command::new(tar()).arg("-tvf").arg(archive), "listing the archive")?;
    check_listing(&names, &long)
}

#[cfg(not(target_os = "macos"))]
pub(super) fn inspect(archive: &Path, _scratch: &Path) -> Result<String, String> {
    let top = list(archive)?;
    let marker = run(Command::new(tar()).arg("-xOf").arg(archive).arg(format!("{top}/{MARKER}")), "reading the package marker")?;
    if marker.len() > 64 || marker.trim() != BUNDLE_ID {
        return Err("the package is not Kelvin's".to_owned());
    }
    let version = run(Command::new(tar()).arg("-xOf").arg(archive).arg(format!("{top}/VERSION")), "reading the package version")?;
    let version = version.trim();
    if super::version::valid_version(version) { Ok(version.to_owned()) } else { Err("the package does not say which version it is".to_owned()) }
}

#[cfg(not(target_os = "macos"))]
pub(super) fn extract(archive: &Path, container: &Path, name: &OsStr, _scratch: &Path) -> Result<PathBuf, String> {
    let top = list(archive)?;
    fresh_folder(container)?;
    run(Command::new(tar()).arg("-xf").arg(archive).arg("-C").arg(container), "unpacking the archive")?;
    let unpacked = container.join(&top);
    check_tree(&unpacked, false)?;
    let staged = container.join(name);
    if staged != unpacked {
        std::fs::rename(&unpacked, &staged).map_err(|error| format!("{}: {error}", staged.display()))?;
    }
    check_package(&staged)?;
    Ok(staged)
}

#[cfg(target_os = "macos")]
fn mounted<T>(archive: &Path, scratch: &Path, work: impl FnOnce(&Path) -> Result<T, String>) -> Result<T, String> {
    let mount = scratch.join(format!("mount-{}", std::process::id()));
    let _ = std::fs::remove_dir(&mount);
    std::fs::create_dir_all(scratch).and_then(|()| std::fs::create_dir(&mount)).map_err(|error| format!("{}: {error}", mount.display()))?;
    let attached = run(Command::new("hdiutil").args(["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint"]).arg(&mount).arg(archive), "attaching the disk image");
    let outcome = attached.and_then(|_| work(&mount));
    let detached = run(Command::new("hdiutil").arg("detach").arg(&mount), "detaching the disk image").or_else(|_| run(Command::new("hdiutil").args(["detach", "-force"]).arg(&mount), "detaching the disk image"));
    let _ = std::fs::remove_dir(&mount);
    let done = outcome?;
    detached?;
    Ok(done)
}

#[cfg(target_os = "macos")]
fn the_app(mount: &Path) -> Result<PathBuf, String> {
    let apps: Vec<PathBuf> = std::fs::read_dir(mount).map_err(|error| error.to_string())?.filter_map(Result::ok).map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|extension| extension == "app")).collect();
    match apps.as_slice() {
        [app] => Ok(app.clone()),
        _ => Err("the disk image does not hold exactly one app".to_owned()),
    }
}

#[cfg(target_os = "macos")]
pub(super) fn inspect(archive: &Path, scratch: &Path) -> Result<String, String> {
    mounted(archive, scratch, |mount| {
        let app = the_app(mount)?;
        check_tree(&app, true)?;
        check_package(&app)?;
        check_signature(&app)?;
        staged_version(&app)
    })
}

#[cfg(target_os = "macos")]
pub(super) fn extract(archive: &Path, container: &Path, name: &OsStr, scratch: &Path) -> Result<PathBuf, String> {
    fresh_folder(container)?;
    let staged = container.join(name);
    mounted(archive, scratch, |mount| {
        let app = the_app(mount)?;
        run(Command::new("ditto").arg(&app).arg(&staged), "copying the app").map(|_| ())
    })?;
    check_tree(&staged, true)?;
    check_package(&staged)?;
    Ok(staged)
}

pub(super) fn staged_version(root: &Path) -> Result<String, String> {
    #[cfg(target_os = "macos")]
    {
        let identifier = super::target::bundle_identifier(root)?;
        if identifier != BUNDLE_ID {
            return Err(format!("the app is {identifier}, not Kelvin"));
        }
    }
    installed_version(root)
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
    use crate::update::target::fake_package;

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

    #[test]
    fn a_path_in_an_archive_must_stay_inside_the_folder_it_is_unpacked_to() {
        for good in ["Kelvin/", "Kelvin/bin/kelvin", "./Kelvin/VERSION", "Kelvin/a b/c.txt"] {
            assert!(entry_name_is_safe(good), "{good}");
        }
        for bad in ["", "/etc/passwd", "../x", "Kelvin/../../x", "Kelvin/./x", "Kelvin//x", "\\x", "C:/x", "Kelvin\\..\\x", "Kelvin/x\0"] {
            assert!(!entry_name_is_safe(bad), "{bad:?}");
        }
    }

    #[test]
    fn a_listing_with_a_link_a_bad_path_a_second_folder_or_a_mismatch_is_refused() {
        let names = "Kelvin/\nKelvin/bin/kelvin\n";
        let long = "drwxr-xr-x  0 a b 0 Dec 18 10:00 Kelvin/\n-rwxr-xr-x  0 a b 5 Dec 18 10:00 Kelvin/bin/kelvin\n";
        assert_eq!(check_listing(names, long).unwrap(), "Kelvin");
        let link = long.replace("-rwxr-xr-x", "lrwxr-xr-x");
        assert!(check_listing(names, &link).unwrap_err().contains("link"));
        let hard = long.replace("-rwxr-xr-x", "hrwxr-xr-x");
        assert!(check_listing(names, &hard).unwrap_err().contains("link"));
        assert!(check_listing("Kelvin/\nKelvin/../../x\n", long).unwrap_err().contains("leaves its folder"));
        assert!(check_listing("Kelvin/\n/etc/x\n", long).unwrap_err().contains("leaves its folder"));
        assert!(check_listing("Kelvin/\nOther/x\n", long).unwrap_err().contains("one program folder"));
        assert!(check_listing(names, "drwxr-xr-x 0 a b 0 Dec 18 10:00 Kelvin/\n").unwrap_err().contains("not understood"));
        assert!(check_listing("", "").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn a_tree_with_a_link_or_a_second_name_for_a_file_is_refused_except_a_link_that_stays_inside_where_the_system_allows_links() {
        let directory = folder("tree");
        let root = directory.join("Kelvin");
        std::fs::create_dir_all(root.join("bin")).unwrap();
        std::fs::write(root.join("bin").join("kelvin"), "x").unwrap();
        check_tree(&root, false).unwrap();
        std::os::unix::fs::symlink("kelvin", root.join("bin").join("inside")).unwrap();
        assert!(check_tree(&root, false).unwrap_err().contains("link"));
        check_tree(&root, true).unwrap();
        std::os::unix::fs::symlink("../../outside", root.join("bin").join("out")).unwrap();
        assert!(check_tree(&root, true).unwrap_err().contains("leads out"));
        std::fs::remove_file(root.join("bin").join("out")).unwrap();
        std::os::unix::fs::symlink("/etc/passwd", root.join("bin").join("absolute")).unwrap();
        assert!(check_tree(&root, true).unwrap_err().contains("leads out"));
        std::fs::remove_file(root.join("bin").join("absolute")).unwrap();
        std::fs::remove_file(root.join("bin").join("inside")).unwrap();
        std::fs::hard_link(root.join("bin").join("kelvin"), root.join("bin").join("twin")).unwrap();
        assert!(check_tree(&root, false).unwrap_err().contains("hard link"));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[test]
    fn a_package_whose_programs_or_marker_are_not_plain_files_is_refused() {
        let directory = folder("package");
        let root = directory.join("Kelvin");
        fake_package(&root, "0.3.0");
        check_package(&root).unwrap();
        std::fs::remove_file(cli_program(&root)).unwrap();
        assert!(check_package(&root).unwrap_err().contains("lacks"));
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("/bin/sh", cli_program(&root)).unwrap();
            assert!(check_package(&root).unwrap_err().contains("lacks"), "a link is not a program file");
        }
        let _ = std::fs::remove_dir_all(&directory);
    }

    fn make(directory: &Path, args: &[&str], names: &[&str]) -> PathBuf {
        let archive = directory.join(format!("{}.tar.xz", names.join("-").replace(['/', '.'], "_")));
        let status = Command::new(tar()).arg("-cJf").arg(&archive).args(args).args(names).current_dir(directory.join("source")).status().unwrap();
        assert!(status.success());
        archive
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn an_archive_with_one_program_folder_is_unpacked_to_that_folder_and_one_with_loose_files_or_links_is_refused_before_anything_is_written() {
        let directory = folder("archive");
        let source = directory.join("source");
        fake_package(&source.join("Kelvin"), "9.9.9");
        std::fs::write(source.join("loose.txt"), b"x").unwrap();
        let good = make(&directory, &[], &["Kelvin"]);
        assert_eq!(inspect(&good, &directory).unwrap(), "9.9.9");
        let staged = extract(&good, &directory.join("stage"), OsStr::new("Renamed"), &directory).unwrap();
        assert_eq!(staged, directory.join("stage").join("Renamed"));
        assert_eq!(std::fs::read(app_program(&staged)).unwrap(), b"app");
        assert_eq!(staged_version(&staged).unwrap(), "9.9.9");
        assert!(extract(&good, &directory.join("stage"), OsStr::new("Renamed"), &directory).is_err(), "a stage folder that exists is not reused");

        let loose = make(&directory, &[], &["Kelvin", "loose.txt"]);
        assert!(extract(&loose, &directory.join("stage2"), OsStr::new("Kelvin"), &directory).unwrap_err().contains("one program folder"));
        assert!(!directory.join("stage2").exists(), "nothing was unpacked");
        assert!(extract(&directory.join("missing.tar.xz"), &directory.join("stage3"), OsStr::new("Kelvin"), &directory).is_err());

        std::fs::write(directory.join("escaped"), b"x").unwrap();
        let outside = make(&directory, &["-P"], &["../escaped"]);
        assert!(extract(&outside, &directory.join("stage4"), OsStr::new("Kelvin"), &directory).unwrap_err().contains("leaves its folder"));
        assert!(!directory.join("stage4").exists() && !directory.join("source").join("..").join("stage4").exists());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(unix)]
    #[test]
    fn the_listing_of_a_real_archive_with_a_symbolic_or_a_hard_link_is_refused() {
        let directory = folder("links");
        let source = directory.join("source");
        fake_package(&source.join("Kelvin"), "9.9.9");
        let plain = make(&directory, &[], &["Kelvin"]);
        assert_eq!(list(&plain).unwrap(), "Kelvin");
        std::os::unix::fs::symlink("/etc/passwd", source.join("Kelvin").join("soft")).unwrap();
        let soft = make(&directory, &[], &["Kelvin"]);
        assert!(list(&soft).unwrap_err().contains("link"), "{:?}", list(&soft));
        std::fs::remove_file(source.join("Kelvin").join("soft")).unwrap();
        std::fs::hard_link(app_program(&source.join("Kelvin")), source.join("Kelvin").join("hard")).unwrap();
        let hard = make(&directory, &[], &["Kelvin"]);
        assert!(list(&hard).unwrap_err().contains("link"), "{:?}", list(&hard));
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(target_os = "macos")]
    fn app(directory: &Path, version: &str, identifier: &str) -> PathBuf {
        let app = directory.join("Kelvin.app");
        fake_package(&app, version);
        for program in [app_program(&app), cli_program(&app)] {
            std::fs::copy("/usr/bin/true", program).unwrap();
        }
        if identifier != BUNDLE_ID {
            let plist = app.join("Contents").join("Info.plist");
            std::fs::write(&plist, std::fs::read_to_string(&plist).unwrap().replace(BUNDLE_ID, identifier)).unwrap();
        }
        app
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_disk_image_is_inspected_and_unpacked_to_the_app_and_the_version_and_identity_are_read_from_it() {
        let directory = folder("dmg");
        let source = directory.join("source");
        app(&source, "9.9.9", BUNDLE_ID);
        let image = directory.join("Kelvin.dmg");
        assert!(Command::new("hdiutil").args(["create", "-quiet", "-volname", "Kelvin", "-format", "UDZO", "-srcfolder"]).arg(&source).arg(&image).status().unwrap().success());
        let error = inspect(&image, &directory).unwrap_err();
        assert!(error.contains("DV6NC6KRYL") || error.contains("signature"), "an unsigned app is refused when the image is inspected: {error}");
        let incomplete = app(&directory.join("incomplete"), "9.9.9", BUNDLE_ID);
        std::fs::remove_file(cli_program(&incomplete)).unwrap();
        let broken = directory.join("Broken.dmg");
        assert!(Command::new("hdiutil").args(["create", "-quiet", "-volname", "Kelvin", "-format", "UDZO", "-srcfolder"]).arg(directory.join("incomplete")).arg(&broken).status().unwrap().success());
        assert!(inspect(&broken, &directory).unwrap_err().contains("lacks"), "an app without its command line program is refused before the signature is looked at");
        let staged = extract(&image, &directory.join("stage"), OsStr::new("Kelvin.app"), &directory).unwrap();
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
        let kelvin = app(&directory.join("kelvin"), "9.9.9", BUNDLE_ID);
        assert!(Command::new("codesign").args(["--force", "--sign", "-"]).arg(&kelvin).status().unwrap().success());
        let error = check_signature(&kelvin).unwrap_err();
        assert!(error.contains("DV6NC6KRYL"), "{error}");
        let unsigned = app(&directory.join("unsigned"), "9.9.9", BUNDLE_ID);
        assert!(check_signature(&unsigned).is_err());
        let _ = std::fs::remove_dir_all(&directory);
    }

    #[cfg(target_os = "macos")]
    #[test]
    #[ignore = "release: needs the signed disk image of a release in KELVIN_UPDATE_REAL_DMG"]
    fn the_signed_and_notarized_disk_image_of_a_release_passes_the_team_check() {
        let image = PathBuf::from(std::env::var_os("KELVIN_UPDATE_REAL_DMG").expect("KELVIN_UPDATE_REAL_DMG names the release disk image"));
        let directory = folder("real");
        let version = inspect(&image, &directory).unwrap();
        eprintln!("version {version}");
        let _ = std::fs::remove_dir_all(&directory);
    }
}
