//! Real hinge (#497, Woodwork settings, Doors, Hinge motion): the door moves as its cup hinge's
//! four-bar would move it, out from the side and round, and not only about a fixed line.
//!
//! The four-bar can't be driven from a joint that means the door's angle (no joint of its loop
//! turns one way through the swing), so the door keeps its revolute, `<Door> hinge`, on the same
//! line as Simple's, and two cams move that line. The revolute stands on a carrier that two
//! sliders move, across (`<Door> hinge X`) and front to back (`<Door> hinge Y`), and each slider
//! follows the door's joint through a `joint.cam` whose profile, a sketch in the door's
//! component centred on the line, is the four-bar's shift of the line at each degree.
//!
//! Top view, in mm, of a door hinged on its left (`Frame`): the side's inner face is x = 0 and
//! the carcass's front y = 0, the carcass at y > 0; the door's back face is y = 0 and its front
//! y = -t, its hinge edge x = -overlay. The door turns clockwise seen from above.

use super::hinge::Hinge;
use crate::kit::{mm, Kit};
use serde_json::json;

type P = [f64; 2];
type P2 = (f64, f64);

// ponytail: `sqrt` and one `sin_cos` a degree, not `hypot` and one a point: the build runs on a
// fuel budget, and the linkage's few thousand points were most of it.
fn dist(a: P, b: P) -> f64 {
    let (x, y) = (a[0] - b[0], a[1] - b[1]);
    (x * x + y * y).sqrt()
}

/// The least gap the door keeps to the side and to the next cabinet's door, in mm, or it is said.
const CLEAR: f64 = 0.5;
/// The cam profile's points: one every 5 degrees.
const STEP: usize = 5;

/// A door's four-bar: its two pins in the door, D1 and D2 (as they stand with the door shut),
/// the arm's two in the carcass, G1 and G2, and the line Simple turns about, F, the door's front
/// hinge-side edge.
#[derive(Debug)]
pub struct Linkage {
    d: [P; 2],
    g: [P; 2],
    f: P,
}

/// The pins D1, D2 and G1, G2 of `hinge` from its cup's centre on the door's back face, in mm
/// (the frame above), scaled from a 35 x 13 mm cup's with a 52 mm arm. The arm's knuckle (G1,
/// G2) stands further across, away from the side into the opening, in proportion to the arm's
/// length (#505): a longer arm reaches further, so the knuckle's pins sit further from the
/// cup's centre (G1 at x 11.5 with 52 mm, 15.48 with 70). Only across: that keeps the linkage's turning point at the door's edge when it starts to open
/// (scaled in depth too, a 70 mm arm swings the door into the side at once).
pub fn pins(hinge: &Hinge) -> [[P; 2]; 2] {
    let (across, into) = (hinge.cup_d / 35.0, hinge.cup_depth / 13.0);
    let arm = hinge.arm_l / 52.0;
    [
        [[-7.5 * across, -11.0 * into], [-9.5 * across, -2.5 * into]],
        [
            [11.5 * across * arm, -12.0 * into],
            [8.0 * across * arm, -2.0 * into],
        ],
    ]
}

impl Linkage {
    /// The linkage of `hinge` on a door `t` thick that overlays the side `overlay` mm: pins in
    /// the cup and the arm's knuckle, by it (`pins`: the cup's size and the arm's length; the
    /// plate only holds the arm on the side, it does not move the door).
    pub fn new(hinge: &Hinge, t: f64, overlay: f64) -> Linkage {
        let cup = -overlay + hinge.boring + hinge.cup_d / 2.0;
        let [d, g] = pins(hinge).map(|p| p.map(|[x, y]| [cup + x, y]));
        Linkage {
            d,
            g,
            f: [-overlay, -t],
        }
    }

    /// Where the door's point `p` (as it stands shut) is turned by the angle whose sine and
    /// cosine are `turn`, the door shifted by `s`.
    fn at(&self, p: P, (sin, cos): P2, s: P) -> P {
        let (x, y) = (p[0] - self.f[0], p[1] - self.f[1]);
        [
            self.f[0] + cos * x + sin * y + s[0],
            self.f[1] - sin * x + cos * y + s[1],
        ]
    }

    /// The line F's shift at each whole degree from 0 to `top`, the links kept at their length
    /// (Newton's method from the degree before); `Err` with the degree where it locks.
    fn shifts(&self, top: usize) -> Result<Vec<P>, usize> {
        let l = [0, 1].map(|i| dist(self.d[i], self.g[i]));
        let (mut s, mut out) = ([0.0, 0.0], vec![[0.0, 0.0]]);
        for deg in 1..=top {
            let turn = (deg as f64).to_radians().sin_cos();
            // a degree it does not settle in is past where it locks (no closed linkage there)
            let mut settled = false;
            for _ in 0..30 {
                let p = [0, 1].map(|i| self.at(self.d[i], turn, s));
                let r = [0, 1].map(|i| dist(p[i], self.g[i]));
                let f = [r[0] - l[0], r[1] - l[1]];
                if f[0].abs().max(f[1].abs()) < 1e-10 {
                    settled = true;
                    break;
                }
                let j = [0, 1].map(|i| [0, 1].map(|k| (p[i][k] - self.g[i][k]) / r[i]));
                let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
                if det.abs() < 1e-6 {
                    return Err(deg);
                }
                s[0] -= (j[1][1] * f[0] - j[0][1] * f[1]) / det;
                s[1] -= (-j[1][0] * f[0] + j[0][0] * f[1]) / det;
            }
            if !settled {
                return Err(deg);
            }
            out.push(s);
        }
        Ok(out)
    }

    /// The least gap at `deg` (shifted `s`) from a door that stands `off` mm further out than
    /// the linkage's (its real edge), to the side's front (x from -t to 0, y >= 0) and to the
    /// next cabinet's door (x <= -t, y from -t to 0): from its hinge edge, through its
    /// thickness, and the first 40 mm of its back face.
    fn gaps(&self, deg: f64, s: P, t: f64, off: f64) -> [f64; 2] {
        let edge = self.f[0];
        let edge_points = (0..=t.ceil() as usize).map(|k| [edge, -(k as f64).min(t)]);
        let back = (1..40).map(|u| [edge + u as f64, 0.0]);
        let mut least = [f64::MAX; 2];
        let turn = deg.to_radians().sin_cos();
        let norm = |a: f64, b: f64| (a * a + b * b).sqrt();
        for p in edge_points.chain(back).map(|p| self.at(p, turn, s)) {
            let (x, y) = (p[0] + off, p[1]);
            let side = norm((-t - x).max(x).max(0.0), (-y).max(0.0));
            let other = norm((x + t).max(0.0), (-t - y).max(y).max(0.0));
            least = [least[0].min(side), least[1].min(other)];
        }
        least
    }
}

/// The line's shift, across and front to back, at each whole degree up to the door's opening
/// `top`: a door `t` thick with a `reveal`, on `hinge`. The linkage is sized for a door that
/// overlays the side by `t - reveal / 2` (17 mm for 18 mm boards and a 2 mm reveal); the real
/// door's edge is a reveal from the side's outside, half a reveal further out, and moves the
/// same. Refused only when the linkage locks before `top`: a door that hits the side or the next
/// door on the way is the user's to fix, as with Simple.
pub fn travel(hinge: &Hinge, t: f64, reveal: f64, top: f64) -> Result<[Vec<f64>; 2], String> {
    let linkage = Linkage::new(hinge, t, t - reveal / 2.0);
    let top = top.round() as usize;
    let name = &hinge.name;
    let fix = "change its Cup diameter, Boring distance or Arm length, pick a smaller Hinge opening, or pick Simple hinge motion";
    let shifts = linkage.shifts(top).map_err(|deg| {
        format!("`{name}` cannot open this door {top} degrees with Real hinge motion: its linkage locks at {deg} degrees; {fix}")
    })?;
    Ok([0, 1].map(|i| shifts.iter().map(|s| s[i]).collect()))
}

/// Where the door `travel` opens hits the side or the next cabinet's door on the way (within
/// `CLEAR`), said, not refused: it is built all the same, and the user moves the hinge or
/// opens it less.
pub fn hits(hinge: &Hinge, t: f64, reveal: f64, travel: &[Vec<f64>; 2]) -> Option<String> {
    let linkage = Linkage::new(hinge, t, t - reveal / 2.0);
    let top = travel[0].len() - 1;
    (1..=top).find_map(|deg| {
        let [side, other] = linkage.gaps(deg as f64, [travel[0][deg], travel[1][deg]], t, reveal / 2.0);
        let what = if side < other { "the side" } else { "the next door" };
        (side.min(other) < CLEAR).then(|| {
            format!("real: on `{}` the door hits {what} at {deg} degrees: pick a smaller Hinge opening or another hinge", hinge.name)
        })
    })
}

/// A follower's travel at each degree of a whole turn from its travel up to the door's
/// opening: then a smooth way to 0 at half a turn, and the second half the first's negative
/// (`L(d + 180) = -L(d)`). The cam is then as wide everywhere, so a follower on either side of
/// its axis gets the same travel: SolidCraft picks the side, and it does not matter.
fn turn(travel: &[f64]) -> Vec<f64> {
    let top = travel.len() - 1;
    let mut out = travel.to_vec();
    let (p0, m0) = (travel[top], travel[top] - travel[top.saturating_sub(1)]);
    let m1 = -(travel.get(1).copied().unwrap_or(0.0) - travel[0]);
    let n = (180 - top) as f64;
    for d in top + 1..180 {
        let u = (d - top) as f64 / n;
        let (u2, u3) = (u * u, u * u * u);
        let h =
            p0 * (2.0 * u3 - 3.0 * u2 + 1.0) + m0 * n * (u3 - 2.0 * u2 + u) + m1 * n * (u3 - u2);
        out.push(h);
    }
    let half: Vec<f64> = out.iter().map(|v| -v).collect();
    out.extend(half);
    out
}

/// The cam profile's points about the line, in the door's frame (x across the door from its
/// hinge edge, y into the carcass), for a follower on the line at `along` degrees: its radius
/// under the follower when the door stands at d degrees is r0 less the travel.
pub fn profile(travel: &[f64], along: f64) -> Vec<P> {
    let full = turn(travel);
    let r0 = 40.0 + full.iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    (0..360)
        .step_by(STEP)
        .map(|d| {
            let r = r0 - full[d];
            let (sin, cos) = (along + d as f64).to_radians().sin_cos();
            [r * cos, r * sin]
        })
        .collect()
}

/// `e` plus `v` mm, as an expression.
fn plus(e: &str, v: f64) -> String {
    let v = (v * 1e4).round() / 1e4;
    match v < 0.0 {
        true => format!("{e} - {}", mm(-v)),
        false => format!("{e} + {}", mm(v)),
    }
}

/// Real hinge's door: `part` hangs on two carriers that two sliders move, and turns on the
/// second about the upright `line` (x and y in the cabinet's coordinates), `turn` the way it
/// opens, up to `limit`; two cams make the sliders follow the door's joint, from `travel`
/// (`travel`). `z` is the profiles' height. The door's front faces -Y, so its frame's x is
/// along -`turn` X and its y along Y. With `links`, the door's thickness, the second profile's
/// sketch also holds the door's pins D1 and D2 (`links`).
#[allow(clippy::too_many_arguments)]
pub fn hinge(
    kit: &Kit,
    part: &str,
    line: [&str; 2],
    z: &str,
    turn: i32,
    limit: f64,
    travel: &[Vec<f64>; 2],
    links: Option<&str>,
) {
    let name = &kit.name;
    let joint = format!("{name} {part} hinge");
    let carriers = [
        format!("{part} hinge carrier X"),
        format!("{part} hinge carrier"),
    ];
    kit.push(("component.activate", json!({"component": name})));
    for c in &carriers {
        let args = json!({"name": format!("{name} {c}"), "grounded": false, "activate": false});
        kit.push(("component.create", args));
    }
    // the door's frame: x across it from the hinge edge, y into the carcass
    let (x, y) = ([-turn, 0, 0], [0, 1, 0]);
    let origin = |occurrence: String, z: [i32; 3]| json!({"occurrence": occurrence, "point": [0, 0, 0], "z": z});
    let bases = [format!("{name}:1"), format!("{name} {}:1", carriers[0])];
    for (i, (axis, slider)) in [(x, "X"), (y, "Y")].into_iter().enumerate() {
        let carrier = format!("{name} {}:1", carriers[i]);
        // as built: the two origins on one line, `flip` so nothing moves
        kit.push((
            "joint.create",
            json!({"type": "slider", "name": format!("{joint} {slider}"), "flip": true,
                "a": origin(bases[i].clone(), axis), "b": origin(carrier, axis)}),
        ));
    }
    kit.hinge(part, Some(&carriers[1]), "hinge", line, None, turn, limit);
    // The profiles, in the door's component, about the line.
    kit.push((
        "component.activate",
        json!({"component": format!("{name} {part}")}),
    ));
    for (i, slider) in ["X", "Y"].into_iter().enumerate() {
        let sketch = format!("{joint} cam {slider}");
        let points: Vec<[String; 2]> = (profile(&travel[i], 90.0 * i as f64).iter())
            .map(|p| {
                let world = [-f64::from(turn) * p[0], p[1]];
                [plus(line[0], world[0]), plus(line[1], world[1])]
            })
            .collect();
        kit.push((
            "sketch.create",
            json!({"plane": "XY", "name": sketch, "offset": z}),
        ));
        kit.push((
            "sketch.spline.fit_point",
            json!({"points": points, "periodic": true}),
        ));
        // every hinge's pins stand on the same two upright lines
        for (k, d) in links
            .filter(|_| i == 1)
            .map_or(vec![], |t| at(kit, line, turn, t, 0))
        {
            kit.push((
                "sketch.point",
                json!({"point": d, "id": format!("D{}", k + 1)}),
            ));
        }
        kit.push(("sketch.finish", json!({})));
    }
    kit.push(("component.activate", json!({"component": name})));
    for slider in ["X", "Y"] {
        // the follower's line through the door's hinge line
        let tip =
            json!({"occurrence": format!("{name} {part}:1"), "axis": format!("{joint} axis")});
        kit.push((
            "joint.cam",
            json!({"a": joint, "b": format!("{joint} {slider}"),
                "profile": {"sketch": format!("{joint} cam {slider}")}, "tip": tip}),
        ));
    }
}

/// The door's pins D1 and D2 (`end` 0) or the arm's G1 and G2 (1), x and y in the cabinet's
/// coordinates: off the cup's centre on the back face of a door `t` thick whose front hinge-side
/// edge is `line`, opening `turn`.
fn at(kit: &Kit, line: [&str; 2], turn: i32, t: &str, end: usize) -> Vec<(usize, [String; 2])> {
    let [x, y] = cup(kit, line, turn, t);
    let sign = -f64::from(turn);
    (pins(&kit.hw)[end].iter().enumerate())
        .map(|(k, p)| (k, [plus(&x, sign * p[0]), plus(&y, p[1])]))
        .collect()
}

/// The cup's centre on the door's back face (`at`).
fn cup(kit: &Kit, line: [&str; 2], turn: i32, t: &str) -> [String; 2] {
    let inset = kit.hw.cup_inset();
    let x = match turn < 0 {
        true => format!("{} + {inset}", line[0]),
        false => format!("{} - {inset}", line[0]),
    };
    [x, format!("{} + {t}", line[1])]
}

/// Real hinge's links (#504): each hinge of the door `part`, at the heights `cups`, as its
/// four-bar: the cup in the door, the arm on the side, and two links between them that the
/// door's turn moves; `hinge` with `links` made first. `line` is the door's front hinge-side
/// edge, `t` its thickness, `turn` the way it opens. Each link is a copy of its model in the
/// cabinet, its origin at its pin G and its X towards D: `<Door> hinge <n> link <k> G` (n 1 the
/// top hinge) turns it there on the side, and `... D`, a pin_slot at the door's pin D (the
/// cam sketch's point), lets it turn and slide up to 0.2 mm along it there (the cams' error).
/// No joint point is a number: G is the copy's origin, placed by the cabinet's expressions.
pub fn links(kit: &Kit, part: &str, line: [&str; 2], turn: i32, cups: &[String], t: &str) {
    let name = &kit.name;
    let door = format!("{name} {part}");
    let [d, g] = pins(&kit.hw);
    let sign = -f64::from(turn);
    let model = kit.hw.model(0.0);
    let axes = [[0, -1, 0], [turn, 0, 0]];
    let [x, y] = cup(kit, line, turn, t);
    let sketch = format!("{door} hinge cam Y");
    for (j, z) in cups.iter().enumerate() {
        let at_cup = json!([x, y, z]);
        super::copy(
            kit,
            &format!("{model} cup"),
            &door,
            at_cup.clone(),
            axes,
            None,
        );
        super::copy(kit, &format!("{model} arm"), name, at_cup, axes, None);
        let n = match j {
            0 => 2,
            1 => 1,
            _ => j + 1,
        };
        for (k, gk) in at(kit, line, turn, t, 1) {
            let link = format!("{door} hinge {n} link {}", k + 1);
            let length = dist(d[k], g[k]);
            let (cos, sin) = (
                sign * (d[k][0] - g[k][0]) / length,
                (d[k][1] - g[k][1]) / length,
            );
            let matrix = json!([[cos, -sin, 0, gk[0]], [sin, cos, 0, gk[1]], [0, 0, 1, z]]);
            let copy = json!({"component": kit.hw.link(length), "parent": name, "_matrix": matrix, "_as": link});
            kit.push(("occurrence.copy", copy));
            let pin = json!({"occurrence": format!("{door}:1"), "sketch": sketch,
                "point": format!("D{}", k + 1), "x": [cos, sin, 0]});
            let joints = [
                json!({"type": "revolute", "a": format!("{name}:1"), "_b": link, "name": format!("{link} G")}),
                json!({"type": "pin_slot", "_a": link, "b": format!("{door}:1"), "at": pin,
                    "limits": [null, [-0.2, 0.2]], "name": format!("{link} D")}),
            ];
            for args in joints {
                kit.push(("joint.as_built", args));
            }
        }
    }
}

#[cfg(test)]
mod tests;
