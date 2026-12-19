mod fetch;
mod journal;
mod swap;
mod target;
mod trust;
mod unpack;
mod version;

use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

use ed25519_compact::PublicKey;
use serde::{Deserialize, Serialize};

use crate::update_check::{self, Asset, Release};
use journal::{Guard, Phase, Txn, Work};
use swap::Stop;

pub use target::{BUNDLE_ID, MARKER as PACKAGE_MARKER, foreign as unlisted_entries, write_inventory};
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

pub(crate) fn release_reply(url: &str) -> Result<(u16, Vec<u8>), String> {
    fetch::api_reply(url)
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

fn named_foreign(found: &[String]) -> String {
    format!("the install folder holds files that are not part of Kelvin ({}), and Kelvin does not replace a folder that holds someone's files by itself", found.iter().take(3).cloned().collect::<Vec<_>>().join(", "))
}

fn prepare_in(release: &Release, context: &Context) -> Result<Ready, Failure> {
    let Context { running, install, work, key, stop, chunk, pauses } = *context;
    if !valid_version(&release.version) {
        return Err(Failure::Rejected(format!("{} is not a version number", release.version)));
    }
    if !update_check::is_newer(release, running) {
        return Err(Failure::Interrupted(format!("{} is not newer than {running}", release.version)));
    }
    let found = target::foreign(&install.root).map_err(Failure::Manual)?;
    if !found.is_empty() {
        return Err(Failure::Manual(named_foreign(&found)));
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
    let Some(_slot) = journal::download_slot(work).map_err(Failure::Interrupted)? else {
        return Err(Failure::Interrupted("another copy of Kelvin is downloading an update".to_owned()));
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
        Err(fault) if fault.refuses() => {
            forget(&folder);
            return Err(Failure::Rejected(fault.to_string()));
        }
        Err(fault) => return Err(Failure::Interrupted(fault.to_string())),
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

fn verified_archive(folder: &Path, key: &PublicKey) -> Result<PathBuf, Stop> {
    let (keep, bad) = (|reason: String| Stop { refuse: false, reason }, |reason: String| Stop { refuse: true, reason });
    let name = unpack::ASSET.ok_or_else(|| keep("there is no automatic update for this computer".to_owned()))?;
    let read = |file: &str| std::fs::read(folder.join(file)).map_err(|error| keep(format!("{}: {error}", folder.join(file).display())));
    let (sums, signature) = (read(trust::SUMS)?, read(trust::SIGNATURE)?);
    trust::verify_sums(&sums, &signature, key).map_err(bad)?;
    let expected = trust::expected_hash(&String::from_utf8_lossy(&sums), name).map_err(bad)?;
    let archive = folder.join(name);
    if trust::hash_of(&archive).map_err(keep)? != expected {
        return Err(bad(format!("{name} does not match its checksum in SHA256SUMS")));
    }
    Ok(archive)
}

fn fill(work: &Work, key: &PublicKey, txn: &Txn) -> Result<(), Stop> {
    let keep = |reason: String| Stop { refuse: false, reason };
    let fault = |fault: unpack::Fault| Stop { refuse: fault.refuses(), reason: fault.to_string() };
    target::validate_root(&txn.root).map_err(keep)?;
    let installed = target::installed_version(&txn.root).map_err(keep)?;
    if installed != txn.old_version {
        return Err(keep(format!("the install is version {installed} and no longer the {} that the update was made for", txn.old_version)));
    }
    if !update_check::version_is_newer(&txn.version, &installed) {
        return Err(keep(format!("{} is not newer than the installed {installed}", txn.version)));
    }
    let archive = verified_archive(&work.0.join(&txn.version), key)?;
    let name = txn.root.file_name().ok_or_else(|| keep("the install folder has no name".to_owned()))?;
    let staged = unpack::extract(&archive, &txn.stage(), name, &work.0).map_err(fault)?;
    if staged != txn.staged() {
        return Err(keep("the new version was unpacked to an unexpected place".to_owned()));
    }
    let version = unpack::check_signature(&staged).and_then(|()| unpack::staged_version(&staged)).map_err(fault)?;
    if version != txn.version {
        return Err(Stop { refuse: true, reason: format!("the package says it is version {version}, not {}", txn.version) });
    }
    Ok(())
}

static PRESENT: OnceLock<std::fs::File> = OnceLock::new();
static LAUNCH: OnceLock<String> = OnceLock::new();

fn hold(work: &Work) {
    if PRESENT.get().is_none() {
        match journal::join(work, Duration::from_secs(20)) {
            Ok(file) => {
                let _ = PRESENT.set(file);
            }
            Err(error) => swap::note(&work.log(), &error),
        }
    }
}

pub fn open_elsewhere() -> bool {
    current().is_some_and(|(_, work)| journal::others_running(&work))
}

fn start_helper(work: &Work, root: &Path) -> Result<(), String> {
    let folder = work.0.join(format!("helper-{}", std::process::id()));
    std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let program = target::cli_program(root);
    let helper = folder.join(program.file_name().ok_or("the command line program has no name")?);
    std::fs::copy(&program, &helper).map_err(|error| format!("{}: {error}", helper.display()))?;
    swap::spawn_helper(&helper, &folder)
}

#[derive(Debug)]
enum Live {
    Nothing,
    Swapped(Txn),
    Rollback(Txn),
}

fn settle(guard: &Guard, root: &Path, running: &str) -> Result<Live, String> {
    let work = &guard.work;
    let Some(txn) = journal::read(guard)? else { return Ok(Live::Nothing) };
    if txn.root != root {
        return Err(format!("the update record belongs to {}, not to this install; nothing was changed", txn.root.display()));
    }
    match txn.phase {
        Phase::Pending => {
            journal::clear(guard, &txn);
            Ok(Live::Nothing)
        }
        Phase::Staging => swap::restore(guard, &txn).map(|()| Live::Nothing),
        Phase::Swapping | Phase::RollingBack => match swap::state_of(&txn) {
            swap::Where::Old => swap::restore(guard, &txn).map(|()| Live::Nothing),
            swap::Where::New if txn.phase == Phase::RollingBack => Ok(Live::Rollback(txn)),
            swap::Where::New if running == txn.version && swap::backup_of(&txn).is_some() => {
                let mut txn = txn;
                txn.phase = Phase::Swapped;
                journal::write(guard, &txn)?;
                swap::note(&work.log(), "the helper stopped after it put the new version in place; the new version carries on");
                Ok(Live::Swapped(txn))
            }
            _ => Err(format!("the install is in a state that Kelvin does not recognise; nothing was changed and everything is kept in {}", txn.stage().display())),
        },
        Phase::Swapped => match swap::state_of(&txn) {
            swap::Where::New => Ok(Live::Swapped(txn)),
            swap::Where::Other => {
                swap::note(&work.log(), &format!("the install is no longer the version that was installed; the update record is dropped and the old version stays in {}", txn.stage().display()));
                journal::clear(guard, &txn);
                Ok(Live::Nothing)
            }
            swap::Where::Old | swap::Where::Unknown => Err(format!("the install is not the version that the update record names; nothing was changed and everything is kept in {}", txn.stage().display())),
        },
    }
}

fn note_problems(work: &Work, problems: Vec<String>) {
    for problem in problems {
        swap::note(&work.log(), &format!("cleaning up: {problem}"));
    }
}

fn start_rollback(guard: &Guard, mut txn: Txn, relaunch: Option<Vec<String>>) -> bool {
    let work = &guard.work;
    txn.phase = Phase::RollingBack;
    txn.relaunch = relaunch;
    txn.cwd = std::env::current_dir().ok();
    hold(work);
    match journal::write(guard, &txn).and_then(|()| start_helper(work, &txn.root)) {
        Ok(()) => true,
        Err(error) => {
            swap::note(&work.log(), &format!("the rollback could not start: {error}"));
            false
        }
    }
}

#[derive(Debug)]
enum Decision {
    Nothing,
    Commit(Txn),
    Rollback(Txn),
    Register(Txn),
}

fn decide(guard: &Guard, root: &Path, running: &str) -> Result<Decision, String> {
    let work = &guard.work;
    Ok(match settle(guard, root, running)? {
        Live::Nothing => Decision::Nothing,
        Live::Rollback(txn) => Decision::Rollback(txn),
        Live::Swapped(txn) if work.ack(&txn.id).exists() => Decision::Commit(txn),
        Live::Swapped(txn) if work.launch(&txn.id).exists() => {
            if journal::others_running(work) { Decision::Nothing } else { Decision::Rollback(txn) }
        }
        Live::Swapped(txn) => Decision::Register(txn),
    })
}

fn judge(guard: Guard, root: &Path, running: &str, start: Option<Vec<String>>) -> Launch {
    let work = guard.work.clone();
    match decide(&guard, root, running) {
        Err(error) => {
            swap::note(&work.log(), &error);
            Launch::Open
        }
        Ok(Decision::Nothing) => Launch::Open,
        Ok(Decision::Rollback(txn)) => {
            if start_rollback(&guard, txn, start) { Launch::Left } else { Launch::Open }
        }
        Ok(Decision::Commit(txn)) => {
            let spawned = std::thread::Builder::new().name("kelvin-update-commit".into()).spawn(move || note_problems(&guard.work, swap::commit(&guard, &txn)));
            if let Err(error) = spawned {
                eprintln!("kelvin: {error}");
            }
            Launch::Open
        }
        Ok(Decision::Register(txn)) => {
            if start.is_some() {
                match std::fs::File::create_new(work.launch(&txn.id)) {
                    Ok(_) => {
                        let _ = LAUNCH.set(txn.id);
                    }
                    Err(error) => swap::note(&work.log(), &format!("the start could not be recorded: {error}")),
                }
            }
            Launch::Open
        }
    }
}

fn publish(guard: &Guard, root: &Path, running: &str, ready: &Ready, relaunch: Option<Vec<String>>) -> Result<Txn, Failure> {
    let work = &guard.work;
    match settle(guard, root, running).map_err(Failure::Interrupted)? {
        Live::Nothing => {}
        Live::Swapped(previous) => note_problems(work, swap::commit(guard, &previous)),
        Live::Rollback(_) => return Err(Failure::Interrupted("an update is being undone".to_owned())),
    }
    let found = target::foreign(root).map_err(Failure::Manual)?;
    if !found.is_empty() {
        return Err(Failure::Manual(named_foreign(&found)));
    }
    let installed = target::installed_version(root).map_err(Failure::Manual)?;
    if !update_check::version_is_newer(&ready.version, &installed) {
        return Err(Failure::Interrupted(format!("{} is not newer than the installed {installed}", ready.version)));
    }
    let txn = Txn::new(&ready.version, &installed, root, relaunch);
    journal::write(guard, &txn).map_err(Failure::Interrupted)?;
    Ok(txn)
}

pub fn install(ready: &Ready, relaunch: Option<Vec<String>>) -> Result<(), Failure> {
    let (install, work) = current().ok_or_else(|| Failure::Manual("this program is not an installed Kelvin package".to_owned()))?;
    let name = unpack::ASSET.ok_or_else(|| Failure::Manual("there is no automatic update for this computer".to_owned()))?;
    if install.root != ready.root || !valid_version(&ready.version) || !work.0.join(&ready.version).join(name).is_file() {
        return Err(Failure::Interrupted("the downloaded update no longer fits this install".to_owned()));
    }
    let guard = journal::lock(&work).map_err(Failure::Interrupted)?.ok_or_else(|| Failure::Interrupted("another Kelvin is working on an update".to_owned()))?;
    let txn = publish(&guard, &install.root, &update_check::running(), ready, relaunch)?;
    hold(&work);
    start_helper(&work, &install.root).map_err(|error| {
        journal::clear(&guard, &txn);
        Failure::Interrupted(error)
    })
}

fn helper_work() -> Result<Work, String> {
    let exe = std::env::current_exe().map_err(|error| error.to_string())?;
    let folder = exe.parent().filter(|folder| folder.file_name().is_some_and(|name| name.to_string_lossy().starts_with("helper-")));
    let work = folder.and_then(Path::parent).ok_or("this command runs only from the copy that Kelvin starts for an update")?;
    Ok(Work(work.to_path_buf()))
}

fn belongs_here(txn: &Txn, work: &Work) -> bool {
    work_for(&txn.root).is_some_and(|expected| expected == *work)
}

pub fn run_helper() -> i32 {
    let outcome = helper_work().and_then(|work| {
        let guard = journal::lock_within(&work, Duration::from_secs(30))?.ok_or("another Kelvin is working on an update")?;
        let txn = match journal::read(&guard)? {
            Some(txn) if matches!(txn.phase, Phase::Pending | Phase::RollingBack) => txn,
            _ => return Err("there is no update waiting".to_owned()),
        };
        if !belongs_here(&txn, &work) {
            return Err("the update record belongs to another install".to_owned());
        }
        let key = trusted_key()?;
        swap::run(&guard, txn, &swap::LIMITS, |txn| fill(&work, &key, txn))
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
    let Some((install, work)) = current() else { return };
    match journal::lock(&work) {
        Ok(Some(guard)) => {
            judge(guard, &install.root, &update_check::running(), None);
        }
        Ok(None) => {}
        Err(error) => swap::note(&work.log(), &error),
    }
}

fn helper_launch_id() -> Option<String> {
    std::env::var(swap::LAUNCH_VARIABLE).ok().filter(|id| journal::valid_id(id))
}

pub fn begin_launch(running: &str) -> Launch {
    let Some((install, work)) = current() else { return Launch::Open };
    if let Some(id) = helper_launch_id() {
        let _ = LAUNCH.set(id);
        hold(&work);
        return Launch::Open;
    }
    match journal::lock(&work) {
        Ok(Some(guard)) => {
            let arguments = std::env::args_os().skip(1).map(|argument| argument.to_string_lossy().into_owned()).collect();
            if judge(guard, &install.root, running, Some(arguments)) == Launch::Left {
                return Launch::Left;
            }
        }
        Ok(None) => {}
        Err(error) => swap::note(&work.log(), &error),
    }
    hold(&work);
    Launch::Open
}

fn acknowledge(work: &Work, launch: Option<&str>) -> Result<bool, String> {
    let Some(id) = launch else { return Ok(false) };
    write_file(&work.ack(id), b"").map(|()| true).map_err(|failure| failure.to_string())
}

fn commit_if_confirmed(guard: &Guard, root: &Path, id: &str) {
    match journal::read(guard) {
        Ok(Some(txn)) if txn.id == id && txn.phase == Phase::Swapped && txn.root == root => note_problems(&guard.work, swap::commit(guard, &txn)),
        Ok(_) => {}
        Err(error) => swap::note(&guard.work.log(), &error),
    }
}

pub fn started() {
    let Some((install, work)) = current() else { return };
    let id = match acknowledge(&work, LAUNCH.get().map(String::as_str)) {
        Ok(true) => LAUNCH.get().cloned().unwrap_or_default(),
        Ok(false) => return,
        Err(error) => {
            swap::note(&work.log(), &format!("the new version could not record that it opened: {error}"));
            return;
        }
    };
    if let Ok(Some(guard)) = journal::lock(&work) {
        let spawned = std::thread::Builder::new().name("kelvin-update-commit".into()).spawn(move || commit_if_confirmed(&guard, &install.root, &id));
        if let Err(error) = spawned {
            eprintln!("kelvin: {error}");
        }
    }
}

pub fn tidy(running: &str) {
    if let Some((_, work)) = current()
        && let Ok(Some(guard)) = journal::lock(&work)
    {
        tidy_in(&guard, running);
    }
}

fn tidy_in(guard: &Guard, running: &str) {
    let work = &guard.work;
    let txn = journal::read(guard).ok().flatten();
    let refused = refused_versions(work);
    for entry in std::fs::read_dir(&work.0).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = entry.path();
        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir());
        if name.starts_with("mount-") && is_folder {
            let _ = std::fs::remove_dir(&path);
        } else if name.starts_with("helper-") && is_folder {
            let _ = std::fs::remove_dir_all(&path);
        } else if valid_version(&name) && is_folder {
            let in_use = txn.as_ref().is_some_and(|txn| txn.version == name);
            if !in_use && (!update_check::version_is_newer(&name, running) || refused.contains(&name)) {
                forget(&path);
            }
        } else if let Some(id) = name.strip_prefix("ack-").or_else(|| name.strip_prefix("launch-")) {
            if txn.as_ref().is_none_or(|txn| txn.id != id) {
                forget(&path);
            }
        }
    }
}

#[cfg(all(test, not(target_os = "macos")))]
mod tests;
