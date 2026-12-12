use super::*;

pub fn sheet_scene_at(s: &mut State, at: [f64; 2], points_per_mm: f64) {
    use kelvin_engine::sch::items::LineLayer;
    use kelvin_engine::sch::screen::SchItem;
    s.set_view(View::Schematic);
    let target = V2::new((at[0] * 1e4) as i32, (at[1] * 1e4) as i32);
    let symbol = s.engine.as_ref().and_then(|engine| {
        let design = engine.design();
        let document = crate::shell::palette::form::sheet_of(s).0?;
        let sheet = design.screen(design.document(&document).unwrap());
        let ends: Vec<V2> = sheet.items.iter().flat_map(|item| match item {
            SchItem::Line(line) if line.layer == LineLayer::Wire => vec![line.start, line.end],
            _ => Vec::new(),
        }).collect();
        sheet.items.iter().filter_map(|item| match item {
            SchItem::Symbol(symbol) => {
                let wired = kelvin_engine::sch::wires::connection_points(item, &sheet.lib_symbols).into_iter().filter(|pin| ends.contains(pin)).count();
                (wired >= 2).then_some((symbol.uuid, symbol.position))
            }
            _ => None,
        }).min_by_key(|(_, position)| {
            let dx = i64::from(position.x - target.x);
            let dy = i64::from(position.y - target.y);
            dx * dx + dy * dy
        })
    });
    let Some((id, position)) = symbol else {
        eprintln!("kelvin: scene set-up craft-rubber: no wired symbol near the target");
        s.canvases[super::super::SHEET].jump_to(([at[0] * 1e4, at[1] * 1e4], points_per_mm * 1e-4));
        return;
    };
    s.canvases[super::super::SHEET].jump_to(([f64::from(position.x), f64::from(position.y)], points_per_mm * 1e-4));
    s.set_selection([id].into_iter().collect());
    let from = screen(s, position);
    s.ui.pointer = Some(from);
    s.run(Action::Move);
    edit::moved(s, screen(s, position + V2::new(6 * 12_700, 4 * 12_700)), rune::Mods::default());
}

pub fn offset_scene(s: &mut State, from: [f32; 2], to: [f32; 2]) {
    start_offset(s);
    measure::click(s, from, Mods::default());
    measure::click(s, to, Mods::default());
}

pub fn microwave_line_scene(s: &mut State, from: [f32; 2], to: [f32; 2]) {
    microwave_line::click(s, from, Mods::default());
    microwave_line::moved(s, to, Mods::default());
}
