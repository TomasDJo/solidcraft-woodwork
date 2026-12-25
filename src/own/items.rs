//! The cabinet's hardware item fields (#496): Hinge, Drawer slide, Shelf pin, Knob, Pull, Leg
//! and Caster, their choices, the items a cabinet's run takes (`resolve`), and Slide type's old
//! kinds read as Slides and that slide.

use super::catalogue::{base_of, builtin, find, of_types, slide_of_kind, SLIDE};
use serde_json::{json, Value};

/// The cabinet fields that pick a hardware item (#496): key, the types it lists, Woodwork's item
/// (the default), and what a refusal calls it. A cabinet remembers the item's name under the key
/// and the item under `_items`.
pub const FIELDS: [(&str, &[&str], &str, &str); 7] = [
    ("hinge", &["Hinge"], "Hinge, 35 mm cup", "hinge"),
    (
        "slide",
        &[SLIDE],
        "Drawer slide, full extension",
        "drawer slide",
    ),
    (
        "shelf_pin",
        &["Shelf pin", "Shelf pilaster strip"],
        "Shelf pin, 5 mm",
        "shelf pin",
    ),
    ("knob", &["Knob"], "Knob", "knob"),
    ("pull", &["Pull"], "Pull, 128 mm", "pull"),
    ("leg", &["Adjustable leg"], "Adjustable leg", "leg"),
    ("caster", &["Caster"], "Caster, locking", "caster"),
];

/// Woodwork's item for cabinet field `key` (`FIELDS`), if it is one.
pub fn default_of(key: &str) -> Option<&'static str> {
    FIELDS.iter().find(|f| f.0 == key).map(|f| f.2)
}

/// Slide type's old values (`partial` ... `under_full`, before #496) as `slides` and the
/// Drawer slide of that kind, unless a `slide` was given (`given`): then that one is the slide.
pub fn normal_slide(params: &mut Value, given: bool) {
    let kind = params["slide_type"].as_str().unwrap_or("");
    if let Some(slide) = slide_of_kind(kind) {
        if !given {
            params["slide"] = json!(slide);
        }
        params["slide_type"] = json!("slides");
    }
}

/// The items a cabinet's `params` name, found in the user's list (`user`), Woodwork's, or what it
/// was built with (`_items`), written to `_items`; an item it names that is none of them is
/// refused. A field it lacks (made before #496) is Woodwork's item.
pub fn resolve(params: &mut Value, user: &[Value]) -> Result<(), String> {
    let mut items = json!({});
    for (key, types, default, called) in FIELDS {
        let Some(name) = params.get(key).and_then(Value::as_str).map(String::from) else {
            continue;
        };
        let name = if name.is_empty() {
            default.to_string()
        } else {
            name
        };
        let unknown =
            || format!("unknown {called} `{name}`: save it in Woodwork settings, Hardware, first");
        let mut item = find(user, &name, &params["_items"][key]).ok_or_else(unknown)?;
        if !types.contains(&item["type"].as_str().unwrap_or("")) {
            return Err(unknown());
        }
        // a measurement it lacks (saved by #481) is Woodwork's for its type
        for (k, v) in base_of(&item)
            .as_ref()
            .and_then(Value::as_object)
            .into_iter()
            .flatten()
        {
            if item.get(k).is_none_or(Value::is_null) {
                item[k] = v.clone();
            }
        }
        items[key] = item;
    }
    // The Shelf clip (#499) and the joinery fasteners (#502) have no field: the first of the
    // type you saved; else none here, and Woodwork's sizes (`fittings::Pins`, `joint`).
    for (key, kind) in UNPICKED {
        if let Some(item) = first_saved(user, kind) {
            items[key] = item;
        }
    }
    params["_items"] = items;
    Ok(())
}

/// The items no field picks, by their `_items` key and type.
const UNPICKED: [(&str, &str); 4] = [
    ("clip", "Shelf clip"),
    ("confirmat", "Confirmat screw"),
    ("screw", "Screw"),
    ("pocket_screw", "Pocket screw"),
];

/// The first item of type `kind` in the list (by name) that you saved (an edit of Woodwork's or one of
/// yours), as saved; none when you saved none.
pub fn first_saved(user: &[Value], kind: &str) -> Option<Value> {
    let id = super::hardware_id;
    let saved = |i: &Value| user.iter().any(|u| id(u) == id(i));
    let first = of_types(user, &[kind]).into_iter().find(saved)?;
    user.iter().find(|u| id(u) == id(&first)).cloned()
}

/// The Drawer slide a cabinet's `params` take: what `resolve` found for its name, else Woodwork's
/// by name, else what it was built with, else Woodwork's full extension slide.
pub fn slide_of(params: &Value) -> Value {
    let named = params["slide"].as_str().unwrap_or("");
    let found = Some(&params["_items"]["slide"]).filter(|f| f.is_object());
    match found.filter(|f| super::hardware_id(f) == named) {
        Some(found) => found.clone(),
        None => builtin(super::HARDWARE, named)
            .or_else(|| found.cloned())
            .or_else(|| builtin(super::HARDWARE, "Drawer slide, full extension"))
            .unwrap_or_default(),
    }
}

/// A cabinet field's choices (`FIELDS`): its types' items by name, then `current` if none of
/// them (an item removed since, which a cabinet still has), and Keep first in Woodwork settings.
pub fn field_choices(key: &str, user: &[Value], current: &[&str], keep: bool) -> Vec<Value> {
    let types = FIELDS.iter().find(|f| f.0 == key).map_or(&[][..], |f| f.1);
    let mut all = vec![];
    if keep {
        all.push(json!({"const": "keep", "title": "Keep"}));
    }
    for item in of_types(user, types) {
        let id = super::hardware_id(&item);
        all.push(json!({"const": id, "title": id}));
    }
    for c in current {
        if !c.is_empty() && *c != "keep" && !all.iter().any(|v| v["const"] == *c) {
            all.push(json!({"const": c, "title": c}));
        }
    }
    all
}

/// Slide type's choices in Woodwork settings: Keep, Slides and the runners, and `current` when
/// it is an old value a script still sends (`partial` ... `under_full`, read as that slide).
pub fn slide_type_choices(current: &str) -> Vec<Value> {
    let mut all = vec![
        json!({"const": "keep", "title": "Keep"}),
        json!({"const": "slides", "title": "Slides"}),
        json!({"const": "wood", "title": "Dado runners"}),
        json!({"const": "strips", "title": "Strip runners"}),
        json!({"const": "friction", "title": "Friction"}),
    ];
    if let Some(slide) = slide_of_kind(current) {
        all.push(json!({"const": current, "title": slide}));
    }
    all
}
