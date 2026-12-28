//! Reads and checks the dialog's fields. The numbers here only check the input.

use crate::kit::{check, num, Kit};
use serde_json::Value;

/// The checked input. Lengths are in mm.
pub struct Input<'a> {
    pub a: f64,
    pub b: f64,
    pub d: f64,
    pub h: f64,
    pub t: f64,
    pub plinth: f64,
    /// board, notch or legs (`fittings::plinth_type`).
    pub plinth_type: &'a str,
    /// How far the plinth board or the sides' notch is back from the front.
    pub plinth_setback: f64,
    /// Depth at the return's end: `d` on the L.
    pub dr: f64,
    pub shelves: u32,
    pub pins: bool,
    /// With `pins`, pilaster strips in dados and clips instead of the rows of holes (#264).
    pub pilasters: bool,
    /// Which end the doors hang on, if there are doors.
    pub on_return: Option<bool>,
    pub handles: &'a str,
    pub handle_at: &'a str,
    pub grooves: Option<crate::fittings::Grooves<'a>>,
    pub frame: Option<[f64; 2]>,
    pub grip_gap: Option<f64>,
    pub handle_edge: bool,
    pub hand: Option<[f64; 3]>,
    pub glass: bool,
    pub right: bool,
    pub diagonal: bool,
    /// The L's bottom, top and shelves each made as two boards dowelled together.
    pub split: bool,
    /// The gap around the doors.
    pub reveal: f64,
    /// The doors sit inside the opening, not in front of it (only with doors).
    pub inset: bool,
    /// Real hinge (#497) on the L's first door, hung on the back leg's end
    /// (`hardware::linkage::travel`); `None` otherwise.
    pub travel: Option<[Vec<f64>; 2]>,
    /// Where a Real hinge door hits the side or the next door on the way, said by the run
    /// (`hardware::linkage::hits`).
    pub hits: Option<String>,
    /// How it hangs on the wall, and the mount board's thickness and height
    /// (`fittings::wall_mount`).
    pub wall_mount: &'a str,
    pub mount_t: f64,
    pub mount_h: f64,
}

pub fn read<'a>(kit: &Kit, p: &'a Value) -> Result<Input<'a>, String> {
    let size = |key: &str, default_mm: f64| kit.size(p, key, default_mm);
    let (a, b, d, h) = (
        size("width", 900.0)?,
        size("return", 900.0)?,
        size("depth", 560.0)?,
        size("height", 720.0)?,
    );
    let t = size("thickness", 18.0)?;
    let plinth = size("plinth", 0.0)?;
    // a corner cabinet has no recessed box: it gets the plain board (`build` says so)
    let plinth_type = match crate::fittings::plinth_type(kit, p, plinth)? {
        "box" => "board",
        other => other,
    };
    let plinth_setback = size("plinth_setback", crate::fittings::KICK_RECESS)?;
    let shelves = num(p, "shelves", 1.0)?;
    let pins = p
        .get("shelf_pins")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    // Movable shelves on pins, or on clips in pilaster strips (#264).
    let pilasters = match p
        .get("shelf_support")
        .and_then(Value::as_str)
        .unwrap_or("pins")
    {
        "pins" => false,
        "strips" => true,
        _ => return Err("shelf_support must be pins or strips".into()),
    } && pins;
    let diagonal = match p.get("shape").and_then(Value::as_str).unwrap_or("L-shaped") {
        "L-shaped" => false,
        "diagonal" => true,
        _ => return Err("shape must be L-shaped or diagonal".into()),
    };
    let split = match p
        .get("boards")
        .and_then(Value::as_str)
        .unwrap_or("one piece")
    {
        "one piece" => false,
        "split" => !diagonal, // ponytail: the diagonal's boards stay whole (their chamfer)
        _ => return Err("boards must be one piece or split".into()),
    };
    let right = hand(p)? == "right";
    // Left and right as you face the corner: the return's end is on the corner's own side.
    let on_return = match p.get("doors").and_then(Value::as_str).unwrap_or("none") {
        "none" => None,
        "hinged left" => Some(!right),
        "hinged right" => Some(right),
        _ => return Err("doors must be none, hinged left or hinged right".into()),
    };
    let doors = on_return.is_some();
    let handles = p.get("handles").and_then(Value::as_str).unwrap_or("none");
    check(
        matches!(
            handles,
            "none" | "knob" | "pull" | "grip" | "groove" | "tab" | "hand"
        ),
        "handles must be none, knob, pull, grip, groove, tab or hand",
    )?;
    // only doors: they take the doors' handles
    let handles = crate::fittings::door_handles(p)?;
    crate::fittings::profile_fits(handles, t)?;
    let grooves = match doors {
        true => crate::fittings::grooves(p, size, t, true)?,
        false => None,
    };
    // ponytail: the doors' least size by the carcass (a leg's front less the other's depth)
    let smallest = (a.min(b) - d).min(h - plinth);
    let frame = match doors {
        true => crate::fittings::frame(p, size, t, Some(smallest), false)?,
        false => None,
    };
    let (handle_at, handle_edge) = crate::fittings::handle_position(p)?;
    let hand = match doors && handles == "hand" {
        true => Some(crate::fittings::hand_hole_sizes(size)?),
        false => None,
    };
    let grip_gap = match doors {
        true => crate::fittings::grip_gap(handles, handle_at, size, h - plinth)?,
        false => None,
    };
    let inset = match p.get("fronts").and_then(Value::as_str).unwrap_or("overlay") {
        "overlay" => false,
        "inset" => doors,
        "pocket" => {
            return Err("pocket doors are for box cabinets: set Fronts to Overlay or Inset".into())
        }
        _ => return Err("fronts must be overlay or inset".into()),
    };
    let reveal = num(p, "reveal", crate::fittings::DOOR_GAP)?;
    check(
        (0.5..=6.0).contains(&reveal),
        "the reveal must be 0.5 to 6 mm",
    )?;

    check((3.0..=50.0).contains(&t), "thickness must be 3 to 50 mm")?;
    if let (Some(sizes), Some(on_return)) = (hand, on_return) {
        // the door with the handle, as `doors::build` and `diagonal::door` make it
        let width = if diagonal {
            let end = match inset {
                false => t + 2.0 * reveal,
                true => t / std::f64::consts::SQRT_2 + reveal,
            };
            std::f64::consts::SQRT_2 * (b - d) - 2.0 * end
        } else {
            // the pair folds at the inner corner: a panel and two or three reveals off its leg
            let leg = if on_return { a } else { b };
            leg - d - t - if inset { 2.0 } else { 3.0 } * reveal
        };
        let edge = if inset { t + reveal } else { reveal };
        let at = crate::fittings::slot(handle_at, handle_edge, true);
        let fw = frame.map(|f| f[0]);
        let size = [width, h - plinth - 2.0 * edge];
        crate::fittings::hand_hole_fits(sizes, at, size, fw)?;
    }
    check(
        (0.0..=20.0).contains(&shelves) && shelves.fract() == 0.0,
        "shelves must be 0 to 20",
    )?;
    check(plinth >= 0.0, "plinth cannot be negative")?;
    check(
        plinth == 0.0
            || matches!(plinth_type, "legs" | "casters")
            || (0.0..d - t).contains(&plinth_setback),
        "the plinth set-back must be 0 up to the depth less a panel thickness",
    )?;
    check(
        a <= 5000.0 && b <= 5000.0 && h <= 5000.0,
        "sizes are limited to 5000 mm",
    )?;
    let (wall_mount, mount_t, mount_h) =
        crate::fittings::wall_mount(kit, p, t, h - plinth - 2.0 * t)?;
    check(d >= 150.0 + t + mount_t, "depth is too small")?;
    check(
        a >= d + 200.0 && b >= d + 200.0,
        "width and return must each be 200 mm more than the depth",
    )?;
    // A front at 45 degrees from the back leg's end reaches the return's end this far from
    // the side wall.
    let dr = if diagonal { a - b + d } else { d };
    check(
        dr >= 150.0 + t,
        "the return is too long for a diagonal front: at most width + depth - 150 mm - thickness",
    )?;
    let clear_h = h - plinth - 2.0 * t; // between bottom and top panels
    check(
        (clear_h - shelves * t) / (shelves + 1.0) >= 20.0,
        "height is too small for the plinth and shelves",
    )?;
    if doors {
        kit.hw.fits(t)?;
    }
    check(
        !doors || h - plinth >= 300.0,
        "too low for a door with two hinges",
    )?;
    if doors {
        let edge = if inset { t + reveal } else { reveal };
        let end = crate::fittings::pull_end(
            handle_at,
            h - plinth,
            crate::fittings::floor_unit(plinth, d),
        );
        kit.handle
            .fits(handles, h - plinth - 2.0 * edge, end, "doors")?;
    }
    check(
        !split || t >= 16.0,
        "8 mm dowels need panels of 16 mm or more",
    )?;
    check(
        !pins || t >= 12.0,
        "shelf pin holes need panels of 12 mm or more",
    )?;
    check(
        !pins || clear_h >= 4.0 * kit.pins.pitch,
        "too low for shelf pin holes",
    )?;
    let travel = match kit.real && on_return == Some(false) && !diagonal && !inset {
        true => Some(crate::hardware::linkage::travel(
            &kit.hw,
            t,
            reveal,
            kit.hinge_angle,
        )?),
        false => None,
    };
    let hits =
        (travel.as_ref()).and_then(|tr| crate::hardware::linkage::hits(&kit.hw, t, reveal, tr));
    Ok(Input {
        travel,
        hits,
        a,
        b,
        d,
        h,
        t,
        plinth,
        plinth_type,
        plinth_setback,
        dr,
        shelves: shelves as u32,
        pins,
        pilasters,
        on_return,
        handles,
        handle_at,
        grooves,
        frame,
        grip_gap,
        handle_edge,
        hand,
        glass: p.get("front_style").and_then(Value::as_str) == Some("glass"),
        right,
        diagonal,
        split,
        reveal,
        inset,
        wall_mount,
        mount_t,
        mount_h,
    })
}

/// Which corner of the room the cabinet is for, left or right, from its `corner` field. On
/// auto it follows `place`: against a cabinet's right side only a right corner makes sense,
/// its return coming forward at the far end of the run; anywhere else it is a left corner.
pub fn hand(p: &Value) -> Result<&'static str, String> {
    let placed_right = p.get("place").and_then(Value::as_str) == Some("right");
    match p.get("corner").and_then(Value::as_str).unwrap_or("auto") {
        "left" => Ok("left"),
        "right" => Ok("right"),
        "auto" if placed_right => Ok("right"),
        "auto" => Ok("left"),
        _ => Err("corner must be auto, left or right".into()),
    }
}
