mod fetch;
mod swap;
mod target;
mod trust;
mod unpack;

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ed25519_compact::PublicKey;
use serde::{Deserialize, Serialize};

use crate::update_check::{self, Asset, Release};

pub use trust::sign_sums;

const START_LIMIT: Duration = Duration::from_secs(120);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ready {
    pub version: String,
    pub root: PathBuf,
    pub staged: PathBuf,
    pub previous: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Failure {
    Manual(String),
    Rejected(String),
    Interrupted(String),
}

impl std::fmt::Display for Failure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (Failure::Manual(reason) | Failure::Rejected(reason) | Failure::Interrupted(reason)) = self;
        formatter.write_str(reason)
    }
}

pub fn local_source() -> Result<Option<PathBuf>, String> {
    let Some(folder) = std::env::var_os("KELVIN_UPDATE_SOURCE").filter(|folder| !folder.is_empty()) else { return Ok(None) };
    if !cfg!(debug_assertions) && std::env::var_os("KELVIN_ALLOW_UPDATE_SOURCE").is_none_or(|allowed| allowed != "1") {
        return Err("KELVIN_UPDATE_SOURCE is refused in a release build unless KELVIN_ALLOW_UPDATE_SOURCE=1 is set".to_owned());
    }
    Ok(Some(folder.into()))
}

pub fn local_release(folder: &Path) -> Result<Release, String> {
    let reply = std::fs::read(folder.join("release.json")).map_err(|error| format!("{}: {error}", folder.join("release.json").display()))?;
    let mut release = update_check::release_of(&reply)?;
    let mut assets = Vec::new();
    for entry in std::fs::read_dir(folder).map_err(|error| format!("{}: {error}", folder.display()))?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name != "release.json" && entry.file_type().is_ok_and(|kind| kind.is_file()) {
            assets.push(Asset { url: format!("file:{}", entry.path().display()), name });
        }
    }
    release.assets = assets;
    Ok(release)
}

fn trusted_key() -> Result<PublicKey, String> {
    match (local_source()?, std::env::var("KELVIN_UPDATE_PUBLIC_KEY")) {
        (Some(_), Ok(hex)) => trust::public_key(&hex),
        _ => Ok(trust::compiled_key()),
    }
}

pub fn updates_dir() -> Option<PathBuf> {
    Some(crate::project::pcm::user_cache_base()?.join("kelvin").join("updates"))
}

fn find<'a>(release: &'a Release, name: &str) -> Option<&'a Asset> {
    release.assets.iter().find(|asset| asset.name == name)
}

fn unsigned(release: &Release) -> bool {
    find(release, trust::SUMS).is_none() || find(release, trust::SIGNATURE).is_none()
}

fn forget(path: &Path) {
    let _ = swap::remove(path);
}

struct Context<'a> {
    running: &'a str,
    install: &'a target::Install,
    work: &'a Path,
    key: &'a PublicKey,
    stop: &'a AtomicBool,
    chunk: u64,
    pauses: &'a [Duration],
}

fn prepare_in(release: &Release, context: &Context) -> Result<Ready, Failure> {
    let Context { running, install, work, key, stop, chunk, pauses } = *context;
    if !update_check::is_newer(release, running) {
        return Err(Failure::Interrupted(format!("{} is not newer than {running}", release.version)));
    }
    let name = unpack::ASSET.ok_or_else(|| Failure::Manual("there is no automatic update for this computer".to_owned()))?;
    let archive = find(release, name).ok_or_else(|| Failure::Manual(format!("this release has no download for this computer ({name})")))?;
    if unsigned(release) {
        return Err(Failure::Manual("this release was not signed for automatic updates".to_owned()));
    }
    let (sums, signature) = (find(release, trust::SUMS).expect("checked above"), find(release, trust::SIGNATURE).expect("checked above"));
    let sums_bytes = fetch::small(sums).map_err(Failure::Interrupted)?;
    let signature_bytes = fetch::small(signature).map_err(Failure::Interrupted)?;
    trust::verify_sums(&sums_bytes, &signature_bytes, key).map_err(Failure::Rejected)?;
    let expected = trust::expected_hash(&String::from_utf8_lossy(&sums_bytes), name).map_err(Failure::Rejected)?;

    let folder = work.join(&release.version);
    let file = folder.join(name);
    let have = |file: &Path| file.is_file() && trust::hash_of(file).is_ok_and(|hash| hash == expected);
    if !have(&file) {
        forget(&file);
        fetch::download(archive, &file, stop, chunk, pauses).map_err(Failure::Interrupted)?;
        let hash = trust::hash_of(&file).map_err(Failure::Interrupted)?;
        if hash != expected {
            forget(&folder);
            return Err(Failure::Rejected(format!("{name} does not match its checksum in SHA256SUMS")));
        }
    }

    let stage = target::sibling(&install.root, ".", "-update").map_err(Failure::Manual)?;
    forget(&stage);
    let staged = match unpack::unpack(&file, &stage, work) {
        Ok(staged) => staged,
        Err(error) => {
            forget(&stage);
            return Err(Failure::Interrupted(error));
        }
    };
    let verdict = unpack::check_signature(&staged).and_then(|()| unpack::staged_version(&staged)).and_then(|version| {
        if version == release.version { Ok(()) } else { Err(format!("the package says it is version {version}, not {}", release.version)) }
    });
    if let Err(error) = verdict {
        forget(&stage);
        forget(&folder);
        return Err(Failure::Rejected(error));
    }
    forget(&folder);
    let ready = Ready { version: release.version.clone(), root: install.root.clone(), staged, previous: target::sibling(&install.root, ".", ".previous").map_err(Failure::Manual)? };
    let json = serde_json::to_vec(&ready).map_err(|error| Failure::Interrupted(error.to_string()))?;
    std::fs::write(work.join("ready.json"), json).map_err(|error| Failure::Interrupted(error.to_string()))?;
    Ok(ready)
}

pub fn prepare(release: &Release, stop: &AtomicBool) -> Result<Ready, Failure> {
    let exe = std::env::current_exe().map_err(|error| Failure::Manual(error.to_string()))?;
    let install = target::detect(&exe).map_err(Failure::Manual)?;
    target::writable(&install.root).map_err(Failure::Manual)?;
    let work = updates_dir().ok_or_else(|| Failure::Manual("there is no cache folder for downloads".to_owned()))?;
    let key = trusted_key().map_err(Failure::Rejected)?;
    let running = update_check::running();
    let result = prepare_in(release, &Context { running: &running, install: &install, work: &work, key: &key, stop, chunk: fetch::CHUNK, pauses: &fetch::PAUSES });
    if let Err(Failure::Rejected(reason)) = &result {
        swap::refuse(&work.join("refused.txt"), &release.version, reason);
    }
    result
}

pub fn remembered(running: &str) -> Option<Ready> {
    let work = updates_dir()?;
    let ready: Ready = serde_json::from_slice(&std::fs::read(work.join("ready.json")).ok()?).ok()?;
    let install = target::detect(&std::env::current_exe().ok()?).ok()?;
    let newer = Release { version: ready.version.clone(), page: format!("https://github.com/hridaya423/kelvin/releases/tag/v{}", ready.version), notes: Vec::new(), assets: Vec::new() };
    (ready.root == install.root && ready.staged.is_dir() && update_check::is_newer(&newer, running)).then_some(ready)
}

pub fn refusals() -> Vec<(String, String)> {
    let Some(text) = updates_dir().and_then(|work| std::fs::read_to_string(work.join("refused.txt")).ok()) else { return Vec::new() };
    text.lines().filter_map(|line| line.split_once('\t')).map(|(version, reason)| (version.to_owned(), reason.to_owned())).collect()
}

pub fn can_install_here() -> Result<(), String> {
    let install = target::detect(&std::env::current_exe().map_err(|error| error.to_string())?)?;
    target::writable(&install.root)
}

pub fn install(ready: &Ready, relaunch: Option<Vec<String>>) -> Result<(), String> {
    let install = target::detect(&std::env::current_exe().map_err(|error| error.to_string())?)?;
    if install.root != ready.root || !ready.staged.is_dir() {
        return Err("the downloaded update no longer fits this install".to_owned());
    }
    let work = updates_dir().ok_or("there is no cache folder")?;
    let folder = work.join(format!("helper-{}", std::process::id()));
    std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let program = target::cli_program(&install.root);
    let helper = folder.join(program.file_name().ok_or("the command line program has no name")?);
    std::fs::copy(&program, &helper).map_err(|error| format!("{}: {error}", helper.display()))?;
    let job = swap::Job {
        root: ready.root.clone(),
        staged: ready.staged.clone(),
        previous: ready.previous.clone(),
        version: ready.version.clone(),
        pid: Some(std::process::id()),
        relaunch,
        marker: work.join(format!("started-{}", ready.version)),
        refused: work.join("refused.txt"),
        installed: work.join("installed.txt"),
        log: work.join("helper.log"),
        start_limit: START_LIMIT,
    };
    let mut arguments = vec!["update".to_owned(), "--swap".to_owned()];
    arguments.extend(swap::arguments(&job));
    swap::spawn_detached(&helper, &arguments, Some(&folder)).map(|_| ()).map_err(|error| format!("{}: {error}", helper.display()))
}

pub fn run_helper(arguments: &[String]) -> i32 {
    match swap::parse(arguments).and_then(|job| swap::run(&job)) {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("kelvin update: {error}");
            1
        }
    }
}

pub fn started(running: &str) {
    let Some(work) = updates_dir() else { return };
    let installed = work.join("installed.txt");
    let Ok(text) = std::fs::read_to_string(&installed) else { return };
    let mut lines = text.lines();
    let (Some(version), Some(previous), supervised) = (lines.next(), lines.next(), lines.next() == Some("supervised")) else { return };
    if version != running {
        return;
    }
    let _ = std::fs::File::create(work.join(format!("started-{running}")));
    if !supervised {
        let previous = PathBuf::from(previous);
        let _ = std::thread::Builder::new().name("kelvin-update-commit".into()).spawn(move || swap::commit(&previous, &installed));
    }
}

pub fn tidy(running: &str) {
    let Some(work) = updates_dir() else { return };
    for entry in std::fs::read_dir(&work).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("mount-") {
            let _ = std::fs::remove_dir(entry.path());
        } else if let Some(pid) = name.strip_prefix("helper-").and_then(|pid| pid.parse::<u32>().ok()) {
            if pid != std::process::id() && !swap::alive(pid) {
                forget(&entry.path());
            }
        } else if name.starts_with(|first: char| first.is_ascii_digit()) && entry.path().is_dir() && !newer_than(&name, running) {
            forget(&entry.path());
        }
    }
    if work.join("installed.txt").exists() {
        return;
    }
    if let Ok(exe) = std::env::current_exe()
        && let Ok(install) = target::detect(&exe)
        && let Ok(previous) = target::sibling(&install.root, ".", ".previous")
    {
        forget(&previous);
    }
}

fn newer_than(version: &str, running: &str) -> bool {
    let release = Release { version: version.to_owned(), page: "https://github.com/hridaya423/kelvin/".to_owned(), notes: Vec::new(), assets: Vec::new() };
    update_check::is_newer(&release, running)
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests;
