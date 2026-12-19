// Port of KiCad 10.0.8 common/tool/common_control.cpp (ShowHelp, GetInvolved, Donate, ReportBug, URL_DOCUMENTATION, URL_GET_INVOLVED, URL_DONATE, m_bugReportUrl, m_bugReportTemplate): the contribution page and the donation page open their page of go.kicad.org in the browser, and the online help and the getting-started guide open the Kelvin manual on trykelvin.app instead of KiCad's documentation (docs/deviations.md, "Help and Getting Started open the Kelvin manual"); Report Bug opens the report surface of Kelvin, which ends in the new-issue page of the tracker of Kelvin or in an issue that `gh` files (docs/deviations.md, "Report a problem").

use super::keymap::Action;
use super::{State, View};

const MANUAL: &str = "https://trykelvin.app/manual/";
const GET_INVOLVED: &str = "https://go.kicad.org/contribute/";
const DONATE: &str = "https://go.kicad.org/app-donate";
pub const TRACKER: &str = "https://github.com/hridaya423/kelvin";

fn manual_page(view: View) -> &'static str {
    match view {
        View::Schematic | View::Symbol => "schematic/",
        View::Gerber => "fabrication/",
        View::Board | View::Board3d | View::Footprint => "board/",
    }
}

pub fn address(action: Action, view: View) -> Option<String> {
    let name = match action {
        Action::GetInvolved => return Some(GET_INVOLVED.to_owned()),
        Action::Donate => return Some(DONATE.to_owned()),
        Action::GettingStarted => "",
        Action::HelpOnline => manual_page(view),
        _ => return None,
    };
    Some(format!("{MANUAL}{name}"))
}

pub(in crate::shell) fn escape(text: &str) -> String {
    text.bytes().map(|byte| if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) { char::from(byte).to_string() } else { format!("%{byte:02X}") }).collect()
}

impl State {
    pub fn report_bug(&mut self) {
        super::palette::report::open(self);
    }

    pub fn open_help(&self, action: Action) {
        if let Some(url) = address(action, self.ui.view)
            && !rune::is_headless()
            && !cfg!(test)
        {
            crate::project_manager::files::open_in_system(url.as_ref());
        }
    }
}
