use super::*;

#[test]
fn each_entry_of_the_gerber_viewer_runs_a_command_and_the_inert_entries_are_common_actions_of_other_streams() {
    let mut s = State::blank();
    s.ui.view = View::Gerber;
    let inert: Vec<&str> = groups(&s, "")
        .into_iter()
        .flat_map(|group| group.hits)
        .filter_map(|hit| match hit.target {
            Target::Menu(name) if name.contains('.') => Some(name),
            _ => None,
        })
        .collect();
    let gerber_own: Vec<&&str> = inert.iter().filter(|name| name.starts_with("gerbview.")).collect();
    assert!(gerber_own.is_empty(), "entries of the viewer that no command runs: {gerber_own:?}");
    crate::shell::gap_list::check(
        "entries of the menu bar of the Gerber viewer that no command runs (palette/menubar.rs)",
        &[],
        &inert,
    );
}
