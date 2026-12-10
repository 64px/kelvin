use rune::El;

use super::State;
use crate::theme::space;

pub const BAR_H: f32 = 52.0;
pub const STRIP_TOP: f32 = BAR_H + 12.0;
pub const BELOW_STRIP: f32 = STRIP_TOP + space::CONTROL + space::BUTTON_GAP;

pub struct Frame {
    window: [f32; 2],
    pub sidebar: f32,
    pub inspector: f32,
    pub dock: f32,
    pub rail: f32,
}

impl Frame {
    pub fn of(s: &State, window: [f32; 2]) -> Frame {
        let rail = if crate::project_manager::welcome_shown(s) { 0.0 } else { space::STATUS_H };
        let r = super::dock::resolved(s, window, rail);
        Frame { window, sidebar: r.sidebar, inspector: r.inspector, dock: r.dock, rail }
    }

    pub fn bar_x(&self) -> f32 {
        self.sidebar
    }

    pub fn free(&self) -> [f32; 4] {
        let [width, height] = self.window;
        [self.sidebar, BAR_H, (width - self.sidebar - self.inspector).max(0.0), (height - BAR_H - self.dock - self.rail).max(0.0)]
    }

    pub fn pin_in_free(&self, el: El, top: Option<f32>, right: Option<f32>, bottom: Option<f32>, left: Option<f32>) -> El {
        let [free_x, free_y, free_w, free_h] = self.free();
        let [width, height] = self.window;
        el.pin(left.map(|l| free_x + l), top.map(|t| free_y + t), right.map(|r| width - free_x - free_w + r), bottom.map(|b| height - free_y - free_h + b))
    }
}

pub fn fit_margins() -> [f32; 4] {
    [30.0, 64.0, 30.0, 22.0]
}

pub fn canvas_origin(s: &State, canvas: usize) -> [f32; 2] {
    rune::memo::layout(&format!("canvas{canvas}")).map_or_else(
        || {
            let free = Frame::of(s, s.ui.window_size).free();
            [free[0], free[1]]
        },
        |[x, y, ..]| [x, y],
    )
}
