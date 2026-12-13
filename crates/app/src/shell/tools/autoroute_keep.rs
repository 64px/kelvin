use super::autoroute_panel;
use crate::shell::{State, feedback::Kind};
use kelvin_engine::{
    core::Call,
    geom::{V2, box2::Box2I},
};
use serde_json::{Value, json};

pub(super) fn arm(s: &mut State) {
    if let Some(review) = s.tools.autoroute.review.as_mut().filter(|r| !r.done.shoved()) {
        review.drawing = true;
        s.say(Kind::Info, "Keep area", "Drag a box around the routes to keep.");
    }
}

pub(super) fn select(s: &mut State, from: V2, to: V2) {
    let Some(review) = s.tools.autoroute.review.as_mut() else { return };
    review.drawing = false;
    let Some(engine) = s.engine.as_ref() else { return };
    let mut area = Box2I::default();
    area.compute(&[from, to]);
    review.ticked = review
        .done
        .entries()
        .iter()
        .filter(|entry| entry.inside(engine.design().pcb(), &area))
        .map(|entry| entry.net_name.clone())
        .collect();
    review.area = Some(area);
}

pub(super) fn reroute(s: &mut State, retry: Option<(String, f64)>) {
    let Some(mut review) = s.tools.autoroute.review.take() else { return };
    let mut accept = json!({"run_id":review.done.output()["run_id"],"mode":"keep_and_reroute","keep_nets":review.ticked});
    if let Some(boxes) = accept_regions(review.area) {
        accept["keep_regions_mm"] = boxes;
    }
    if !s.engine.as_mut().is_some_and(|engine| engine.hand_over_autorouted(review.done)) {
        return s.say(Kind::Refusal { near: None }, "Autoroute", "The board changed. Run again.");
    }
    if let Err(error) = s.engine_apply(Call {
        command: "board.autoroute_accept".into(),
        args: accept,
    }) {
        if let Some(done) = s.engine.as_mut().and_then(|engine| engine.take_back_autorouted()) {
            review.done = done;
            s.tools.autoroute.review = Some(review);
        }
        return s.say(Kind::Refusal { near: None }, "Not done", error);
    }
    let mut options = s.tools.autoroute.options.clone();
    let mut nets = s.last_output["reroute_nets"].clone();
    if let Some((net, width)) = retry {
        options.intent.set(&net, "width_mm", json!(width));
        nets = json!([net]);
    }
    if nets.as_array().is_none_or(Vec::is_empty) {
        return s.say(Kind::HiddenEdit { undo: true }, "Autoroute", "Kept the selected routes.");
    }
    let mut args = options.arguments(&[]);
    if let Some(object) = args.as_object_mut() {
        object.remove("items");
    }
    args["nets"] = nets;
    args["keep_nets"] = s.last_output["kept"].clone();
    if let Some(boxes) = accept_regions(review.area) {
        args["keep_regions_mm"] = boxes;
    }
    autoroute_panel::launch(s, args);
}

fn accept_regions(area: Option<Box2I>) -> Option<Value> {
    area.map(|a| json!([([a.left(), a.top(), a.right(), a.bottom()].map(|v| f64::from(v) / 1e6))]))
}
