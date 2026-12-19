use std::process::Command;

use ed25519_compact::{KeyPair, Seed};

use super::super::journal::Phase;
use super::super::target::{fake_unit, installed_version};
use super::*;

const NEW: &str = "9.9.9";
const OLD: &str = "0.2.1";

struct Fixture {
    directory: PathBuf,
    root: PathBuf,
    work: Work,
    key: PublicKey,
}

fn pair() -> KeyPair {
    KeyPair::from_seed(Seed::from_slice(&[5; 32]).unwrap())
}

fn tar() -> PathBuf {
    if cfg!(windows) { PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32").join("tar.exe") } else { PathBuf::from("tar") }
}

fn like_ditto(archive: &Path, container: &Path, name: &std::ffi::OsStr, _version: &str, _scratch: &Path) -> Result<PathBuf, unpack::Fault> {
    let fault = |error: String| unpack::Fault::Io(error);
    let status = Command::new(tar()).arg("-xf").arg(archive).arg("-C").arg(container).status().map_err(|error| fault(error.to_string()))?;
    if !status.success() {
        return Err(fault("the archive could not be read".to_owned()));
    }
    let staged = container.join(name);
    std::fs::rename(container.join("Kelvin"), &staged).map_err(|error| fault(error.to_string()))?;
    Ok(staged)
}

fn build(name: &str, package_version: &str) -> Fixture {
    let directory = std::env::temp_dir().join(format!("kelvin-bundle-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    fake_unit(&directory.join("package").join("Kelvin"), package_version);
    let work = Work(directory.join("cache"));
    let folder = work.0.join(NEW);
    std::fs::create_dir_all(&folder).unwrap();
    let asset = unpack::ASSET.unwrap();
    assert!(Command::new(tar()).arg("-cJf").arg(folder.join(asset)).arg("-C").arg(directory.join("package")).arg("Kelvin").status().unwrap().success());
    let sums = format!("{}  {asset}\n", trust::hash_of(&folder.join(asset)).unwrap());
    std::fs::write(folder.join("SHA256SUMS"), &sums).unwrap();
    let signature: String = pair().sk.sign(sums.as_bytes(), None).iter().map(|byte| format!("{byte:02x}")).collect();
    std::fs::write(folder.join("SHA256SUMS.sig"), format!("{signature}\n")).unwrap();
    let root = directory.join("installed").join("Kelvin");
    fake_unit(&root, OLD);
    Fixture { root, work, key: pair().pk, directory }
}

impl Fixture {
    fn transaction(&self, phase: Phase) -> Txn {
        let mut txn = Txn::new(NEW, OLD, &self.root, None);
        txn.phase = phase;
        txn
    }

    fn lock(&self) -> Guard {
        journal::lock(&self.work).unwrap().expect("the install lock is free")
    }

    fn swapped(&self, guard: &Guard, phase: Phase) -> Txn {
        let txn = self.transaction(phase);
        std::fs::create_dir_all(txn.stage()).unwrap();
        fake_unit(&txn.staged(), NEW);
        std::fs::rename(&self.root, txn.old()).unwrap();
        std::fs::rename(txn.staged(), &self.root).unwrap();
        journal::write(guard, &txn).unwrap();
        txn
    }

    fn fill(&self, txn: &Txn) -> Result<(), Stop> {
        std::fs::create_dir_all(txn.stage()).unwrap();
        fill(&self.work, &self.key, txn, like_ditto)
    }
}

#[test]
fn the_installer_copies_the_verified_archive_into_the_folder_of_its_own_transaction_and_unpacks_that_copy() {
    let fixture = build("fill", NEW);
    let txn = fixture.transaction(Phase::Staging);
    fixture.fill(&txn).unwrap_or_else(|stop| panic!("{}", stop.reason));
    assert_eq!(installed_version(&txn.staged()).unwrap(), NEW);
    assert!(txn.stage().join("archive").is_file(), "the archive that was unpacked is the private copy that was hashed");
    assert_eq!(installed_version(&fixture.root).unwrap(), OLD);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn an_archive_changed_after_the_download_check_a_changed_sums_file_or_an_unreadable_archive_never_unpacks() {
    let fixture = build("fill-changed", NEW);
    let archive = fixture.work.0.join(NEW).join(unpack::ASSET.unwrap());
    let mut bytes = std::fs::read(&archive).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    std::fs::write(&archive, bytes).unwrap();
    let txn = fixture.transaction(Phase::Staging);
    let stop = fixture.fill(&txn).unwrap_err();
    assert!(stop.refuse && stop.reason.contains("checksum"), "{}", stop.reason);
    assert_eq!(std::fs::read_dir(txn.stage()).unwrap().count(), 1, "only the private copy was made, and nothing was unpacked from it");
    let _ = std::fs::remove_dir_all(&fixture.directory);

    let fixture = build("fill-sums", NEW);
    std::fs::write(fixture.work.0.join(NEW).join("SHA256SUMS"), format!("{}  {}\n", "0".repeat(64), unpack::ASSET.unwrap())).unwrap();
    let stop = fixture.fill(&fixture.transaction(Phase::Staging)).unwrap_err();
    assert!(stop.refuse && stop.reason.contains("signature"), "{}", stop.reason);
    let _ = std::fs::remove_dir_all(&fixture.directory);

    let fixture = build("fill-missing", NEW);
    std::fs::remove_file(fixture.work.0.join(NEW).join(unpack::ASSET.unwrap())).unwrap();
    let stop = fixture.fill(&fixture.transaction(Phase::Staging)).unwrap_err();
    assert!(!stop.refuse, "a read error is not a verdict on the release: {}", stop.reason);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_package_of_another_version_or_a_changed_install_stops_the_installer_and_only_the_package_is_a_verdict() {
    let fixture = build("fill-version", "0.2.5");
    let stop = fixture.fill(&fixture.transaction(Phase::Staging)).unwrap_err();
    assert!(stop.refuse && stop.reason.contains("says it is version"), "{}", stop.reason);
    let _ = std::fs::remove_dir_all(&fixture.directory);

    let fixture = build("fill-older", NEW);
    std::fs::write(fixture.root.join("VERSION"), format!("{NEW}\n")).unwrap();
    let txn = Txn { old_version: NEW.to_owned(), ..fixture.transaction(Phase::Staging) };
    let stop = fixture.fill(&txn).unwrap_err();
    assert!(!stop.refuse && stop.reason.contains("not newer"), "{}", stop.reason);
    std::fs::write(fixture.root.join("VERSION"), "0.2.4\n").unwrap();
    let stop = fixture.fill(&txn).unwrap_err();
    assert!(!stop.refuse && stop.reason.contains("no longer"), "{}", stop.reason);
    std::fs::remove_file(fixture.root.join(super::super::target::MARKER)).unwrap();
    let stop = fixture.fill(&txn).unwrap_err();
    assert!(stop.reason.contains("installed package"), "{}", stop.reason);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_helper_runs_only_the_record_it_was_started_for_and_only_in_the_folder_of_its_own_install() {
    let fixture = build("claimed", NEW);
    let guard = fixture.lock();
    assert_eq!(claimed(&guard, "0000000000000000").unwrap_err(), "there is no update waiting");
    let txn = fixture.transaction(Phase::Pending);
    journal::write(&guard, &txn).unwrap();
    assert!(claimed(&guard, "0000000000000000").unwrap_err().contains("no longer the one waiting"), "a record that another copy replaced is not run by this helper");
    assert!(claimed(&guard, &txn.id).unwrap_err().contains("another install"), "the work folder of this fixture is not the state folder of that root");
    let (one, two) = (fixture.directory.join("a").join("Kelvin"), fixture.directory.join("b").join("Kelvin"));
    let owned = |root: &Path| Txn::new(NEW, OLD, root, None);
    assert!(belongs_here(&owned(&one), &Work(target::bundle_state(&one).unwrap())));
    assert!(!belongs_here(&owned(&one), &Work(target::bundle_state(&two).unwrap())), "a record that names another install is not run by this install's helper");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_helper_that_stopped_after_the_exchange_leaves_a_new_version_that_carries_on_and_a_helper_that_stopped_before_it_leaves_the_old_one_whole() {
    let fixture = build("crash", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapping);
    assert!(matches!(settle(&guard, &fixture.root, NEW), Ok(Live::Swapped(txn)) if txn.phase == Phase::Swapped), "the new version that finds the swap done records it and keeps the old one as the backup");
    assert_eq!(journal::read(&guard).unwrap().unwrap().phase, Phase::Swapped);
    assert!(txn.old().exists(), "the old version is still where the record says");
    let _ = std::fs::remove_dir_all(&fixture.directory);

    let fixture = build("crash-before", NEW);
    let guard = fixture.lock();
    let txn = fixture.transaction(Phase::Swapping);
    std::fs::create_dir_all(txn.stage()).unwrap();
    fake_unit(&txn.staged(), NEW);
    journal::write(&guard, &txn).unwrap();
    assert!(matches!(settle(&guard, &fixture.root, OLD), Ok(Live::Nothing)));
    assert_eq!((journal::read(&guard).unwrap(), txn.stage().exists()), (None, false), "the stage is removed and the record with it");
    assert_eq!(installed_version(&fixture.root).unwrap(), OLD);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn an_install_in_a_state_that_kelvin_does_not_recognise_or_that_was_replaced_by_hand_keeps_every_folder() {
    let fixture = build("unknown", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapped);
    std::fs::write(fixture.root.join("VERSION"), "broken\n").unwrap();
    let error = settle(&guard, &fixture.root, NEW).err().expect("an install whose version cannot be read is not touched");
    assert!(error.contains("kept"), "{error}");
    assert!(txn.old().exists() && txn.stage().exists() && fixture.work.journal().exists());
    std::fs::write(fixture.root.join("VERSION"), "9.9.10\n").unwrap();
    assert!(matches!(settle(&guard, &fixture.root, "9.9.10"), Ok(Live::Nothing)));
    assert!(journal::read(&guard).unwrap().is_none() && txn.old().exists(), "a stale record does not block the next update and what it kept stays");
    assert!(std::fs::read_to_string(fixture.work.log()).unwrap().contains(&txn.stage().display().to_string()));
    let _ = std::fs::remove_dir_all(&fixture.directory);

    let fixture = build("unknown-new", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapping);
    assert!(settle(&guard, &fixture.root, OLD).is_err(), "a start that is not the new version does not adopt a swap that it did not make");
    std::fs::remove_dir_all(txn.old()).unwrap();
    assert!(settle(&guard, &fixture.root, NEW).is_err(), "with no old version anywhere there is no backup to keep, so nothing is promoted");
    assert_eq!(journal::read(&guard).unwrap().unwrap().phase, Phase::Swapping);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_record_that_names_another_install_is_refused_by_every_recovery_entry_before_any_file_changes() {
    let fixture = build("other-root", NEW);
    let other = fixture.directory.join("elsewhere").join("Kelvin");
    fake_unit(&other, OLD);
    let guard = fixture.lock();
    let mut theirs = Txn::new(NEW, OLD, &other, None);
    theirs.phase = Phase::Swapping;
    std::fs::create_dir_all(theirs.stage()).unwrap();
    fake_unit(&theirs.staged(), NEW);
    std::fs::rename(&other, theirs.old()).unwrap();
    journal::write(&guard, &theirs).unwrap();
    let error = settle(&guard, &fixture.root, OLD).err().expect("a record for another install is refused");
    assert!(error.contains("not to this install") && error.contains("nothing was changed"), "{error}");
    assert!(decide(&guard, &fixture.root, NEW).is_err());
    assert_eq!(judge(guard, &fixture.root, OLD, Some(Vec::new())), Launch::Open);
    assert!(!other.exists() && theirs.old().exists() && theirs.staged().exists(), "the other install's folders were not touched");
    assert!(std::fs::read_to_string(fixture.work.journal()).unwrap().contains(&theirs.id), "and its record is kept");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_start_is_registered_the_first_time_judged_a_failure_when_it_ends_without_the_acknowledgement_and_not_while_a_copy_runs() {
    let fixture = build("launch", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapped);
    let decided = |guard: &Guard| decide(guard, &fixture.root, NEW).unwrap();
    assert!(matches!(decided(&guard), Decision::Register(_)), "the first start is never judged");
    std::fs::write(fixture.work.launch(&txn.id), b"").unwrap();
    let running = journal::join(&fixture.work, Duration::from_millis(100)).unwrap();
    assert!(matches!(decided(&guard), Decision::Nothing), "an earlier start that still runs is fine");
    drop(running);
    assert!(matches!(decided(&guard), Decision::Rollback(_)), "an earlier start that ended without opening is rolled back");
    std::fs::write(fixture.work.ack(&txn.id), b"").unwrap();
    assert!(matches!(decided(&guard), Decision::Commit(_)), "a start that opened is committed");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_new_version_that_cannot_be_rolled_back_because_its_backup_is_gone_lets_kelvin_open_instead_of_leaving_at_every_start() {
    let fixture = build("nobackup", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::RollingBack);
    std::fs::remove_dir_all(txn.old()).unwrap();
    assert!(decide(&guard, &fixture.root, NEW).is_err(), "a rollback with no old version to go back to is not started");
    assert_eq!(judge(guard, &fixture.root, NEW, Some(Vec::new())), Launch::Open, "Kelvin opens and does not exit to start a helper that fails again");
    assert_eq!(installed_version(&fixture.root).unwrap(), NEW);
    assert!(fixture.work.journal().exists(), "the record stays");
    let guard = fixture.lock();
    let txn = Txn { phase: Phase::Swapped, ..txn };
    journal::write(&guard, &txn).unwrap();
    std::fs::write(fixture.work.launch(&txn.id), b"").unwrap();
    assert!(matches!(decide(&guard, &fixture.root, NEW).unwrap(), Decision::Nothing), "a start that failed but has no backup is not rolled back");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_command_line_run_never_registers_a_start_and_a_window_does() {
    let fixture = build("register", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapped);
    assert_eq!(judge(guard, &fixture.root, NEW, None), Launch::Open);
    assert!(!fixture.work.launch(&txn.id).exists(), "a command that only recovers is not a start of the new version");
    let guard = fixture.lock();
    assert_eq!(judge(guard, &fixture.root, NEW, Some(Vec::new())), Launch::Open);
    assert!(fixture.work.launch(&txn.id).exists(), "the first start of the new version is registered");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn only_a_registered_launch_is_acknowledged_and_only_its_own_transaction_is_committed() {
    let fixture = build("ack", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapped);
    assert_eq!(acknowledge(&fixture.work, None), Ok(false), "a headless, script, calculator or drawing sheet start registered nothing");
    assert!(!fixture.work.ack(&txn.id).exists());
    assert_eq!(acknowledge(&fixture.work, Some(&txn.id)), Ok(true));
    assert!(fixture.work.ack(&txn.id).exists());
    commit_if_confirmed(&guard, &fixture.root, "0000000000000000");
    assert!(txn.old().exists() && fixture.work.journal().exists(), "another transaction's start does not commit this one");
    commit_if_confirmed(&guard, &fixture.root, &txn.id);
    assert!(!fixture.work.journal().exists() && !fixture.work.ack(&txn.id).exists());
    assert_eq!(installed_version(&fixture.root).unwrap(), NEW);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_record_that_a_helper_is_about_to_take_is_not_cleared_by_another_copy_and_an_abandoned_one_is_dropped() {
    let fixture = build("young", NEW);
    let guard = fixture.lock();
    let txn = fixture.transaction(Phase::Pending);
    journal::write(&guard, &txn).unwrap();
    let error = settle(&guard, &fixture.root, OLD).err().expect("a young request is left to its helper");
    assert!(error.contains("starting"), "{error}");
    assert_eq!(journal::read(&guard).unwrap().unwrap().id, txn.id, "and its record is still there");
    let old = std::time::SystemTime::now() - Duration::from_secs(3600);
    std::fs::File::options().write(true).open(fixture.work.journal()).unwrap().set_modified(old).unwrap();
    assert!(matches!(settle(&guard, &fixture.root, OLD), Ok(Live::Nothing)));
    assert!(journal::read(&guard).unwrap().is_none(), "a request that no helper took for an hour is dropped");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_new_update_waits_for_the_one_before_it_to_open_and_a_confirmed_one_is_committed_first() {
    let fixture = build("again", "0.2.1");
    let guard = fixture.lock();
    let previous = fixture.swapped(&guard, Phase::Swapped);
    let ready = Ready { version: "9.9.10".to_owned(), root: fixture.root.clone() };
    let Failure::Interrupted(reason) = publish(&guard, &fixture.root, NEW, &ready, None).unwrap_err() else { panic!("an unconfirmed update keeps its backup") };
    assert!(reason.contains("not been confirmed"), "{reason}");
    assert!(previous.stage().exists() && previous.old().exists(), "the backup of the update before it is kept until that update opened once");
    std::fs::write(fixture.work.ack(&previous.id), b"").unwrap();
    let txn = publish(&guard, &fixture.root, NEW, &ready, Some(vec!["a.kicad_pro".to_owned()])).unwrap();
    assert!(!previous.stage().exists(), "after its acknowledgement the backup is deleted");
    assert_eq!((txn.old_version.as_str(), txn.phase), (NEW, Phase::Pending));
    assert_eq!(journal::read(&guard).unwrap().unwrap(), txn);
    assert!(journal::lock(&fixture.work).unwrap().is_none(), "while this copy holds the lock no other copy publishes");
    let same = Ready { version: NEW.to_owned(), root: fixture.root.clone() };
    std::fs::remove_file(fixture.work.journal()).unwrap();
    let Failure::Interrupted(reason) = publish(&guard, &fixture.root, NEW, &same, None).unwrap_err() else { panic!("a release that is not newer than the install is not published") };
    assert!(reason.contains("not newer"), "{reason}");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn tidying_removes_only_what_the_updater_made_and_no_longer_needs_and_nothing_when_the_record_cannot_be_read() {
    let fixture = build("tidy", NEW);
    let work = &fixture.work;
    let version = |name: &str| {
        let folder = work.0.join(name);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    };
    let (old, current, newer, refused) = (version("0.2.0"), version(OLD), version("9.9.8"), version("9.9.7"));
    swap::refuse(&work.refused(), "9.9.7", "it did not open");
    let guard = fixture.lock();
    let txn = Txn { version: OLD.to_owned(), ..fixture.transaction(Phase::Swapped) };
    journal::write(&guard, &txn).unwrap();
    let helper = version("helper-4242");
    let (orphan, active, launch) = (work.0.join("ack-0000000000000000"), work.ack(&txn.id), work.launch(&txn.id));
    for file in [&orphan, &active, &launch] {
        std::fs::write(file, b"").unwrap();
    }
    let stranger = work.0.join("notes.txt");
    std::fs::write(&stranger, b"keep").unwrap();
    drop(guard);
    std::fs::write(work.journal(), b"damaged record").unwrap();
    tidy(work, OLD);
    for kept in [&old, &refused, &helper, &orphan] {
        assert!(kept.exists(), "{} stays while the record cannot be read", kept.display());
    }
    assert!(work.0.join("transaction.damaged").exists(), "the damaged record was set aside and not read as nothing");
    let guard = fixture.lock();
    journal::write(&guard, &txn).unwrap();
    drop(guard);
    tidy(work, OLD);
    for gone in [&old, &refused, &helper, &orphan] {
        assert!(!gone.exists(), "{} is removed", gone.display());
    }
    for kept in [&current, &newer, &active, &launch, &stranger, &work.journal(), &work.lock()] {
        assert!(kept.exists(), "{} stays", kept.display());
    }
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn the_state_of_a_bundle_install_is_in_the_home_folder_and_does_not_follow_a_cache_variable() {
    let (one, two) = (Path::new("/Applications/Kelvin.app"), Path::new("/Users/me/Kelvin.app"));
    let (a, b) = (target::bundle_state(one).unwrap(), target::bundle_state(two).unwrap());
    assert_ne!(a, b);
    assert!(a.ends_with(Path::new("Library/Caches/kelvin/updates").join(target::install_key(one))));
    assert_eq!(target::install_key(Path::new("a")), "af63dc4c8601ec8c", "the key is the published FNV-1a hash, so every version of Kelvin finds the same folder");
}
