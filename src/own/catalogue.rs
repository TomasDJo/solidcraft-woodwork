//! Woodwork's own hardware items and boards (#496): the measurements it builds with, listed in
//! Hardware and Own materials so the user can edit or copy them. They live here, not in user
//! storage: an edited one is saved there under the same name and replaces this one.
//! The numbers are today's constants (`fittings`, `hardware`, `joint`, `base`); the geometry
//! reads them from the item in #497 to #502.

use serde_json::{json, Value};

/// A measurement of a hardware item: key, the dialog's title, the types that have it, and its
/// bounds in mm. Its default is the built-in item's of each type.
pub const MEASURES: [(&str, &str, &[&str], f64, f64); 35] = [
    ("cup_d", "Cup diameter", &["Hinge"], 20.0, 40.0),
    ("cup_depth", "Cup depth", &["Hinge"], 8.0, 16.0),
    ("boring", "Boring distance", &["Hinge"], 2.0, 10.0),
    (
        "cup_from_end",
        "Cups from door end",
        &["Hinge"],
        50.0,
        300.0,
    ),
    (
        "plate_setback",
        "Plate holes behind front",
        &["Hinge"],
        20.0,
        60.0,
    ),
    ("plate_t", "Plate thickness", &["Hinge"], 0.0, 20.0),
    ("plate_d", "Plate depth", &["Hinge"], 20.0, 60.0),
    ("plate_h", "Plate height", &["Hinge"], 20.0, 80.0),
    ("arm_l", "Arm length", &["Hinge"], 30.0, 80.0),
    ("overlay", "Overlay", &["Hinge"], 0.0, 25.0),
    ("side_clear", "Side clearance", &[SLIDE], 5.0, 20.0),
    ("behind", "Room behind", &[SLIDE], 0.0, 50.0),
    ("recess", "Recess", &[SLIDE], 5.0, 25.0),
    // an undermount slide's (#477)
    ("narrower", "Box narrower by", &[SLIDE], 20.0, 200.0),
    ("shorter", "Box shorter by", &[SLIDE], 0.0, 100.0),
    ("hole_height", "Side hole height", &[SLIDE], -8.0, 100.0),
    ("first_hole", "First hole", &[SLIDE], 20.0, 100.0),
    ("hole_pitch", "Hole spacing", &[SLIDE], 16.0, 64.0),
    ("pin_d", "Pin diameter", &["Shelf pin"], 3.0, 8.0),
    ("pin_setback", "Row setback", &["Shelf pin"], 20.0, 100.0),
    ("pin_pitch", "Hole spacing", &["Shelf pin"], 16.0, 64.0),
    (
        "strip_w",
        "Strip width",
        &["Shelf pilaster strip"],
        10.0,
        30.0,
    ),
    (
        "strip_t",
        "Strip thickness",
        &["Shelf pilaster strip"],
        3.0,
        10.0,
    ),
    ("clip_out", "Clip reach", &["Shelf clip"], 4.0, 20.0),
    ("clip_h", "Clip height", &["Shelf clip"], 3.0, 15.0),
    (
        "screw_d",
        "Screw hole",
        &["Knob", "Pull", "Caster"],
        2.0,
        8.0,
    ),
    ("spacing", "Hole spacing", &["Pull"], 32.0, 1200.0),
    ("leg_d", "Leg diameter", &["Adjustable leg"], 20.0, 80.0),
    ("leg_inset", "Leg inset", &["Adjustable leg"], 20.0, 150.0),
    ("plate", "Plate", &["Caster"], 40.0, 150.0),
    (
        "plate_screws",
        "Plate screws apart",
        &["Caster"],
        20.0,
        140.0,
    ),
    ("wheel_d", "Wheel diameter", &["Caster"], 25.0, 150.0),
    ("least_plinth", "Least plinth", &["Caster"], 30.0, 200.0),
    (
        "clearance",
        "Clearance hole",
        &["Confirmat screw", "Screw"],
        3.0,
        10.0,
    ),
    (
        "pilot",
        "Pilot hole",
        &["Confirmat screw", "Screw"],
        2.0,
        7.0,
    ),
];

/// The measurements a few types share with `MEASURES`' bounds of their own: a pocket screw's
/// length and the connector bolt's holes.
pub const MORE: [(&str, &str, &[&str], f64, f64); 4] = [
    (
        "length",
        "Length",
        &["Confirmat screw", "Screw", "Pocket screw"],
        20.0,
        80.0,
    ),
    ("bolt_hole", "Bolt hole", &["Connector bolt"], 6.0, 12.0),
    (
        "counterbore",
        "Counterbore",
        &["Connector bolt"],
        12.0,
        30.0,
    ),
    (
        "counterbore_depth",
        "Counterbore depth",
        &["Connector bolt"],
        2.0,
        15.0,
    ),
];

pub const SLIDE: &str = "Drawer slide";

/// The side-mount and undermount slide lengths in mm (`hardware::SLIDES`, `UNDER`, the mm ones).
const SIDE_LENGTHS: [f64; 11] = [
    200.0, 250.0, 270.0, 300.0, 350.0, 400.0, 450.0, 500.0, 550.0, 600.0, 650.0,
];
const UNDER_LENGTHS: [f64; 9] = [
    250.0, 270.0, 300.0, 350.0, 400.0, 450.0, 500.0, 550.0, 600.0,
];

/// Every measurement: `MEASURES` and `MORE`.
pub fn measures() -> impl Iterator<
    Item = &'static (
        &'static str,
        &'static str,
        &'static [&'static str],
        f64,
        f64,
    ),
> {
    MEASURES.iter().chain(MORE.iter())
}

/// An item of Woodwork's: no size, maker or price.
fn item(name: &str, kind: &str, measures: Value) -> Value {
    let mut item = json!({"name": name, "type": kind, "size": "", "maker": "", "article": "",
        "price": 0.0, "store": "", "link": ""});
    for (key, value) in measures.as_object().into_iter().flatten() {
        item[key.as_str()] = value.clone();
    }
    item
}

fn slide(name: &str, fitting: &str, extension: &str) -> Value {
    let measures = match fitting {
        "under" => json!({"fitting": "under", "extension": extension, "lengths": UNDER_LENGTHS,
            "recess": 13.0, "behind": 3.0, "narrower": 42.0, "shorter": 0.0,
            "hole_height": 14.5, "holes": []}),
        _ => json!({"fitting": "side", "extension": extension, "lengths": SIDE_LENGTHS,
            "side_clear": 12.7, "behind": 3.0, "first_hole": 37.0, "hole_pitch": 32.0}),
    };
    item(name, SLIDE, measures)
}

/// Woodwork's hardware items, in the order Hardware lists them.
pub fn builtins() -> Vec<Value> {
    vec![
        item(
            "Hinge, 35 mm cup",
            "Hinge",
            json!({"cup_d": 35.0, "cup_depth": 13.0, "boring": 5.0, "cup_from_end": 100.0,
                "plate_setback": 37.0, "plate_t": 8.5, "plate_d": 40.0, "plate_h": 48.0,
                "arm_l": 52.0, "overlay": 0.0}),
        ),
        slide("Drawer slide, partial extension", "side", "partial"),
        slide("Drawer slide, full extension", "side", "full"),
        slide("Drawer slide, over-travel", "side", "over"),
        slide(
            "Drawer slide, undermount partial extension",
            "under",
            "partial",
        ),
        slide("Drawer slide, undermount full extension", "under", "full"),
        item(
            "Shelf pin, 5 mm",
            "Shelf pin",
            json!({"pin_d": 5.0, "pin_setback": 37.0, "pin_pitch": 32.0}),
        ),
        item(
            "Shelf pilaster strip",
            "Shelf pilaster strip",
            json!({"strip_w": 16.0, "strip_t": 5.0}),
        ),
        item(
            "Shelf clip",
            "Shelf clip",
            json!({"clip_out": 10.0, "clip_h": 6.0}),
        ),
        item("Knob", "Knob", json!({"screw_d": 5.0})),
        item(
            "Pull, 128 mm",
            "Pull",
            json!({"spacing": 128.0, "screw_d": 5.0}),
        ),
        item(
            "Adjustable leg",
            "Adjustable leg",
            json!({"leg_d": 40.0, "leg_inset": 50.0}),
        ),
        item(
            "Caster, locking",
            "Caster",
            json!({"plate": 80.0, "plate_screws": 60.0, "screw_d": 4.0, "wheel_d": 75.0,
                "least_plinth": 50.0}),
        ),
        item(
            "Confirmat screw, 7 x 50 mm",
            "Confirmat screw",
            json!({"clearance": 7.0, "pilot": 5.0, "length": 50.0}),
        ),
        item(
            "Screw, 4 x 50 mm",
            "Screw",
            json!({"clearance": 4.5, "pilot": 3.0, "length": 50.0}),
        ),
        item(
            "Pocket screw, 32 mm",
            "Pocket screw",
            json!({"length": 32.0}),
        ),
        item(
            "Connector bolt, M6",
            "Connector bolt",
            json!({"bolt_hole": 9.0, "counterbore": 20.0, "counterbore_depth": 6.0}),
        ),
    ]
}

/// Woodwork's boards, as Own materials lists them: name and thickness, grain as the cut list
/// turns them (`material::GRAINED`).
pub fn boards() -> Vec<Value> {
    [
        ("Birch plywood", 18.0),
        ("MDF", 18.0),
        ("White melamine", 18.0),
        ("Oak", 38.0),
    ]
    .iter()
    .map(|(name, t)| {
        json!({"name": name, "thickness": t, "sheet": [2440.0, 1220.0], "price": 0.0,
                "grain": crate::material::GRAINED.contains(name), "color": "#c9b08a",
                "store": "", "link": ""})
    })
    .collect()
}

/// Woodwork's item or board of list `key` with this id, if there is one.
pub fn builtin(key: &str, id: &str) -> Option<Value> {
    let all = match key {
        super::MATERIALS => boards(),
        _ => builtins(),
    };
    let id_of = super::id_of(key);
    all.into_iter().find(|i| id_of(i) == id)
}

/// The list as its dialog shows it: Woodwork's items, each replaced by the user's edit of it
/// (marked `edited`), and the user's own, all by name (boards by name and thickness).
pub fn listed(key: &str, user: &[Value]) -> Vec<Value> {
    let id = super::id_of(key);
    let ours = match key {
        super::MATERIALS => boards(),
        _ => builtins(),
    };
    let mut all: Vec<Value> = (ours.iter())
        .map(|b| match user.iter().find(|u| id(u) == id(b)) {
            Some(edit) => {
                let mut edit = edit.clone();
                edit["edited"] = json!(true);
                edit
            }
            None => b.clone(),
        })
        .collect();
    let own: Vec<Value> = (user.iter())
        .filter(|u| !ours.iter().any(|b| id(b) == id(u)))
        .cloned()
        .collect();
    // a thickness is never negative, so its bits order as it does
    let by = |i: &Value| match key {
        super::MATERIALS => (
            i["name"].as_str().unwrap_or("").to_lowercase(),
            i["thickness"].as_f64().unwrap_or(0.0).to_bits(),
        ),
        _ => (id(i).to_lowercase(), 0),
    };
    all.extend(own);
    all.sort_by_cached_key(by);
    all
}

/// The hardware items of the `types` given, as a field lists them (`listed`'s order).
pub fn of_types(user: &[Value], types: &[&str]) -> Vec<Value> {
    (listed(super::HARDWARE, user).into_iter())
        .filter(|i| types.contains(&i["type"].as_str().unwrap_or("")))
        .collect()
}

/// The hardware item called `name`: the user's (an edit of Woodwork's included), else
/// Woodwork's, else `remembered` (what a cabinet was built with) if it has that name.
pub fn find(user: &[Value], name: &str, remembered: &Value) -> Option<Value> {
    let id = super::hardware_id;
    (user.iter().find(|u| id(u) == name).cloned())
        .or_else(|| builtin(super::HARDWARE, name))
        .or_else(|| (remembered.is_object() && id(remembered) == name).then(|| remembered.clone()))
}

/// Woodwork's item of `item`'s type (a slide's of its fitting and extension): where a
/// measurement the item lacks comes from (one saved by #481 has none).
pub(super) fn base_of(item: &Value) -> Option<Value> {
    let kind = item["type"].as_str().unwrap_or("");
    let all = builtins().into_iter().filter(|b| b["type"] == kind);
    let all: Vec<Value> = all.collect();
    let same = |b: &&Value| {
        kind != SLIDE || (b["fitting"] == item["fitting"] && b["extension"] == item["extension"])
    };
    let full = |b: &&Value| b["extension"] == "full" && b["fitting"] != "under";
    (all.iter()
        .find(same)
        .or_else(|| all.iter().find(full))
        .or(all.first()))
    .cloned()
}

/// The slide kind (`hardware::SLIDE_TYPES`' key) a Drawer slide item is: `full`, `under_partial`...
pub fn slide_kind(item: &Value) -> &'static str {
    let under = item["fitting"] == "under";
    match (under, item["extension"].as_str().unwrap_or("full")) {
        (false, "partial") => "partial",
        (false, "over") => "over",
        (false, _) => "full",
        (true, "partial") => "under_partial",
        (true, _) => "under_full",
    }
}

/// Woodwork's slide of an old Slide type value (`partial` ... `under_full`), if it is one.
pub fn slide_of_kind(kind: &str) -> Option<&'static str> {
    match kind {
        "partial" => Some("Drawer slide, partial extension"),
        "full" => Some("Drawer slide, full extension"),
        "over" => Some("Drawer slide, over-travel"),
        "under_partial" => Some("Drawer slide, undermount partial extension"),
        "under_full" => Some("Drawer slide, undermount full extension"),
        _ => None,
    }
}

/// Lengths as the dialog writes them, `200, 250, 18 in`, in mm; each 150 to 1200 mm, 1 to 30.
pub fn lengths(text: &str) -> Result<Vec<f64>, String> {
    let wrong = |t: &str| {
        format!("Lengths: `{t}` is not a length; write lengths in mm separated by commas, such as `300, 350, 400`")
    };
    let mut all = Vec::new();
    for t in text.split(',').map(str::trim).filter(|t| !t.is_empty()) {
        let (number, scale) = match (t.strip_suffix("in"), t.strip_suffix("mm")) {
            (Some(n), _) => (n, 25.4),
            (_, Some(n)) => (n, 1.0),
            _ => (t, 1.0),
        };
        let v = number.trim().parse::<f64>().map_err(|_| wrong(t))? * scale;
        if !(150.0..=1200.0).contains(&v) {
            return Err(format!("Lengths: `{t}` is not 150 to 1200 mm"));
        }
        all.push((v * 1000.0).round() / 1000.0);
    }
    match all.len() {
        1..=30 => Ok(all),
        0 => Err(wrong(text.trim())),
        _ => Err("Lengths: at most 30 lengths".into()),
    }
}

/// An undermount slide's side holes as the dialog writes them (#477), `37, 261`, in mm, back
/// from the front of the opening; `standard` (or nothing) for none of its own. Up to 8, going up.
pub fn holes(text: &str) -> Result<Vec<f64>, String> {
    let text = text.trim();
    if ["", "standard"].contains(&text) {
        return Ok(Vec::new());
    }
    let wrong = || {
        format!("Side holes: `{text}` must be up to 8 lengths that go up, such as `37, 261`, or `standard`")
    };
    let mut all: Vec<f64> = Vec::new();
    for t in text.split(',').map(str::trim) {
        let (number, scale) = match (t.strip_suffix("in"), t.strip_suffix("mm")) {
            (Some(n), _) => (n, 25.4),
            (_, Some(n)) => (n, 1.0),
            _ => (t, 1.0),
        };
        let v = number.trim().parse::<f64>().map_err(|_| wrong())? * scale;
        let last = all.last().copied().unwrap_or(0.0);
        if !(v.is_finite() && v > last) || all.len() == 8 {
            return Err(wrong());
        }
        all.push((v * 1000.0).round() / 1000.0);
    }
    Ok(all)
}

/// An item's measurements from its dialog's values (`params`), checked: only its type's, each
/// within its bounds; one left out is Woodwork's for that type.
pub fn checked(kind: &str, params: &Value) -> Result<Value, String> {
    let mut out = json!({});
    if kind == SLIDE {
        let fitting = params["fitting"].as_str().unwrap_or("side");
        let extension = params["extension"].as_str().unwrap_or("full");
        if !matches!(fitting, "side" | "under") {
            return Err("fitting must be side or under".into());
        }
        if !matches!(extension, "partial" | "full" | "over") {
            return Err("extension must be partial, full or over".into());
        }
        if fitting == "under" && extension == "over" {
            return Err("an undermount slide is partial or full extension".into());
        }
        out["fitting"] = json!(fitting);
        out["extension"] = json!(extension);
    }
    let base = base_of(&{
        let mut probe = out.clone();
        probe["type"] = json!(kind);
        probe
    })
    .unwrap_or_default();
    if kind == SLIDE {
        out["lengths"] = match &params["lengths"] {
            Value::String(text) => json!(lengths(text)?),
            Value::Array(_) => json!(lengths(&joined(&params["lengths"]))?),
            _ => base["lengths"].clone(),
        };
        if out["fitting"] == "under" {
            out["holes"] = match &params["holes"] {
                Value::String(text) => json!(holes(text)?),
                Value::Array(_) => json!(holes(&joined(&params["holes"]))?),
                _ => json!([]),
            };
        }
    }
    for (key, title, types, low, high) in measures() {
        if !types.contains(&kind) || !base.get(*key).is_some_and(Value::is_number) {
            continue;
        }
        let v = match &params[*key] {
            Value::Null => base[*key].as_f64().unwrap_or(*low),
            v => v
                .as_f64()
                .ok_or(format!("{title} must be a number of mm"))?,
        };
        // a caster's screws are inside its plate
        let high = match *key {
            "plate_screws" => out["plate"]
                .as_f64()
                .map_or(*high, |p| (p - 10.0).min(*high)),
            _ => *high,
        };
        if !(*low..=high).contains(&v) {
            return Err(format!(
                "{title} must be {} to {} mm",
                number(*low),
                number(high)
            ));
        }
        out[*key] = json!(v);
    }
    Ok(out)
}

/// Lengths in mm as the dialog shows them: `200, 250, 270`.
pub fn joined(lengths: &Value) -> String {
    (lengths.as_array().into_iter().flatten())
        .map(|v| match v {
            Value::Number(n) => number(n.as_f64().unwrap_or(0.0)),
            other => other.as_str().unwrap_or("").to_string(),
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn number(v: f64) -> String {
    format!("{}", (v * 1000.0).round() / 1000.0)
}

#[cfg(test)]
#[path = "catalogue_tests.rs"]
mod tests;
