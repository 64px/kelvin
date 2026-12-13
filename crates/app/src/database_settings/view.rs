// Port of KiCad 10.0.8 eeschema/dialogs/dialog_database_lib_settings_base.cpp: the Connection, Libraries and Caching groups in Kelvin's look.

use rune::{El, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize};

use super::{DatabaseSettingsDialog, TITLE};
use crate::shell::State;
use crate::shell::chrome::{Cut, group_label};
use crate::shell::dialog_shell::{Body, Footer, Primary, Spec, Width, dialog};
use crate::theme::{Colors, text as ty};

const WIDTH: f32 = 560.0;
const LABEL_W: f32 = 130.0;

fn line(c: &Colors, label: &'static str, value: String, enabled: bool) -> El {
    let ink = if enabled { c.ink } else { c.ink_muted };
    row().gap(12.0).px(16.0).min_h(26.0).items_center().child(text(label).font(ty::LABEL).color(c.ink_muted).w(LABEL_W)).child(Cut::Tail.text(value).font(ty::LABEL).color(ink).grow(1.0).min_w(0.0))
}

pub fn view(s: &State, d: &DatabaseSettingsDialog, window: [f32; 2]) -> El {
    let c = &s.theme.c;
    let by_string = d.uses_connection_string();
    let secret = "*".repeat(d.source.password.chars().count());
    let connection = col()
        .gap(2.0)
        .child(group_label(c, "Connection"))
        .child(line(c, "Use", if by_string { "Connection string" } else { "DSN" }.to_owned(), true))
        .child(line(c, "DSN", d.source.dsn.clone(), !by_string))
        .child(line(c, "Username", d.source.username.clone(), !by_string))
        .child(line(c, "Password", secret, !by_string))
        .child(line(c, "Connection string", d.source.connection_string.clone(), by_string))
        .child(
            row().gap(12.0)
                .px(16.0)
                .py(4.0)
                .items_center()
                .child(Button::new("Test").variant(ButtonVariant::Neutral).control_size(ControlSize::Regular).on_press(|s: &mut State| s.database_settings_test()).build(&d.kit).key("database-test"))
                .child(text(d.load_error.clone().unwrap_or_else(|| d.connection_status.clone())).font(ty::LABEL).color(if d.load_error.is_some() { c.error } else { c.ink_muted }).wrap().min_w(0.0).shrink().key("database-connection-status"))
                .children(d.details.as_deref().map(|raw| crate::shell::explain::details(raw, c))),
        );
    let libraries = col().gap(2.0).child(group_label(c, "Libraries")).child(
        row().gap(12.0)
            .px(16.0)
            .py(4.0)
            .items_center()
            .child(Button::new("Reload Configuration").variant(ButtonVariant::Neutral).control_size(ControlSize::Regular).on_press(|s: &mut State| s.database_settings_reload()).build(&d.kit).key("database-reload"))
            .child(text(d.libraries_status.clone()).font(ty::LABEL).color(c.ink_muted).key("database-libraries-status")),
    );
    let caching = col().gap(2.0).child(group_label(c, "Caching")).child(line(c, "Cache size", d.cache.max_size.to_string(), true)).child(line(c, "Cache timeout", format!("{} seconds", d.cache.max_age), true));
    let content = col().w_full().gap(12.0).pb(12.0).child(connection).child(libraries).child(caching);
    let spec = Spec {
        key: "database-settings",
        scrim: "database-settings-scrim",
        content: "database-settings-content",
        role: "dialog",
        title: TITLE.to_owned(),
        subject: None,
        width: Width::Fixed(WIDTH),
        height_hint: None,
        top: None,
        click_outside: false,
        close: Some(State::close_database_settings),
    };
    let footer = Footer::Actions {
        summary: Some(d.path.display().to_string()),
        error: false,
        extra: Vec::new(),
        cancel: None,
        primary: Primary::Ready { key: "database-close".to_owned(), label: "Close".to_owned(), press: State::close_database_settings },
    };
    dialog(s, window, spec, Body::Scroll(content), footer)
}
