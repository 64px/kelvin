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
        Frame { window, sidebar: 0.0, inspector: 0.0, dock: 0.0, rail }
    }

    pub fn bar_x(&self) -> f32 {
        self.sidebar
    }

    pub fn free(&self) -> [f32; 4] {
        let [width, height] = self.window;
        [self.sidebar, BAR_H, (width - self.sidebar - self.inspector).max(0.0), (height - BAR_H - self.dock - self.rail).max(0.0)]
    }
}

pub fn fit_margins() -> [f32; 4] {
    [30.0, 64.0, 30.0, 22.0]
}

pub fn canvas_origin(canvas: usize) -> [f32; 2] {
    rune::memo::layout(&format!("canvas{canvas}")).map_or([0.0, BAR_H], |[x, y, ..]| [x, y])
}
