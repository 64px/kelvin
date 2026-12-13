use kelvin_engine::core::Call;

use crate::shell::State;

use super::form::Outcome;
use crate::shell::feedback::Kind;

pub(super) fn send_checked(s: &mut State, call: Call, then_steps: impl FnOnce(&mut State) + 'static) {
    let Some(form) = s.palette.form.as_mut() else { return };
    let migration = call.command == crate::dialogs::sch::MIGRATE_BUSES.command && form.dialog.is_some();
    if !migration && form.dialog.is_some_and(|dialog| dialog.modeless) {
        s.engine_call(call);
        return then_steps(s);
    }
    form.applying = true;
    let (form_name, form_title, dialog_command) = (form.name, form.title, form.dialog.map(|dialog| dialog.command));
    let then_ok = move |s: &mut State| {
        if migration {
            if same_form(s, form_name, form_title) && let Some(form) = s.palette.form.as_mut() {
                form.applying = false;
                crate::dialogs::sch::bus_migration::applied(s);
            }
            return;
        }
        if same_form(s, form_name, form_title) {
            crate::dialogs::remember(s);
            s.palette.form = None;
            s.ui.palette_open = false;
        }
        then_steps(s);
    };
    let then_failed = move |s: &mut State, error: String| {
        let message = crate::dialogs::refusal_words(dialog_command, error.clone());
        if same_form(s, form_name, form_title)
            && let Some(form) = s.palette.form.as_mut()
        {
            form.applying = false;
            form.outcome = Outcome::Failed(message);
        }
        s.say(Kind::Refusal { near: None }, "Not done", error);
    };
    if call.command.starts_with("design_block.") {
        let applied = s.engine_apply(call.clone());
        crate::shell::design_blocks::reload(s);
        return match applied {
            Ok(applied) => {
                let name = call.command.clone();
                s.say_applied(&[name.as_str()], Ok(applied));
                then_ok(s)
            }
            Err(error) => then_failed(s, error),
        };
    }
    let mut calls = vec![call];
    calls.extend(crate::dialogs::pcb::zone_manager::renames(form));
    s.engine_send_checked(calls, then_ok, then_failed);
}

fn same_form(s: &State, name: &'static str, title: &'static str) -> bool {
    s.palette.form.as_ref().is_some_and(|form| form.name == name && form.title == title)
}

pub fn scene_applying(s: &mut State) {
    s.set_view(crate::shell::View::Board);
    crate::shell::select_footprints(s, &["U1"]);
    crate::dialogs::open(s, &crate::dialogs::pcb::BOARD_FOOTPRINT_PROPERTIES);
    if let Some(form) = s.palette.form.as_mut() {
        form.applying = true;
    }
}

#[cfg(test)]
mod tests {
    use crate::shell::{State, View};

    use super::super::form::{Input, Outcome, apply};

    fn footprint_properties() -> State {
        let mut s = crate::test_ref::installed_pic();
        s.set_view(View::Board);
        crate::shell::select_footprints(&mut s, &["U1"]);
        crate::dialogs::open(&mut s, &crate::dialogs::pcb::BOARD_FOOTPRINT_PROPERTIES);
        s.palette.form.as_mut().unwrap().toggle("locked", true);
        s
    }

    #[test]
    fn a_failed_apply_keeps_the_dialog_and_its_values() {
        let mut s = footprint_properties();
        crate::shell::plugin_runner::lock_board_for_test(&mut s);
        apply(&mut s);
        let form = s.palette.form.as_ref().expect("the dialog stays open when the apply fails");
        let locked = form.fields.iter().find(|field| field.def.name == "locked").map(|field| &field.input);
        assert!(matches!(locked, Some(Input::Toggle(Some(true)))), "the typed value is kept");
        match &form.outcome {
            Outcome::Failed(message) => assert!(message.contains("plugin"), "the reason is shown on the form: {message}"),
            _ => panic!("the refusal is shown on the form as a failed outcome"),
        }
        assert!(s.ui.toasts.iter().any(|toast| toast.detail.contains("plugin")), "the refusal is also toasted: {:?}", s.ui.toasts.iter().map(|t| &t.detail).collect::<Vec<_>>());
    }

    #[test]
    fn a_successful_apply_closes_the_dialog_after_the_change() {
        let mut s = footprint_properties();
        let depth = s.engine.as_ref().unwrap().undo_depth();
        apply(&mut s);
        assert!(s.palette.form.is_none(), "the dialog closes after a successful apply");
        assert!(!s.ui.palette_open);
        assert_eq!(s.engine.as_ref().unwrap().undo_depth(), depth + 1, "the change reached the engine");
    }
}
