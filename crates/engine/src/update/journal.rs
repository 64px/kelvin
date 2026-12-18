use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::swap::{alive, remove, rename};
use super::target::{installed_version, shape, sibling};
use super::version::valid_version;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Phase {
    Pending,
    Staging,
    Swapping,
    Swapped,
    RollingBack,
}

impl Phase {
    fn name(self) -> &'static str {
        match self {
            Phase::Pending => "pending",
            Phase::Staging => "staging",
            Phase::Swapping => "swapping",
            Phase::Swapped => "swapped",
            Phase::RollingBack => "rolling-back",
        }
    }

    fn named(name: &str) -> Option<Phase> {
        [Phase::Pending, Phase::Staging, Phase::Swapping, Phase::Swapped, Phase::RollingBack].into_iter().find(|phase| phase.name() == name)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Txn {
    pub id: String,
    pub version: String,
    pub root: PathBuf,
    pub phase: Phase,
    pub pid: Option<u32>,
    pub relaunch: Option<Vec<String>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Work(pub PathBuf);

impl Work {
    pub fn journal(&self) -> PathBuf {
        self.0.join("transaction")
    }

    pub fn lock(&self) -> PathBuf {
        self.0.join("lock")
    }

    pub fn log(&self) -> PathBuf {
        self.0.join("helper.log")
    }

    pub fn refused(&self) -> PathBuf {
        self.0.join("refused.txt")
    }

    pub fn ack(&self, txn: &Txn) -> PathBuf {
        self.0.join(format!("ack-{}", txn.id))
    }

    pub fn launches(&self, txn: &Txn) -> PathBuf {
        self.0.join(format!("launches-{}", txn.id))
    }
}

fn fresh_id() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
    hasher.write_u128(SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos()));
    hasher.write_u32(std::process::id());
    format!("{:016x}", hasher.finish())
}

fn plain(text: &str) -> bool {
    !text.contains(['\n', '\r', '\t', '\0'])
}

impl Txn {
    pub fn new(version: &str, root: &Path, pid: Option<u32>, relaunch: Option<Vec<String>>) -> Txn {
        Txn { id: fresh_id(), version: version.to_owned(), root: root.to_path_buf(), phase: Phase::Pending, pid, relaunch }
    }

    pub fn stage(&self) -> PathBuf {
        sibling(&self.root, ".", &format!("-update-{}", self.id)).unwrap_or_default()
    }

    pub fn staged(&self) -> PathBuf {
        self.stage().join(self.root.file_name().unwrap_or_default())
    }

    pub fn previous(&self) -> PathBuf {
        sibling(&self.root, ".", &format!("-previous-{}", self.id)).unwrap_or_default()
    }

    pub fn failed(&self) -> PathBuf {
        sibling(&self.root, ".", &format!("-failed-{}", self.id)).unwrap_or_default()
    }

    fn text(&self) -> Result<String, String> {
        let root = self.root.to_str().filter(|root| plain(root)).ok_or("the install folder name cannot be recorded")?;
        let mut text = format!("kelvin-update-transaction 1\nid\t{}\nversion\t{}\nroot\t{root}\nphase\t{}\n", self.id, self.version, self.phase.name());
        if let Some(pid) = self.pid {
            text.push_str(&format!("pid\t{pid}\n"));
        }
        if let Some(arguments) = &self.relaunch {
            text.push_str("relaunch\t1\n");
            for argument in arguments {
                if !plain(argument) {
                    return Err("an argument for the new version cannot be recorded".to_owned());
                }
                text.push_str(&format!("arg\t{argument}\n"));
            }
        }
        Ok(text)
    }

    fn parse(text: &str) -> Result<Txn, String> {
        let mut lines = text.lines();
        if lines.next() != Some("kelvin-update-transaction 1") {
            return Err("the update record is not one of Kelvin's".to_owned());
        }
        let (mut id, mut version, mut root, mut phase, mut pid, mut relaunch, mut arguments) = (None, None, None, None, None, false, Vec::new());
        for line in lines {
            let (key, value) = line.split_once('\t').ok_or("the update record is damaged")?;
            match key {
                "id" => id = Some(value.to_owned()),
                "version" => version = Some(value.to_owned()),
                "root" => root = Some(PathBuf::from(value)),
                "phase" => phase = Phase::named(value),
                "pid" => pid = value.parse().ok(),
                "relaunch" => relaunch = value == "1",
                "arg" => arguments.push(value.to_owned()),
                _ => return Err("the update record is damaged".to_owned()),
            }
        }
        let (Some(id), Some(version), Some(root), Some(phase)) = (id, version, root, phase) else { return Err("the update record is incomplete".to_owned()) };
        if id.len() != 16 || !id.bytes().all(|byte| byte.is_ascii_hexdigit()) || !valid_version(&version) {
            return Err("the update record names something that is not an update".to_owned());
        }
        shape(&root, None)?;
        Ok(Txn { id, version, root, phase, pid, relaunch: relaunch.then_some(arguments) })
    }
}

pub(super) fn write(work: &Work, txn: &Txn) -> Result<(), String> {
    use std::io::Write;
    let text = txn.text()?;
    std::fs::create_dir_all(&work.0).map_err(|error| format!("{}: {error}", work.0.display()))?;
    let temporary = work.0.join("transaction.new");
    let mut file = std::fs::File::create(&temporary).map_err(|error| format!("{}: {error}", temporary.display()))?;
    file.write_all(text.as_bytes()).and_then(|()| file.sync_all()).map_err(|error| format!("{}: {error}", temporary.display()))?;
    drop(file);
    std::fs::rename(&temporary, work.journal()).map_err(|error| format!("{}: {error}", work.journal().display()))
}

pub(super) fn read(work: &Work) -> Result<Option<Txn>, String> {
    match std::fs::read_to_string(work.journal()) {
        Ok(text) => Txn::parse(&text).map(Some),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{}: {error}", work.journal().display())),
    }
}

pub(super) fn clear(work: &Work, txn: &Txn) {
    let _ = std::fs::remove_file(work.journal());
    let _ = std::fs::remove_file(work.ack(txn));
    let _ = std::fs::remove_file(work.launches(txn));
}

pub(super) struct Lock(PathBuf);

impl Lock {
    pub fn take(path: &Path) -> Option<Lock> {
        use std::io::Write;
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        for _ in 0..2 {
            match std::fs::OpenOptions::new().write(true).create_new(true).open(path) {
                Ok(mut file) => {
                    let _ = write!(file, "{}", std::process::id());
                    return Some(Lock(path.to_path_buf()));
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    if held(path) {
                        return None;
                    }
                    let _ = std::fs::remove_file(path);
                }
                Err(_) => return None,
            }
        }
        None
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

pub(super) fn held(path: &Path) -> bool {
    std::fs::read_to_string(path).ok().and_then(|text| text.trim().parse::<u32>().ok()).is_some_and(|pid| pid != std::process::id() && alive(pid))
}

fn is_there(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

pub(super) fn revert(work: &Work, txn: &Txn) -> Result<(), String> {
    let (root, stage, staged, previous, failed) = (&txn.root, txn.stage(), txn.staged(), txn.previous(), txn.failed());
    let new_in_place = installed_version(root).is_ok_and(|version| version == txn.version);
    if new_in_place {
        let Some(old) = [&previous, &staged].into_iter().find(|path| is_there(path)) else {
            return Err("the old version is gone, the new one stays".to_owned());
        };
        rename(root, &failed)?;
        rename(old, root)?;
    } else if !is_there(root) {
        let Some(old) = [&previous, &staged].into_iter().find(|path| is_there(path)) else {
            return Err("there is no version to put back".to_owned());
        };
        rename(old, root)?;
    }
    remove(&failed)?;
    remove(&stage)?;
    remove(&previous)?;
    clear(work, txn);
    Ok(())
}

pub(super) fn recover(work: &Work) -> Result<Option<Txn>, String> {
    let txn = match read(work) {
        Ok(Some(txn)) => txn,
        Ok(None) => return Ok(None),
        Err(error) => {
            let _ = std::fs::remove_file(work.journal());
            return Err(format!("{error}; the record was removed and nothing else was touched"));
        }
    };
    if held(&work.lock()) {
        return Ok(Some(txn));
    }
    match txn.phase {
        Phase::Pending if txn.pid.is_some_and(alive) => Ok(Some(txn)),
        Phase::Pending => {
            clear(work, &txn);
            Ok(None)
        }
        Phase::Staging | Phase::Swapping | Phase::RollingBack => revert(work, &txn).map(|()| None),
        Phase::Swapped => Ok(Some(txn)),
    }
}

pub(super) enum Start {
    Fine,
    Rollback,
}

pub(super) fn judge_start(earlier_launches: &[u32], acknowledged: bool, helper_running: bool, running: impl Fn(u32) -> bool) -> Start {
    if acknowledged || helper_running || !earlier_launches.iter().any(|pid| !running(*pid)) { Start::Fine } else { Start::Rollback }
}

pub(super) fn launches(work: &Work, txn: &Txn) -> Vec<u32> {
    std::fs::read_to_string(work.launches(txn)).map(|text| text.lines().filter_map(|line| line.trim().parse().ok()).collect()).unwrap_or_default()
}

pub(super) fn record_launch(work: &Work, txn: &Txn) -> Result<(), String> {
    use std::io::Write;
    let path = work.launches(txn);
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    writeln!(file, "{}", std::process::id()).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::target::fake_package;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("kelvin-journal-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    }

    fn root_of(parent: &Path) -> PathBuf {
        parent.join("apps").join(if cfg!(target_os = "macos") { "Kelvin.app" } else { "Kelvin" })
    }

    fn seen(root: &Path) -> String {
        installed_version(root).unwrap_or_else(|_| "nothing".to_owned())
    }

    #[test]
    fn a_record_reads_back_as_written_and_a_record_that_names_something_else_is_refused() {
        let parent = folder("record");
        let work = Work(parent.join("cache"));
        let root = root_of(&parent);
        let mut txn = Txn::new("0.3.0", &root, Some(4242), Some(vec!["--flag".to_owned(), "/my projects/board.kicad_pro".to_owned()]));
        write(&work, &txn).unwrap();
        assert_eq!(read(&work).unwrap().unwrap(), txn);
        txn.relaunch = None;
        txn.pid = None;
        txn.phase = Phase::Swapped;
        write(&work, &txn).unwrap();
        assert_eq!(read(&work).unwrap().unwrap(), txn);

        let text = std::fs::read_to_string(work.journal()).unwrap();
        for (from, to) in [("version\t0.3.0", "version\t../../x"), (&format!("id\t{}", txn.id), "id\t1234"), ("root\t", "root\trelative/path/")] {
            std::fs::write(work.journal(), text.replacen(from, to, 1)).unwrap();
            assert!(read(&work).is_err(), "{to}");
        }
        std::fs::write(work.journal(), "").unwrap();
        assert!(read(&work).is_err());
        assert!(Txn::new("0.3.0", &root, None, Some(vec!["a\nb".to_owned()])).text().is_err(), "an argument with a line break cannot be recorded");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn every_path_of_a_transaction_is_a_sibling_of_the_install_named_with_its_own_id() {
        let root = root_of(&std::env::temp_dir());
        let (one, two) = (Txn::new("0.3.0", &root, None, None), Txn::new("0.3.0", &root, None, None));
        assert_ne!(one.id, two.id);
        for path in [one.stage(), one.previous(), one.failed()] {
            assert_eq!(path.parent(), root.parent());
            assert!(path.file_name().unwrap().to_string_lossy().ends_with(&one.id), "{}", path.display());
        }
        assert_eq!(one.staged(), one.stage().join(root.file_name().unwrap()));
    }

    #[test]
    fn a_lock_is_held_by_one_process_at_a_time_and_a_dead_holder_does_not_keep_it() {
        let parent = folder("lock");
        let path = parent.join("lock");
        let first = Lock::take(&path).unwrap();
        std::fs::write(&path, "4294967294").unwrap();
        let stolen = Lock::take(&path);
        assert!(stolen.is_some(), "a lock whose process is gone is taken over");
        drop(stolen);
        drop(first);
        let holder = if cfg!(windows) { std::process::Command::new("cmd").args(["/c", "ping -n 20 127.0.0.1 >nul"]).spawn() } else { std::process::Command::new("sleep").arg("20").spawn() };
        let mut holder = holder.unwrap();
        std::fs::write(&path, holder.id().to_string()).unwrap();
        assert!(Lock::take(&path).is_none(), "a lock held by a live process is not taken");
        assert!(held(&path));
        let _ = holder.kill();
        let _ = holder.wait();
        let _ = std::fs::remove_dir_all(&parent);
    }

    struct Crashed {
        parent: PathBuf,
        work: Work,
        txn: Txn,
    }

    fn crashed(name: &str, phase: Phase) -> Crashed {
        let parent = folder(name);
        let work = Work(parent.join("cache"));
        let root = root_of(&parent);
        std::fs::create_dir_all(root.parent().unwrap()).unwrap();
        let mut txn = Txn::new("0.3.0", &root, Some(4294967294), None);
        txn.phase = phase;
        write(&work, &txn).unwrap();
        Crashed { parent, work, txn }
    }

    #[test]
    fn a_crash_while_staging_removes_the_half_stage_and_keeps_the_old_version() {
        let Crashed { parent, work, txn } = crashed("staging", Phase::Staging);
        fake_package(&txn.root, "0.2.1");
        fake_package(&txn.staged(), "0.3.0");
        assert!(recover(&work).unwrap().is_none());
        assert_eq!((seen(&txn.root), txn.stage().exists(), work.journal().exists()), ("0.2.1".to_owned(), false, false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_crash_between_the_two_renames_puts_the_old_version_back_where_nothing_is_installed() {
        let Crashed { parent, work, txn } = crashed("between", Phase::Swapping);
        fake_package(&txn.previous(), "0.2.1");
        fake_package(&txn.staged(), "0.3.0");
        assert!(!txn.root.exists());
        assert!(recover(&work).unwrap().is_none());
        assert_eq!((seen(&txn.root), txn.previous().exists(), txn.stage().exists(), work.journal().exists()), ("0.2.1".to_owned(), false, false, false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_crash_after_the_exchange_but_before_the_record_says_swapped_puts_the_old_version_back() {
        let Crashed { parent, work, txn } = crashed("exchanged", Phase::Swapping);
        fake_package(&txn.root, "0.3.0");
        fake_package(&txn.staged(), "0.2.1");
        assert!(recover(&work).unwrap().is_none());
        assert_eq!((seen(&txn.root), txn.stage().exists(), txn.failed().exists(), work.journal().exists()), ("0.2.1".to_owned(), false, false, false));
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn an_interrupted_rollback_is_finished_by_the_next_start_and_a_failed_restore_keeps_the_record() {
        let Crashed { parent, work, txn } = crashed("rollback", Phase::RollingBack);
        fake_package(&txn.failed(), "0.3.0");
        fake_package(&txn.previous(), "0.2.1");
        assert!(recover(&work).unwrap().is_none());
        assert_eq!((seen(&txn.root), txn.failed().exists(), txn.previous().exists()), ("0.2.1".to_owned(), false, false));

        write(&work, &txn).unwrap();
        fake_package(&txn.root, "0.3.0");
        let error = revert(&work, &txn).unwrap_err();
        assert!(error.contains("gone"), "{error}");
        assert!(work.journal().exists(), "the record stays until the old version is back");
        assert_eq!(seen(&txn.root), "0.3.0");
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn nothing_but_what_a_record_names_is_ever_removed() {
        let Crashed { parent, work, txn } = crashed("owned", Phase::Staging);
        fake_package(&txn.root, "0.2.1");
        let name = txn.root.file_name().unwrap().to_string_lossy().into_owned();
        let others = [".previous", "-previous", "-failed", "-update", "-update-0000000000000000", "-previous-0000000000000000"].map(|suffix| parent.join("apps").join(format!(".{name}{suffix}")));
        for other in &others {
            std::fs::create_dir_all(other).unwrap();
            std::fs::write(other.join("mine.txt"), "a user's file").unwrap();
        }
        recover(&work).unwrap();
        for other in &others {
            assert!(other.join("mine.txt").exists(), "{}", other.display());
        }
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_swapped_install_is_left_alone_and_a_pending_record_of_a_dead_process_is_dropped() {
        let Crashed { parent, work, txn } = crashed("swapped", Phase::Swapped);
        fake_package(&txn.root, "0.3.0");
        fake_package(&txn.previous(), "0.2.1");
        assert_eq!(recover(&work).unwrap().unwrap().phase, Phase::Swapped);
        assert_eq!((seen(&txn.root), txn.previous().exists()), ("0.3.0".to_owned(), true));
        let pending = Txn { phase: Phase::Pending, ..txn.clone() };
        write(&work, &pending).unwrap();
        assert!(recover(&work).unwrap().is_none());
        assert!(!work.journal().exists());
        let _ = std::fs::remove_dir_all(&parent);
    }

    #[test]
    fn a_start_is_judged_a_failure_only_when_an_earlier_start_ended_without_the_acknowledgement() {
        let gone = |pid: u32| pid != 1;
        assert!(matches!(judge_start(&[], false, false, gone), Start::Fine), "the first start");
        assert!(matches!(judge_start(&[1], false, false, gone), Start::Rollback), "an earlier start that ended without an acknowledgement");
        assert!(matches!(judge_start(&[1], true, false, gone), Start::Fine), "it was acknowledged");
        assert!(matches!(judge_start(&[1], false, true, gone), Start::Fine), "a helper is watching");
        assert!(matches!(judge_start(&[2], false, false, gone), Start::Fine), "the earlier start is still running");
    }
}
