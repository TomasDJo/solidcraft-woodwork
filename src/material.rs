//! Board materials: made in the design on first use, then assigned to bodies.

use crate::Run;
use serde_json::{json, Value};

/// Name, density in g/cm3, and look: an appearance from the app's library, or a colour.
/// Oak is the app's own material. The manifest lists the same names.
pub const BOARDS: [(&str, f64, (&str, &str)); 4] = [
    (
        "Birch plywood",
        0.68,
        ("appearance", "Wood - Cream Birch Uniform Preview"),
    ),
    ("MDF", 0.75, ("color", "#b59a73")),
    ("White melamine", 0.68, ("color", "#f1f1ec")),
    ("Oak", 0.75, ("appearance", "Wood - Oak")),
];

/// A glass door's pane (`fittings::is_glass`): always see-through, and no board, so See-through
/// boards leaves it alone.
const GLASS: (&str, f64, (&str, &str)) = ("Glass", 2.5, ("color", "#cfe3ea"));
const GLASS_OPACITY: f64 = 0.3;

/// Solid timber (a base's timber frame): no board, so the cut list buys it by length per
/// section, not on sheets, and See-through boards leaves it alone.
pub const TIMBER: (&str, f64, (&str, &str)) = ("Softwood timber", 0.5, ("color", "#d8b47a"));

/// The materials of `BOARDS` that come in sheets: a worktop in one is laid out on sheets in the
/// cut list and split to fit one (#295); in any other (oak) it is worktop stock, bought to length.
pub const SHEETS: [&str; 3] = ["Birch plywood", "MDF", "White melamine"];

/// The materials of `BOARDS` with a grain: their parts must not be turned on the sheet.
pub const GRAINED: [&str; 2] = ["Birch plywood", "Oak"];

/// Our boards' opacity with Woodwork settings' See-through boards on: the fasteners and fittings
/// inside show through.
pub const SEE_THROUGH: f64 = 0.35;

/// The opacity Woodwork settings ask for, from `storage.get`'s reply.
pub fn opacity(stored: &Value) -> f64 {
    match stored["document"]["settings"]["see_through"] == "on" {
        true => SEE_THROUGH,
        false => 1.0,
    }
}

/// Whether `material` comes in sheets: one of `SHEETS`, or a board the user saved (#416), which
/// is any name Woodwork does not know otherwise.
/// ponytail: a material the user gave our boards in the app itself counts as a sheet too.
pub fn sheet(material: &str) -> bool {
    SHEETS.contains(&material) || !known(material) && !matches!(material, "" | "none")
}

/// One of Woodwork's own materials: a built-in board, glass or timber.
fn known(material: &str) -> bool {
    (BOARDS.iter().chain([&GLASS, &TIMBER])).any(|b| b.0 == material)
}

/// One of the built-in boards (`BOARDS`).
pub fn builtin(material: &str) -> bool {
    BOARDS.iter().any(|b| b.0 == material)
}

/// A name an own board may not have (#416), case aside: None (no material), and Glass and
/// timber, which Woodwork makes as glass and timber, not as a board.
pub fn reserved(name: &str) -> bool {
    let name = name.to_lowercase();
    name == "none" || [GLASS.0, TIMBER.0].iter().any(|n| n.to_lowercase() == name)
}

/// Whether `material`'s parts `t` mm thick keep their grain on the sheet: a built-in board with
/// one, or the saved board of that name and thickness marked so (`own` the user's boards).
pub fn grained(material: &str, t: f64, own: &[Value]) -> bool {
    match known(material) {
        true => GRAINED.contains(&material),
        false => crate::own::board(own, material, t).is_some_and(|b| b["grain"] == true),
    }
}

/// The density an own board is made with.
/// ponytail: one density for every own board; a field when the weight matters.
const OWN_DENSITY: f64 = 0.7;

pub fn assign(run: Run, material: &str, bodies: &[String]) -> Result<(), String> {
    let list = run("material.list", json!({}))?;
    let list = list.get("materials").unwrap_or(&list);
    let made = list
        .as_array()
        .is_some_and(|all| all.iter().any(|m| m["name"] == material));
    let builtin = (BOARDS.iter().chain([&GLASS, &TIMBER])).find(|board| board.0 == material);
    match builtin {
        _ if made => {}
        Some((name, density, look)) => {
            let mut args = json!({"name": name, "density_g_cm3": density});
            args[look.0] = json!(look.1);
            // made see-through when the boards already made are
            let opacity = match *name {
                n if n == GLASS.0 => GLASS_OPACITY,
                n if n == TIMBER.0 => 1.0,
                _ => opacity(&run("storage.get", json!({}))?),
            };
            if opacity < 1.0 {
                args["opacity"] = json!(opacity);
                args["pbr"] = Value::Null; // a library look's shading is opaque only
            }
            run("material.create", args)?;
        }
        // an own board (#416), the first time this design uses it: from the user's saved boards
        None => {
            let own = run("_user_get", json!({"key": crate::own::MATERIALS}))?;
            let own = crate::own::list(&own);
            let board = (own.iter().find(|m| m["name"] == material)).ok_or(format!(
                "unknown material `{material}`: save it in Woodwork settings, Own materials, first"
            ))?;
            let color = board["color"].as_str().unwrap_or("#c9b08a");
            let mut args = json!({"name": material, "density_g_cm3": OWN_DENSITY, "color": color});
            let opacity = opacity(&run("storage.get", json!({}))?);
            if opacity < 1.0 {
                args["opacity"] = json!(opacity);
            }
            run("material.create", args)?;
        }
    }
    run(
        "material.assign",
        json!({"bodies": bodies, "material": material}),
    )?;
    Ok(())
}

/// Gives our boards' materials in the design `opacity` (`material.edit`, which takes it only
/// with the look, so that is given again), each that has another. One the app has built in, such
/// as Oak, cannot be changed and stays solid. Returns the materials changed.
pub fn see_through(run: Run, opacity: f64) -> Result<Vec<String>, String> {
    let list = run("material.list", json!({}))?;
    let list = list.get("materials").unwrap_or(&list);
    let mut changed = Vec::new();
    // the user's own boards (#416), not a material the user made in the app for something else
    // none without a user settings folder
    let saved = run("_user_get", json!({"key": crate::own::MATERIALS})).unwrap_or_default();
    let saved = crate::own::list(&saved);
    let names = crate::own::names(&saved);
    for m in list.as_array().into_iter().flatten() {
        // and, going solid, one this made see-through whose saved board was removed since: at
        // exactly our opacity, so another material of the user's is left alone
        let now = m["appearance"]["opacity"].as_f64().unwrap_or(1.0);
        let ours_then = opacity >= 1.0 && (now - SEE_THROUGH).abs() < 1e-6;
        let own =
            (m["name"].as_str()).filter(|n| names.iter().any(|o| o == n) || ours_then && !known(n));
        // an own board (#416) keeps the color it was made with
        let color = m["appearance"]["color"].as_str().unwrap_or("#c9b08a");
        let (name, look) = match (BOARDS.iter().find(|b| m["name"] == b.0), own) {
            (Some((name, _, look)), _) => (*name, *look),
            (None, Some(name)) => (name, ("color", color)),
            (None, None) => continue,
        };
        if m["user"] != true || (now - opacity).abs() < 1e-6 {
            continue;
        }
        let mut args = json!({"material": name, "opacity": opacity});
        args[look.0] = json!(look.1);
        // a library look's shading (PBR) is opaque only: plain shading while see-through, its
        // own again (`pbr` left out) when solid
        if opacity < 1.0 {
            args["pbr"] = Value::Null;
        }
        run("material.edit", args)?;
        changed.push(name.to_string());
    }
    Ok(changed)
}
