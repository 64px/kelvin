use crate::shell::{State, View};

pub fn open(s: &mut State) {
    s.set_view(View::Board);
    s.open_board_statistics();
    fixed_date(s);
}

pub fn options(s: &mut State) {
    open(s);
    if s.board_statistics.is_some() {
        s.board_statistics_option(|o| o.exclude_footprints_without_pads = true);
        s.board_statistics_option(|o| o.subtract_holes_from_board = true);
    }
    fixed_date(s);
}

fn fixed_date(s: &mut State) {
    if let Some(panel) = s.board_statistics.as_mut() {
        let trailing = panel.report.ends_with('\n');
        let mut report = panel.report.lines().map(|line| if line.starts_with("- Date: ") { "- Date: 2026-01-01 00:00:00" } else { line }).collect::<Vec<_>>().join("\n");
        if trailing {
            report.push('\n');
        }
        panel.report = report;
    }
}
