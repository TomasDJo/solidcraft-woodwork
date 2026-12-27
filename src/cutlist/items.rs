//! The hardware lines by the item each cabinet picked (#496): a cabinet's hinges, slides, shelf
//! pins or strips, knobs, pulls, legs and casters are its remembered items (`_items`, in its
//! Edit file), so two cabinets on two hinges give two lines, each saying which item it is
//! (`of`) for the cost estimate to price. A Woodwork item keeps the line's own words (`Hinge,
//! cup`), so the lists of before stay as they were; one of the user's is named after it
//! (`Soft hinge, half overlay`). A cabinet that has no item (made before) has Woodwork's.

use super::hardware;
use crate::own::{self, catalogue};
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// A line's item field, its type, the words after the type's (`, half overlay`) and, for a
/// slide, Woodwork's of the kind it names.
type Kind = (&'static str, &'static str, String, Option<&'static str>);

fn kind(line: &str) -> Option<Kind> {
    let after = |prefix: &str| line.strip_prefix(prefix).map(String::from);
    if let Some(rest) = after("Hinge, cup") {
        return Some(("hinge", "Hinge", rest, None));
    }
    if let Some(rest) = after("Drawer slide") {
        // the slide's kind is the item's: `, full extension, 450 mm, pair` is `, 450 mm, pair`
        // (a drawer of before the slides' names, `Drawer slide, pair`: full extension)
        for (key, words) in crate::hardware::SLIDE_TYPES {
            if let Some(after) = rest.strip_prefix(&format!(", {words}")) {
                let slide = catalogue::slide_of_kind(key);
                return Some(("slide", catalogue::SLIDE, after.to_string(), slide));
            }
        }
        let full = catalogue::slide_of_kind("full");
        return Some(("slide", catalogue::SLIDE, rest, full));
    }
    let whole = [
        ("Shelf pin, 5 mm", "shelf_pin", "Shelf pin"),
        ("Adjustable leg", "leg", "Adjustable leg"),
        ("Caster, locking", "caster", "Caster"),
        ("Knob", "knob", "Knob"),
        ("Pull, 128 mm", "pull", "Pull"),
        // the clip has no field: `own::items::resolve` puts yours in `_items.clip` (#499)
        ("Shelf clip", "clip", "Shelf clip"),
        // the joinery fasteners have none either (#502); the bolt is the Bolts or Base run's
        ("Confirmat screw, 7 x 50 mm", "confirmat", "Confirmat screw"),
        ("Screw, 4 x 50 mm", "screw", "Screw"),
        ("Pocket screw, 32 mm", "pocket_screw", "Pocket screw"),
        ("Connector bolt, M6", "bolt", "Connector bolt"),
    ];
    if let Some((_, field, kind)) = whole.iter().find(|w| w.0 == line) {
        return Some((field, kind, String::new(), None));
    }
    let rest = after("Shelf pilaster strip")?;
    Some(("shelf_pin", "Shelf pilaster strip", rest, None))
}

/// A cabinet's hardware `lines`, each with its item (`items`, the cabinet's `_items`; of the
/// line's type, else Woodwork's of that type) as `of`, named after the item when it is not one
/// of Woodwork's.
pub fn by_item(lines: &Value, items: &Value) -> Vec<Value> {
    let mut out = Vec::new();
    for line in lines.as_array().into_iter().flatten() {
        let mut line = line.clone();
        if let Some((field, kind, rest, slide)) = kind(line["item"].as_str().unwrap_or("")) {
            // a slide of the other fitting is not this line's: the rollouts of a cabinet on
            // side-mount drawer slides run on undermount ones (#477)
            let under = |id: &str| id.contains("undermount");
            let fits = |i: &&Value| {
                let fitting = i["fitting"].as_str();
                i["type"] == kind
                    && (slide.zip(fitting)).is_none_or(|(s, f)| under(s) == (f == "under"))
            };
            let picked = Some(&items[field]).filter(fits).cloned();
            let woodworks = || match slide {
                Some(id) => catalogue::builtin(own::HARDWARE, id),
                None => catalogue::builtins()
                    .into_iter()
                    .find(|b| b["type"] == kind),
            };
            if let Some(item) = picked.or_else(woodworks) {
                let id = own::hardware_id(&item);
                if catalogue::builtin(own::HARDWARE, &id).is_none() {
                    line["item"] = json!(format!("{id}{rest}"));
                } else if field == "pull" {
                    // Woodwork's pull, or your edit of it, by its spacing (#500): `Pull, 160 mm`
                    let spacing = item["spacing"].as_f64().unwrap_or(crate::fittings::PULL);
                    line["item"] = json!(format!("Pull, {} mm", crate::kit::round(spacing)));
                }
                line["of"] = json!(id);
            }
        }
        out.push(line);
    }
    out
}

/// `hardware` counted for each cabinet of `measure` on its own (its bodies and the features
/// under its name), its lines by its item (`items`: each cabinet's `_items` by its name), then
/// what no cabinet owns (a base's frame, a worktop); the same line of two cabinets is one.
pub fn by_cabinet(
    measure: &Value,
    local: &BTreeMap<String, [f64; 3]>,
    design: &Value,
    items: &BTreeMap<String, Value>,
) -> Value {
    let cabinets = crate::select::cabinet_names(measure);
    let owner = |v: &Value| crate::select::owner_of(&cabinets, v["name"].as_str().unwrap_or(""));
    let mut groups: Vec<Option<&str>> = cabinets.iter().copied().map(Some).collect();
    groups.push(None);
    let mut merged: Vec<Value> = Vec::new();
    for group in groups {
        let only = |list: &Value| -> Value {
            let all = list.as_array().into_iter().flatten();
            Value::from(
                all.filter(|v| owner(v) == group)
                    .cloned()
                    .collect::<Vec<_>>(),
            )
        };
        let mut part = measure.clone();
        part["bodies"] = only(&measure["bodies"]);
        let mut timeline = design.clone();
        timeline["timeline"] = only(&design["timeline"]);
        let lines = hardware(&part, local, &timeline);
        let lines = match group {
            Some(c) => by_item(&lines, items.get(c).unwrap_or(&Value::Null)),
            None => lines.as_array().cloned().unwrap_or_default(),
        };
        for line in lines {
            let same = |m: &&mut Value| m["item"] == line["item"] && m["of"] == line["of"];
            match merged.iter_mut().find(same) {
                Some(m) => {
                    m["qty"] =
                        json!(m["qty"].as_u64().unwrap_or(0) + line["qty"].as_u64().unwrap_or(0))
                }
                None => merged.push(line),
            }
        }
    }
    Value::from(merged)
}

#[cfg(test)]
#[path = "items_tests.rs"]
mod tests;
