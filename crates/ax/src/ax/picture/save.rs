use std::path::{Component, Path, PathBuf};

use kelvin_engine::ax::{AxError, Fault};
use kelvin_engine::core::Engine;
use kelvin_engine::geom::box2::Box2I;
use kelvin_engine::geom::V2;
use serde::{Deserialize, Serialize};

pub(crate) const MAX_MARKS: usize = 24;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MarkColor {
    Red,
    Orange,
    Yellow,
    Green,
    Cyan,
    Magenta,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MarkArg {
    #[serde(default)]
    pub at: Option<[f64; 2]>,
    #[serde(default)]
    pub from: Option<[f64; 2]>,
    #[serde(default)]
    pub to: Option<[f64; 2]>,
    #[serde(default, rename = "box")]
    pub area: Option<[f64; 4]>,
    pub label: String,
    #[serde(default)]
    pub color: Option<MarkColor>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SavedPicture {
    pub path: String,
    pub bytes: u64,
    pub px: [u32; 2],
    pub box_mm: [f64; 4],
}

#[derive(Clone)]
pub(crate) struct SaveSpec {
    pub rel: String,
    pub full: PathBuf,
}

pub(crate) enum MarkKind {
    At(V2),
    Line(V2, V2),
    Box(Box2I),
}

pub(crate) struct MarkDraw {
    pub kind: MarkKind,
    pub label: String,
    pub color: usize,
}

pub(crate) fn validate_marks(marks: &[MarkArg]) -> Result<(), AxError> {
    if marks.len() > MAX_MARKS {
        return Err(AxError::argument("marks", format!("{} marks are more than the {MAX_MARKS} a picture carries", marks.len()), "pass at most 24 marks"));
    }
    for mark in marks {
        if mark.label.is_empty() || mark.label.chars().count() > 24 {
            return Err(AxError::argument("marks.label", format!("{:?} is not a label of 1 to 24 characters", mark.label), "shorten the label"));
        }
        let kinds = usize::from(mark.at.is_some()) + usize::from(mark.from.is_some() && mark.to.is_some()) + usize::from(mark.area.is_some());
        if mark.from.is_some() != mark.to.is_some() || kinds != 1 {
            return Err(AxError::argument("marks", format!("{:?} is neither a point, a line nor a box", mark.label), "pass at with a label, from and to, or box"));
        }
        let finite = [mark.at, mark.from, mark.to].into_iter().flatten().all(|[x, y]| x.is_finite() && y.is_finite()) && mark.area.is_none_or(|[x1, y1, x2, y2]| [x1, y1, x2, y2].iter().all(|value| value.is_finite()));
        if !finite {
            return Err(AxError::argument("marks", format!("{:?} has a mark outside the numbers", mark.label), "pass finite millimetre coordinates"));
        }
    }
    Ok(())
}

fn mark_point([x, y]: [f64; 2], per_mm: f64) -> V2 {
    let iu = |value: f64| (value * per_mm).round().clamp(f64::from(i32::MIN), f64::from(i32::MAX)) as i32;
    V2::new(iu(x), iu(y))
}

pub(crate) fn to_draw(marks: &[MarkArg], per_mm: f64) -> Vec<MarkDraw> {
    marks
        .iter()
        .enumerate()
        .map(|(index, mark)| {
            let kind = if let Some(at) = mark.at {
                MarkKind::At(mark_point(at, per_mm))
            } else if let (Some(from), Some(to)) = (mark.from, mark.to) {
                MarkKind::Line(mark_point(from, per_mm), mark_point(to, per_mm))
            } else {
                let [x1, y1, x2, y2] = mark.area.expect("validated");
                MarkKind::Box(Box2I::by_corners(mark_point([x1, y1], per_mm), mark_point([x2, y2], per_mm)))
            };
            MarkDraw { kind, label: mark.label.clone(), color: mark.color.map_or(index % 3, |color| color as usize) }
        })
        .collect()
}

pub(crate) fn marks_bbox(marks: &[MarkDraw]) -> Option<Box2I> {
    let mut bbox: Option<Box2I> = None;
    let mut add = |at: V2| match &mut bbox {
        Some(held) => {
            held.merge_point(at);
        }
        None => bbox = Some(Box2I::by_corners(at, at)),
    };
    for mark in marks {
        match &mark.kind {
            MarkKind::At(at) => add(*at),
            MarkKind::Line(a, b) => {
                add(*a);
                add(*b);
            }
            MarkKind::Box(area) => {
                add(V2::new(area.left(), area.top()));
                add(V2::new(area.right(), area.bottom()));
            }
        }
    }
    bbox
}

pub(crate) fn resolve_save(engine: &Engine, rel: &str) -> Result<PathBuf, AxError> {
    let bad = |cause: String| AxError::argument("save", cause, "pictures are saved inside the project folder, such as \"review/f1.png\"");
    let path = Path::new(rel);
    let plain = path.components().all(|part| matches!(part, Component::Normal(_) | Component::CurDir));
    if rel.is_empty() || path.is_absolute() || !plain {
        return Err(bad("pictures are saved inside the project folder".to_owned()));
    }
    if !path.extension().is_some_and(|extension| extension.to_string_lossy().eq_ignore_ascii_case("png")) {
        return Err(bad(format!("{rel} does not end in .png")));
    }
    let root = engine.design().dir.clone();
    if root.as_os_str().is_empty() {
        return Err(AxError::new(Fault::Refused, Some(rel), "the design is not saved, so its folder is unknown", "save the design first"));
    }
    let full = root.join(path);
    let existing = full.ancestors().find(|ancestor| ancestor.symlink_metadata().is_ok()).unwrap_or(&root);
    let real = |candidate: &Path| std::fs::canonicalize(candidate).map_err(|error| bad(format!("{} cannot be checked: {error}", candidate.display())));
    let (reached, base) = (real(existing)?, real(&root)?);
    if reached.strip_prefix(&base).is_err() {
        return Err(bad(format!("{rel} leaves the project folder through a link")));
    }
    if full.is_file() && !std::fs::read(&full).map_or(false, |bytes| bytes.starts_with(b"\x89PNG\r\n\x1a\n")) {
        return Err(AxError::argument("save", format!("{rel} exists and is not a PNG picture"), "choose another name"));
    }
    Ok(full)
}

pub(crate) fn write_save(spec: &SaveSpec, bytes: &[u8], pixels: (u32, u32), frame_mm: [f64; 4]) -> Result<SavedPicture, AxError> {
    let failed = |error: std::io::Error| AxError::new(Fault::Refused, Some(spec.rel.as_str()), format!("{}: {error}", spec.full.display()), "check the folder is writable");
    if let Some(parent) = spec.full.parent() {
        std::fs::create_dir_all(parent).map_err(failed)?;
    }
    kelvin_engine::atomic_file::write(&spec.full, bytes).map_err(failed)?;
    Ok(SavedPicture { path: spec.rel.clone(), bytes: bytes.len() as u64, px: [pixels.0, pixels.1], box_mm: frame_mm })
}
