use std::collections::BTreeMap;

use serde_json::{Value, json};

pub const VERBS: &str = "class, width, ripup, route, pour, place, lock, unlock";

const HEADER: &str = r##"const out = [];
const pick = (globs) => { const tests = globs.map(g => new RegExp("^" + g.replace(/[.+?^${}()|[\]\\]/g, "\\$&").replace(/\*/g, ".*") + "$")); return name => tests.some(t => t.test(name)); };
const copper = (kinds, nets) => { const ok = nets === "all" ? () => true : pick(nets); return kinds.flatMap(kind => [...kelvin.find({kind, fields: ["id", "net"], limit: 1000000})]).filter(row => ok(row.net)).map(row => row.id); };
const parts = (refs) => refs.map(ref => { const part = [...kelvin.find({kind: "part", ref, fields: ["id", "x", "y"]})][0]; if (!part) throw new Error("no part " + ref); return part; });
"##;

const CLASS: &str = r##"kelvin.setup({net_classes: @CLASS@});
out.push("class " + @NAME@);
"##;

const WIDTH: &str = r##"{ const ids = copper(["track"], @NETS@); if (ids.length) kelvin.apply("board_item.set_track_via_properties", {selection: ids, width: mm(@WIDTH@)}); out.push("width " + ids.length + " tracks"); }
"##;

const RIPUP: &str = r##"{ const ids = copper(["track", "via"], @NETS@); if (ids.length) kelvin.apply("item.delete", {ids}); out.push("ripup " + ids.length + " tracks and vias"); }
"##;

const ROUTE: &str = r##"{ const done = kelvin.apply("board.autoroute", @ARGS@); out.push(done.output?.[0] ?? done); }
"##;

const POUR: &str = r##"out.push(kelvin.board.pour(@SPEC@));
"##;

const PLACE: &str = r##"{ const [part] = parts([@REF@]); kelvin.apply("board_item.move_exact", {ids: [part.id], dx: mm(@X@ - part.x), dy: mm(@Y@ - part.y), angle: @TURN@, anchor: "item"}); out.push("place " + @REF@); }
"##;

const LOCK: &str = r##"kelvin.apply("board_item.lock", {ids: parts(@REFS@).map(part => part.id), mode: @MODE@});
out.push(@MODE@ + " " + @REFS@.join(","));
"##;

fn usage(verb: &str) -> &'static str {
    match verb {
        "class" => "class NAME [w=mm] [clr=mm] [via=DIAMETER/DRILL] [nets=A,B]",
        "width" => "width NETS w=mm",
        "ripup" => "ripup NETS|all",
        "route" => "route [NETS|all] [max=seconds]",
        "pour" => "pour NET layers=F.Cu,B.Cu [clr=mm]",
        "place" => "place REF at=X,Y [turn=degrees]",
        _ => "lock REFS, or unlock REFS",
    }
}

struct Statement<'a> {
    number: usize,
    verb: &'a str,
    words: Vec<&'a str>,
    keys: BTreeMap<&'a str, &'a str>,
}

impl Statement<'_> {
    fn fail(&self, problem: impl std::fmt::Display) -> String {
        format!("do: dsl line {}: {problem}. Use: {}", self.number, usage(self.verb))
    }

    fn only(&self, allowed: &[&str]) -> Result<(), String> {
        match self.keys.keys().find(|key| !allowed.contains(key)) {
            Some(key) => Err(self.fail(format!("{} has no {key}=", self.verb))),
            None => Ok(()),
        }
    }

    fn number(&self, key: &str) -> Result<Option<f64>, String> {
        let Some(text) = self.keys.get(key) else { return Ok(None) };
        match text.parse::<f64>() {
            Ok(value) if value.is_finite() && value >= 0.0 => Ok(Some(value)),
            _ => Err(self.fail(format!("{key}= is a length in mm, 0 or more, not {text:?}"))),
        }
    }

    fn list(&self, text: &str) -> Vec<String> {
        text.split(',').filter(|part| !part.is_empty()).map(str::to_owned).collect()
    }

    fn targets(&self) -> Result<Value, String> {
        match self.words.as_slice() {
            ["all"] => Ok(json!("all")),
            [names] if !self.list(names).is_empty() => Ok(json!(self.list(names))),
            _ => Err(self.fail("name nets, comma separated, or all")),
        }
    }

    fn one(&self, what: &str) -> Result<&str, String> {
        match self.words.as_slice() {
            [word] => Ok(*word),
            _ => Err(self.fail(format!("name one {what}"))),
        }
    }
}

fn fill(template: &str, values: &[(&str, Value)]) -> String {
    template
        .split('@')
        .enumerate()
        .map(|(at, piece)| if at % 2 == 0 { piece.to_owned() } else { values.iter().find(|(key, _)| *key == piece).map_or_else(String::new, |(_, value)| value.to_string()) })
        .collect()
}

fn emit(statement: &Statement) -> Result<String, String> {
    match statement.verb {
        "class" => {
            statement.only(&["w", "clr", "via", "nets"])?;
            let name = statement.one("class")?;
            let mut class = json!({"name": name});
            for (key, field) in [("w", "track_mm"), ("clr", "clearance_mm")] {
                if let Some(value) = statement.number(key)? {
                    class[field] = json!(value);
                }
            }
            if let Some(via) = statement.keys.get("via") {
                let sizes = via.split_once('/').and_then(|(diameter, drill)| Some((diameter.parse::<f64>().ok()?, drill.parse::<f64>().ok()?)));
                let Some((diameter, drill)) = sizes.filter(|(diameter, drill)| *drill > 0.0 && diameter > drill) else { return Err(statement.fail("via= is DIAMETER/DRILL in mm, the drill smaller than the diameter")) };
                class["via_mm"] = json!(diameter);
                class["via_drill_mm"] = json!(drill);
            }
            let patterns: Vec<Value> = statement.keys.get("nets").map(|nets| statement.list(nets)).unwrap_or_default().into_iter().map(|pattern| json!({"pattern": pattern, "netclass": name})).collect();
            Ok(fill(CLASS, &[("CLASS", json!({"classes": [class], "patterns": patterns})), ("NAME", json!(name))]))
        }
        "width" => {
            statement.only(&["w"])?;
            let width = statement.number("w")?.filter(|width| *width > 0.0).ok_or_else(|| statement.fail("give w=, the track width in mm"))?;
            Ok(fill(WIDTH, &[("NETS", statement.targets()?), ("WIDTH", json!(width))]))
        }
        "ripup" => {
            statement.only(&[])?;
            Ok(fill(RIPUP, &[("NETS", statement.targets()?)]))
        }
        "route" => {
            statement.only(&["max"])?;
            let mut args = json!({"retry": true});
            if let Some(seconds) = statement.number("max")?.filter(|seconds| *seconds >= 1.0) {
                args["max_seconds"] = json!(seconds.round());
            } else if statement.keys.contains_key("max") {
                return Err(statement.fail("max= is whole seconds, 1 or more"));
            }
            if !statement.words.is_empty() && statement.words != ["all"] {
                args["nets"] = statement.targets()?;
            }
            Ok(fill(ROUTE, &[("ARGS", args)]))
        }
        "pour" => {
            statement.only(&["layers", "clr"])?;
            let net = statement.one("net")?;
            let layers = statement.keys.get("layers").map(|layers| statement.list(layers)).filter(|layers| !layers.is_empty()).ok_or_else(|| statement.fail("give layers=, such as layers=F.Cu,B.Cu"))?;
            let mut spec = json!({"net": net, "layers": layers});
            if let Some(clearance) = statement.number("clr")? {
                spec["clearance_mm"] = json!(clearance);
            }
            Ok(fill(POUR, &[("SPEC", spec)]))
        }
        "place" => {
            statement.only(&["at", "turn"])?;
            let reference = statement.one("part")?;
            let at = statement.keys.get("at").and_then(|at| at.split_once(',')).and_then(|(x, y)| Some((x.parse::<f64>().ok()?, y.parse::<f64>().ok()?))).filter(|(x, y)| x.is_finite() && y.is_finite());
            let Some((x, y)) = at else { return Err(statement.fail("give at=X,Y in mm")) };
            let turn = match statement.keys.get("turn") {
                None => 0.0,
                Some(turn) => turn.parse::<f64>().ok().filter(|turn| turn.is_finite()).ok_or_else(|| statement.fail("turn= is degrees"))?,
            };
            Ok(fill(PLACE, &[("REF", json!(reference)), ("X", json!(x)), ("Y", json!(y)), ("TURN", json!(turn))]))
        }
        _ => {
            statement.only(&[])?;
            let refs = statement.one("list of parts, comma separated").map(|refs| statement.list(refs))?;
            Ok(fill(LOCK, &[("REFS", json!(refs)), ("MODE", json!(statement.verb))]))
        }
    }
}

pub fn compile(text: &str) -> Result<String, String> {
    let mut body = String::from(HEADER);
    let mut statements = 0;
    for (index, line) in text.lines().enumerate() {
        for piece in line.split(';') {
            let piece = piece.trim();
            if piece.is_empty() || piece.starts_with('#') {
                continue;
            }
            let mut words = Vec::new();
            let mut keys = BTreeMap::new();
            let mut tokens = piece.split_whitespace();
            let verb = tokens.next().unwrap_or_default();
            for token in tokens {
                match token.split_once('=') {
                    Some((key, value)) if keys.insert(key, value).is_none() => {}
                    Some((key, _)) => return Err(format!("do: dsl line {}: {key}= is given twice", index + 1)),
                    None => words.push(token),
                }
            }
            let verb = VERBS.split(", ").find(|known| *known == verb).ok_or_else(|| format!("do: dsl line {}: {verb:?} is not a verb; the verbs are {VERBS}", index + 1))?;
            body.push_str(&emit(&Statement { number: index + 1, verb, words, keys })?);
            statements += 1;
        }
    }
    if statements == 0 {
        return Err(format!("do: dsl has no statement; write one per line, such as {}", usage("route")));
    }
    body.push_str("return out.length === 1 ? out[0] : out;\n");
    Ok(body)
}

#[cfg(test)]
mod tests {
    use super::compile;

    #[test]
    fn an_error_names_the_line_and_the_form_to_use() {
        for (text, wanted) in [
            ("route all\nwidth VM", "line 2: give w=, the track width in mm. Use: width NETS w=mm"),
            ("pour GND", "line 1: give layers=, such as layers=F.Cu,B.Cu. Use: pour NET layers=F.Cu,B.Cu [clr=mm]"),
            ("route all; fly U1", "line 1: \"fly\" is not a verb; the verbs are class, width"),
            ("class Power w=0.5 w=0.6", "line 1: w= is given twice"),
            ("class Power via=0.3/0.4", "via= is DIAMETER/DRILL in mm, the drill smaller"),
            ("place R1 at=4", "give at=X,Y in mm"),
            ("# only a note\n", "dsl has no statement"),
        ] {
            let error = compile(text).unwrap_err();
            assert!(error.contains(wanted), "{text:?}: {error}");
        }
    }

    #[test]
    fn a_net_name_stays_data_in_the_script() {
        let code = compile("ripup a\"b\\c").unwrap();
        assert!(code.contains(r#"["a\"b\\c"]"#), "{code}");
    }
}
