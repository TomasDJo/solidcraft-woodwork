//! The Drawer slide item a cabinet's drawers run on (#498): its lengths, side clearance, room
//! behind, recess and hole pattern. A measurement equal to Woodwork's keeps its shared
//! parameter (`HW_slide_t`, `HW_setback`, `HW_pitch`), so changing one in Parameters still cuts
//! every board again; another is written into the cabinet's expressions in mm. Woodwork's
//! lengths keep today's standard ones, inches too (`SLIDES`, `UNDER`).

use super::{PICKED, PROFILE_SCREWS, SLIDES, UNDER};
use crate::kit::{check, mm};
use serde_json::Value;

/// Woodwork's side clearance (`HW_slide_t`), room behind, recess, first hole and spacing.
const STANDARD: [f64; 5] = [12.7, 3.0, 13.0, 37.0, 32.0];

/// How much narrower inside than the opening an undermount slide's box is (Blum's rule).
pub const NARROWER: f64 = 42.0;

/// The item's measurements, in mm.
#[derive(Clone, Debug, PartialEq)]
pub struct Slide {
    /// The item's name, for a refusal.
    pub name: String,
    pub under: bool,
    /// Its kind as `SLIDE_TYPES` keys it (`under_full`).
    pub kind: &'static str,
    /// The lengths it comes in, in mm.
    pub lengths: Vec<f64>,
    /// Between the box's side and the carcass's, each side (side-mount).
    pub side_clear: f64,
    /// Room the slide leaves behind it in the box's depth (in the inside, undermount).
    pub behind: f64,
    /// How far the box's bottom stands above the sides' lower edge (undermount).
    pub recess: f64,
    pub first_hole: f64,
    pub hole_pitch: f64,
    /// Undermount (#477): the box's inside narrower than the opening, the box shorter than the
    /// slide, and the side holes, over the box's lower edge and behind the front of the opening
    /// (none for `first_hole` and `hole_pitch`).
    pub narrower: f64,
    pub shorter: f64,
    pub hole_height: f64,
    pub holes: Vec<f64>,
}

impl Slide {
    /// The cabinet's resolved Drawer slide item (`own::items::slide_of`); a measurement it
    /// lacks is Woodwork's.
    pub fn of(item: &Value) -> Slide {
        let v = |key: &str, i: usize| item[key].as_f64().unwrap_or(STANDARD[i]);
        let under = item["fitting"] == "under";
        let lengths: Vec<f64> = (item["lengths"].as_array().into_iter().flatten())
            .filter_map(Value::as_f64)
            .collect();
        let lengths = match lengths.is_empty() {
            true => standard(under).iter().map(|s| s.1).collect(),
            false => lengths,
        };
        Slide {
            name: item["name"].as_str().unwrap_or("Drawer slide").to_string(),
            under,
            kind: crate::own::catalogue::slide_kind(item),
            lengths,
            side_clear: v("side_clear", 0),
            behind: v("behind", 1),
            recess: v("recess", 2),
            first_hole: v("first_hole", 3),
            hole_pitch: v("hole_pitch", 4),
            narrower: item["narrower"].as_f64().unwrap_or(NARROWER),
            shorter: item["shorter"].as_f64().unwrap_or(0.0),
            hole_height: item["hole_height"].as_f64().unwrap_or(PROFILE_SCREWS),
            holes: (item["holes"].as_array().into_iter().flatten())
                .filter_map(Value::as_f64)
                .collect(),
        }
    }

    fn size(parameter: &str, value: f64, standard: f64) -> String {
        match value == standard {
            true => parameter.to_string(),
            false => mm(value),
        }
    }

    /// The clearance each side: `HW_slide_t` for Woodwork's.
    pub fn clear(&self) -> String {
        Self::size("HW_slide_t", self.side_clear, STANDARD[0])
    }

    /// The first screw hole behind the box's (and the opening's) front.
    pub fn setback(&self) -> String {
        Self::size("HW_setback", self.first_hole, STANDARD[3])
    }

    pub fn pitch(&self) -> String {
        Self::size("HW_pitch", self.hole_pitch, STANDARD[4])
    }

    /// What the members' model names add for another clearance (` t13`), the runner's for
    /// another recess (` r15`).
    pub fn members(&self) -> String {
        match self.side_clear == STANDARD[0] {
            true => String::new(),
            false => format!(" t{}", self.side_clear),
        }
    }

    pub fn runner(&self) -> String {
        match self.recess == STANDARD[2] {
            true => String::new(),
            false => format!(" r{}", self.recess),
        }
    }

    /// Whether it comes in Woodwork's lengths: then today's standard ones, inches included.
    fn standard_lengths(&self) -> bool {
        let ours: Vec<f64> = standard(self.under).iter().map(|s| s.1).collect();
        self.lengths == ours
    }

    /// The lengths Auto picks from in a design in `unit`, shortest first, each with its label.
    pub fn choices(&self, unit: &str) -> Vec<(String, f64)> {
        match self.standard_lengths() {
            true => (standard_all(self.under).iter())
                .filter(|s| s.0.ends_with(unit))
                .map(|s| (s.0.to_string(), s.1))
                .collect(),
            false => {
                let mut all: Vec<f64> = self.lengths.clone();
                all.sort_by(f64::total_cmp);
                all.into_iter().map(|v| (mm(v), v)).collect()
            }
        }
    }

    /// The lengths Auto takes: `choices` without the undermount one that is only a pick (`PICKED`).
    pub fn auto_choices(&self, unit: &str) -> Vec<(String, f64)> {
        let mut all = self.choices(unit);
        all.retain(|s| !self.under || s.0 != PICKED);
        all
    }

    /// The slide's length, in mm and as a length with its unit (`450 mm`, `18 in`): `field` is
    /// `slide_length`, `auto` (the longest of its lengths that fits `room_mm` less the room
    /// behind) or one of its lengths.
    pub fn length(&self, field: &str, unit: &str, room_mm: f64) -> Result<(f64, String), String> {
        let room = room_mm - self.behind;
        let ours = self.standard_lengths();
        let name = &self.name;
        let behind = self.behind;
        if field == "auto" {
            let all = self.auto_choices(unit);
            let shortest = all.first().map_or(String::new(), |s| s.0.clone());
            return match all.iter().rfind(|(_, v)| *v <= room + 1e-9) {
                Some((label, v)) => Ok((*v, label.clone())),
                None if ours => Err(format!(
                    "the drawer boxes are {room_mm:.0} mm deep: no standard slide fits (the shortest is `{shortest}`, with {behind} mm behind it)"
                )),
                None => Err(format!(
                    "the drawer boxes are {room_mm:.0} mm deep: no length of `{name}` fits (the shortest is {shortest}, with {behind} mm behind it)"
                )),
            };
        }
        let found = match ours {
            true => (standard_all(self.under).iter())
                .find(|s| s.0 == field)
                .map(|s| (s.1, s.0.to_string())),
            false => (self.choices(unit).into_iter())
                .find(|s| s.0 == field)
                .map(|(label, v)| (v, label)),
        };
        let (v, label) = match (found, ours) {
            (Some(found), _) => found,
            (None, true) => {
                return Err(
                    "slide_length must be auto or a standard length such as `450 mm` or `18 in`"
                        .into(),
                )
            }
            (None, false) => {
                let listed: Vec<String> = (self.choices(unit).iter())
                    .map(|s| s.1.to_string())
                    .collect();
                return Err(format!(
                    "a `{field}` slide is not in `{name}`'s lengths ({}): pick one of them, or Auto",
                    listed.join(", ")
                ));
            }
        };
        check(
            v <= room + 1e-9,
            &format!("a `{label}` slide does not fit drawer boxes {room_mm:.0} mm deep: pick a shorter one, or Auto"),
        )?;
        Ok((v, label))
    }
}

/// Woodwork's lengths in mm for a side-mount or undermount slide.
fn standard(under: bool) -> Vec<(&'static str, f64)> {
    (standard_all(under).iter())
        .filter(|s| s.0.ends_with("mm"))
        .copied()
        .collect()
}

fn standard_all(under: bool) -> &'static [(&'static str, f64)] {
    match under {
        true => &UNDER,
        false => &SLIDES,
    }
}

#[cfg(test)]
mod tests;
