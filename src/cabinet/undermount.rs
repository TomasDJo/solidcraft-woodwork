//! What an undermount slide needs of a box and its cabinet: a drawer's (`drawers`) and a
//! rollout's (`rollouts`).

use super::Cabinet;
use crate::fittings;
use crate::hardware::{self, Undermount};
use crate::kit::mm;

/// A box's pair of undermount slides.
pub struct Slides<'a> {
    /// The box's part, whose component it is: `Drawer 1`.
    pub part: &'a str,
    /// The box's lower left front corner.
    pub corner: [&'a str; 3],
    pub box_w: &'a str,
    /// The front face of the box's back, and its boards' thickness.
    pub back_y: &'a str,
    pub boards: &'a str,
    /// The slide's type and length as the cut list has them.
    pub kind: &'a str,
    pub label: &'a str,
    pub spec: Undermount,
    /// Where the screw holes behind the front of the opening are counted from.
    pub from: &'a str,
    /// The strip's part and thickness between the slide and the left and the right side.
    pub spacers: [Option<(String, &'a str)>; 2],
}

/// The box's length on a slide `label` long: as long, or as much shorter as a custom one says.
pub fn box_length(spec: &Undermount, label: &str) -> String {
    match spec.shorter > 0.0 {
        true => format!("({label} - {})", mm(spec.shorter)),
        false => label.to_string(),
    }
}

impl Slides<'_> {
    /// The faces the slides are screwed to: each side's inner face, or its spacer's.
    fn faces(&self, cabinet: &Cabinet) -> [String; 2] {
        let Cabinet { ew, et, .. } = cabinet;
        let [left, right] = &self.spacers;
        [
            match left {
                Some((_, thick)) => format!("{et} + {thick}"),
                None => et.clone(),
            },
            match right {
                Some((_, thick)) => format!("{ew} - {et} - {thick}"),
                None => format!("{ew} - {et}"),
            },
        ]
    }

    /// The box's back notched over the runners at each lower corner (35 mm from the box's
    /// outside), their rear hooks' holes in it (the left one named as a slide's first hole,
    /// which the cut list counts), and a runner model under each side, hung on its cabinet
    /// profile, which is screwed to the carcass side.
    pub fn hang(&self, cabinet: &Cabinet) {
        let kit = cabinet.kit;
        let Slides {
            part,
            corner: [x, y, z],
            box_w,
            back_y,
            boards: bt,
            kind,
            label,
            spec,
            ..
        } = self;
        let back = format!("{part} Box back");
        let target = [format!("{} {back}", kit.name)];
        let lift = format!("{z} + {}", mm(spec.recess));
        let (y0, hook_z) = (format!("{back_y} - 1 mm"), format!("{lift} + 7 mm"));
        let half = mm(hardware::UNDER_SIZE[0] / 2.0);
        // the runner's model is made for the usual recess
        let runner_z = match spec.recess == hardware::UNDER_RECESS {
            true => z.to_string(),
            false => format!("{z} + {}", mm(spec.recess - hardware::UNDER_RECESS)),
        };
        let ends = [
            (
                x.to_string(),
                format!("{x} + 17.5 mm"),
                "Left",
                format!("{x} + {bt} + {half}"),
            ),
            (
                format!("{x} + {box_w} - 35 mm"),
                format!("{x} + {box_w} - 17.5 mm"),
                "Right",
                format!("{x} + {box_w} - {bt} - {half}"),
            ),
        ];
        let component = format!("{} {part}", kit.name);
        for (k, (notch_x, hook_x, side, runner_x)) in ends.iter().enumerate() {
            kit.panel(
                &format!("{back} notch {}", k + 1),
                [notch_x, &y0, &format!("{z} - 1 mm")],
                [
                    "35 mm",
                    &format!("{bt} + 2 mm"),
                    &format!("{} + 1 mm", mm(spec.recess)),
                ],
                Some(&target),
            );
            let at = kit.at(hook_x, &format!("{back_y} + {bt}"), &hook_z);
            let what = format!("{side} slide 1 ({label}, {kind})");
            fittings::hole(kit, &back, at, [0, -1, 0], "6 mm", "10 mm", &what);
            let model = format!("{} {label}", hardware::SLIDE_UNDER);
            let upright = hardware::upright([0, -1, 0]);
            let at = kit.at(runner_x, y, &runner_z);
            hardware::copy(kit, &model, &component, at, upright, None);
        }
        // The cabinet profiles, in the cabinet's component so that they stay when the box is
        // out. One model for both sides: the right one is turned half round, so it starts at
        // the slide's back end.
        let model = format!("{} {label}", hardware::SLIDE_PROFILE);
        let [left, right] = self.faces(cabinet);
        let profiles = [
            (left, y.to_string(), [0, -1, 0]),
            (right, format!("{y} + {label}"), [0, 1, 0]),
        ];
        for (face, from, into) in &profiles {
            let upright = hardware::upright(*into);
            hardware::copy(kit, &model, &kit.name, kit.at(face, from, z), upright, None);
        }
    }

    /// The profiles' screw holes in each carcass side, through a spacer first: at the shared
    /// `HW_setback` and the last whole `HW_pitch` the length allows, or where a custom slide
    /// has them.
    pub fn screws(&self, cabinet: &Cabinet) {
        let Cabinet { kit, ew, et, .. } = cabinet;
        let Slides {
            part, label, spec, ..
        } = self;
        let z = format!("{} + {}", self.corner[2], mm(spec.hole_up));
        let along: Vec<String> = match spec.holes[0] > 0.0 {
            true => (spec.holes.iter().filter(|h| **h > 0.0))
                .map(|h| mm(*h))
                .collect(),
            false => vec![
                "HW_setback".into(),
                format!("HW_setback + floor(({label} - 2*HW_setback) / HW_pitch) * HW_pitch"),
            ],
        };
        let sides = [
            ("Side L", et.to_string(), -1),
            ("Side R", format!("{ew} - {et}"), 1),
        ];
        let faces = self.faces(cabinet);
        for (((side, inner, out), face), spacer) in sides.iter().zip(&faces).zip(&self.spacers) {
            for (k, along) in along.iter().enumerate() {
                let y = format!("{} + {along}", self.from);
                let into = [*out, 0, 0];
                if let Some((strip, thick)) = spacer {
                    let what = format!("slide {}", k + 1);
                    let at = kit.at(face, &y, &z);
                    fittings::hole(kit, strip, at, into, "HW_screw_d", thick, &what);
                }
                let what = format!("{part} slide {}", k + 1);
                let depth = hardware::screw_depth(et);
                let at = kit.at(inner, &y, &z);
                fittings::hole(kit, side, at, into, "HW_screw_d", &depth, &what);
            }
        }
    }
}
