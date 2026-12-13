mod agents;
mod kit;
mod marks;
mod view_agents;
#[cfg(test)]
mod tests;

use rune::{El, ScrollSpec, col, el, row, spacer, text};

use crate::shell::State;
use crate::theme::{radius, step, stroke, text as ty};

pub use agents::Agents;
pub use agents::poll;

const HEAD_H: f32 = 128.0;
const ACTIONS_H: f32 = 72.0;

pub struct ConnectAgents {
    pub agents: Agents,
}

impl State {
    pub fn open_connect_agents(&mut self) {
        if self.connect_agents.is_some() {
            return;
        }
        self.connect_agents = Some(Box::new(ConnectAgents { agents: Agents::of_this_computer() }));
    }

    pub fn close_connect_agents(&mut self) {
        if self.connect_agents.as_ref().is_some_and(|open| open.agents.busy()) {
            return;
        }
        self.connect_agents = None;
    }
}

pub fn view(s: &State, open: &ConnectAgents, window: [f32; 2]) -> El {
    let c = &s.theme.c;
    let width = (window[0] * 0.72).clamp(760.0, 1080.0).min((window[0] - 96.0).max(320.0));
    let height = (window[1] - 160.0).max(400.0);
    let body_h = (height - HEAD_H - ACTIONS_H).max(180.0);
    let busy = open.agents.busy();
    let ticked = open.agents.ticked();
    let label = match ticked {
        _ if busy => "Connecting\u{2026}".to_owned(),
        0 => "Connect".to_owned(),
        1 => "Connect 1 agent".to_owned(),
        n => format!("Connect {n} agents"),
    };
    let cancel = kit::button(c, "connect-agents-cancel", "Cancel", kit::Weight::Quiet, !busy).on_press(|s: &mut State| s.close_connect_agents());
    let connect = kit::button(c, "connect-agents-connect", label, kit::Weight::Primary, !busy && ticked > 0).on_press(|s: &mut State| s.connect_agent_connect());
    let head = col()
        .px(step::S6)
        .pt(step::S6)
        .pb(step::S4)
        .gap(step::S2)
        .child(text("Connect your agents").font(ty::DISPLAY).color(c.ink))
        .child(text("Let your coding agents read, check and edit your boards. Nothing is written until you connect.").font(ty::LEAD).color(c.ink_muted).wrap());
    let sheet = col()
        .key("connect-agents")
        .w(width)
        .h(height)
        .fill(c.raised)
        .radius(radius::SHEET)
        .border(0.5, c.edge)
        .shadow(24.0, 64.0, c.shadow)
        .clip_rounded(radius::SHEET)
        .role("dialog")
        .label("Connect an agent outside Kelvin")
        .child(head)
        .child(col().key("connect-agents-body").h(body_h).px(step::S6).scroll(ScrollSpec { stick_bottom: false }).scroll_edge_fade(step::S6).child(view_agents::view(s, open, c, width)))
        .child(row().h(ACTIONS_H).px(step::S6).gap(step::S2).items_center().border_sides([stroke::HAIRLINE, 0.0, 0.0, 0.0], c.rule).child(cancel).child(spacer()).child(connect.min_w(104.0)));
    el().key("connect-agents-scrim")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .fill(c.scrim)
        .modal_tx(false, |s: &mut State, tx| {
            tx.instant();
            s.close_connect_agents();
        })
        .center()
        .child(sheet)
}
