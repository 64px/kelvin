mod align;
mod facts;
mod guard;
mod lamp;
mod reveal;
pub(super) mod search;
pub(super) mod scenes;
mod view;
#[cfg(test)]
mod tests;

use std::sync::atomic::{AtomicU64, Ordering};

use super::frame::{self, Frame};
use kelvin_engine::threads::drop_later;

use super::{BOARD, SHEET, State, View, workspace};

pub(super) use view::{leave_button, margin, reveal_stage, title};

const TOP_ROOM: f64 = 64.0;
const SIDE_ROOM: f64 = 24.0;
const CHECKS_W: f64 = 320.0;

static RUNS: AtomicU64 = AtomicU64::new(1);

pub struct Tour {
    pub(super) run: u64,
    origin: Box<State>,
    scratch: lamp::Scratch,
    anchors: align::Anchors,
    layout: align::Layout,
    sized: [f32; 2],
    reveal: Option<reveal::Reveal>,
    edge: facts::Edge,
    note: Option<(facts::Note, facts::Facts)>,
    keys: Option<bool>,
}

impl State {
    pub(super) fn begin_tour(&mut self) -> Result<(), String> {
        let scratch = lamp::extract().map_err(|error| format!("Couldn't open the practice board. {error}"))?;
        let opened = super::open::open(&scratch.project(), self.look(), None).map_err(|error| format!("Couldn't open the practice board. {error}"))?;
        let origin = workspace::park_for_tour(self);
        self.manager.shown = false;
        self.install(opened);
        self.tour_quiet();
        self.set_view(View::Schematic);
        match self.tour_posed() {
            Ok((anchors, layout)) => {
                self.apply_layout(&anchors, &layout);
                self.tour = Some(Box::new(Tour { run: RUNS.fetch_add(1, Ordering::Relaxed), origin, scratch, anchors, layout, sized: self.ui.window_size, reveal: None, edge: facts::Edge::default(), note: None, keys: None }));
                self.apply_board_display();
                Ok(())
            }
            Err(error) => {
                self.give_back(origin, scratch);
                Err(format!("Couldn't open the practice board. {error}"))
            }
        }
    }

    fn tour_quiet(&mut self) {
        for layer in &mut self.doc.layers {
            if matches!(layer.name.as_str(), "F.Fab" | "B.Fab" | "F.CrtYd" | "B.CrtYd" | "F.Courtyard" | "B.Courtyard") {
                layer.visible = false;
            }
        }
        self.show_layers();
    }

    fn tour_posed(&self) -> Result<(align::Anchors, align::Layout), String> {
        let anchors = align::resolve(self)?;
        let (board, sheet) = self.tour_extents().ok_or("the practice board has no extent")?;
        let extent = align::union_extent(&anchors, board, sheet);
        let layout = self.tour_layout(&anchors, extent);
        Ok((anchors, layout))
    }

    pub(super) fn leave_tour(&mut self) {
        let Some(tour) = self.tour.take() else { return };
        let Tour { origin, scratch, .. } = *tour;
        self.give_back(origin, scratch);
    }

    fn give_back(&mut self, origin: Box<State>, scratch: lamp::Scratch) {
        let mut gone = workspace::unpark_from_tour(self, origin);
        let (engine, pcb) = (gone.engine.take(), gone.pcb.take());
        drop(gone);
        drop_later((engine, pcb, scratch));
    }

    fn tour_layout(&self, anchors: &align::Anchors, extent: [f64; 4]) -> align::Layout {
        let [_, _, width, height] = Frame::of(self, self.ui.window_size).free();
        let slot = [f64::from(width), f64::from(height)];
        let docked = [(slot[0] - CHECKS_W).max(slot[0] / 2.0), slot[1]];
        let compact = self.ui.window_size[0] < 1100.0;
        let top = if compact { TOP_ROOM + 32.0 } else { TOP_ROOM };
        let side = if compact { 16.0 } else { SIDE_ROOM };
        let bottom = f64::from(frame::fit_margins()[3]);
        align::fit(anchors, extent, slot, docked, align::Insets { left: side, top: top + side, right: side, bottom })
    }

    pub(super) fn tour_refit(&mut self) {
        let Some(anchors) = self.tour.as_ref().map(|tour| tour.anchors.clone()) else { return };
        let Some((board, sheet)) = self.tour_extents() else { return };
        let layout = self.tour_layout(&anchors, align::union_extent(&anchors, board, sheet));
        self.apply_layout(&anchors, &layout);
        if let Some(tour) = self.tour.as_mut() {
            tour.layout = layout;
            tour.sized = self.ui.window_size;
        }
    }

    #[cfg(test)]
    pub(super) fn tour_drift(&self) -> Option<[f64; 2]> {
        let tour = self.tour.as_ref()?;
        Some(align::drift(&tour.anchors, &self.canvases[BOARD], &self.canvases[SHEET], self.canvases[BOARD].pixels_per_point))
    }
}

pub(super) fn poll(s: &mut State, now: f64) -> bool {
    if s.tour.as_ref().is_some_and(|tour| tour.sized != s.ui.window_size) {
        s.tour_refit();
    }
    let connected = s.tour_facts().is_some_and(|facts| facts.armed && !facts.routing && !facts.open);
    if connected {
        super::tools::selection_tool(s);
    }
    let Some(tour) = s.tour.as_mut() else { return connected };
    let Some(reveal) = tour.reveal.as_mut() else { return connected };
    reveal.started.get_or_insert(now);
    if reveal.finished(now) || crate::theme::motion::reduced() {
        tour.reveal = None;
    }
    true
}
