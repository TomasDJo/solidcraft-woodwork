//! The Hinge item a cabinet's doors hang on (#497): the sizes its cups, plate holes and models
//! take. Woodwork's own hinge, or one with the same measurements, keeps the shared parameters
//! (`HW_cup_d` ...), so changing one in Parameters still cuts every board again; any other
//! item's sizes go into the cabinet's expressions as mm.

use super::{ARM_SIZE, HINGE, PLATE, PLATE_SIZE};
use crate::fittings::{CUP_CENTRE, CUP_D, CUP_DEPTH};
use crate::kit::mm;
use serde_json::Value;

/// The item's measurements, in mm, under their keys in Woodwork settings, Hardware.
#[derive(Clone, Debug, PartialEq)]
pub struct Hinge {
    /// The item's name, for a refusal.
    pub name: String,
    pub cup_d: f64,
    pub cup_depth: f64,
    /// From the door's edge to the cup's edge.
    pub boring: f64,
    pub cup_from_end: f64,
    pub plate_setback: f64,
    pub plate_t: f64,
    pub plate_d: f64,
    pub plate_h: f64,
    pub arm_l: f64,
}

/// The keys of the measurements, in `Hinge::values`' order.
const KEYS: [&str; 9] = [
    "cup_d",
    "cup_depth",
    "boring",
    "cup_from_end",
    "plate_setback",
    "plate_t",
    "plate_d",
    "plate_h",
    "arm_l",
];

/// Woodwork's hinge's measurements: those of the shared parameters and of today's models.
const STANDARD: [f64; 9] = [
    CUP_D,
    CUP_DEPTH,
    CUP_CENTRE - CUP_D / 2.0,
    100.0,
    37.0,
    PLATE_SIZE[0],
    PLATE_SIZE[1],
    PLATE_SIZE[2],
    ARM_SIZE[1],
];

impl Hinge {
    /// The cabinet's resolved Hinge item (`_items.hinge`); a measurement it lacks, or no item
    /// at all (a cabinet made before #496), is Woodwork's.
    pub fn of(item: &Value) -> Hinge {
        let v = |i: usize| item[KEYS[i]].as_f64().unwrap_or(STANDARD[i]);
        let name = item["name"].as_str().filter(|n| !n.is_empty());
        Hinge {
            name: name.unwrap_or("Hinge, 35 mm cup").to_string(),
            cup_d: v(0),
            cup_depth: v(1),
            boring: v(2),
            cup_from_end: v(3),
            plate_setback: v(4),
            plate_t: v(5),
            plate_d: v(6),
            plate_h: v(7),
            arm_l: v(8),
        }
    }

    fn values(&self) -> [f64; 9] {
        [
            self.cup_d,
            self.cup_depth,
            self.boring,
            self.cup_from_end,
            self.plate_setback,
            self.plate_t,
            self.plate_d,
            self.plate_h,
            self.arm_l,
        ]
    }

    /// Whether it measures as Woodwork's hinge: then it takes the shared parameters.
    pub fn standard(&self) -> bool {
        self.values() == STANDARD
    }

    fn size(&self, parameter: &str, value: f64) -> String {
        match self.standard() {
            true => parameter.to_string(),
            false => mm(value),
        }
    }

    pub fn cup_d(&self) -> String {
        self.size("HW_cup_d", self.cup_d)
    }

    pub fn cup_depth(&self) -> String {
        self.size("HW_cup_depth", self.cup_depth)
    }

    /// The cup's centre, in from the door's hinge edge: the boring distance and half the cup.
    pub fn cup_inset(&self) -> String {
        self.size("HW_cup_inset", self.boring + self.cup_d / 2.0)
    }

    pub fn cup_from_end(&self) -> String {
        self.size("HW_cup_from_end", self.cup_from_end)
    }

    /// The plate's screw holes, behind the front of the opening.
    pub fn setback(&self) -> String {
        self.size("HW_setback", self.plate_setback)
    }

    /// The least door its cup fits: the cup and a 2 mm skin.
    pub fn least_door(&self) -> f64 {
        self.cup_depth + 2.0
    }

    /// The refusal of a door `t` mm thick that its cup does not fit, if it does not.
    pub fn fits(&self, t: f64) -> Result<(), String> {
        let (depth, least) = (self.cup_depth, self.least_door());
        match t >= least {
            true => Ok(()),
            false => Err(format!(
                "a {depth} mm deep hinge cup (`{}`) needs doors {least} mm or thicker: make Panel thickness {least} mm or more, or pick a hinge with a shallower cup",
                self.name
            )),
        }
    }

    /// The hinge model for an arm cranked `crank` mm (0, 9.5 or 18): `HW hinge` (`HW hinge
    /// crank 18`) for Woodwork's, else named by its sizes, `HW hinge 26x11 p6x40x44 a48`.
    pub fn model(&self, crank: f64) -> String {
        let sized = match self.standard() {
            true => HINGE.to_string(),
            false => format!(
                "{HINGE} {}x{} p{}x{}x{} a{}",
                self.cup_d, self.cup_depth, self.plate_t, self.plate_d, self.plate_h, self.arm_l
            ),
        };
        match crank {
            0.0 => sized,
            _ => format!("{sized} crank {crank}"),
        }
    }

    /// A link of its four-bar (#504), `length` mm between its pins: `HW hinge link 19.03 h16`,
    /// as high as the arm.
    pub fn link(&self, length: f64) -> String {
        let r = |v: f64| (v * 100.0).round() / 100.0;
        format!("{HINGE} link {} h{}", r(length), r(self.plate_h / 3.0))
    }

    /// The mounting plate model: `HW hinge plate`, or `HW hinge plate 6x40x44`.
    pub fn plate(&self) -> String {
        match self.standard() {
            true => PLATE.to_string(),
            false => format!("{PLATE} {}x{}x{}", self.plate_t, self.plate_d, self.plate_h),
        }
    }
}

/// A hinge model's sizes, from its name (`Hinge::model`).
#[derive(Debug, PartialEq)]
pub struct Sized {
    /// The cup's diameter and depth: the shared parameters for Woodwork's hinge, else mm.
    pub cup: [String; 2],
    pub cup_d: f64,
    /// The plate's thickness, depth and height.
    pub plate: [f64; 3],
    pub arm_l: f64,
    pub crank: f64,
}

/// `None` for a name that is no hinge model.
pub fn sized(model: &str) -> Option<Sized> {
    let rest = model.strip_prefix(HINGE)?;
    let (rest, crank) = match rest.split_once(" crank ") {
        Some((head, crank)) => (head, crank.parse().ok()?),
        None => (rest, 0.0),
    };
    if rest.is_empty() {
        let cup = ["HW_cup_d".to_string(), "HW_cup_depth".to_string()];
        let (cup_d, plate, arm_l) = (CUP_D, PLATE_SIZE, ARM_SIZE[1]);
        return Some(Sized {
            cup,
            cup_d,
            plate,
            arm_l,
            crank,
        });
    }
    let numbers = |s: &str| -> Option<Vec<f64>> { s.split('x').map(|n| n.parse().ok()).collect() };
    let mut parts = rest.trim().split(' ');
    let cup = numbers(parts.next()?)?;
    let plate = numbers(parts.next()?.strip_prefix('p')?)?;
    let arm_l: f64 = parts.next()?.strip_prefix('a')?.parse().ok()?;
    match (cup.as_slice(), plate.as_slice()) {
        ([d, depth], [t, pd, h]) => Some(Sized {
            cup: [mm(*d), mm(*depth)],
            cup_d: *d,
            plate: [*t, *pd, *h],
            arm_l,
            crank,
        }),
        _ => None,
    }
}

/// A plate model's sizes, from its name (`Hinge::plate`).
pub fn plate_sized(model: &str) -> Option<[f64; 3]> {
    let rest = model.strip_prefix(PLATE)?.trim();
    if rest.is_empty() {
        return Some(PLATE_SIZE);
    }
    let n: Vec<f64> = rest
        .split('x')
        .map(|n| n.parse().ok())
        .collect::<Option<_>>()?;
    match n.as_slice() {
        [t, d, h] => Some([*t, *d, *h]),
        _ => None,
    }
}
