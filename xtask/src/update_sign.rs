use std::path::PathBuf;
use std::process::ExitCode;

pub fn run(file: &str) -> ExitCode {
    let Some(seed) = std::env::var("KELVIN_UPDATE_SIGNING_KEY").ok().filter(|seed| !seed.trim().is_empty()) else {
        eprintln!("sign-update: KELVIN_UPDATE_SIGNING_KEY is not set. Run: KELVIN_UPDATE_SIGNING_KEY=$(envsync get KELVIN_UPDATE_SIGNING_KEY) xtask sign-update SHA256SUMS");
        return ExitCode::FAILURE;
    };
    let sums = match std::fs::read(file) {
        Ok(sums) => sums,
        Err(error) => {
            eprintln!("sign-update: {file}: {error}");
            return ExitCode::FAILURE;
        }
    };
    let signature = match kelvin_engine::update::sign_sums(&sums, seed.trim()) {
        Ok(signature) => signature,
        Err(error) => {
            eprintln!("sign-update: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut target = PathBuf::from(file).into_os_string();
    target.push(".sig");
    match std::fs::write(&target, signature) {
        Ok(()) => {
            println!("sign-update: wrote {}", PathBuf::from(target).display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("sign-update: {}: {error}", PathBuf::from(target).display());
            ExitCode::FAILURE
        }
    }
}
