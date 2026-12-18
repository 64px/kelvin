use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

const FILES: [(&str, &[u8]); 3] = [
    ("lamp.kicad_pro", include_bytes!("../../../assets/tour/lamp/lamp.kicad_pro")),
    ("lamp.kicad_sch", include_bytes!("../../../assets/tour/lamp/lamp.kicad_sch")),
    ("lamp.kicad_pcb", include_bytes!("../../../assets/tour/lamp/lamp.kicad_pcb")),
];

static RUNS: AtomicU64 = AtomicU64::new(0);

pub struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    pub fn project(&self) -> PathBuf {
        self.dir.join("lamp.kicad_pro")
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.dir) {
            eprintln!("kelvin: tour scratch {} was not removed: {error}", self.dir.display());
        }
    }
}

#[cfg(unix)]
fn create_private(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    std::fs::DirBuilder::new().mode(0o700).create(dir)
}

#[cfg(not(unix))]
fn create_private(dir: &Path) -> io::Result<()> {
    std::fs::create_dir(dir)
}

pub fn extract() -> io::Result<Scratch> {
    let run = RUNS.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_nanos());
    let dir = std::env::temp_dir().join(format!("kelvin-tour-{}-{run}-{nanos:x}", std::process::id()));
    create_private(&dir)?;
    let scratch = Scratch { dir };
    for (name, bytes) in FILES {
        std::fs::write(scratch.dir.join(name), bytes)?;
    }
    Ok(scratch)
}
