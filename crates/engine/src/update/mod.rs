mod fetch;
mod journal;
mod swap;
mod target;
mod trust;
mod unpack;
mod version;

use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ed25519_compact::PublicKey;
use serde::{Deserialize, Serialize};

use crate::update_check::{self, Asset, Release};
use journal::{Lock, Phase, Start, Txn, Work};

pub use target::{BUNDLE_ID, MARKER as PACKAGE_MARKER};
pub use trust::sign_sums;
pub(crate) use version::valid_version;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ready {
    pub version: String,
    pub root: PathBuf,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Launch {
    Open,
    Left,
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

fn install_key(root: &Path) -> String {
    let hash = root.to_string_lossy().bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3));
    format!("{hash:016x}")
}

fn updates_base() -> Option<PathBuf> {
    Some(crate::project::pcm::user_cache_base()?.join("kelvin").join("updates"))
}

fn work_for(root: &Path) -> Option<Work> {
    Some(Work(updates_base()?.join(install_key(root))))
}

fn current() -> Option<(target::Install, Work)> {
    let install = target::detect(&std::env::current_exe().ok()?).ok()?;
    let work = work_for(&install.root)?;
    Some((install, work))
}

fn find<'a>(release: &'a Release, name: &str) -> Option<&'a Asset> {
    release.assets.iter().find(|asset| asset.name == name)
}

fn unsigned(release: &Release) -> bool {
    find(release, trust::SUMS).is_none() || find(release, trust::SIGNATURE).is_none()
}

fn forget(path: &Path) {
    if let Err(error) = swap::remove(path) {
        eprintln!("kelvin: {error}");
    }
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), Failure> {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".new");
    let temporary = path.with_file_name(name);
    std::fs::write(&temporary, bytes).and_then(|()| std::fs::rename(&temporary, path)).map_err(|error| Failure::Interrupted(format!("{}: {error}", path.display())))
}

struct Context<'a> {
    running: &'a str,
    install: &'a target::Install,
    work: &'a Work,
    key: &'a PublicKey,
    stop: &'a AtomicBool,
    chunk: u64,
    pauses: &'a [Duration],
}

fn prepare_in(release: &Release, context: &Context) -> Result<Ready, Failure> {
    let Context { running, install, work, key, stop, chunk, pauses } = *context;
    if !valid_version(&release.version) {
        return Err(Failure::Rejected(format!("{} is not a version number", release.version)));
    }
    if !update_check::is_newer(release, running) {
        return Err(Failure::Interrupted(format!("{} is not newer than {running}", release.version)));
    }
    let name = unpack::ASSET.ok_or_else(|| Failure::Manual("there is no automatic update for this computer".to_owned()))?;
    let archive = find(release, name).ok_or_else(|| Failure::Manual(format!("this release has no download for this computer ({name})")))?;
    let (Some(sums), Some(signature)) = (find(release, trust::SUMS), find(release, trust::SIGNATURE)) else {
        return Err(Failure::Manual("this release was not signed for automatic updates".to_owned()));
    };
    let sums_bytes = fetch::small(sums).map_err(Failure::Interrupted)?;
    let signature_bytes = fetch::small(signature).map_err(Failure::Interrupted)?;
    trust::verify_sums(&sums_bytes, &signature_bytes, key).map_err(Failure::Rejected)?;
    let expected = trust::expected_hash(&String::from_utf8_lossy(&sums_bytes), name).map_err(Failure::Rejected)?;

    std::fs::create_dir_all(&work.0).map_err(|error| Failure::Interrupted(format!("{}: {error}", work.0.display())))?;
    let Some(_lock) = Lock::take(&work.0.join(format!("download-{}.lock", release.version))) else {
        return Err(Failure::Interrupted("this update is already being downloaded".to_owned()));
    };
    let folder = work.0.join(&release.version);
    std::fs::create_dir_all(&folder).map_err(|error| Failure::Interrupted(format!("{}: {error}", folder.display())))?;
    write_file(&folder.join(trust::SUMS), &sums_bytes)?;
    write_file(&folder.join(trust::SIGNATURE), &signature_bytes)?;
    let file = folder.join(name);
    if !(file.is_file() && trust::hash_of(&file).is_ok_and(|hash| hash == expected)) {
        forget(&file);
        fetch::download(archive, &file, stop, chunk, pauses).map_err(Failure::Interrupted)?;
        let hash = trust::hash_of(&file).map_err(Failure::Interrupted)?;
        if hash != expected {
            forget(&folder);
            return Err(Failure::Rejected(format!("{name} does not match its checksum in SHA256SUMS")));
        }
    }
    match unpack::inspect(&file, &work.0) {
        Ok(version) if version == release.version => {}
        Ok(version) => {
            forget(&folder);
            return Err(Failure::Rejected(format!("the package says it is version {version}, not {}", release.version)));
        }
        Err(error) => {
            forget(&folder);
            return Err(Failure::Rejected(error));
        }
    }
    let ready = Ready { version: release.version.clone(), root: install.root.clone() };
    let json = serde_json::to_vec(&ready).map_err(|error| Failure::Interrupted(error.to_string()))?;
    write_file(&folder.join("ready.json"), &json)?;
    Ok(ready)
}

pub fn prepare(release: &Release, stop: &AtomicBool) -> Result<Ready, Failure> {
    let exe = std::env::current_exe().map_err(|error| Failure::Manual(error.to_string()))?;
    let install = target::detect(&exe).map_err(Failure::Manual)?;
    target::writable(&install.root).map_err(Failure::Manual)?;
    let work = work_for(&install.root).ok_or_else(|| Failure::Manual("there is no cache folder for downloads".to_owned()))?;
    let key = trusted_key().map_err(Failure::Rejected)?;
    let running = update_check::running();
    let result = prepare_in(release, &Context { running: &running, install: &install, work: &work, key: &key, stop, chunk: fetch::CHUNK, pauses: &fetch::PAUSES });
    if let Err(Failure::Rejected(reason)) = &result {
        swap::refuse(&work.refused(), &release.version, reason);
    }
    result
}

fn refused_versions(work: &Work) -> Vec<String> {
    refusals_in(work).into_iter().map(|(version, _)| version).collect()
}

fn refusals_in(work: &Work) -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(work.refused()) else { return Vec::new() };
    text.lines().filter_map(|line| line.split_once('\t')).map(|(version, reason)| (version.to_owned(), reason.to_owned())).collect()
}

pub fn refusals() -> Vec<(String, String)> {
    current().map(|(_, work)| refusals_in(&work)).unwrap_or_default()
}

fn newest_first(a: &Ready, b: &Ready) -> Ordering {
    if update_check::version_is_newer(&a.version, &b.version) {
        Ordering::Greater
    } else if update_check::version_is_newer(&b.version, &a.version) {
        Ordering::Less
    } else {
        Ordering::Equal
    }
}

fn remembered_in(work: &Work, root: &Path, running: &str) -> Option<Ready> {
    let name = unpack::ASSET?;
    let refused = refused_versions(work);
    std::fs::read_dir(&work.0)
        .ok()?
        .flatten()
        .filter_map(|entry| {
            let version = entry.file_name().into_string().ok()?;
            if !valid_version(&version) || !update_check::version_is_newer(&version, running) || refused.contains(&version) {
                return None;
            }
            let ready: Ready = serde_json::from_slice(&std::fs::read(entry.path().join("ready.json")).ok()?).ok()?;
            (ready.version == version && ready.root == root && entry.path().join(name).is_file()).then_some(ready)
        })
        .max_by(newest_first)
}

pub fn remembered(running: &str) -> Option<Ready> {
    let (install, work) = current()?;
    remembered_in(&work, &install.root, running)
}

fn verified_archive(folder: &Path, key: &PublicKey) -> Result<PathBuf, String> {
    let name = unpack::ASSET.ok_or("there is no automatic update for this computer")?;
    let read = |file: &str| std::fs::read(folder.join(file)).map_err(|error| format!("{}: {error}", folder.join(file).display()));
    let (sums, signature) = (read(trust::SUMS)?, read(trust::SIGNATURE)?);
    trust::verify_sums(&sums, &signature, key)?;
    let expected = trust::expected_hash(&String::from_utf8_lossy(&sums), name)?;
    let archive = folder.join(name);
    if trust::hash_of(&archive)? != expected {
        return Err(format!("{name} does not match its checksum in SHA256SUMS"));
    }
    Ok(archive)
}

fn stage(work: &Work, key: &PublicKey, txn: &Txn) -> Result<(), (bool, String)> {
    let (refuse, keep) = (|error: String| (true, error), |error: String| (false, error));
    target::validate_root(&txn.root).map_err(keep)?;
    let installed = target::installed_version(&txn.root).map_err(keep)?;
    if !update_check::version_is_newer(&txn.version, &installed) {
        return Err(keep(format!("{} is not newer than the installed {installed}", txn.version)));
    }
    let archive = verified_archive(&work.0.join(&txn.version), key).map_err(refuse)?;
    let name = txn.root.file_name().ok_or_else(|| keep("the install folder has no name".to_owned()))?;
    let staged = unpack::extract(&archive, &txn.stage(), name, &work.0).map_err(refuse)?;
    if staged != txn.staged() {
        return Err(keep("the new version was unpacked to an unexpected place".to_owned()));
    }
    let version = unpack::check_signature(&staged).and_then(|()| unpack::staged_version(&staged)).map_err(refuse)?;
    if version != txn.version {
        return Err(refuse(format!("the package says it is version {version}, not {}", txn.version)));
    }
    Ok(())
}

fn start_helper(work: &Work, root: &Path) -> Result<(), String> {
    let folder = work.0.join(format!("helper-{}", std::process::id()));
    std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let program = target::cli_program(root);
    let helper = folder.join(program.file_name().ok_or("the command line program has no name")?);
    std::fs::copy(&program, &helper).map_err(|error| format!("{}: {error}", helper.display()))?;
    swap::spawn_helper(&helper, &folder)
}

pub fn install(ready: &Ready, relaunch: Option<Vec<String>>) -> Result<(), String> {
    let (install, work) = current().ok_or("this program is not an installed Kelvin package")?;
    let name = unpack::ASSET.ok_or("there is no automatic update for this computer")?;
    if install.root != ready.root || !valid_version(&ready.version) || !work.0.join(&ready.version).join(name).is_file() {
        return Err("the downloaded update no longer fits this install".to_owned());
    }
    if journal::recover(&work)?.is_some() {
        return Err("another update is already in progress".to_owned());
    }
    let txn = Txn::new(&ready.version, &install.root, Some(std::process::id()), relaunch);
    journal::write(&work, &txn)?;
    start_helper(&work, &install.root).inspect_err(|_| journal::clear(&work, &txn))
}

fn helper_work() -> Result<Work, String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let folder = exe.parent().filter(|folder| folder.file_name().is_some_and(|name| name.to_string_lossy().starts_with("helper-")));
    let work = folder.and_then(Path::parent).ok_or("this command runs only from the copy that Kelvin starts for an update")?;
    Ok(Work(work.to_path_buf()))
}

pub fn run_helper() -> i32 {
    let outcome = helper_work().and_then(|work| {
        let txn = match journal::read(&work)? {
            Some(txn) if matches!(txn.phase, Phase::Pending | Phase::RollingBack) => txn,
            _ => return Err("there is no update waiting".to_owned()),
        };
        if work_for(&txn.root).is_none_or(|expected| expected != work) {
            return Err("the update record belongs to another install".to_owned());
        }
        let key = trusted_key()?;
        swap::run(&work, txn, &swap::LIMITS, |txn| stage(&work, &key, txn))
    });
    match outcome {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("kelvin update: {error}");
            1
        }
    }
}

pub fn recover() {
    let Some((_, work)) = current() else { return };
    if let Err(error) = journal::recover(&work) {
        swap::note(&work.log(), &error);
    }
}

fn rolled_forward(work: &Work, install_root: &Path, running: &str) -> Option<Txn> {
    let mut txn = journal::read(work).ok().flatten()?;
    if txn.phase == Phase::Swapping && txn.root == install_root && txn.version == running && !journal::held(&work.lock()) {
        txn.phase = Phase::Swapped;
        journal::write(work, &txn).ok()?;
        return Some(txn);
    }
    None
}

fn begin_launch_in(work: &Work, install_root: &Path, running: &str, alive: impl Fn(u32) -> bool) -> Option<Txn> {
    let txn = match rolled_forward(work, install_root, running) {
        Some(txn) => txn,
        None => match journal::recover(work) {
            Ok(Some(txn)) => txn,
            Ok(None) => return None,
            Err(error) => {
                swap::note(&work.log(), &error);
                return None;
            }
        },
    };
    if txn.phase != Phase::Swapped || txn.version != running || txn.root != install_root {
        return None;
    }
    match journal::judge_start(&journal::launches(work, &txn), work.ack(&txn).exists(), journal::held(&work.lock()), alive) {
        Start::Fine => {
            if let Err(error) = journal::record_launch(work, &txn) {
                swap::note(&work.log(), &error);
            }
            None
        }
        Start::Rollback => Some(txn),
    }
}

fn roll_back(work: &Work, mut txn: Txn, root: &Path) -> Launch {
    txn.phase = Phase::RollingBack;
    txn.pid = Some(std::process::id());
    txn.relaunch = Some(std::env::args_os().skip(1).map(|argument| argument.to_string_lossy().into_owned()).collect());
    let started = journal::write(work, &txn).and_then(|()| start_helper(work, root));
    match started {
        Ok(()) => Launch::Left,
        Err(error) => {
            swap::note(&work.log(), &format!("the rollback could not start: {error}"));
            Launch::Open
        }
    }
}

pub fn begin_launch(running: &str) -> Launch {
    let Some((install, work)) = current() else { return Launch::Open };
    match begin_launch_in(&work, &install.root, running, swap::alive) {
        Some(txn) => roll_back(&work, txn, &install.root),
        None => Launch::Open,
    }
}

pub fn started(running: &str) {
    let Some((install, work)) = current() else { return };
    let Ok(Some(txn)) = journal::read(&work) else { return };
    if txn.phase != Phase::Swapped || txn.version != running || txn.root != install.root {
        return;
    }
    if let Err(error) = std::fs::write(work.ack(&txn), b"") {
        swap::note(&work.log(), &format!("the new version could not record that it opened: {error}"));
        return;
    }
    if !journal::held(&work.lock()) {
        let spawned = std::thread::Builder::new().name("kelvin-update-commit".into()).spawn(move || {
            for problem in swap::commit(&work, &txn) {
                swap::note(&work.log(), &format!("cleaning up: {problem}"));
            }
        });
        if let Err(error) = spawned {
            eprintln!("kelvin: {error}");
        }
    }
}

pub fn tidy(running: &str) {
    if let Some((_, work)) = current() {
        tidy_in(&work, running);
    }
}

fn tidy_in(work: &Work, running: &str) {
    let txn = journal::read(work).ok().flatten();
    let refused = refused_versions(work);
    for entry in std::fs::read_dir(&work.0).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if name.starts_with("mount-") && is_folder {
            let _ = std::fs::remove_dir(&path);
        } else if let Some(pid) = name.strip_prefix("helper-").and_then(|pid| pid.parse::<u32>().ok()) {
            if is_folder && pid != std::process::id() && !swap::alive(pid) {
                forget(&path);
            }
        } else if valid_version(&name) && is_folder {
            let in_use = txn.as_ref().is_some_and(|txn| txn.version == name);
            if !in_use && (!update_check::version_is_newer(&name, running) || refused.contains(&name)) {
                forget(&path);
            }
        } else if name.ends_with(".lock") && name.starts_with("download-") && !journal::held(&path) {
            forget(&path);
        } else if let Some(id) = name.strip_prefix("ack-").or_else(|| name.strip_prefix("launches-")) {
            if txn.as_ref().is_none_or(|txn| txn.id != id) {
                forget(&path);
            }
        }
    }
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests;
