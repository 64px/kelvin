use super::super::State;

pub(in crate::shell) fn drawing(s: &mut State) {
    s.begin_tour().expect("the practice board opens");
}

pub(in crate::shell) fn board(s: &mut State) {
    drawing(s);
    s.tour_show_board(true);
}

pub(in crate::shell) fn from_tabs(s: &mut State) {
    super::super::workspace::scenes::tabs(s);
    drawing(s);
}
