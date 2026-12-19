use std::process::Command;

use ed25519_compact::{KeyPair, Seed};

use super::*;
use super::journal::Phase;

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
    let directory = std::env::temp_dir().join(format!("kelvin-update-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    let package = directory.join("package").join("Kelvin");
    target::fake_package(&package, package_version);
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
        let mut txn = Txn::new(NEW, &self.install.root, None, None);
        txn.phase = phase;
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
fn the_installer_unpacks_the_verified_archive_into_its_own_fresh_folder_and_leaves_the_install_alone() {
    let fixture = build("stage", NEW);
    fixture.prepare(&fixture.key).unwrap();
    let txn = fixture.transaction(Phase::Staging);
    stage(&fixture.work, &fixture.key, &txn).unwrap();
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
    let (refused, reason) = stage(&fixture.work, &fixture.key, &txn).unwrap_err();
    assert!(refused && reason.contains("checksum"), "{reason}");
    assert!(!txn.stage().exists(), "nothing was unpacked");
    fixture.untouched();
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_sums_file_changed_after_the_download_check_fails_the_installers_own_signature_check() {
    let fixture = build("resigned", NEW);
    fixture.prepare(&fixture.key).unwrap();
    let sums = fixture.downloaded().join("SHA256SUMS");
    let replaced = format!("{}  {}\n", "0".repeat(64), unpack::ASSET.unwrap());
    std::fs::write(&sums, replaced).unwrap();
    let (refused, reason) = stage(&fixture.work, &fixture.key, &fixture.transaction(Phase::Staging)).unwrap_err();
    assert!(refused && reason.contains("signature"), "{reason}");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn the_installer_refuses_an_older_or_equal_version_than_the_one_installed() {
    let fixture = build("older", NEW);
    fixture.prepare(&fixture.key).unwrap();
    std::fs::write(fixture.install.root.join("VERSION"), format!("{NEW}\n")).unwrap();
    let (refused, reason) = stage(&fixture.work, &fixture.key, &fixture.transaction(Phase::Staging)).unwrap_err();
    assert!(!refused && reason.contains("not newer"), "{reason}");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn the_installer_refuses_a_root_that_is_not_a_marked_package() {
    let fixture = build("unmarked", NEW);
    fixture.prepare(&fixture.key).unwrap();
    std::fs::remove_file(fixture.install.root.join(target::MARKER)).unwrap();
    let (_, reason) = stage(&fixture.work, &fixture.key, &fixture.transaction(Phase::Staging)).unwrap_err();
    assert!(reason.contains("installed package"), "{reason}");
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
fn a_new_version_that_died_before_it_opened_is_rolled_back_at_the_next_start_and_one_that_opened_is_not() {
    let fixture = build("launch", NEW);
    let (root, work) = (&fixture.install.root, &fixture.work);
    let txn = fixture.transaction(Phase::Swapped);
    journal::write(work, &txn).unwrap();
    assert!(begin_launch_in(work, root, NEW, |_| false).is_none(), "the first start is never judged");
    assert!(begin_launch_in(work, root, NEW, |pid| pid == std::process::id()).is_none(), "an earlier start that still runs is fine");
    assert!(begin_launch_in(work, root, NEW, |_| false).is_some(), "an earlier start that died before it opened is rolled back");
    std::fs::write(work.ack(&txn), b"").unwrap();
    assert!(begin_launch_in(work, root, NEW, |_| false).is_none(), "an acknowledged start stays");
    assert!(begin_launch_in(work, root, OLD, |_| false).is_none(), "the old version is never judged");
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_crash_after_the_swap_rolls_forward_in_the_new_version_and_back_in_the_old_one() {
    let fixture = build("crash", NEW);
    let (root, work) = (&fixture.install.root, &fixture.work);
    journal::write(work, &fixture.transaction(Phase::Swapping)).unwrap();
    std::fs::write(root.join("VERSION"), format!("{NEW}\n")).unwrap();
    assert!(begin_launch_in(work, root, NEW, |_| false).is_none());
    assert_eq!(journal::read(work).unwrap().unwrap().phase, Phase::Swapped);

    journal::write(work, &fixture.transaction(Phase::Swapping)).unwrap();
    std::fs::write(root.join("VERSION"), format!("{OLD}\n")).unwrap();
    assert!(begin_launch_in(work, root, OLD, |_| false).is_none());
    assert_eq!(journal::read(work).unwrap(), None, "the interrupted swap was undone");
    assert_eq!(target::installed_version(root).unwrap(), OLD);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn tidying_removes_only_what_the_updater_made_and_no_longer_needs() {
    let fixture = build("tidy", NEW);
    let work = &fixture.work;
    let version = |name: &str| {
        let folder = work.0.join(name);
        std::fs::create_dir_all(&folder).unwrap();
        folder
    };
    let (old, current, newer, refused, pending) = (version("0.2.0"), version(OLD), version("9.9.8"), version("9.9.7"), version(NEW));
    swap::refuse(&work.refused(), "9.9.7", "it did not open");
    let txn = Txn { version: OLD.to_owned(), ..fixture.transaction(Phase::Swapped) };
    journal::write(work, &txn).unwrap();
    let (dead, mine) = (version("helper-4294967294"), version(&format!("helper-{}", std::process::id())));
    let (orphan, active) = (work.0.join("ack-0000000000000000"), work.ack(&txn));
    std::fs::write(&orphan, b"").unwrap();
    std::fs::write(&active, b"").unwrap();
    let stranger = work.0.join("notes.txt");
    std::fs::write(&stranger, b"keep").unwrap();
    tidy_in(work, OLD);
    for gone in [&old, &refused, &dead, &orphan] {
        assert!(!gone.exists(), "{} is removed", gone.display());
    }
    for kept in [&current, &newer, &pending, &mine, &active, &stranger, &work.journal()] {
        assert!(kept.exists(), "{} stays", kept.display());
    }
    let _ = std::fs::remove_dir_all(&fixture.directory);
}
