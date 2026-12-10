use std::path::{Path, PathBuf};

fn ngspice_usable(path: &Path) -> bool {
    path.is_file()
        && !path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("exe"))
}

fn set_ngspice(candidates: &[&str]) {
    if let Some(current) = std::env::var_os("KELVIN_NGSPICE") {
        let path = PathBuf::from(&current);
        if ngspice_usable(&path) {
            println!("scenes: env KELVIN_NGSPICE={}", path.display());
            return;
        }
    }
    for candidate in candidates {
        if ngspice_usable(Path::new(candidate)) {
            unsafe { std::env::set_var("KELVIN_NGSPICE", candidate) };
            println!("scenes: env KELVIN_NGSPICE={candidate}");
            return;
        }
    }
    println!("scenes: env KELVIN_NGSPICE not set (nothing found)");
}

fn set_from_candidates(key: &str, candidates: &[&str]) {
    if let Some(current) = std::env::var_os(key) {
        let path = PathBuf::from(&current);
        if path.is_file() || path.is_dir() {
            println!("scenes: env {key}={}", path.display());
            return;
        }
    }
    for candidate in candidates {
        let path = Path::new(candidate);
        if path.is_file() || path.is_dir() {
            unsafe { std::env::set_var(key, candidate) };
            println!("scenes: env {key}={candidate}");
            return;
        }
    }
    println!("scenes: env {key} not set (nothing found)");
}

pub(super) fn apply_machine_env() {
    if cfg!(target_os = "macos") {
        set_ngspice(&[
            "/opt/homebrew/lib/libngspice.dylib",
            "/Applications/KiCad/KiCad.app/Contents/PlugIns/sim/libngspice.dylib",
        ]);
        set_from_candidates(
            "KICAD_CLI",
            &["/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli"],
        );
        set_from_candidates(
            "KICAD10_3DMODEL_DIR",
            &["/Applications/KiCad/KiCad.app/Contents/SharedSupport/3dmodels"],
        );
        set_from_candidates(
            "KICAD10_SYMBOL_DIR",
            &["/Applications/KiCad/KiCad.app/Contents/SharedSupport/symbols"],
        );
        set_from_candidates(
            "KICAD10_FOOTPRINT_DIR",
            &["/Applications/KiCad/KiCad.app/Contents/SharedSupport/footprints"],
        );
    } else if cfg!(windows) {
        set_ngspice(&["D:/KiCad/bin/ngspice.dll"]);
        set_from_candidates("KICAD_CLI", &["D:/KiCad/bin/kicad-cli.exe"]);
        set_from_candidates(
            "KICAD10_3DMODEL_DIR",
            &["D:/KiCad/share/kicad/3dmodels"],
        );
        set_from_candidates(
            "KICAD10_SYMBOL_DIR",
            &["D:/KiCad/share/kicad/symbols"],
        );
        set_from_candidates(
            "KICAD10_FOOTPRINT_DIR",
            &["D:/KiCad/share/kicad/footprints"],
        );
    } else {
        for key in [
            "KELVIN_NGSPICE",
            "KICAD_CLI",
            "KICAD10_3DMODEL_DIR",
            "KICAD10_SYMBOL_DIR",
            "KICAD10_FOOTPRINT_DIR",
        ] {
            match std::env::var_os(key) {
                Some(value) => println!("scenes: env {key}={}", PathBuf::from(value).display()),
                None => println!("scenes: env {key} not set (nothing found)"),
            }
        }
    }
}

pub(super) fn needs_met(need: &str) -> bool {
    match need {
        "ngspice" => std::env::var_os("KELVIN_NGSPICE")
            .is_some_and(|path| ngspice_usable(Path::new(&path))),
        "models" => [
            "KICAD10_3DMODEL_DIR",
            "KICAD3DMOD",
            "KISYS3DMOD",
        ]
        .iter()
        .any(|key| std::env::var_os(key).is_some_and(|path| Path::new(&path).is_dir())),
        _ => false,
    }
}

pub(super) fn apply_seed(_copy: &Path, seed: &str) -> Result<(), String> {
    Err(format!(
        "seed {seed} is named in the contract but is not wired into the runner"
    ))
}
