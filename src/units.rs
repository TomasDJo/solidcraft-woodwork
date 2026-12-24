//! Lengths in a design set to inches. Woodwork's own numbers are mm everywhere (the dialogs'
//! `"unit": "mm"` fields give mm whatever the design's units are); here is what still differs:
//! how a parameter's expression is written, the round sizes a new part starts at, the sizes in
//! a message, and what a release up to 0.8.0 remembered in inches.

use serde_json::{json, Map, Value};

const INCH: f64 = 25.4;

/// Whether `units` (`document.inspect`'s) are inches or feet.
pub fn imperial(units: &Value) -> bool {
    matches!(units.as_str(), Some("in" | "ft"))
}

fn round(v: f64) -> f64 {
    (v * 1e6).round() / 1e6
}

/// Whether a length is a whole number of `step`s (both in mm), but for the rounding of one that
/// was converted (`kit::ROUNDING`).
fn whole(mm: f64, step: f64) -> bool {
    (mm - (mm / step).round() * step).abs() < crate::kit::ROUNDING
}

/// A length in mm as a parameter's expression. With `inches` in inches; but a round number of
/// mm that is none of 64ths or thousandths of an inch, such as a 15 mm cam, is `15 mm` rather
/// than `0.590551 in`.
pub fn expression(mm: f64, inches: bool) -> String {
    let clean = whole(mm, INCH / 64.0) || whole(mm, INCH / 1000.0);
    match inches {
        true if !clean && whole(mm, 0.1) => format!("{} mm", (mm * 10.0).round() / 10.0),
        true => format!("{} in", round(mm / INCH)),
        false => format!("{} mm", round(mm)),
    }
}

/// A length in mm as a message gives it in inches, without the unit: `3 1/2`, else `0.197`.
fn shown(mm: f64) -> String {
    if !whole(mm, INCH / 64.0) {
        return format!("{}", (mm / INCH * 1e3).round() / 1e3);
    }
    let parts = (mm / INCH * 64.0).round() as u64;
    let (full, mut up, mut down) = (parts / 64, parts % 64, 64);
    while up > 0 && up % 2 == 0 {
        (up, down) = (up / 2, down / 2);
    }
    match (full, up) {
        (_, 0) => format!("{full}"),
        (0, _) => format!("{up}/{down}"),
        _ => format!("{full} {up}/{down}"),
    }
}

/// What may stand between two numbers that share one `mm`: `3 to 50 mm`, `140, 200 and 90 mm`.
const BETWEEN: [&str; 9] = [
    " to ", " or ", " and ", ", ", " x ", " × ", " + ", " → ", "-",
];

/// A message for a design in inches: every size it names in mm (`3 to 50 mm`) in inches. Names
/// between backticks stay as they are.
pub fn text(message: &str) -> String {
    sized(message, shown)
}

/// `text` for a cut list's notes: a size of 1/8 in or more as the list's rows give it, to
/// 1/32 in; a thinner one (edge tape, a thin kerf) as `text` does, as 1/32 would make 0.4, 0.8
/// and 1 mm alike.
pub fn listed(message: &str) -> String {
    sized(message, |mm| match mm >= INCH / 8.0 {
        true => crate::cutlist::inches(mm),
        false => shown(mm),
    })
}

/// `message` with each size in mm in inches, written by `shown`.
fn sized(message: &str, shown: fn(f64) -> String) -> String {
    let parts = message.split('`').enumerate();
    let parts = parts.map(|(i, part)| match i % 2 {
        0 => converted(part, shown),
        _ => part.to_string(),
    });
    parts.collect::<Vec<_>>().join("`")
}

fn converted(text: &str, shown: fn(f64) -> String) -> String {
    let (mut out, mut done, mut from) = (String::new(), 0, 0);
    while let Some(at) = text[from..].find(" mm").map(|i| i + from) {
        from = at + 3;
        if text[from..].starts_with(|c: char| c.is_alphanumeric()) {
            continue;
        }
        // the numbers before it, the last first: where each starts and ends, and its mm
        let (mut numbers, mut end) = (Vec::new(), at);
        loop {
            let before = &text[done..end];
            let digits = before.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
            let start = done + digits.len();
            let part_of_a_word = digits.ends_with(|c: char| c.is_alphanumeric() || c == '_');
            let Some(mm) = text[start..end]
                .parse::<f64>()
                .ok()
                .filter(|_| !part_of_a_word)
            else {
                break;
            };
            numbers.push((start, end, mm));
            match BETWEEN.iter().find(|s| digits.ends_with(**s)) {
                Some(s) => end = start - s.len(),
                None => break,
            }
        }
        for (start, end, mm) in numbers.iter().rev() {
            out += &text[done..*start];
            out += &shown(*mm);
            done = *end;
        }
        if !numbers.is_empty() {
            out += " in";
            done = from;
        }
    }
    out + &text[done..]
}

/// The sizes a new part starts at in a design in inches (the dialog hook's defaults): entry,
/// field, the field's default in mm and the round size in inches. `corner` is the Cabinet
/// dialog with a corner Shape, `blind` and `blind both` with one or two blind ends (#461). What
/// Woodwork settings give is in `settings::INCHES`.
#[rustfmt::skip]
pub const STARTS: [(&str, &str, f64, f64); 42] = [
    ("corner", "width", 900.0, 36.0),
    ("blind", "width", 1200.0, 48.0),
    ("blind both", "width", 1800.0, 72.0),
    ("cabinet", "width", 600.0, 24.0),
    ("cabinet", "return", 900.0, 36.0),
    ("cabinet", "depth", 560.0, 22.0),
    ("cabinet", "height", 720.0, 28.5),
    ("cabinet", "thickness", 18.0, 0.75),
    ("cabinet", "drawer_width", 500.0, 20.0),
    ("cabinet", "drawer_depth", 450.0, 18.0),
    ("cabinet", "rollout_spacer", 25.0, 1.0),
    ("drawers", "front", 140.0, 5.5),
    ("panel", "width", 50.0, 2.0),
    ("base", "caster_height", 100.0, 4.0),
    ("base", "kick_thickness", 6.0, 0.25),
    ("base", "timber_thickness", 48.0, 1.5),
    ("base", "timber_width", 98.0, 3.5),
    ("base", "frame_height", 70.0, 2.75),
    ("base", "thickness", 18.0, 0.75),
    ("base", "stiffener_spacing", 600.0, 24.0),
    ("worktop", "box_height", 120.0, 4.75),
    ("worktop", "opening_margin", 20.0, 0.75),
    ("worktop", "front_overhang", 40.0, 1.5),
    ("worktop", "dog_d", 20.0, 0.75),
    ("worktop", "dog_spacing", 96.0, 3.75),
    ("worktop", "zone_x", 100.0, 4.0),
    ("worktop", "zone_y", 100.0, 4.0),
    ("worktop", "zone_length", 800.0, 32.0),
    ("worktop", "zone_width", 400.0, 16.0),
    ("worktop", "cutout_length", 500.0, 20.0),
    ("worktop", "cutout_width", 400.0, 16.0),
    ("worktop", "cutout_x", 600.0, 24.0),
    ("worktop", "cutout_y", 300.0, 12.0),
    ("worktop", "rebate_width", 10.0, 0.375),
    ("worktop", "rebate_depth", 10.0, 0.375),
    ("worktop", "tool_width", 640.0, 25.0),
    ("worktop", "tool_depth", 540.0, 21.0),
    ("worktop", "tool_height", 300.0, 12.0),
    ("worktop", "tool_x", 600.0, 24.0),
    ("worktop", "tool_y", 300.0, 12.0),
    ("worktop", "tool_clearance", 3.0, 0.125),
    ("worktop", "wing_length", 600.0, 24.0),
];

/// The `STARTS` of `entry` with the dialog's `values`, sizes in mm: field, default, start.
fn starts<'a>(entry: &'a str, values: &Value) -> impl Iterator<Item = (&'a str, f64, f64)> {
    let corner = matches!(values["shape"].as_str(), Some("L-shaped" | "diagonal"));
    let width = match values["blind"].as_str() {
        _ if entry != "cabinet" => entry,
        _ if corner => "corner",
        Some("left" | "right") => "blind",
        Some("both") => "blind both",
        _ => entry,
    };
    (STARTS.iter())
        .filter(move |(of, field, ..)| *of == if *field == "width" { width } else { entry })
        .map(|&(_, field, mm, inches)| (field, mm, round(inches * INCH)))
}

/// Fills the dialog hook's `reply` for a new part in a design in inches: each size it says
/// nothing of starts at a round number of inches.
pub fn start(entry: &str, values: &Value, reply: &mut Value) {
    for (field, _, mm) in starts(entry, values) {
        if reply[field].get("default").is_none() {
            reply[field]["default"] = json!(mm);
        }
    }
}

/// The dialog's `values` as it shows them in a design in inches: the hook gets a field the user
/// did not touch at its default in mm, from before its own reply.
pub fn started(entry: &str, values: &Value) -> Value {
    let mut out = values.clone();
    for (field, default, mm) in starts(entry, values) {
        if values[field].as_f64() == Some(default) {
            out[field] = json!(mm);
        }
    }
    out
}

/// The bounds in mm of the fields that start at what a part remembers or measures: entry, field,
/// minimum, maximum, as the manifest has them (a test compares them). A base's were mm in every
/// release, Woodwork settings' are in `settings::table`.
#[rustfmt::skip]
const LIMITS: [(&str, &str, f64, f64); 44] = [
    ("cabinet", "blind_width", 0.0, 5000.0),
    ("cabinet", "rollout_height", 0.0, 400.0), ("cabinet", "rollout_spacer", 0.0, 100.0),
    ("cabinet", "width", 50.0, 5000.0), ("cabinet", "return", 50.0, 5000.0),
    ("cabinet", "depth", 50.0, 5000.0), ("cabinet", "height", 50.0, 5000.0),
    ("cabinet", "thickness", 3.0, 50.0), ("cabinet", "drawer_height", 0.0, 1000.0),
    ("cabinet", "drawer_width", 50.0, 5000.0), ("cabinet", "drawer_depth", 50.0, 5000.0),
    ("cabinet", "reveal", 0.5, 6.0), ("cabinet", "offset", -10000.0, 10000.0),
    ("drawers", "front", 10.0, 1000.0), ("worktop", "box_height", 25.0, 1000.0),
    ("worktop", "opening_margin", 0.0, 200.0), ("worktop", "front_overhang", 0.0, 5000.0),
    ("worktop", "back_overhang", 0.0, 5000.0), ("worktop", "left_overhang", 0.0, 5000.0),
    ("worktop", "right_overhang", 0.0, 5000.0), ("worktop", "dog_d", 5.0, 100.0),
    ("worktop", "dog_spacing", 76.2, 1000.0), ("worktop", "zone_x", 0.0, 10000.0),
    ("worktop", "zone_y", 0.0, 10000.0), ("worktop", "zone_length", 10.0, 10000.0),
    ("worktop", "zone_width", 10.0, 10000.0), ("worktop", "cutout_length", 10.0, 5000.0),
    ("worktop", "cutout_width", 10.0, 5000.0), ("worktop", "cutout_x", 0.0, 10000.0),
    ("worktop", "cutout_y", 0.0, 10000.0), ("worktop", "rebate_width", 1.0, 200.0),
    ("worktop", "rebate_depth", 1.0, 100.0), ("worktop", "tool_width", 10.0, 3000.0),
    ("worktop", "tool_depth", 10.0, 3000.0), ("worktop", "tool_height", 10.0, 2000.0),
    ("worktop", "tool_x", 0.0, 10000.0), ("worktop", "tool_y", 0.0, 10000.0),
    ("worktop", "tool_clearance", 0.0, 100.0), ("worktop", "bolt_x", 0.0, 2000.0),
    ("worktop", "bolt_y", 0.0, 2000.0), ("worktop", "wing_length", 10.0, 10000.0),
    ("worktop", "thickness", 3.0, 200.0), ("worktop", "stock_depth", 100.0, 5000.0),
    ("worktop", "stock_length", 300.0, 10000.0),
];

/// Brings each default in the dialog hook's `reply` to its field's nearest bound: 0.8.0 took
/// other sizes in inches (`stock_depth` 610 in, 3.93 in), and a parameter takes any. The field's
/// hint says so, after the one it has.
pub fn within(entry: &str, reply: &mut Value) {
    for (_, field, low, high) in LIMITS.iter().filter(|l| l.0 == entry) {
        let default = reply.get_mut(*field).and_then(|f| f.get_mut("default"));
        if let Some((default, mm)) = default.and_then(|d| d.as_f64().map(|mm| (d, mm))) {
            if !(*low..=*high).contains(&mm) {
                let bound = mm.clamp(*low, *high);
                *default = json!(bound);
                let side = if mm > *high {
                    "over the most"
                } else {
                    "under the least"
                };
                let was = format!(
                    "It was {} mm, {side} this field takes ({bound} mm): a run makes it that",
                    round(mm)
                );
                reply[*field]["hint"] = json!(match reply[*field]["hint"].as_str() {
                    Some(hint) => format!("{hint}. {was}"),
                    None => was,
                });
            }
        }
    }
}

/// The remembered values a release up to 0.8.0 kept in inches with `units: in`. Others were mm
/// in every unit: the reveal, a base's lift, a drawer stack's fronts.
#[rustfmt::skip]
const LENGTHS: [&str; 72] = [
    "width", "height", "depth", "return", "thickness", "offset", "plinth", "plinth_setback",
    "drawer_height", "drawer_width", "drawer_depth", "back_thickness", "drawer_thickness",
    "drawer_bottom", "drawer_side_height", "drawer_back_height", "tab_width", "runner_depth",
    "runner_play", "runner_pitch", "strip_thickness", "strip_height", "false_back", "sled_bottom",
    "cleat_height", "cleat_thickness", "wall_rail", "wall_rail_return", "joint_spacing",
    "joint_edge", "dowel_d", "dowel_length", "dado_depth", "cam_d", "cam_bolt", "finger_width",
    "groove_spacing", "groove_depth", "frame_width", "panel_thickness", "grip_gap",
    "box_height", "opening_margin", "rib_spacing_x", "rib_spacing_y", "front_overhang",
    "back_overhang", "left_overhang", "right_overhang", "dog_d", "dog_spacing", "zone_x", "zone_y",
    "zone_length", "zone_width", "cutout_length", "cutout_width", "cutout_x", "cutout_y",
    "rebate_width", "rebate_depth", "tool_width", "tool_depth", "tool_height", "tool_x", "tool_y",
    "tool_clearance", "bolt_x", "bolt_y", "wing_length", "stock_depth", "stock_length",
];

/// Brings remembered values to mm: `units` (up to 0.8.0: what their lengths are in) goes, and a
/// part made in inches keeps `unit: in`, what its expressions are written in. Values without
/// `units` are in mm already.
pub fn to_mm(values: &mut Map<String, Value>) {
    if values.remove("units") != Some(json!("in")) {
        return;
    }
    let convert = |values: &mut Map<String, Value>| {
        for key in LENGTHS {
            if let Some(inches) = values.get(key).and_then(Value::as_f64) {
                values.insert(key.into(), json!(round(inches * INCH)));
            }
        }
    };
    convert(values);
    if let Some(defaults) = values.get_mut("_defaults").and_then(Value::as_object_mut) {
        convert(defaults);
    }
    values.insert("unit".into(), json!("in"));
}

/// Brings what a release up to 0.8.0 left in the design to mm as it is read: `reply` is
/// `command`'s. A cabinet's own params are `edit::migrate`'s; here are its panels, the worktops
/// and the files the dialogs read.
pub fn remembered(command: &str, reply: &mut Value) {
    if command == "_get_blob" {
        let units = reply.get("units").cloned();
        let shown = reply.get_mut("shown").and_then(Value::as_object_mut);
        match (shown, units) {
            // Edit's file: `units` stands beside its values
            (Some(shown), Some(units)) => {
                shown.insert("units".into(), units);
                to_mm(shown);
                let unit = shown.remove("unit");
                if let Some(all) = reply.as_object_mut() {
                    all.remove("units");
                    all.extend(unit.map(|u| ("unit".to_string(), u)));
                }
            }
            _ => reply.as_object_mut().into_iter().for_each(to_mm),
        }
    }
    if command != "component.metadata" {
        return;
    }
    let Some(ours) = reply["metadata"].get_mut(crate::edit::KEY) else {
        return;
    };
    let cabinet = matches!(ours["entry"].as_str(), Some("cabinet" | "corner"));
    let own = ours.get_mut("params").filter(|_| !cabinet);
    own.and_then(Value::as_object_mut)
        .into_iter()
        .for_each(to_mm);
    for list in ["extras", "panels"] {
        let all = ours.get_mut(list).and_then(Value::as_array_mut);
        for panel in all.into_iter().flatten() {
            // (a panel of the first releases is its params)
            let panel = match list {
                "extras" => &mut panel["params"],
                _ => panel,
            };
            panel.as_object_mut().into_iter().for_each(to_mm);
        }
    }
}

/// A test's values given in inches, as the dialog gives them in a design set to inches: in mm,
/// with the unit.
#[cfg(test)]
pub fn inches(mut values: Value) -> Value {
    values["units"] = json!("in");
    values.as_object_mut().into_iter().for_each(to_mm);
    values
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The manifest's entries, from `manifest/entries/` (#465), as `{"runtime": {"entries": [..]}}`.
    fn manifest() -> Value {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/manifest/entries");
        let entries: Vec<Value> = std::fs::read_dir(dir)
            .unwrap()
            .map(|f| {
                serde_json::from_str(&std::fs::read_to_string(f.unwrap().path()).unwrap()).unwrap()
            })
            .collect();
        serde_json::json!({"runtime": {"entries": entries}})
    }

    #[test]
    fn an_inch_designs_parameters_are_clean() {
        for (mm, inches) in [
            (609.6, "24 in"),
            (723.9, "28.5 in"),
            (19.05, "0.75 in"),
            (7.9375, "0.3125 in"),
            (5.9944, "0.236 in"), // typed so
            (100.0, "100 mm"),
            (15.0, "15 mm"),
            (100.0000032, "100 mm"), // 3.937008 in
            (333.333333, "13.12336 in"),
        ] {
            assert_eq!(expression(mm, true), inches);
        }
        assert_eq!(expression(609.6, false), "609.6 mm");
    }

    #[test]
    fn the_limits_are_the_fields() {
        let manifest = manifest();
        let mut fields = Vec::new();
        for entry in manifest["runtime"]["entries"].as_array().unwrap() {
            let name = entry["name"].as_str().unwrap();
            let all = entry["input_schema"]["properties"].as_object().unwrap();
            for (key, field) in all.iter().filter(|f| f.1["type"] == "number") {
                if ["cabinet", "drawers", "worktop"].contains(&name) {
                    let bound = |b: &str| field[b].as_f64().unwrap();
                    fields.push((name, key.as_str(), bound("minimum"), bound("maximum")));
                }
            }
        }
        let sorted = |mut all: Vec<(_, _, _, _)>| {
            all.sort_by_key(|l: &(&str, &str, f64, f64)| (l.0.to_string(), l.1.to_string()));
            format!("{all:?}")
        };
        assert_eq!(sorted(LIMITS.to_vec()), sorted(fields));
    }

    #[test]
    fn a_cut_lists_note_rounds_to_32nds_from_an_eighth_up() {
        // a thin tape or kerf keeps its decimals: at 1/32 0.4, 0.8 and 1 mm would read alike
        assert_eq!(
            listed("4 mm kerf, 10 mm trim, 2440 × 1220 mm sheets"),
            "5/32 in kerf, 13/32 in trim, 96 1/16 × 48 1/32 in sheets"
        );
        assert_eq!(
            listed("0.4 mm tape, 1 mm tape, 3 mm kerf"),
            "0.016 in tape, 0.039 in tape, 0.118 in kerf"
        );
    }

    #[test]
    fn a_message_names_its_sizes_in_inches() {
        for (mm, inches) in [
            (
                "thickness must be 3 to 50 mm",
                "thickness must be 0.118 to 1.969 in",
            ),
            ("at least 101.6 mm", "at least 4 in"),
            ("such as 88.9 or 120.65 mm", "such as 3 1/2 or 4 3/4 in"),
            (
                "drawer 2 127 → 139.7 mm, 2 open",
                "drawer 2 5 → 5 1/2 in, 2 open",
            ),
            ("0 (off) or 25.4 mm or more", "0 (off) or 1 in or more"),
            ("`18 mm side` is 19.05 mm", "`18 mm side` is 3/4 in"),
            ("no sizes, 3 doors", "no sizes, 3 doors"),
            ("M6 mm, 5 mmx", "M6 mm, 5 mmx"),
        ] {
            assert_eq!(text(mm), inches);
            assert_eq!(text(inches), inches, "a second time changes nothing");
        }
    }

    #[test]
    fn the_manifest_starts_where_the_table_says() {
        let manifest = manifest();
        for (entry, field, mm, inches) in STARTS {
            if ["corner", "blind", "blind both"].contains(&entry) {
                continue; // the Cabinet dialog's conditional defaults
            }
            let entries = manifest["runtime"]["entries"].as_array().unwrap();
            let of = entries.iter().find(|e| e["name"] == entry).unwrap();
            let field = &of["input_schema"]["properties"][field];
            assert_eq!(field["default"].as_f64(), Some(mm), "{entry} {field}");
            let bounds = field["minimum"].as_f64().unwrap()..=field["maximum"].as_f64().unwrap();
            assert!(bounds.contains(&(inches * INCH)), "{entry} {field}");
        }
    }

    #[test]
    fn a_new_part_starts_at_round_inches() {
        let mut reply = json!({"thickness": {"default": 12.7}});
        start("cabinet", &json!({"shape": "box"}), &mut reply);
        assert_eq!(reply["width"]["default"], 609.6);
        assert_eq!(reply["height"]["default"], 723.9);
        assert_eq!(reply["thickness"]["default"], 12.7); // the settings' stays
        let corner = json!({"shape": "L-shaped", "width": 900, "depth": 500});
        let mut reply = json!({});
        start("cabinet", &corner, &mut reply);
        assert_eq!(reply["width"]["default"], 914.4);
        let now = started("cabinet", &corner);
        assert_eq!((&now["width"], &now["depth"]), (&json!(914.4), &json!(500)));
        for (blind, width) in [("left", 1219.2), ("both", 1828.8)] {
            let mut reply = json!({});
            start(
                "cabinet",
                &json!({"shape": "box", "blind": blind}),
                &mut reply,
            );
            assert_eq!(reply["width"]["default"], width);
        }
    }

    #[test]
    fn what_0_8_0_kept_in_inches_reads_in_mm() {
        let mut worktop = json!({"metadata": {crate::edit::KEY: {"entry": "worktop",
            "params": {"units": "in", "thickness": 1.5, "dog_spacing": 3, "_sheet": [2420.0, 1200.0]}}}});
        remembered("component.metadata", &mut worktop);
        let params = &worktop["metadata"][crate::edit::KEY]["params"];
        assert_eq!(
            params,
            &json!({"unit": "in", "thickness": 38.1, "dog_spacing": 76.2, "_sheet": [2420.0, 1200.0]})
        );
        // a cabinet's filler; its own params are `edit::migrate`'s
        let filler = json!({"entry": "panel", "params": {"units": "in", "width": 2.0}});
        let mut cabinet = json!({"metadata": {crate::edit::KEY: {"entry": "cabinet",
            "params": {"units": "in", "width": 24}, "extras": [filler]}}});
        remembered("component.metadata", &mut cabinet);
        let ours = &cabinet["metadata"][crate::edit::KEY];
        assert_eq!(ours["params"]["width"], 24);
        assert_eq!(
            ours["extras"][0]["params"],
            json!({"unit": "in", "width": 50.8})
        );
        // Edit's file, and a file of a part made in mm
        let mut file = json!({"units": "in", "shown": {"drawer_height": 5.5, "doors": 1}});
        remembered("_get_blob", &mut file);
        assert_eq!(
            file,
            json!({"unit": "in", "shown": {"drawer_height": 139.7, "doors": 1}})
        );
        let mut file = json!({"units": "mm", "thickness": 38});
        remembered("_get_blob", &mut file);
        assert_eq!(file, json!({"thickness": 38}));
        remembered("_get_blob", &mut file);
        assert_eq!(file, json!({"thickness": 38}));
    }
}
