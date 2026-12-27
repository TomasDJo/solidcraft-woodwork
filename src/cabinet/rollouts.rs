//! Rollouts (#477): pull-out trays behind the doors, each a box on undermount slides in a
//! component of its own on a slider joint, under the shelves.

use super::doors::hinged_left;
use super::drawers::{BOTTOM_GROOVE, BOX_CLEAR};
use super::input::{rollout_slide_item, Input, ROLLOUT_SETBACK};
use super::undermount::{self, Slides};
use super::Cabinet;
use crate::hardware;
use crate::kit::mm;

/// A hinge spacer's height, from the slides' foot: over the profile's flange (45 mm).
const SPACER_H: f64 = 50.0;
/// The side hole heights over a box's lower edge that are inside a spacer, with a screw hole's
/// width to spare: its foot is `BOX_CLEAR` under the box.
pub const SPACER_HOLES: (f64, f64) = (5.0 - BOX_CLEAR, SPACER_H - BOX_CLEAR - 5.0);

/// Where the rollouts and the shelves over them go, as expressions over the floor of the shelf
/// zone.
pub struct Places {
    /// Each box's lower edge.
    pub trays: Vec<String>,
    /// The gap over each shelf (and over each tray, when they are evenly spaced), and where the
    /// first one under the shelves starts.
    pub gap: String,
    pub over: String,
}

/// Evenly: the lowest tray's slides on the floor, and the same gap over each tray and each
/// shelf. With Rollout positions the trays where they say, and the shelves share what is left.
/// `None` without rollouts.
pub fn places(cabinet: &Cabinet) -> Option<Places> {
    let [height, _] = cabinet.erollout.as_ref()?;
    let (_, zone) = cabinet.shelf_zone();
    let Input {
        rollouts,
        rollout_at: at,
        shelves,
        ..
    } = cabinet.input;
    let (n, s, et) = (rollouts as usize, shelves as usize, &cabinet.et);
    let foot = mm(BOX_CLEAR);
    if at[0] > 0.0 {
        let over = format!("{} + {height}", mm(at[n - 1]));
        return Some(Places {
            trays: at[..n].iter().map(|z| mm(*z)).collect(),
            gap: format!("(({zone} - ({over}) - {s}*{et}) / {})", s + 1),
            over,
        });
    }
    let gap = format!(
        "(({zone} - {n}*({height} + {foot}) - {s}*{et}) / {})",
        n + s
    );
    let pitch = format!("({height} + {foot} + {gap})");
    Some(Places {
        trays: (0..n).map(|k| format!("{foot} + {pitch}*{k}")).collect(),
        over: format!("{n}*{pitch} - {gap}"),
        gap,
    })
}

/// The sides a door hinges on, left and right: where a rollout needs its spacer.
fn hinged(input: &Input) -> [bool; 2] {
    let count = input.doors as usize;
    let first = usize::from(input.hinge_right && count != 2);
    match count {
        0 => [false; 2],
        _ => [
            hinged_left(0, count, first, input.inset),
            !hinged_left(count - 1, count, first, input.inset),
        ],
    }
}

/// The trays, each `ROLLOUT_SETBACK` behind the front of the opening, between spacers on the
/// sides a door hinges on: a strip as long as the slide, which is screwed through it.
pub fn build(cabinet: &Cabinet) {
    let (Some(places), Some([height, thick])) = (places(cabinet), &cabinet.erollout) else {
        return;
    };
    let Cabinet {
        kit, ew, et, ein, ..
    } = cabinet;
    let Input {
        d,
        t,
        inset,
        plinth,
        drawers,
        box_t,
        spacer,
        rollout_slide: (long, ref label),
        ..
    } = cabinet.input;
    // the drawers' box boards, whose parameters they have made already
    let [bt, bb] = [
        ("drawer_thickness", box_t[0], "drawer box board thickness"),
        ("drawer_bottom", box_t[1], "drawer box bottom thickness"),
    ]
    .map(|(key, value, comment)| match drawers > 0.0 {
        true => format!("{}_{key}", kit.prefix),
        false => kit.parameter(key, value, comment),
    });
    let (floor, _) = cabinet.shelf_zone();
    let spec = &rollout_slide_item(kit);
    let named = (hardware::SLIDE_TYPES.iter()).find(|k| k.0 == spec.kind);
    let spaced = hinged(&cabinet.input).map(|on| on && spacer > 0.0);
    let y = format!("{ein} + {}", mm(ROLLOUT_SETBACK));
    let box_d = undermount::box_length(spec, label);
    let back_y = format!("{y} + {box_d} - {bt}");
    // the opening's two faces, less the spacers
    let left = match spaced[0] {
        true => format!("{et} + {thick}"),
        false => et.clone(),
    };
    let taken = match spaced.iter().filter(|on| **on).count() {
        0 => String::new(),
        n => format!(" - {n}*{thick}"),
    };
    let x = format!("{left} + {} - {bt}", mm(spec.narrower / 2.0));
    let box_w = format!("({ew} - 2*{et}{taken} - {} + 2*{bt})", mm(spec.narrower));
    let right = format!("{x} + {box_w} - {bt}");
    let inner_x = format!("{x} + {bt}");
    let inner_w = format!("({box_w} - 2*{bt})");
    for (k, place) in places.trays.iter().enumerate() {
        let tray = format!("Rollout {}", k + 1);
        let z = format!("{floor} + {place}");
        let foot = format!("{z} - {}", mm(BOX_CLEAR));
        let mut spacers = [None, None];
        for (i, side, sx) in [
            (0, "L", et.clone()),
            (1, "R", format!("{ew} - {et} - {thick}")),
        ] {
            if spaced[i] {
                let part = format!("{tray} Spacer {side}");
                let size = [thick.as_str(), label, &mm(SPACER_H)];
                kit.panel(&part, [&sx, &y, &foot], size, None);
                spacers[i] = Some((part, thick.as_str()));
            }
        }
        kit.open(&tray);
        let panel = |part: &str, corner: [&str; 3], size: [&str; 3]| {
            kit.panel(&format!("{tray} {part}"), corner, size, None)
        };
        panel("Left", [&x, &y, &z], [&bt, &box_d, height]);
        panel("Right", [&right, &y, &z], [&bt, &box_d, height]);
        panel("Box front", [&inner_x, &y, &z], [&inner_w, &bt, height]);
        panel("Box back", [&inner_x, &back_y, &z], [&inner_w, &bt, height]);
        // the bottom in a groove round the four boards, over the runners
        let g = mm(BOTTOM_GROOVE);
        let corner = [
            format!("{inner_x} - {g}"),
            format!("{y} + {bt} - {g}"),
            format!("{z} + {}", mm(spec.recess)),
        ];
        let corner = [corner[0].as_str(), &corner[1], &corner[2]];
        let size = [
            format!("{inner_w} + 2*{g}"),
            format!("{box_d} - 2*{bt} + 2*{g}"),
        ];
        let size = [size[0].as_str(), &size[1], &bb];
        let boards = ["Left", "Right", "Box front", "Box back"]
            .map(|board| format!("{} {tray} {board}", kit.name));
        kit.panel(
            &format!("{tray} Bottom groove"),
            corner,
            size,
            Some(&boards),
        );
        panel("Bottom", corner, size);
        let slides = Slides {
            part: &tray,
            corner: [&x, &y, &z],
            box_w: &box_w,
            back_y: &back_y,
            boards: &bt,
            kind: named.map_or("", |k| k.1),
            label,
            spec,
            from: &y,
            spacers,
        };
        slides.hang(cabinet);
        let at = [0.0, -d / 2.0 + if inset { t } else { 0.0 }, plinth + t];
        let travel = hardware::travel(spec.kind, long);
        kit.close(&tray, None, "slider", "slide", at, [0, -1, 0], travel);
        slides.screws(cabinet);
    }
}

/// What the run says of spacers that stand where a hinge's plate goes: the plate's block is
/// screwed to the same side.
/// ponytail: at the Hinge item's `cup_from_end`; `HW_cup_from_end` changed in Parameters is
/// not looked at again.
pub fn at_hinge(input: &Input, cup_from_end: f64) -> Option<String> {
    let n = input.rollouts as usize;
    if n == 0 || input.spacer == 0.0 || input.doors == 0.0 {
        return None;
    }
    let (g, t) = (input.reveal, input.t);
    let o = if input.inset { t } else { 0.0 };
    let fronts = input.drawers * (input.drawer_h + g);
    // the doors' lower edge and the shelf zone's floor (`Cabinet::shelf_zone`)
    let (door, floor) = match input.mixed && !input.drawers_top {
        true => {
            let door = input.plinth + o + g + fronts;
            (door, door - g / 2.0 + t / 2.0)
        }
        false => (input.plinth + o + g, input.plinth + t),
    };
    let cups = crate::fittings::cup_places(door, input.door_h, cup_from_end);
    let pitch = crate::fittings::PITCH;
    let cups: Vec<f64> = (cups.iter())
        .map(|z| pitch / 2.0 + ((z - floor - pitch / 2.0) / pitch).round() * pitch)
        .collect();
    let s = input.shelves;
    let even = (input.clear_h - n as f64 * (input.rollout_h + BOX_CLEAR) - s * t) / (n as f64 + s);
    let at = |k: usize| match input.rollout_at[0] > 0.0 {
        true => input.rollout_at[k],
        false => BOX_CLEAR + (input.rollout_h + BOX_CLEAR + even) * k as f64,
    };
    let reach = (SPACER_H + hardware::PLATE_SIZE[2]) / 2.0;
    let hit: Vec<String> = (0..n)
        .filter(|&k| {
            let middle = at(k) - BOX_CLEAR + SPACER_H / 2.0;
            cups.iter().any(|z| (z - middle).abs() < reach - 1e-6)
        })
        .map(|k| (k + 1).to_string())
        .collect();
    (!hit.is_empty()).then(|| {
        format!(
            "Rollout {}: the hinge spacer stands where a hinge plate goes. Move it with Rollout positions, or notch the spacer.",
            hit.join(", ")
        )
    })
}
