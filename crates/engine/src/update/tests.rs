use std::process::Command;

use ed25519_compact::{KeyPair, Seed};

use super::journal::Phase;
use super::*;

const NEW: &str = "9.9.9";
const OLD: &str = "0.2.1";

struct Fixture {
    directory: PathBuf,
    release: Release,
    install: target::Install,
    work: Work,
    key: PublicKey,
}

fn pair(byte: u8) -> KeyPair {
    KeyPair::from_seed(Seed::from_slice(&[byte; 32]).unwrap())
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn tar() -> PathBuf {
    if cfg!(windows) { PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32").join("tar.exe") } else { PathBuf::from("tar") }
}

fn build(name: &str, package_version: &str) -> Fixture {
    build_with(name, package_version, |_| {})
}

fn build_with(name: &str, package_version: &str, tweak: impl FnOnce(&Path)) -> Fixture {
    let directory = std::env::temp_dir().join(format!("kelvin-update-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    let package = directory.join("package").join("Kelvin");
    target::fake_package(&package, package_version);
    tweak(&package);
    let source = directory.join("release");
    std::fs::create_dir_all(&source).unwrap();
    let asset = unpack::ASSET.unwrap();
    assert!(Command::new(tar()).arg("-cJf").arg(source.join(asset)).arg("-C").arg(directory.join("package")).arg("Kelvin").status().unwrap().success());
    let sums = format!("{}  {asset}\n", trust::hash_of(&source.join(asset)).unwrap());
    std::fs::write(source.join("SHA256SUMS"), &sums).unwrap();
    let keys = pair(5);
    std::fs::write(source.join("SHA256SUMS.sig"), format!("{}\n", hex(&keys.sk.sign(sums.as_bytes(), None)[..]))).unwrap();
    std::fs::write(source.join("release.json"), format!("{{\"tag_name\":\"v{NEW}\",\"html_url\":\"https://github.com/hridaya423/kelvin/releases/tag/v{NEW}\",\"body\":\"- A change\"}}")).unwrap();
    let root = directory.join("installed").join("Kelvin");
    target::fake_package(&root, OLD);
    Fixture { release: local_release(&source).unwrap(), install: target::Install { root }, work: Work(directory.join("cache")), key: keys.pk, directory }
}

impl Fixture {
    fn prepare(&self, key: &PublicKey) -> Result<Ready, Failure> {
        let context = Context { running: OLD, install: &self.install, work: &self.work, key, stop: &AtomicBool::new(false), chunk: fetch::CHUNK, pauses: &[] };
        prepare_in(&self.release, &context)
    }

    fn asset(&self, name: &str) -> PathBuf {
        self.directory.join("release").join(name)
    }

    fn reload(&mut self) {
        self.release = local_release(&self.directory.join("release")).unwrap();
    }

    fn downloaded(&self) -> PathBuf {
        self.work.0.join(NEW)
    }

    fn transaction(&self, phase: Phase) -> Txn {
        let mut txn = Txn::new(NEW, OLD, &self.install.root, None);
        txn.phase = phase;
        txn
    }

    fn lock(&self) -> Guard {
        journal::lock(&self.work).unwrap().expect("the install lock is free")
    }

    fn swapped(&self, guard: &Guard, phase: Phase) -> Txn {
        let txn = self.transaction(phase);
        std::fs::create_dir_all(txn.stage()).unwrap();
        target::fake_package(&txn.staged(), NEW);
        std::fs::rename(&self.install.root, txn.old()).unwrap();
        std::fs::rename(txn.staged(), &self.install.root).unwrap();
        journal::write(guard, &txn).unwrap();
        txn
    }

    fn untouched(&self) {
        assert_eq!(target::installed_version(&self.install.root).unwrap(), OLD);
        let beside: Vec<String> = std::fs::read_dir(self.install.root.parent().unwrap()).unwrap().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(beside, ["Kelvin"], "nothing was left beside the install");
    }
}

#[test]
fn a_signed_release_is_downloaded_and_checked_and_its_signed_archive_is_kept_for_the_installer() {
    let fixture = build("ready", NEW);
    let ready = fixture.prepare(&fixture.key).unwrap();
    assert_eq!(ready, Ready { version: NEW.to_owned(), root: fixture.install.root.clone() });
    for kept in [unpack::ASSET.unwrap(), "SHA256SUMS", "SHA256SUMS.sig", "ready.json"] {
        assert!(fixture.downloaded().join(kept).is_file(), "{kept} is kept");
    }
    fixture.untouched();
    assert_eq!(remembered_in(&fixture.work, &fixture.install.root, OLD), Some(ready));
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_changed_byte_in_the_checksum_list_or_a_signature_of_another_key_is_rejected_before_anything_downloads() {
    let fixture = build("sums", NEW);
    let sums = fixture.asset("SHA256SUMS");
    let mut bytes = std::fs::read(&sums).unwrap();
    bytes[0] = if bytes[0] == b'a' { b'b' } else { b'a' };
    std::fs::write(&sums, bytes).unwrap();
    let Failure::Rejected(reason) = fixture.prepare(&fixture.key).unwrap_err() else { panic!("a tampered list is rejected") };
    assert!(reason.contains("signature"), "{reason}");
    assert!(!fixture.work.0.exists(), "nothing was downloaded");

    let other = build("other-key", NEW);
    let Failure::Rejected(reason) = other.prepare(&pair(6).pk).unwrap_err() else { panic!("another key is rejected") };
    assert!(reason.contains("signature"), "{reason}");
    assert!(!other.downloaded().exists());
    let _ = std::fs::remove_dir_all(&fixture.directory);
    let _ = std::fs::remove_dir_all(&other.directory);
}

#[test]
fn an_archive_with_one_changed_byte_is_deleted_and_never_made_ready() {
    let fixture = build("archive", NEW);
    let asset = fixture.asset(unpack::ASSET.unwrap());
    let mut bytes = std::fs::read(&asset).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    std::fs::write(&asset, bytes).unwrap();
    let Failure::Rejected(reason) = fixture.prepare(&fixture.key).unwrap_err() else { panic!("a changed archive is rejected") };
    assert!(reason.contains("checksum"), "{reason}");
    assert!(!fixture.downloaded().exists(), "the download is deleted");
    fixture.untouched();
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_package_that_says_it_is_another_version_than_the_release_is_rejected_and_its_files_are_deleted() {
    let fixture = build("replay", "0.2.5");
    let Failure::Rejected(reason) = fixture.prepare(&fixture.key).unwrap_err() else { panic!("an old package under a new tag is rejected") };
    assert!(reason.contains("0.2.5") && reason.contains(NEW), "{reason}");
    assert!(!fixture.downloaded().exists());
    fixture.untouched();
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_release_without_a_signature_asset_is_left_to_the_release_page() {
    let mut fixture = build("unsigned", NEW);
    std::fs::remove_file(fixture.asset("SHA256SUMS.sig")).unwrap();
    fixture.reload();
    let Failure::Manual(reason) = fixture.prepare(&fixture.key).unwrap_err() else { panic!("an unsigned release is not installed") };
    assert!(reason.contains("not signed"), "{reason}");
    assert!(!fixture.work.0.exists());
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_release_that_is_not_newer_is_not_prepared() {
    let fixture = build("same", NEW);
    let context = Context { running: NEW, install: &fixture.install, work: &fixture.work, key: &fixture.key, stop: &AtomicBool::new(false), chunk: fetch::CHUNK, pauses: &[] };
    assert!(matches!(prepare_in(&fixture.release, &context), Err(Failure::Interrupted(_))));
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_test_build_is_not_an_install_so_it_never_updates_itself_and_says_why() {
    let release = Release { version: NEW.to_owned(), page: format!("https://github.com/hridaya423/kelvin/releases/tag/v{NEW}"), notes: Vec::new(), assets: Vec::new() };
    let Failure::Manual(reason) = prepare(&release, &AtomicBool::new(false)).unwrap_err() else { panic!("a build folder is not an install") };
    assert!(reason.contains("installed package") || reason.contains("app bundle"), "{reason}");
}

#[test]
fn an_install_folder_that_holds_a_users_file_is_left_to_the_release_page_and_nothing_is_downloaded() {
    let fixture = build("foreign", NEW);
    std::fs::write(fixture.install.root.join("my-notes.txt"), "a user's file").unwrap();
    std::fs::create_dir_all(fixture.install.root.join("__pycache__")).unwrap();
    std::fs::write(fixture.install.root.join("__pycache__").join("a.pyc"), "python's own cache").unwrap();
    let Failure::Manual(reason) = fixture.prepare(&fixture.key).unwrap_err() else { panic!("a folder with someone's files is not replaced") };
    assert!(reason.contains("my-notes.txt") && !reason.contains("pycache"), "{reason}");
    assert!(!fixture.work.0.exists(), "nothing was downloaded");
    assert_eq!(std::fs::read_to_string(fixture.install.root.join("my-notes.txt")).unwrap(), "a user's file");
    std::fs::remove_file(fixture.install.root.join("my-notes.txt")).unwrap();
    fixture.prepare(&fixture.key).expect("Python's own cache is not a user's file");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn two_copies_of_kelvin_do_not_download_the_same_update_at_once() {
    let fixture = build("slot", NEW);
    std::fs::create_dir_all(&fixture.work.0).unwrap();
    let busy = journal::download_slot(&fixture.work).unwrap().expect("the first copy takes the slot");
    let Failure::Interrupted(reason) = fixture.prepare(&fixture.key).unwrap_err() else { panic!("the second copy waits") };
    assert!(reason.contains("downloading"), "{reason}");
    assert!(!fixture.downloaded().join(unpack::ASSET.unwrap()).exists(), "the second copy wrote nothing into the first one's file");
    drop(busy);
    fixture.prepare(&fixture.key).unwrap();
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

fn made_stage(txn: &Txn) {
    std::fs::create_dir_all(txn.stage()).unwrap();
}

#[test]
fn the_installer_unpacks_the_verified_archive_into_the_folder_of_its_own_transaction_and_leaves_the_install_alone() {
    let fixture = build("stage", NEW);
    fixture.prepare(&fixture.key).unwrap();
    let txn = fixture.transaction(Phase::Staging);
    made_stage(&txn);
    fill(&fixture.work, &fixture.key, &txn).unwrap_or_else(|stop| panic!("{}", stop.reason));
    assert_eq!(target::installed_version(&txn.staged()).unwrap(), NEW);
    assert!(txn.staged().starts_with(txn.stage()) && txn.stage().file_name().unwrap().to_string_lossy().contains(&txn.id));
    assert_eq!(target::installed_version(&fixture.install.root).unwrap(), OLD);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn an_archive_swapped_after_the_download_check_is_caught_by_the_installer_before_anything_unpacks() {
    let fixture = build("swapped", NEW);
    fixture.prepare(&fixture.key).unwrap();
    let archive = fixture.downloaded().join(unpack::ASSET.unwrap());
    let mut bytes = std::fs::read(&archive).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    std::fs::write(&archive, bytes).unwrap();
    let txn = fixture.transaction(Phase::Staging);
    made_stage(&txn);
    let stop = fill(&fixture.work, &fixture.key, &txn).unwrap_err();
    assert!(stop.refuse && stop.reason.contains("checksum"), "{}", stop.reason);
    assert_eq!(std::fs::read_dir(txn.stage()).unwrap().count(), 0, "nothing was unpacked");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_sums_file_changed_after_the_download_check_fails_the_installers_own_signature_check() {
    let fixture = build("resigned", NEW);
    fixture.prepare(&fixture.key).unwrap();
    let sums = fixture.downloaded().join("SHA256SUMS");
    std::fs::write(&sums, format!("{}  {}\n", "0".repeat(64), unpack::ASSET.unwrap())).unwrap();
    let txn = fixture.transaction(Phase::Staging);
    made_stage(&txn);
    let stop = fill(&fixture.work, &fixture.key, &txn).unwrap_err();
    assert!(stop.refuse && stop.reason.contains("signature"), "{}", stop.reason);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn an_archive_that_cannot_be_read_is_a_passing_fault_and_does_not_blacklist_the_release() {
    let fixture = build("unreadable", NEW);
    fixture.prepare(&fixture.key).unwrap();
    std::fs::remove_file(fixture.downloaded().join(unpack::ASSET.unwrap())).unwrap();
    let txn = fixture.transaction(Phase::Staging);
    made_stage(&txn);
    let stop = fill(&fixture.work, &fixture.key, &txn).unwrap_err();
    assert!(!stop.refuse, "a read error is not a verdict on the release: {}", stop.reason);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_package_that_fails_the_checks_refuses_the_release_and_a_stage_that_cannot_be_written_to_does_not() {
    let fixture = build_with("bad-package", NEW, |package| std::fs::remove_file(package.join(target::INVENTORY)).unwrap());
    let folder = fixture.downloaded();
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["SHA256SUMS", "SHA256SUMS.sig", unpack::ASSET.unwrap()] {
        std::fs::copy(fixture.asset(name), folder.join(name)).unwrap();
    }
    let txn = fixture.transaction(Phase::Staging);
    made_stage(&txn);
    let stop = fill(&fixture.work, &fixture.key, &txn).unwrap_err();
    assert!(stop.refuse && stop.reason.contains(target::INVENTORY), "a signed package without its file list is a verdict on the release: {}", stop.reason);
    let _ = std::fs::remove_dir_all(&fixture.directory);

    let fixture = build("no-stage", NEW);
    fixture.prepare(&fixture.key).unwrap();
    let txn = fixture.transaction(Phase::Staging);
    let stop = fill(&fixture.work, &fixture.key, &txn).unwrap_err();
    assert!(!stop.refuse, "a stage that is missing is the machine's fault and not the release's: {}", stop.reason);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_package_that_says_it_is_another_version_than_the_one_being_installed_is_refused_by_the_installer_too() {
    let fixture = build("other-version", NEW);
    fixture.prepare(&fixture.key).unwrap();
    std::fs::rename(fixture.downloaded(), fixture.work.0.join("9.9.10")).unwrap();
    let txn = Txn { version: "9.9.10".to_owned(), ..fixture.transaction(Phase::Staging) };
    made_stage(&txn);
    let stop = fill(&fixture.work, &fixture.key, &txn).unwrap_err();
    assert!(stop.refuse && stop.reason.contains("says it is version"), "{}", stop.reason);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_signed_download_that_tar_cannot_list_is_tried_again_later_and_is_not_refused_for_good() {
    let fixture = build("garbage", NEW);
    let asset = fixture.asset(unpack::ASSET.unwrap());
    std::fs::write(&asset, b"not an archive at all").unwrap();
    let sums = format!("{}  {}\n", trust::hash_of(&asset).unwrap(), unpack::ASSET.unwrap());
    std::fs::write(fixture.asset("SHA256SUMS"), &sums).unwrap();
    std::fs::write(fixture.asset("SHA256SUMS.sig"), format!("{}\n", hex(&pair(5).sk.sign(sums.as_bytes(), None)[..]))).unwrap();
    let failure = fixture.prepare(&fixture.key).unwrap_err();
    assert!(matches!(failure, Failure::Interrupted(_)), "{failure:?}");
    assert!(fixture.downloaded().exists(), "the download is kept for the next try");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn the_installer_refuses_an_older_or_equal_version_than_the_one_installed_and_an_install_that_changed() {
    let fixture = build("older", NEW);
    fixture.prepare(&fixture.key).unwrap();
    let txn = Txn { old_version: NEW.to_owned(), ..fixture.transaction(Phase::Staging) };
    made_stage(&txn);
    std::fs::write(fixture.install.root.join("VERSION"), format!("{NEW}\n")).unwrap();
    let stop = fill(&fixture.work, &fixture.key, &txn).unwrap_err();
    assert!(!stop.refuse && stop.reason.contains("not newer"), "{}", stop.reason);

    std::fs::write(fixture.install.root.join("VERSION"), "0.2.4\n").unwrap();
    let stop = fill(&fixture.work, &fixture.key, &txn).unwrap_err();
    assert!(!stop.refuse && stop.reason.contains("no longer"), "{}", stop.reason);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn the_installer_refuses_a_root_that_is_not_a_marked_package() {
    let fixture = build("unmarked", NEW);
    fixture.prepare(&fixture.key).unwrap();
    std::fs::remove_file(fixture.install.root.join(target::MARKER)).unwrap();
    let txn = fixture.transaction(Phase::Staging);
    made_stage(&txn);
    let stop = fill(&fixture.work, &fixture.key, &txn).unwrap_err();
    assert!(stop.reason.contains("installed package"), "{}", stop.reason);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn the_ready_update_is_the_newest_one_for_this_install_and_never_a_refused_or_foreign_one() {
    let fixture = build("remembered", NEW);
    let work = &fixture.work;
    let name = unpack::ASSET.unwrap();
    for (version, root) in [("9.9.9", &fixture.install.root), ("9.9.10", &fixture.install.root), ("9.9.11", &fixture.directory.join("elsewhere").join("Kelvin")), ("9.9.12", &fixture.install.root)] {
        let folder = work.0.join(version);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(name), b"x").unwrap();
        std::fs::write(folder.join("ready.json"), serde_json::to_vec(&Ready { version: version.to_owned(), root: root.clone() }).unwrap()).unwrap();
    }
    swap::refuse(&work.refused(), "9.9.12", "it did not open");
    let ready = remembered_in(work, &fixture.install.root, OLD).unwrap();
    assert_eq!(ready.version, "9.9.10");
    assert_eq!(remembered_in(work, &fixture.install.root, "9.9.10"), None);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn an_install_key_is_the_published_fnv_1a_hash_so_every_version_of_kelvin_finds_the_same_folder() {
    assert_eq!(install_key(Path::new("a")), "af63dc4c8601ec8c");
    assert_ne!(install_key(Path::new("/one/Kelvin")), install_key(Path::new("/two/Kelvin")));
}

#[test]
fn a_helper_runs_only_a_record_that_belongs_to_the_folder_it_was_started_from() {
    let temp = std::env::temp_dir();
    let (one, two) = (temp.join("kelvin-owner-one").join("Kelvin"), temp.join("kelvin-owner-two").join("Kelvin"));
    let txn = Txn::new(NEW, OLD, &one, None);
    assert!(belongs_here(&txn, &work_for(&one).unwrap()));
    assert!(!belongs_here(&txn, &work_for(&two).unwrap()), "a record that names another install is not run by this install's helper");
}

#[test]
fn a_record_that_names_another_install_is_refused_by_every_recovery_entry_before_any_file_changes() {
    let fixture = build("other-root", NEW);
    let other = fixture.directory.join("elsewhere").join("Kelvin");
    target::fake_package(&other, OLD);
    let guard = fixture.lock();
    let mut theirs = Txn::new(NEW, OLD, &other, None);
    theirs.phase = Phase::Swapping;
    std::fs::create_dir_all(theirs.stage()).unwrap();
    target::fake_package(&theirs.staged(), NEW);
    std::fs::rename(&other, theirs.old()).unwrap();
    journal::write(&guard, &theirs).unwrap();

    let error = settle(&guard, &fixture.install.root, OLD).err().expect("a record for another install is refused");
    assert!(error.contains("not to this install") && error.contains("nothing was changed"), "{error}");
    let error = decide(&guard, &fixture.install.root, NEW).err().expect("the launch judge refuses it as well");
    assert!(error.contains("not to this install"), "{error}");
    assert_eq!(judge(guard, &fixture.install.root, OLD, Some(Vec::new())), Launch::Open);
    assert!(!other.exists() && theirs.old().exists() && theirs.staged().exists(), "the other install's folders were not touched, not even to put them back");
    assert!(std::fs::read_to_string(fixture.work.journal()).unwrap().contains(&theirs.id), "and its record is kept");
    fixture.untouched_install_version();
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

impl Fixture {
    fn untouched_install_version(&self) {
        assert_eq!(target::installed_version(&self.install.root).unwrap(), OLD);
    }
}

#[test]
fn a_helper_that_stopped_after_the_exchange_leaves_a_new_version_that_carries_on_and_a_helper_that_stopped_before_it_leaves_the_old_one_whole() {
    let fixture = build("crash", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapping);
    assert!(matches!(settle(&guard, &fixture.install.root, NEW), Ok(Live::Swapped(txn)) if txn.phase == Phase::Swapped), "the new version that finds the swap done records it and keeps the old one as the backup");
    assert_eq!(journal::read(&guard).unwrap().unwrap().phase, Phase::Swapped);
    assert!(txn.old().exists(), "the old version is still where the record says");
    let _ = std::fs::remove_dir_all(&fixture.directory);

    let fixture = build("crash-before", NEW);
    let guard = fixture.lock();
    let mut txn = fixture.transaction(Phase::Swapping);
    std::fs::create_dir_all(txn.stage()).unwrap();
    target::fake_package(&txn.staged(), NEW);
    journal::write(&guard, &txn).unwrap();
    assert!(matches!(settle(&guard, &fixture.install.root, OLD), Ok(Live::Nothing)));
    assert_eq!((journal::read(&guard).unwrap(), txn.stage().exists()), (None, false), "the stage is removed and the record with it");
    fixture.untouched();
    txn.phase = Phase::Pending;
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn an_install_in_a_state_that_kelvin_does_not_recognise_keeps_every_folder_and_the_record() {
    let fixture = build("unknown", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapped);
    std::fs::write(fixture.install.root.join("VERSION"), "broken\n").unwrap();
    let error = settle(&guard, &fixture.install.root, NEW).err().expect("an install whose version cannot be read is not touched");
    assert!(error.contains("kept"), "{error}");
    assert!(txn.old().exists() && txn.stage().exists() && fixture.work.journal().exists());
    let _ = std::fs::remove_dir_all(&fixture.directory);

    let fixture = build("unknown-new", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapping);
    assert!(settle(&guard, &fixture.install.root, OLD).is_err(), "a start that is not the new version does not adopt a swap that it did not make");
    std::fs::remove_dir_all(txn.old()).unwrap();
    assert!(settle(&guard, &fixture.install.root, NEW).is_err(), "with no old version anywhere there is no backup to keep, so nothing is promoted");
    assert_eq!(journal::read(&guard).unwrap().unwrap().phase, Phase::Swapping);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn an_install_that_was_replaced_by_hand_drops_the_stale_record_and_keeps_the_old_version_it_found() {
    let fixture = build("stale", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapped);
    std::fs::write(fixture.install.root.join("VERSION"), "9.9.10\n").unwrap();
    assert!(matches!(settle(&guard, &fixture.install.root, "9.9.10"), Ok(Live::Nothing)));
    assert!(journal::read(&guard).unwrap().is_none(), "a stale record does not block the next update");
    assert!(txn.old().exists(), "the old version is kept for the user to delete");
    let log = std::fs::read_to_string(fixture.work.log()).unwrap();
    assert!(log.contains("no longer the version") && log.contains(&txn.stage().display().to_string()), "{log}");
    let _ = std::fs::remove_dir_all(&fixture.directory);

    let fixture = build("stale-old", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapped);
    std::fs::write(fixture.install.root.join("VERSION"), format!("{OLD}\n")).unwrap();
    assert!(matches!(settle(&guard, &fixture.install.root, OLD), Ok(Live::Nothing)), "an install that went back to the old version by hand does not keep the updater blocked");
    assert!(journal::read(&guard).unwrap().is_none() && txn.old().exists(), "the record is dropped and nothing is deleted");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_start_is_registered_the_first_time_judged_a_failure_when_it_ends_without_the_acknowledgement_and_not_while_a_copy_runs() {
    let fixture = build("launch", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapped);
    let decided = |guard: &Guard| decide(guard, &fixture.install.root, NEW).unwrap();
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
fn a_command_line_run_never_registers_a_start_and_a_window_does() {
    let fixture = build("register", NEW);
    let guard = fixture.lock();
    let txn = fixture.swapped(&guard, Phase::Swapped);
    assert_eq!(judge(guard, &fixture.install.root, NEW, None), Launch::Open);
    assert!(!fixture.work.launch(&txn.id).exists(), "a command that only recovers is not a start of the new version");
    let guard = fixture.lock();
    assert_eq!(judge(guard, &fixture.install.root, NEW, Some(Vec::new())), Launch::Open);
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

    commit_if_confirmed(&guard, &fixture.install.root, "0000000000000000");
    assert!(txn.old().exists() && fixture.work.journal().exists(), "another transaction's start does not commit this one");
    commit_if_confirmed(&guard, &fixture.install.root, &txn.id);
    assert!(!txn.stage().exists() && !fixture.work.journal().exists() && !fixture.work.ack(&txn.id).exists());
    assert_eq!(target::installed_version(&fixture.install.root).unwrap(), NEW);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_second_update_publishes_one_record_and_a_record_that_is_already_live_or_a_users_file_stops_it() {
    let fixture = build("publish", NEW);
    let ready = fixture.prepare(&fixture.key).unwrap();
    let guard = fixture.lock();
    let txn = publish(&guard, &fixture.install.root, OLD, &ready, Some(vec!["a.kicad_pro".to_owned()])).unwrap();
    assert_eq!((txn.phase, txn.old_version.as_str()), (Phase::Pending, OLD));
    assert_eq!(journal::read(&guard).unwrap().unwrap(), txn);
    assert!(journal::lock(&fixture.work).unwrap().is_none(), "while this copy holds the lock no other copy publishes");
    drop(guard);

    let guard = fixture.lock();
    let again = publish(&guard, &fixture.install.root, OLD, &ready, None).unwrap();
    assert_ne!(again.id, txn.id, "a record that no helper took is dropped and replaced, never two at once");
    let same = Ready { version: OLD.to_owned(), root: fixture.install.root.clone() };
    let Failure::Interrupted(reason) = publish(&guard, &fixture.install.root, OLD, &same, None).unwrap_err() else { panic!("a release that is not newer than the install is not published") };
    assert!(reason.contains("not newer"), "{reason}");
    std::fs::write(fixture.install.root.join("my-notes.txt"), "a user's file").unwrap();
    let Failure::Manual(reason) = publish(&guard, &fixture.install.root, OLD, &ready, None).unwrap_err() else { panic!("a user's file stops the install") };
    assert!(reason.contains("my-notes.txt"), "{reason}");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn an_update_installed_while_the_one_before_it_is_still_unconfirmed_keeps_the_new_one_and_drops_the_older_backup() {
    let fixture = build("again", "0.2.1");
    let guard = fixture.lock();
    let previous = fixture.swapped(&guard, Phase::Swapped);
    let ready = Ready { version: "9.9.10".to_owned(), root: fixture.install.root.clone() };
    let txn = publish(&guard, &fixture.install.root, NEW, &ready, None).unwrap();
    assert!(!previous.stage().exists(), "the backup of the update before it is deleted");
    assert_eq!((txn.old_version.as_str(), txn.phase), (NEW, Phase::Pending));
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn tidying_removes_only_what_the_updater_made_and_no_longer_needs_and_only_under_the_lock() {
    let fixture = build("tidy", NEW);
    let work = &fixture.work;
    let version = |name: &str| {
        let folder = work.0.join(name);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    };
    let (old, current, newer, refused, pending) = (version("0.2.0"), version(OLD), version("9.9.8"), version("9.9.7"), version(NEW));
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
    tidy_in(&guard, OLD);
    for gone in [&old, &refused, &helper, &orphan] {
        assert!(!gone.exists(), "{} is removed", gone.display());
    }
    for kept in [&current, &newer, &pending, &active, &launch, &stranger, &work.journal(), &work.lock()] {
        assert!(kept.exists(), "{} stays", kept.display());
    }
    let _ = std::fs::remove_dir_all(&fixture.directory);
}
