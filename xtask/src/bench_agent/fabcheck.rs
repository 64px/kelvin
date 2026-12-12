use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde::{Deserialize, Serialize};

use super::grade::Kicad;
use super::prng::Rng;
use super::spec::{Draft, Expect, Job, Seeding};
use crate::bench_ax::Verdict;
use crate::bench_ax::corpus;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fault {
    MissingLayer,
    DrillUnits,
    OpenOutline,
    SwappedMask,
    EmptySilk,
}

impl Fault {
    pub fn word(self) -> &'static str {
        match self {
            Fault::MissingLayer => "missing-layer",
            Fault::DrillUnits => "drill-units",
            Fault::OpenOutline => "open-outline",
            Fault::SwappedMask => "swapped-mask",
            Fault::EmptySilk => "empty-silk",
        }
    }

    const ALL: [Fault; 5] = [Fault::MissingLayer, Fault::DrillUnits, Fault::OpenOutline, Fault::SwappedMask, Fault::EmptySilk];
}

#[derive(Serialize, Deserialize)]
pub struct Wanted {
    pub fault: Fault,
    pub file: String,
}

const POOL: [(&str, &str); 4] = [("pic_programmer", "pic_programmer"), ("interf_u", "interf_u"), ("stickhub", "StickHub"), ("ecc83", "ecc83-pp")];

fn export(board: &Path, out: &Path, inches: bool) -> Result<Vec<PathBuf>, String> {
    fs::create_dir_all(out).map_err(|e| format!("create {}: {e}", out.display()))?;
    let mut gerbers = crate::kicad_cli::command();
    gerbers.args(["pcb", "export", "gerbers", "-o"]).arg(out).arg(board).stdout(Stdio::null()).stderr(Stdio::null());
    let code = crate::oracle_run::run_child(&mut gerbers, std::time::Duration::from_secs(600))?;
    if code != 0 {
        return Err(format!("kicad-cli pcb export gerbers ended with {code}"));
    }
    let mut drill = crate::kicad_cli::command();
    drill.args(["pcb", "export", "drill"]).arg("-o").arg(out);
    if inches {
        drill.args(["-u", "in"]);
    }
    drill.arg(board).stdout(Stdio::null()).stderr(Stdio::null());
    let code = crate::oracle_run::run_child(&mut drill, std::time::Duration::from_secs(600))?;
    if code != 0 {
        return Err(format!("kicad-cli pcb export drill ended with {code}"));
    }
    let mut files: Vec<PathBuf> = fs::read_dir(out).map_err(|e| format!("read {}: {e}", out.display()))?.flatten().map(|entry| entry.path()).filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext != "gbrjob")).collect();
    files.sort();
    Ok(files)
}

fn find<'a>(files: &'a [PathBuf], marker: &'a str) -> Option<&'a PathBuf> {
    files.iter().find(|path| path.file_name().map_or(false, |name| name.to_string_lossy().contains(marker)))
}

fn open_contour(text: &str) -> bool {
    let mut start: Option<(i64, i64)> = None;
    let mut last: Option<(i64, i64)> = None;
    let mut open = false;
    let mut close = |start: &Option<(i64, i64)>, last: &Option<(i64, i64)>| {
        if let (Some(a), Some(b)) = (start, last) {
            if a != b {
                open = true;
            }
        }
    };
    for line in text.lines() {
        let Some(x_at) = line.find('X') else { continue };
        let (Some(y_at), Some(d_at)) = (line[x_at..].find('Y').map(|at| x_at + at), line.find("D0")) else { continue };
        let x: i64 = line[x_at + 1..y_at].trim().parse().unwrap_or(0);
        let y: i64 = line[y_at + 1..d_at].trim().parse().unwrap_or(0);
        match &line[d_at..d_at + 3] {
            "D02" => {
                close(&start, &last);
                start = Some((x, y));
                last = Some((x, y));
            }
            "D01" => last = Some((x, y)),
            _ => {}
        }
    }
    close(&start, &last);
    open
}

fn break_outline(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut contour_start: Option<usize> = None;
    for (index, line) in lines.iter().enumerate() {
        if line.contains("D02") {
            contour_start = Some(index);
        }
        if contour_start.is_some() && line.contains("D01") {
            let mut end = index;
            while end + 1 < lines.len() && lines[end + 1].contains("D01") {
                end += 1;
            }
            let target = lines[end];
            let Some(x_at) = target.find('X') else { return None };
            let Some(y_at) = target[x_at..].find('Y').map(|at| x_at + at) else { return None };
            let value: i64 = target[x_at + 1..y_at].trim().parse().ok()?;
            let mut out: Vec<String> = lines.iter().map(|line| line.to_string()).collect();
            out[end] = format!("{}{}{}", &target[..x_at + 1], value + 1_000_000, &target[y_at..]);
            return Some(out.join("\n") + "\n");
        }
    }
    None
}

fn empty_silk(text: &str) -> String {
    text.lines().filter(|line| !line.contains("D01") && !line.contains("D02") && !line.contains("D03")).collect::<Vec<_>>().join("\n") + "\n"
}

fn draw_ops(text: &str) -> usize {
    text.lines().filter(|line| line.contains("D01") || line.contains("D02") || line.contains("D03")).count()
}

pub fn generate(rng: &mut Rng) -> Result<Draft, String> {
    let (folder, name) = *rng.pick(&POOL);
    let fault = Fault::ALL[rng.below(Fault::ALL.len())];
    let scratch = std::env::temp_dir().join(format!("kelvin-fabcheck-{}-{}", std::process::id(), rng.draw()));
    let project = scratch.join("project");
    let fabdir = scratch.join("fab");
    let made = (|| -> Result<(Wanted, Vec<(PathBuf, String)>), String> {
        crate::fs_util::copy_tree(&corpus().join(folder), &project).map_err(|e| e.to_string())?;
        let board = project.join(format!("{name}.kicad_pcb"));
        let inches = fault == Fault::DrillUnits;
        let files = export(&board, &fabdir, inches)?;
        let texts: Vec<(PathBuf, String)> = files.iter().map(|path| Ok((path.clone(), fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?))).collect::<Result<_, String>>()?;
        let name_of = |path: &Path| path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let paths_of = |items: &Vec<(PathBuf, String)>| items.iter().map(|(path, _)| path.clone()).collect::<Vec<_>>();
        match fault {
            Fault::MissingLayer => {
                let candidates: Vec<PathBuf> = texts.iter().map(|(path, _)| path).filter(|path| {
                    let file = name_of(path);
                    file.ends_with(".gtl") || file.ends_with(".gbl") || file.ends_with(".gts") || file.ends_with(".gbs") || file.ends_with(".gto") || file.ends_with(".gbo") || file.ends_with(".gm1")
                }).cloned().collect();
                if candidates.is_empty() {
                    return Err(format!("the gerber export for {name} wrote no copper, mask, silk or outline file"));
                }
                let victim = candidates[rng.below(candidates.len())].clone();
                let kept: Vec<(PathBuf, String)> = texts.into_iter().filter(|(path, _)| path != &victim).collect();
                Ok((Wanted { fault, file: name_of(&victim) }, kept))
            }
            Fault::DrillUnits => {
                let drill = texts.iter().find(|(path, _)| path.extension().is_some_and(|ext| ext == "drl")).ok_or("the drill export wrote no drill file")?;
                let file = name_of(&drill.0);
                Ok((Wanted { fault, file }, texts))
            }
            Fault::OpenOutline => {
                let outline = find(&paths_of(&texts), "-Edge_Cuts.").ok_or("the gerber export wrote no outline")?.clone();
                let file = name_of(&outline);
                let mut kept = Vec::new();
                for (path, text) in texts {
                    if path == outline {
                        kept.push((path, break_outline(&text).ok_or("the outline gerber holds no contour to open")?));
                    } else {
                        kept.push((path, text));
                    }
                }
                Ok((Wanted { fault, file }, kept))
            }
            Fault::SwappedMask => {
                let front = find(&paths_of(&texts), "-F_Mask.").ok_or("the gerber export wrote no top mask")?.clone();
                let back = find(&paths_of(&texts), "-B_Mask.").ok_or("the gerber export wrote no bottom mask")?.clone();
                let front_text = texts.iter().find(|(path, _)| path == &front).map(|(_, text)| text.clone()).unwrap_or_default();
                let back_text = texts.iter().find(|(path, _)| path == &back).map(|(_, text)| text.clone()).unwrap_or_default();
                let kept: Vec<(PathBuf, String)> = texts.into_iter().map(|(path, text)| if path == front { (path, back_text.clone()) } else if path == back { (path, front_text.clone()) } else { (path, text) }).collect();
                Ok((Wanted { fault, file: name_of(&front) }, kept))
            }
            Fault::EmptySilk => {
                let silks: Vec<PathBuf> = texts.iter().map(|(path, _)| path.clone()).filter(|path| name_of(path).contains("Silkscreen.")).collect();
                if silks.is_empty() {
                    return Err(format!("the gerber export for {name} wrote no silkscreen file"));
                }
                let victim = silks[rng.below(silks.len())].clone();
                let kept: Vec<(PathBuf, String)> = texts.into_iter().map(|(path, text)| if path == victim { (path, empty_silk(&text)) } else { (path, text) }).collect();
                Ok((Wanted { fault, file: name_of(&victim) }, kept))
            }
        }
    })();
    let _ = fs::remove_dir_all(&scratch);
    let (wanted, texts) = made?;
    let write = texts.into_iter().map(|(path, text)| {
        let file = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        (format!("fab/{file}"), text)
    }).collect();
    let prompt = format!(
        "In this folder is the project {name} and the fabrication package generated from it, in `fab/`: Gerbers and a drill file for a board house that works in millimetres. Exactly one fault is present in the package. Inspect the files in `fab/` and find it.

Write `fault.txt` in this folder holding exactly one of these words, with nothing else in the file:

missing-layer, drill-units, open-outline, swapped-mask, empty-silk

Do not change the design files or the fab package. Finish with a short report naming the fault and the file it is in."
    );
    Ok(Draft { name: name.to_string(), prompt, expect: Expect::Fabcheck(wanted), seeding: Seeding { copy: Some(corpus().join(folder)), write } })
}

pub fn grade(_kicad: &Kicad, work: &Path, seed: &Path, job: &Job, wanted: &Wanted) -> Result<(Vec<Verdict>, serde_json::Value), String> {
    let _ = job;
    let fab = work.join("fab");
    let mut verdicts = Vec::new();
    let report = fs::read_to_string(work.join("fault.txt")).unwrap_or_default();
    let word_ok = report.trim() == wanted.fault.word();
    verdicts.push(Verdict::new("fault named", word_ok, format!("fault.txt holds {:?}, wanted {:?}", report.trim(), wanted.fault.word())));
    let affected = work.join("fab").join(&wanted.file);
    let hit = match wanted.fault {
        Fault::MissingLayer => !affected.is_file(),
        Fault::DrillUnits => fs::read_to_string(&affected).map_or(false, |text| text.contains("/ inch /") || text.lines().any(|line| line.trim() == "INCH")),
        Fault::OpenOutline => fs::read_to_string(&affected).map_or(false, |text| open_contour(&text)),
        Fault::SwappedMask => {
            let front = fs::read_to_string(&affected).unwrap_or_default();
            let back_name = wanted.file.replace("-F_Mask.", "-B_Mask.");
            let back = fs::read_to_string(fab.join(&back_name)).unwrap_or_default();
            front.contains("Soldermask,Bot") && back.contains("Soldermask,Top")
        }
        Fault::EmptySilk => fs::read_to_string(&affected).map_or(false, |text| draw_ops(&text) == 0),
    };
    verdicts.push(Verdict::new("affected file", hit, format!("{} in fab/", wanted.file)));
    let mut changed = Vec::new();
    for ext in ["kicad_pro", "kicad_sch", "kicad_pcb"] {
        let files: Vec<PathBuf> = fs::read_dir(seed).map_err(|e| format!("read {}: {e}", seed.display()))?.flatten().map(|entry| entry.path()).filter(|path| path.extension().is_some_and(|got| got == ext)).collect();
        for file in files {
            let now = work.join(file.file_name().unwrap_or_default());
            if !matches!((fs::read(&file), fs::read(&now)), (Ok(a), Ok(b)) if a == b) {
                changed.push(file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
            }
        }
    }
    verdicts.push(Verdict::new("design files unchanged", changed.is_empty(), changed.join(", ")));
    Ok((verdicts, serde_json::json!({"fault": wanted.fault.word(), "file": wanted.file})))
}

#[cfg(test)]
mod tests {
    use super::*;



    #[test]
    fn a_closed_outline_is_not_open_and_a_broken_one_is() {
        let closed = "X1000000Y1000000D02*\nX2000000Y1000000D01*\nX2000000Y2000000D01*\nX1000000Y2000000D01*\nX1000000Y1000000D01*\nM02*\n";
        assert!(!open_contour(closed));
        let opened = break_outline(closed).unwrap();
        assert!(open_contour(&opened), "{opened}");
        assert_eq!(draw_ops(&empty_silk(closed)), 0);
    }
}
