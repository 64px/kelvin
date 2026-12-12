use crate::shell::chrome::Cut;
use std::time::Duration;

use rune::{El, col, row};
use rune_kit::Progress;

use crate::theme::{Colors, kit, step, text as ty};

pub(crate) fn progress_row(c: &Colors, what: &str, count: Option<(u64, u64)>, fraction: Option<f32>, elapsed: Option<Duration>, cancel: Option<El>) -> El {
    let mut label = what.to_owned();
    if let Some((done, total)) = count {
        label.push_str(&format!(" \u{b7} {done} of {total}"));
    }
    if let Some(elapsed) = elapsed {
        label.push_str(&format!(" \u{b7} {} s", if rune::is_headless() { 0 } else { elapsed.as_secs() }));
    }
    let value = fraction.or_else(|| count.and_then(|(done, total)| (total > 0).then_some(done as f32 / total as f32)));
    let bar = Progress::new(value.map(|at| at.clamp(0.0, 1.0))).build(&kit(c));
    col()
        .role("status")
        .gap(step::S1H)
        .child(
            row()
                .items_center()
                .gap(step::S2)
                .child(Cut::Tail.text(label).font(ty::FIGURE).color(c.ink).grow(1.0).min_w(0.0))
                .children(cancel),
        )
        .child(bar)
}
