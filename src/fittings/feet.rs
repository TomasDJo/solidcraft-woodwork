//! Legs and casters under a cabinet (`plinth_type` legs or casters), sized by its Leg and
//! Caster items (#501).

use crate::kit::{mm, Kit};
use serde_json::{json, Value};

pub const LEG_D: f64 = 40.0; // an adjustable leg
pub const LEG_INSET: f64 = 50.0; // a leg's middle, in from the carcass's outside edges
pub const CASTER_MIN: f64 = 50.0; // the lowest plinth a caster fits under
pub const CASTER_PLATE: f64 = 80.0; // a caster's square mounting plate
pub const CASTER_SCREWS: f64 = 60.0; // between the plate's screw holes, both ways
pub const CASTER_SCREW_D: f64 = 4.0; // a pilot hole for one of them
pub const CASTER_WHEEL: f64 = 75.0; // the wheel's diameter, less on a lower plinth

/// The cabinet's Leg and Caster items' sizes, in mm; what an item lacks, or none, is
/// Woodwork's (`LEG_*`, `CASTER_*`).
#[derive(Clone, Debug, PartialEq)]
pub struct Feet {
    pub leg_d: f64,
    pub leg_inset: f64,
    pub plate: f64,
    pub screws: f64,
    pub screw_d: f64,
    pub wheel_d: f64,
    /// The lowest plinth the caster fits under (its height).
    pub least: f64,
    /// The caster's name, for a refusal.
    pub caster: String,
}

impl Feet {
    /// From a cabinet's `_items` (`leg`, `caster`).
    pub fn of(p: &Value) -> Feet {
        let v = |item: &str, key: &str, standard: f64| {
            p["_items"][item][key].as_f64().unwrap_or(standard)
        };
        Feet {
            leg_d: v("leg", "leg_d", LEG_D),
            leg_inset: v("leg", "leg_inset", LEG_INSET),
            plate: v("caster", "plate", CASTER_PLATE),
            screws: v("caster", "plate_screws", CASTER_SCREWS),
            screw_d: v("caster", "screw_d", CASTER_SCREW_D),
            wheel_d: v("caster", "wheel_d", CASTER_WHEEL),
            least: v("caster", "least_plinth", CASTER_MIN),
            caster: (p["_items"]["caster"]["name"].as_str())
                .unwrap_or("Caster, locking")
                .to_string(),
        }
    }

    /// A foot's middle in from the carcass's edges: a leg's Leg inset from the outside; a
    /// caster's `LEG_INSET` from the inside of the sides, or half its plate if more, so the
    /// plate and its screws stay under the bottom panel.
    pub fn inset(&self, kind: &str) -> f64 {
        match kind {
            "legs" => self.leg_inset,
            _ => LEG_INSET.max(self.plate / 2.0),
        }
    }
}

/// The `plinth_type` field: `board` (one set back, the default), `box` (a recessed box of four
/// mitred boards, a box cabinet's only), `notch` (the sides notched
/// at the front, no board: for one long board across a run), `legs` (the carcass on legs) or
/// `casters` (on casters, under a `plinth` of the Caster's Least plinth or more; 0 is no
/// plinth).
pub fn plinth_type<'a>(kit: &Kit, p: &'a Value, plinth: f64) -> Result<&'a str, String> {
    let kind = match p
        .get("plinth_type")
        .and_then(Value::as_str)
        .unwrap_or("board")
    {
        kind @ ("board" | "box" | "notch" | "legs" | "casters") => kind,
        _ => return Err("plinth_type must be board, box, notch, legs or casters".into()),
    };
    let least = kit.feet.least;
    crate::kit::check(
        plinth == 0.0 || kind != "casters" || plinth >= least,
        &format!(
            "a `{}` needs a plinth of {least:.0} mm or more: make Plinth / toe kick {least:.0} mm or more",
            kit.feet.caster
        ),
    )?;
    Ok(kind)
}

/// A leg or (`kind` casters) a caster, number `n`, under `(x, y)` from the carcass's front
/// left corner at the floor, `height` high; a caster's screws go into the board `bottom`.
pub fn foot(
    kit: &Kit,
    kind: &str,
    n: usize,
    [x, y]: [&str; 2],
    height: &str,
    [t, bottom]: [&str; 2],
) {
    match kind {
        "legs" => leg(kit, n, kit.at(x, y, &mm(0.0)), height),
        _ => caster(kit, n, x, y, height, t, bottom),
    }
}

/// An adjustable leg, `<Name> Leg <n>`: a cylinder Leg diameter across from the floor up to
/// the bottom panel, `height` high, under `at` (`Kit::at`, at the floor). A body of its own,
/// not a board: the cut list counts it as hardware.
pub fn leg(kit: &Kit, n: usize, at: Value, height: &str) {
    let body = format!("{} Leg {n}", kit.name);
    kit.push((
        "solid.cylinder",
        json!({
            "base": at, "axis": [0, 0, 1], "diameter": mm(kit.feet.leg_d), "height": height,
            "name": body, "body_name": body,
        }),
    ));
}

/// A locking caster, `<Name> Caster <n>`, one body `height` high under `(x, y)` (from the
/// carcass's front left corner, at the floor): a square Plate under the bottom panel, a post
/// Plate / 4 across and a wheel on the floor, Wheel diameter across (at most the plinth less
/// 2 mm) and a third of it wide. The plate's four screws get pilot holes in the bottom panel,
/// from its underside: one cut and a 2 x 2 pattern, at most half the panel deep so they stay
/// clear of a back groove in its top. `bottom` is that panel's part name.
pub fn caster(kit: &Kit, n: usize, x: &str, y: &str, height: &str, thickness: &str, bottom: &str) {
    let name = &kit.name;
    let feet = &kit.feet;
    let body = format!("{name} Caster {n}");
    let (plate, plate_t, wheel_w) = (mm(feet.plate), mm(5.0), mm(feet.wheel_d / 3.0));
    let half = |v: f64| mm(v / 2.0);
    let plate_at = kit.at(
        &format!("{x} - {}", half(feet.plate)),
        &format!("{y} - {}", half(feet.plate)),
        &format!("{height} - {plate_t}"),
    );
    // A wheel on the floor, at most the plinth less 2 mm so it stays under the carcass, and a
    // post from its middle 2 mm into the 5 mm plate: one solid.
    let wheel_d = format!("min({}, {height} - {})", mm(feet.wheel_d), mm(2.0));
    let wheel_at = kit.at(&format!("{x} - {wheel_w}/2"), y, &format!("{wheel_d}/2"));
    let post_h = format!("{height} - {} - {wheel_d}/2", mm(3.0));
    let screw = |v: &str| format!("{v} - {}", half(feet.screws));
    let feature = format!("{name} {bottom} caster {n}");
    kit.push((
        "solid.box",
        json!({
            "length": plate, "width": plate, "height": plate_t, "corner": plate_at,
            "name": body, "body_name": body,
        }),
    ));
    // The post first: joined before it, the wheel would not touch the plate yet.
    kit.push((
        "solid.cylinder",
        json!({
            "base": kit.at(x, y, &format!("{wheel_d}/2")), "axis": [0, 0, 1],
            "diameter": mm(feet.plate / 4.0), "height": post_h,
            "operation": "join", "targets": [body], "name": format!("{body} post"),
        }),
    ));
    kit.push((
        "solid.cylinder",
        json!({
            "base": wheel_at, "axis": [1, 0, 0], "diameter": wheel_d, "height": wheel_w,
            "operation": "join", "targets": [body], "name": format!("{body} wheel"),
        }),
    ));
    kit.push((
        "solid.cylinder",
        json!({
            "base": kit.at(&screw(x), &screw(y), height), "axis": [0, 0, 1],
            "diameter": mm(feet.screw_d),
            "height": format!("min({}, {thickness}/2 - {})", mm(10.0), mm(1.0)),
            "operation": "cut", "targets": [format!("{name} {bottom}")], "name": feature,
        }),
    ));
    kit.push((
        "solid.pattern.rectangular",
        json!({
            "features": [feature], "name": format!("{feature} screws"),
            "dir1": [1, 0, 0], "count1": 2, "spacing1": mm(feet.screws),
            "dir2": [0, 1, 0], "count2": 2, "spacing2": mm(feet.screws),
        }),
    ));
}
