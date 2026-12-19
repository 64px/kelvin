use std::collections::HashSet;

use kelvin_engine::geom::V2;
use kelvin_engine::kiid::Kiid;
use kelvin_engine::pcb::item_bbox::pad_bbox;

use super::super::tools::{board, screen, world};
use super::super::{BOARD, frame};
use super::super::{State, palette};
use super::facts::Note;

impl State {
    fn tour_pad_at(&self, at: V2) -> Option<Kiid> {
        let host = board::host(self)?;
        host.board.footprints.iter().flat_map(|footprint| footprint.pads.iter()).find(|pad| pad_bbox(pad, host.board.design.max_error).contains(at)).map(|pad| pad.uuid)
    }

    pub(in crate::shell) fn tour_secondary(&mut self, local: [f32; 2], window: [f32; 2]) {
        self.tour_pointer_takes_over();
        if self.tour_facts().is_some_and(|facts| facts.link == super::facts::Link::Joined) {
            return;
        }
        if self.tools.active.is_some() {
            palette::menu::open(self, window);
            return;
        }
        let Some(start) = self.tour.as_mut().map(|tour| {
            tour.reveal = None;
            tour.anchors.pads[0]
        }) else { return };
        if self.tour_pad_at(world(self, local)) != Some(start) {
            self.tour_note(Note::StartAtR1);
        } else if let Some(note) = self.tour_route_refusal() {
            self.tour_note(note);
        } else {
            if let Some(tour) = self.tour.as_mut() {
                tour.note = None;
            }
            self.set_selection(HashSet::from([start]));
            palette::menu::open(self, window);
        }
    }
}

const MENU_CLEARANCE: f32 = 12.0;
const MENU_BEHIND: f32 = 16.0;
const MENU_EDGE: f32 = 8.0;

impl State {
    pub(in crate::shell) fn tour_menu_at(&self, size: [f32; 2]) -> Option<[f32; 2]> {
        let start = self.tour.as_ref().filter(|_| self.tools.active.is_none())?.anchors.pads[0];
        let host = board::host(self)?;
        let pad = host.board.footprints.iter().flat_map(|footprint| footprint.pads.iter()).find(|pad| pad.uuid == start)?;
        let bounds = pad_bbox(pad, host.board.design.max_error);
        let (a, b) = (screen(self, V2::new(bounds.left(), bounds.top())), screen(self, V2::new(bounds.right(), bounds.bottom())));
        let [x, y] = frame::canvas_origin(self, BOARD);
        let [width, height] = self.ui.window_size;
        let at = [(a[0] + b[0]) / 2.0 + x - MENU_BEHIND, a[1].min(b[1]) + y - MENU_CLEARANCE - size[1]];
        Some([at[0].clamp(MENU_EDGE, (width - size[0] - MENU_EDGE).max(MENU_EDGE)), at[1].clamp(MENU_EDGE, (height - size[1] - MENU_EDGE).max(MENU_EDGE))])
    }
}
