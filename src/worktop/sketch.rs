//! The cut-out from a sketch (#328): a closed sketch of the user's own, read from
//! `sketch.inspect` and cut along its own profile, arcs and all.
//!
//! The app extrudes the sketch itself, so the code needs the outline's points only to know which
//! pieces it crosses.

use super::{Piece, V};
use crate::kit::check;
use serde_json::Value;

/// How far a chord of an arc may be off the arc itself, in mm (#328).
const CHORD: f64 = 0.5;

/// How nearly the curve before an arc must come back along the arc's own tangent for the joint
/// to be a cusp, where neither that curve nor the loop's way round says which way the arc goes
/// (#328).
const CUSP: f64 = 0.99;

/// The plane a sketch is drawn on, in the world: where it is and which way its axes go.
struct Plane {
    origin: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
}

impl Plane {
    /// A point in the sketch's plane, in the world (x and y: the plane is level).
    fn world(&self, at: V) -> V {
        [
            self.origin[0] + at[0] * self.x[0] + at[1] * self.y[0],
            self.origin[1] + at[0] * self.x[1] + at[1] * self.y[1],
        ]
    }
}

/// The cut-out's sketch: the plane it is drawn on, and its outline in the world.
pub struct Sketch {
    /// The sketch's feature id, for `solid.extrude`.
    pub id: u64,
    /// The plane's height in the world, mm.
    pub z: f64,
    /// The profile the picked curve is in, by the reply's own number, for `solid.extrude`.
    /// `None` when the curve is in no profile: the curve alone is what is cut.
    pub profile: Option<usize>,
    /// The outline's points in the world.
    pub points: Vec<V>,
    /// Where two adjacent points are joined without an edge between them: an unknown arc's
    /// two runs meet end to start there, and the chord between them is not the outline's
    /// (#328). Each entry is an index `i` for the pair (`points[i]`, `points[i + 1]`).
    breaks: Vec<usize>,
}

impl Sketch {
    /// Whether the outline would remove a whole piece: it holds all four corners of one. That is
    /// the outline of the top's own edges (the face's projected lines, #470), which cutting
    /// would take whole. A notch past an edge, or one over a joint, does not.
    pub fn swallows(&self, pieces: &[Piece]) -> bool {
        pieces.iter().any(|piece| {
            let (at, size) = piece.world_box([0.0, 0.0, piece.length(), piece.depth]);
            [
                [0.0, 0.0],
                [size[0], 0.0],
                [size[0], size[1]],
                [0.0, size[1]],
            ]
            .iter()
            .all(|c| self.holds([at[0] + c[0], at[1] + c[1]]))
        })
    }

    /// Whether the outline holds the point, on its edge too: a crossing count, with a point
    /// within a hair of an edge held.
    fn holds(&self, p: V) -> bool {
        let n = self.points.len();
        let mut inside = false;
        for i in 0..n {
            let (a, b) = (self.points[i], self.points[(i + 1) % n]);
            let (d, e) = ([b[0] - a[0], b[1] - a[1]], [p[0] - a[0], p[1] - a[1]]);
            let len2 = d[0] * d[0] + d[1] * d[1];
            let t = match len2 > 0.0 {
                true => ((e[0] * d[0] + e[1] * d[1]) / len2).clamp(0.0, 1.0),
                false => 0.0,
            };
            let off = [e[0] - t * d[0], e[1] - t * d[1]];
            if off[0] * off[0] + off[1] * off[1] < 1e-6 {
                return true;
            }
            if (a[1] > p[1]) != (b[1] > p[1])
                && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
            {
                inside = !inside;
            }
        }
        inside
    }

    /// Whether the outline crosses the piece: a segment of it goes into the piece's box. The
    /// outline's box would answer the same question for a convex outline, and wrongly for a
    /// concave one (a piece the box reaches but the outline does not).
    pub fn crosses(&self, piece: &Piece) -> bool {
        let (at, size) = piece.world_box([0.0, 0.0, piece.length(), piece.depth]);
        let lo = at;
        let hi = [at[0] + size[0], at[1] + size[1]];
        let points = &self.points;
        // A break's pair is no edge: it is the join between the two sampled ways of an
        // unknown arc, a chord the outline never runs along (#328).
        (0..points.len().saturating_sub(1))
            .any(|i| !self.breaks.contains(&i) && crosses_box(points[i], points[i + 1], lo, hi))
            || points
                .last()
                .zip(points.first())
                .is_some_and(|(last, first)| crosses_box(*last, *first, lo, hi))
    }
}

/// Whether the segment from `a` to `b` crosses the box (lo, hi): Liang-Barsky, the parameter of
/// the segment against each of the box's four sides.
fn crosses_box(a: V, b: V, lo: V, hi: V) -> bool {
    let (mut t0, mut t1) = (0.0f64, 1.0f64);
    for i in 0..2 {
        let d = b[i] - a[i];
        for (p, q) in [(-d, a[i] - lo[i]), (d, hi[i] - a[i])] {
            if p.abs() < 1e-12 {
                if q < 0.0 {
                    return false;
                }
                continue;
            }
            let r = q / p;
            match p < 0.0 {
                true => t0 = t0.max(r),
                false => t1 = t1.min(r),
            }
            if t0 > t1 {
                return false;
            }
        }
    }
    true
}

/// A point in the sketch's plane, `[x, y]`.
fn at(v: &Value) -> Option<V> {
    let p = v.as_array()?;
    Some([p.first()?.as_f64()?, p.get(1)?.as_f64()?])
}

/// A point or a direction in the world, `[x, y, z]`.
fn xyz(v: &Value) -> Option<[f64; 3]> {
    let p = v.as_array()?;
    Some([
        p.first()?.as_f64()?,
        p.get(1)?.as_f64()?,
        p.get(2)?.as_f64()?,
    ])
}

/// How many chords an arc of `radius` and `sweep` (in radians) takes: the sagitta of a chord
/// of `angle` is `r (1 - cos (angle / 2))`, so that no chord is more than `CHORD` off the arc.
// ponytail: at most 512 chords, which keeps the reply's size bounded: the sagitta of a
// 512-chord circle is about 1.9e-5 of the radius, so the rule holds for every radius a
// worktop cut-out can have (up to about 26 000 mm).
fn chords(radius: f64, sweep: f64) -> usize {
    let r = radius.abs();
    if r < 1e-9 {
        return 1;
    }
    let step = 2.0 * (1.0 - CHORD / r).clamp(-1.0, 1.0).acos();
    match step > 1e-6 {
        true => ((sweep / step).ceil() as usize).clamp(1, 512),
        false => 1,
    }
}

/// The way an arc goes at a point: the radius turned a quarter turn, `ccw` the way it goes.
fn tangent(centre: V, at: V, ccw: bool) -> V {
    let r = [at[0] - centre[0], at[1] - centre[1]];
    let t = match ccw {
        true => [-r[1], r[0]],
        false => [r[1], -r[0]],
    };
    let len = (t[0] * t[0] + t[1] * t[1]).sqrt();
    match len > 0.0 {
        true => [t[0] / len, t[1] / len],
        false => [1.0, 0.0],
    }
}

/// An arc's points in the sketch's plane, from its start to its end: `ccw` the way it goes.
pub fn arc(centre: V, radius: f64, start: V, end: V, ccw: bool) -> Vec<V> {
    let angle = |p: V| (p[1] - centre[1]).atan2(p[0] - centre[0]);
    let (a, b) = (angle(start), angle(end));
    let mut sweep = b - a;
    match ccw {
        true => {
            while sweep <= 0.0 {
                sweep += std::f64::consts::TAU;
            }
        }
        false => {
            while sweep >= 0.0 {
                sweep -= std::f64::consts::TAU;
            }
        }
    }
    let n = chords(radius, sweep.abs());
    (0..=n)
        .map(|i| {
            let t = a + sweep * (i as f64 / n as f64);
            [centre[0] + radius * t.cos(), centre[1] + radius * t.sin()]
        })
        .collect()
}

/// The pick for the cut-out's sketch (#328): it must name a sketch (by its id or its name) and
/// one of its curves. The worktop's entry asks it before the app is called, so that nothing
/// picked is the plugin's own refusal and not the app's answer about a null sketch.
pub fn sketch_pick(pick: &Value) -> Result<(), String> {
    let named = pick["sketch"].as_u64().is_some() || pick["sketch"].as_str().is_some();
    let curve = pick["id"].as_str().is_some_and(|id| !id.is_empty());
    check(named && curve, "pick a line of the cut-out's sketch")
}

/// The cut-out's sketch from `sketch.inspect`'s reply: the plane it is drawn on and the box of
/// its outline, in the world. The outline is the profile the picked curve is in; its arcs are
/// chorded finely enough that no chord is more than `CHORD` off the arc.
pub fn sketch(reply: &Value, curve: &str) -> Result<Sketch, String> {
    let frame = match reply["world_plane"]["origin"].is_array() {
        true => &reply["world_plane"],
        false => &reply["plane"],
    };
    let (Some(origin), Some(x), Some(y)) = (
        xyz(&frame["origin"]),
        xyz(&frame["x_dir"]),
        xyz(&frame["y_dir"]),
    ) else {
        return Err("the cut-out's sketch has no plane".into());
    };
    check(
        x[2].abs() < 1e-6 && y[2].abs() < 1e-6,
        "the cut-out's sketch must be drawn on a horizontal plane",
    )?;
    let plane = Plane { origin, x, y };
    let curves = reply["curves"].as_array().cloned().unwrap_or_default();
    let curve_of = |id: &str| {
        curves
            .iter()
            .find(|c| c["id"].as_str() == Some(id))
            .cloned()
            .unwrap_or(Value::Null)
    };
    // the profile the picked curve is in: its outer loop, in loop order
    let profiles = reply["profiles"].as_array().cloned().unwrap_or_default();
    let found = profiles.iter().position(|p| {
        p["curves"]
            .as_array()
            .is_some_and(|c| c.iter().any(|i| i == curve))
    });
    let loop_of: Vec<String> = match found {
        Some(i) => profiles[i]["curves"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|c| c.as_str().map(String::from))
            .collect(),
        // not in a profile: the picked curve itself, and the app's extrude says if the sketch
        // is not closed
        None => vec![curve.to_string()],
    };
    // A spline in the picked profile is refused: the app does not hand over the curve sampled,
    // so the outline would be its control polygon, which is bigger than the curve and can miss
    // a piece the curve crosses (#328).
    if loop_of
        .iter()
        .any(|id| curve_of(id)["type"].as_str() == Some("spline"))
    {
        return Err(
            "Cut-out: the sketch has a spline; draw the outline with lines and arcs".into(),
        );
    }
    // the profile's own number, as `solid.extrude` takes it: the app extrudes every profile of
    // the sketch by default, so the cut names the one the picked curve is in (#328)
    let profile = found.map(|i| match profiles[i]["index"].as_u64() {
        Some(n) => n as usize,
        None => i,
    });
    // the loop's way round: the chords' area, so that the arcs go with it
    let verts: Vec<V> = loop_of
        .iter()
        .map(|id| at(&curve_of(id)["start_at"]).unwrap_or([0.0, 0.0]))
        .collect();
    let area: f64 = verts
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let w = verts[(i + 1) % verts.len().max(1)];
            v[0] * w[1] - w[0] * v[1]
        })
        .sum::<f64>()
        / 2.0;
    let way_round = match area.abs() > 1e-6 {
        true => Some(area > 0.0),
        false => None,
    };
    // the outline's points: each curve's, the arcs chorded
    let mut ends: Vec<Option<V>> = vec![None; loop_of.len()];
    let mut outline: Vec<V> = vec![];
    let mut breaks: Vec<usize> = vec![];
    for (i, id) in loop_of.iter().enumerate() {
        let c = curve_of(id);
        let kind = c["type"].as_str().unwrap_or_default();
        let start = at(&c["start_at"]);
        let end = at(&c["end_at"]);
        // the join between the two runs of an unknown arc, named by its own two points
        let mut join: Option<(V, V)> = None;
        let mut points = match kind {
            "arc" => {
                let (Some(centre), Some(start), Some(end)) = (at(&c["center_at"]), start, end)
                else {
                    continue;
                };
                let radius = c["radius"].as_f64().unwrap_or(0.0);
                // the way the arc goes: the way the curve before it comes in, else the way the
                // loop goes.
                let way = match ends[(i + loop_of.len() - 1) % loop_of.len().max(1)] {
                    Some(incoming) => {
                        let t = tangent(centre, start, true);
                        let dot = incoming[0] * t[0] + incoming[1] * t[1];
                        // The curve before it coming in along the arc's tangent says the arc
                        // leaves the way it arrives. One that comes back along it is a cusp:
                        // the outline doubles back on itself there, so the curve says nothing,
                        // and neither does the loop's way round — a smooth joint in a clockwise
                        // loop looks exactly the same, and an arc tangent to the sides that
                        // hold it (a sink's corner) runs against the loop. The arc is then
                        // sampled both ways, as when neither is known (#328).
                        if dot < -CUSP {
                            None
                        } else if dot.abs() > 1e-6 {
                            Some(dot > 0.0)
                        } else {
                            way_round
                        }
                    }
                    None => way_round,
                };
                ends[i] = way.map(|ccw| tangent(centre, end, ccw));
                let mut both = match way {
                    Some(ccw) => arc(centre, radius, start, end, ccw),
                    None => {
                        // ponytail: neither the curve before it nor the loop's area says which
                        // way the arc goes — a cusp included — so both are sampled: the box then
                        // holds the outline either way, and may be larger than the outline needs.
                        let mut both = arc(centre, radius, start, end, true);
                        // run 1 ends at the arc's end, run 2 starts again at its start: the pair
                        // between them is a chord the outline does not have (PR #368's review).
                        let from = both.last().copied();
                        let second = both.len();
                        both.extend(arc(centre, radius, start, end, false));
                        join = from.zip(both.get(second).copied());
                        both
                    }
                };
                both.dedup();
                both
            }
            "circle" => {
                let (Some(centre), Some(radius)) = (at(&c["center_at"]), c["radius"].as_f64())
                else {
                    continue;
                };
                ends[i] = None;
                // the whole circle: from its centre back to it
                arc(centre, radius, centre, centre, true)
            }
            "ellipse" => {
                ends[i] = None;
                let (Some(centre), Some(major)) = (at(&c["center_at"]), at(&c["major_at"])) else {
                    continue;
                };
                let minor = c["minor_radius"].as_f64().unwrap_or(0.0);
                let (dx, dy) = (major[0] - centre[0], major[1] - centre[1]);
                let a = (dx * dx + dy * dy).sqrt();
                if a < 1e-9 {
                    continue;
                }
                // its major axis, and the minor one across it
                let (ex, ey) = (dx / a, dy / a);
                // ponytail: a hundred and twenty-eight points round it: an ellipse's curvature
                // varies, so the chords are not the circle's.
                let n = 128;
                (0..n)
                    .map(|i| {
                        let t = std::f64::consts::TAU * (i as f64 / n as f64);
                        [
                            centre[0] + a * t.cos() * ex - minor * t.sin() * ey,
                            centre[1] + a * t.cos() * ey + minor * t.sin() * ex,
                        ]
                    })
                    .collect()
            }
            _ => {
                ends[i] = match (start, end) {
                    (Some(s), Some(e)) => {
                        let d = [e[0] - s[0], e[1] - s[1]];
                        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
                        match len > 0.0 {
                            true => Some([d[0] / len, d[1] / len]),
                            false => None,
                        }
                    }
                    _ => None,
                };
                [start, end].into_iter().flatten().collect()
            }
        };
        points.dedup();
        // The join between an unknown arc's two runs is not an outline edge. It is found here,
        // after the dedup, by its own two points: at a cusp the runs share the arc's
        // endpoints, so a break kept by index could shift when the dedup takes points away —
        // the pair's values survive it, an index recorded before it would not.
        if let Some((from, to)) = join {
            if let Some(at) = points.windows(2).position(|w| w[0] == from && w[1] == to) {
                breaks.push(outline.len() + at);
            }
        }
        outline.extend(points);
    }
    let world: Vec<V> = outline.iter().map(|p| plane.world(*p)).collect();
    check(!world.is_empty(), "the cut-out's sketch has no outline")?;
    let id = reply["id"]
        .as_u64()
        .ok_or("the cut-out's sketch has no id, so it cannot be cut")?;
    Ok(Sketch {
        id,
        z: origin[2],
        profile,
        points: world,
        breaks,
    })
}
