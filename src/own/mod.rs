//! The user's own boards and hardware (#416), kept for the user, not the design
//! (`user-storage@0.1`), so every design has them: a JSON list under `materials` and one under
//! `hardware`. A board is one name and thickness, bought in sheets of its own size at its own price;
//! a hardware item prices the cut list's hardware lines that start with its type (and name its size).
//! Edited through dialogs: Own materials / Hardware pick an item and open its own dialog filled in
//! (`forms@0.1`), whose run saves it.

use serde_json::{json, Value};

pub mod catalogue;
pub mod items;

pub const MATERIALS: &str = "materials";
pub const HARDWARE: &str = "hardware";

/// The first words of the cut list's hardware lines (`cutlist::hardware`, `joint::hardware`): a
/// hardware item's type.
pub const TYPES: [&str; 21] = [
    "Hinge",
    "Drawer slide",
    "Shelf pin",
    "Shelf pilaster strip",
    "Shelf clip",
    "Knob",
    "Pull",
    "Adjustable leg",
    "Caster",
    "Connector bolt",
    "Washer",
    "Cam lock",
    "Confirmat screw",
    "Dowel",
    "Biscuit",
    "Pocket screw",
    "Screw",
    "Frame screw",
    "Steel wall rail",
    "Cabinet hanger",
    "Glass",
];

const MOST_BOARDS: usize = 64;
const MOST_ITEMS: usize = 128;

/// A number as the ids and the cut list's price names write it: `19`, `19.05`.
fn number(v: f64) -> String {
    format!("{}", (v * 1000.0).round() / 1000.0)
}

/// A board's id: its name and thickness in mm, as the cut list names its sheets (`Walnut 19`).
pub fn material_id(item: &Value) -> String {
    let t = item["thickness"].as_f64().unwrap_or(0.0);
    format!("{} {}", item["name"].as_str().unwrap_or(""), number(t))
}

/// A hardware item's id: its Name (#496), else its type and its size when it has one
/// (`Drawer slide, 500 mm`), as #481 saved it.
pub fn hardware_id(item: &Value) -> String {
    if let Some(name) = item["name"].as_str().filter(|n| !n.trim().is_empty()) {
        return name.trim().to_string();
    }
    let kind = item["type"].as_str().unwrap_or("");
    match item["size"].as_str().unwrap_or("") {
        "" => kind.to_string(),
        size => format!("{kind}, {size}"),
    }
}

/// A text field's value, trimmed, at most `most` characters.
fn text(params: &Value, key: &str, most: usize) -> Result<String, String> {
    let value = params[key].as_str().unwrap_or("").trim().to_string();
    match value.chars().count() > most {
        true => Err(format!("{key} is at most {most} characters")),
        false => Ok(value),
    }
}

fn price(params: &Value) -> Result<f64, String> {
    match &params["price"] {
        Value::Null => Ok(0.0),
        v => (v.as_f64().filter(|p| *p >= 0.0)).ok_or("a price is 0 or more".into()),
    }
}

/// A board from the Own material dialog's values (lengths in mm), checked.
pub fn material(params: &Value) -> Result<Value, String> {
    let name = text(params, "name", 1000)?;
    if name.is_empty() || name.chars().count() > 40 || name.contains([';', '=']) {
        return Err(format!(
            "a board's name is 1 to 40 characters, without ; or =: `{name}`"
        ));
    }
    if crate::material::reserved(&name) {
        return Err(format!(
            "`{name}` is a name Woodwork keeps for itself (None, Glass, Softwood timber): give your board another"
        ));
    }
    let t = (params["thickness"]
        .as_f64()
        .filter(|t| (1.0..=100.0).contains(t)))
    .ok_or("a board's thickness is 1 to 100 mm")?;
    let side = |key: &str, default: f64| match &params[key] {
        Value::Null => Ok(default),
        v => (v.as_f64().filter(|s| (100.0..=5000.0).contains(s)))
            .ok_or("a sheet is 100 to 5000 mm each way".to_string()),
    };
    let sheet = [side("sheet_length", 2440.0)?, side("sheet_width", 1220.0)?];
    let color = text(params, "color", 7)?;
    let hex = color.len() == 7
        && color.starts_with('#')
        && color[1..].chars().all(|c| c.is_ascii_hexdigit());
    if !color.is_empty() && !hex {
        return Err(format!("`{color}` is not a color: write it as #rrggbb"));
    }
    Ok(json!({
        "name": name, "thickness": t, "sheet": sheet, "price": price(params)?,
        "grain": params["grain"] == true, "color": if color.is_empty() { "#c9b08a".into() } else { color },
        "store": text(params, "store", 200)?, "link": text(params, "link", 500)?,
    }))
}

/// A hardware item from the Hardware item dialog's values, checked, with its type's
/// measurements (`catalogue::checked`).
pub fn hardware(params: &Value) -> Result<Value, String> {
    let kind = params["type"].as_str().unwrap_or("");
    if !TYPES.contains(&kind) {
        return Err(format!("type must be one of {}", TYPES.join(", ")));
    }
    let name = text(params, "name", 1000)?;
    if name.chars().count() > 60 || name.contains([';', '=']) {
        return Err(format!(
            "a hardware item's name is at most 60 characters, without ; or =: `{name}`"
        ));
    }
    let mut item = json!({
        "type": kind, "size": text(params, "size", 40)?, "maker": text(params, "maker", 60)?,
        "article": text(params, "article", 60)?, "price": price(params)?,
        "store": text(params, "store", 200)?, "link": text(params, "link", 500)?,
    });
    if !name.is_empty() {
        item["name"] = json!(name);
    }
    // under one of Woodwork's names it is an edit of that item: a Hinge stays a Hinge, or every
    // cabinet on it would be refused (`items::resolve` finds it, of another type)
    let id = hardware_id(&item);
    if let Some(own) = catalogue::builtin(HARDWARE, &id).filter(|b| b["type"] != kind) {
        let theirs = own["type"].as_str().unwrap_or("");
        return Err(format!(
            "`{id}` is one of Woodwork's own {theirs}s: keep its Type, or give it another Name"
        ));
    }
    for (key, value) in catalogue::checked(kind, params)?
        .as_object()
        .into_iter()
        .flatten()
    {
        item[key.as_str()] = value.clone();
    }
    Ok(item)
}

/// The id function of a list's items.
pub fn id_of(key: &str) -> fn(&Value) -> String {
    match key {
        MATERIALS => material_id,
        _ => hardware_id,
    }
}

/// The saved list (`user-storage`'s value, none read as empty).
pub fn list(saved: &Value) -> Vec<Value> {
    saved.as_array().cloned().unwrap_or_default()
}

/// `items` with `item` in it: in the place of the one with its id, else last.
pub fn saved(key: &str, mut items: Vec<Value>, item: Value) -> Result<Vec<Value>, String> {
    let id = id_of(key);
    match items.iter_mut().find(|i| id(i) == id(&item)) {
        Some(old) => *old = item,
        None => {
            let (most, what) = match key {
                MATERIALS => (MOST_BOARDS, "Own materials holds at most 64 boards"),
                _ => (MOST_ITEMS, "Hardware holds at most 128 items"),
            };
            if items.len() >= most {
                return Err(what.into());
            }
            items.push(item);
        }
    }
    Ok(items)
}

/// `items` without the one with `wanted` as its id. Woodwork's own item can't be removed, only
/// the user's edit of it (it is then Woodwork's again).
pub fn removed(key: &str, mut items: Vec<Value>, wanted: &str) -> Result<Vec<Value>, String> {
    let id = id_of(key);
    let before = items.len();
    items.retain(|i| id(i) != wanted);
    match (items.len() < before, catalogue::builtin(key, wanted).is_some()) {
        (true, _) => Ok(items),
        (false, true) => Err(format!(
            "`{wanted}` is one of Woodwork's own: Edit it to change it, or Copy it to make one of yours"
        )),
        (false, false) => Err(format!(
            "nothing saved as `{wanted}`: pick an item to remove"
        )),
    }
}

/// The most user storage keeps for the plugin, all its keys together.
const STORAGE: usize = 64 * 1024;

/// Refused when `items` saved under `key`, beside the `other` list, would pass user storage's
/// 64 KiB.
pub fn fits(items: &[Value], other: &Value) -> Result<(), String> {
    let size = |v: &Value| serde_json::to_string(v).map_or(0, |s| s.len());
    // the keys and the JSON round them: a little room
    match size(&json!(items)) + size(other) + 64 > STORAGE {
        true => Err("your saved boards and hardware are full (64 KiB): remove some first".into()),
        false => Ok(()),
    }
}

/// A saved item as its dialog's values (`forms.open`'s params).
pub fn values(key: &str, item: &Value) -> Value {
    let mut values = item.clone();
    if let Some(all) = values.as_object_mut() {
        all.remove("edited");
        all.remove("snapshot");
    }
    if item.get("lengths").is_some() {
        values["lengths"] = json!(catalogue::joined(&item["lengths"]));
    }
    if item.get("holes").is_some() {
        values["holes"] = match catalogue::joined(&item["holes"]) {
            none if none.is_empty() => json!("standard"),
            listed => json!(listed),
        };
    }
    if key == HARDWARE {
        values["name"] = json!(hardware_id(item));
    }
    if key == MATERIALS {
        values["sheet_length"] = item["sheet"][0].clone();
        values["sheet_width"] = item["sheet"][1].clone();
        if let Some(all) = values.as_object_mut() {
            all.remove("sheet");
        }
    }
    values
}

/// The Item field's choices: New, then Woodwork's items and the user's (`catalogue::listed`),
/// each titled with its price and store, an edit of Woodwork's marked `(edited)`.
pub fn choices(key: &str, user: &[Value], inches: bool) -> Vec<Value> {
    let items = &catalogue::listed(key, user);
    let new = match key {
        MATERIALS => "New board",
        _ => "New hardware item",
    };
    let mut all = vec![json!({"const": "new", "title": new})];
    for item in items {
        let id = id_of(key)(item);
        let title = match key {
            MATERIALS => format!(
                "{} {} mm",
                item["name"].as_str().unwrap_or(""),
                number(item["thickness"].as_f64().unwrap_or(0.0))
            ),
            _ => {
                let made = [&item["maker"], &item["article"]].map(|v| v.as_str().unwrap_or(""));
                let made = made
                    .iter()
                    .filter(|s| !s.is_empty())
                    .copied()
                    .collect::<Vec<_>>();
                match made.is_empty() {
                    true => id.clone(),
                    false => format!("{id}, {}", made.join(" ")),
                }
            }
        };
        let edited = if item["edited"] == true {
            " (edited)"
        } else {
            ""
        };
        let mut title = format!(
            "{title}{edited}, {}",
            number(item["price"].as_f64().unwrap_or(0.0))
        );
        if let Some(store) = item["store"].as_str().filter(|s| !s.is_empty()) {
            title += &format!(", {store}");
        }
        let title = if inches {
            crate::units::text(&title)
        } else {
            title
        };
        all.push(json!({"const": id, "title": title.chars().take(256).collect::<String>()}));
    }
    all
}

/// The own boards' names, each once, in the order saved, without the built-in boards' names.
pub fn names(materials: &[Value]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for m in materials {
        let name = m["name"].as_str().unwrap_or("").to_string();
        let builtin = crate::material::BOARDS.iter().any(|b| b.0 == name);
        let reserved = crate::material::reserved(&name);
        if !name.is_empty() && !builtin && !reserved && !names.contains(&name) {
            names.push(name);
        }
    }
    names
}

/// The Material field's choices: the built-in boards, the own boards, None where the field has
/// it (`none`), and `current` (a part's material, or the stored default) if none of those.
pub fn material_choices(materials: &[Value], none: bool, current: &[&str]) -> Vec<Value> {
    let mut all: Vec<Value> = (crate::material::BOARDS.iter())
        .map(|b| json!({"const": b.0, "title": b.0}))
        .collect();
    for name in names(materials) {
        all.push(json!({"const": name, "title": name}));
    }
    for c in current {
        let listed = all.iter().any(|v| v["const"] == *c);
        if !c.is_empty() && *c != "none" && !listed {
            all.push(json!({"const": c, "title": c}));
        }
    }
    if none {
        all.push(json!({"const": "none", "title": "None"}));
    }
    all
}

/// The saved board of `name` and thickness `t` (mm), among `materials`: within 0.05 mm, as the
/// cut list gives thicknesses to a tenth (a 3/4 in board, saved as 19.05, is its 19.1).
pub fn board<'a>(materials: &'a [Value], name: &str, t: f64) -> Option<&'a Value> {
    // the nearest, so Walnut 19 is found for 19 even when Walnut 19.05 was saved first
    let off = |m: &Value| (m["thickness"].as_f64()).map_or(f64::MAX, |s| (s - t).abs());
    (materials.iter())
        .filter(|m| m["name"] == name && off(m) < 0.05 + 1e-9)
        .min_by(|a, b| off(a).total_cmp(&off(b)))
}

/// The user's items, then those of the design's snapshot (`priced`) the user has not, marked
/// `snapshot`, so the user's price comes first.
pub fn merged(key: &str, user: &[Value], snapshot: &Value) -> Vec<Value> {
    let id = id_of(key);
    let mut all = user.to_vec();
    for old in snapshot.as_array().into_iter().flatten() {
        if !user.iter().any(|u| id(u) == id(old)) {
            let mut old = old.clone();
            old["snapshot"] = json!(true);
            all.push(old);
        }
    }
    all
}

/// Whether a snapshot (`cost::estimate`'s `used`) holds no item.
pub fn is_empty(used: &Value) -> bool {
    [MATERIALS, HARDWARE]
        .iter()
        .all(|k| used[k].as_array().is_none_or(Vec::is_empty))
}

#[cfg(test)]
mod tests;
