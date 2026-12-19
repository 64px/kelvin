use super::Item::*;
use super::Menu;

pub(super) const HELP: Menu = Menu(
    "Help",
    &[
        A("common.SuiteControl.help"),
        L("common.SuiteControl.gettingStarted", "Kelvin Manual"),
        A("common.SuiteControl.listHotKeys"),
        A("common.SuiteControl.getInvolved"),
        A("common.SuiteControl.donate"),
        A("common.SuiteControl.reportBug"),
        Sep,
        L("kelvin.Shell.comingFromKicad", "Coming from KiCad"),
        L("kelvin.Shell.whatsNew", "What's New"),
        A("common.SuiteControl.about"),
    ],
);
