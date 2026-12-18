use std::process::Command;

use ed25519_compact::{KeyPair, Seed};

use super::*;

const NEW: &str = "9.9.9";
const OLD: &str = "0.2.1";

struct Fixture {
    directory: PathBuf,
    release: Release,
    install: target::Install,
    work: PathBuf,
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

fn fixture(name: &str, package_version: &str) -> Fixture {
    let directory = std::env::temp_dir().join(format!("kelvin-update-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    let package = directory.join("package").join("Kelvin");
    std::fs::create_dir_all(package.join("bin")).unwrap();
    for program in ["kelvin-app", "kelvin"] {
        std::fs::write(package.join("bin").join(program), program).unwrap();
    }
    std::fs::write(package.join("VERSION"), format!("{package_version}\n")).unwrap();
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
    std::fs::create_dir_all(root.join("bin")).unwrap();
    for program in ["kelvin-app", "kelvin"] {
        std::fs::write(root.join("bin").join(program), "old").unwrap();
    }
    Fixture { release: local_release(&source).unwrap(), install: target::Install { root }, work: directory.join("cache"), key: keys.pk, directory }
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
}

#[test]
fn a_signed_release_is_downloaded_checked_unpacked_and_readied_beside_the_install() {
    let fixture = fixture("ready", NEW);
    let ready = fixture.prepare(&fixture.key).unwrap();
    assert_eq!(ready.version, NEW);
    assert_eq!(ready.root, fixture.install.root);
    assert_eq!(ready.staged, fixture.directory.join("installed").join(".Kelvin-update").join("Kelvin"));
    assert_eq!(ready.previous, fixture.directory.join("installed").join(".Kelvin.previous"));
    assert_eq!(std::fs::read_to_string(ready.staged.join("bin").join("kelvin")).unwrap(), "kelvin");
    assert!(!fixture.work.join(NEW).exists(), "the downloaded archive is deleted once it is unpacked");
    let remembered: Ready = serde_json::from_slice(&std::fs::read(fixture.work.join("ready.json")).unwrap()).unwrap();
    assert_eq!(remembered, ready);
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_changed_byte_in_the_checksum_list_or_a_signature_of_another_key_is_rejected_before_anything_downloads() {
    let fixture = fixture("sums", NEW);
    let sums = fixture.asset("SHA256SUMS");
    let mut bytes = std::fs::read(&sums).unwrap();
    bytes[0] = if bytes[0] == b'a' { b'b' } else { b'a' };
    std::fs::write(&sums, bytes).unwrap();
    let Failure::Rejected(reason) = fixture.prepare(&fixture.key).unwrap_err() else { panic!("a tampered list is rejected") };
    assert!(reason.contains("signature"), "{reason}");
    assert!(!fixture.work.exists(), "nothing was downloaded");

    let other = fixture("other-key", NEW);
    let Failure::Rejected(reason) = other.prepare(&pair(6).pk).unwrap_err() else { panic!("another key is rejected") };
    assert!(reason.contains("signature"), "{reason}");
    assert!(!other.install.root.with_file_name(".Kelvin-update").exists());
    let _ = std::fs::remove_dir_all(&fixture.directory);
    let _ = std::fs::remove_dir_all(&other.directory);
}

#[test]
fn an_archive_with_one_changed_byte_is_deleted_and_never_unpacked() {
    let fixture = fixture("archive", NEW);
    let asset = fixture.asset(unpack::ASSET.unwrap());
    let mut bytes = std::fs::read(&asset).unwrap();
    let middle = bytes.len() / 2;
    bytes[middle] ^= 1;
    std::fs::write(&asset, bytes).unwrap();
    let Failure::Rejected(reason) = fixture.prepare(&fixture.key).unwrap_err() else { panic!("a changed archive is rejected") };
    assert!(reason.contains("checksum"), "{reason}");
    assert!(!fixture.work.join(NEW).exists(), "the download is deleted");
    assert!(!fixture.directory.join("installed").join(".Kelvin-update").exists(), "nothing was unpacked");
    assert!(!fixture.work.join("ready.json").exists());
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_package_that_says_it_is_another_version_than_the_release_is_rejected_and_its_files_are_deleted() {
    let fixture = fixture("replay", "0.2.5");
    let Failure::Rejected(reason) = fixture.prepare(&fixture.key).unwrap_err() else { panic!("an old package under a new tag is rejected") };
    assert!(reason.contains("0.2.5") && reason.contains(NEW), "{reason}");
    assert!(!fixture.directory.join("installed").join(".Kelvin-update").exists());
    assert!(!fixture.work.join(NEW).exists());
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_release_without_a_signature_asset_is_left_to_the_release_page() {
    let mut fixture = fixture("unsigned", NEW);
    std::fs::remove_file(fixture.asset("SHA256SUMS.sig")).unwrap();
    fixture.reload();
    let Failure::Manual(reason) = fixture.prepare(&fixture.key).unwrap_err() else { panic!("an unsigned release is not installed") };
    assert!(reason.contains("not signed"), "{reason}");
    assert!(!fixture.work.exists());
    let _ = std::fs::remove_dir_all(&fixture.directory);
}

#[test]
fn a_release_that_is_not_newer_is_not_prepared() {
    let fixture = fixture("same", NEW);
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
