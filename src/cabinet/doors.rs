//! Doors on cup hinges, overlay or inset, each a component of its own on a revolute joint.

use super::input::Input;
use super::Cabinet;
use crate::fittings;
use crate::hardware;
use crate::kit::mm;

/// Equal doors across the front. They hinge left, right, left..., or right, left, right...
/// when the first is asked to hinge on its right; with three or more the end doors hinge on
/// the sides whatever is asked (`hinged_left`), so as few as can hinge in the middle, on a
/// divider. Two doors are a pair that opens from the middle whatever is asked: hinged the
/// other way both would hang in the middle. Overlay, one door per compartment puts every gap
/// on a divider (within half a panel), where a door covers half of it: one hinged there gets
/// half overlay hinges; inset, each door fills its own compartment.
pub fn build(cabinet: &Cabinet) {
    let Cabinet {
        kit,
        ew,
        et,
        er,
        eopen: ein,
        eblind,
        ecell,
        efront,
        eback,
        edoor: [z0, z1, door_h],
        ..
    } = cabinet;
    let Input {
        d,
        plinth,
        doors,
        dividers,
        door_handles: handles,
        handle_at,
        hinge_right,
        inset,
        double,
        blind,
        blind_on_panel,
        door_h: door_h_mm,
        ..
    } = cabinet.input;
    let count = doors as usize;
    let pocketed = cabinet.input.pocket.contains(&true);
    let first = usize::from(hinge_right && count != 2); // 1: the first door hinges on its right
    let per_cell = inset && dividers > 0.0 && doors == dividers + 1.0;
    // Between the blind ends (#461), where a stile's face stands as a side's does.
    let blinds = blind.iter().filter(|b| **b).count();
    let across = match blinds {
        0 => ew.clone(),
        1 => format!("({ew} - {eblind})"),
        _ => format!("({ew} - 2*{eblind})"),
    };
    let from = match blind[0] {
        true => format!("{eblind} + "),
        false => String::new(),
    };
    let door_w = match per_cell {
        true => format!("({ecell} - 2*{er})"),
        false => format!(
            "(({across} - 2*{ein} - 2*{er} - {}*{er}) / {count})",
            count.max(1) - 1
        ),
    };
    // From the plinth (or the bottom panel) up to the top (or under the top panel), or to
    // the drawers.
    // On the pin rows' grid, so that each plate's two screw holes go into the system holes.
    let (base, _) = cabinet.shelf_zone();
    let cups = hardware::cups(kit, z0, z1, door_h_mm, &base);
    let floor = fittings::floor_unit(plinth, d);
    let handle_z = fittings::handle_height(kit, handles, handle_at, z0, z1, door_h_mm, floor);
    let grip_top = fittings::grip_on_top(handle_at, floor);
    for i in 0..count {
        let part = match count {
            1 => "Door".to_string(),
            2 => ["Door L", "Door R"][i].to_string(),
            _ => format!("Door {}", i + 1),
        };
        let x0 = match per_cell {
            true => format!("{} + {er}", cabinet.cell_x(i as u32)),
            false => format!("{from}{ein} + {er} + ({door_w} + {er}) * {i}"),
        };
        // a shaker door's own name is its hinge stile's, which takes the cups
        let left = hinged_left(i, count, first, inset);
        // A pocket door (#473) hangs on a carrier that slides, made and jointed before it.
        let carrier = format!("{part} Carrier");
        if pocketed {
            pocket(cabinet, &carrier, !left);
        }
        kit.open(&part);
        // a grip edge's door stops the grip gap short of its grip edge (#230)
        let (gz, gh) = cabinet.gripped_door(z0, door_h, grip_top);
        cabinet.front(&part, [&x0, efront, &gz], [&door_w, et, &gh], left, true);
        // The hinge cups, from the door's back face, the hinge's cup inset (`HW_cup_inset`) in
        // from its hinge edge.
        let inset_c = kit.hw.cup_inset();
        let cup_x = match left {
            true => format!("{x0} + {inset_c}"),
            false => format!("{x0} + {door_w} - {inset_c}"),
        };
        let at = |z: &str| kit.at(&cup_x, eback, z);
        let toward = [if left { -1 } else { 1 }, 0, 0];
        // The hinge's arm: straight to a side or a double divider's board, cranked 9.5 mm to a
        // divider (half overlay), or 18 mm for an inset door.
        let on_side = matches!(
            (left, i == 0, i + 1 == count),
            (true, true, _) | (false, _, true)
        );
        // at a blind end, overlay: the stile there is shared with the blind panel
        let at_blind = on_side && blind[usize::from(!left)];
        let crank = match (inset, on_side) {
            (true, _) => 18.0,
            _ if at_blind => hardware::HALF_OVERLAY,
            (false, false) if !double => hardware::HALF_OVERLAY,
            (false, _) => 0.0,
        };
        // at a blind end, on a blind corner hinge: its plate is on the back of the blind panel
        let on_panel = at_blind && blind_on_panel;
        match on_panel {
            _ if pocketed => {
                let x = match left {
                    true => format!("{x0} + HW_pocket_cup_inset"),
                    false => format!("{x0} + {door_w} - HW_pocket_cup_inset"),
                };
                hardware::pocket_cups(kit, &part, |z| kit.at(&x, eback, z), toward, [z0, z1]);
            }
            true => hardware::blind_cups(kit, &part, at, &cups),
            false => hardware::cup_holes(kit, &part, at, [[0, -1, 0], toward], Some(crank), &cups),
        }
        // The handle is on the side away from the hinges.
        let edge = fittings::handle_edge(cabinet.eframe.as_ref());
        let handle_x = match left {
            true => format!("{x0} + {door_w} - {edge}"),
            false => format!("{x0} + {edge}"),
        };
        cabinet.handle(&part, &handle_x, &handle_z, 2);
        cabinet.grooves(&part, [&x0, efront, &gz], [&door_w, et, &gh]);
        cabinet.grip(&part, [&x0, efront, &gz], [&door_w, et, &gh], grip_top);
        cabinet.hand_hole(&part, [&x0, efront, &gz], [&door_w, et, &gh]);
        if pocketed {
            // The hinge, on the carrier: square at 90 degrees the door stands
            // `POCKET_CLEAR` off the side's inner face, its hinge edge just before the carcass.
            let (off, before) = (mm(hardware::POCKET_AXIS[0]), mm(hardware::POCKET_AXIS[1]));
            let (x, turn) = match left {
                true => (format!("{et} - {off}"), -1),
                false => (format!("{ew} - {et} + {off}"), 1),
            };
            let line = kit.at(&x, &format!("{efront} - {before}"), z0);
            let line = [0, 1].map(|i| line[i].as_str().unwrap_or_default());
            kit.hinge(&part, Some(&carrier), "hinge", line, None, turn, 90.0);
            continue;
        }
        // The hinge: turning outwards up to `hinge_angle` (110 degrees by default) about the
        // front edge on the door's hinge side. A cup hinge carries the door out and round so that its edge clears the door of
        // the next cabinet; about the back edge it would swing a panel thickness into it. An
        // inset door's back edge then moves away from the side as it opens.
        let (x, turn) = match left {
            true => (x0.clone(), -1),
            false => (format!("{x0} + {door_w}"), 1),
        };
        let line = kit.at(&x, efront, z0);
        let line = [0, 1].map(|i| line[i].as_str().unwrap_or_default());
        let limit = match on_panel {
            true => kit.hinge_angle.min(hardware::BLIND_ANGLE),
            false => kit.hinge_angle,
        };
        // Real hinge (#497): a full overlay door on a side or a double divider moves as its
        // hinge's linkage would; a half overlay, inset or blind corner hinge's door keeps the
        // fixed line.
        // ponytail: the linkage is a full overlay hinge's, so other cranks keep Simple.
        match (&cabinet.input.travel, crank == 0.0) {
            (Some(travel), true) => {
                let z = format!("{gz} + {gh}/2");
                hardware::linkage::hinge(kit, &part, line, &z, turn, limit, travel)
            }
            _ => kit.hinge(&part, None, "hinge", line, None, turn, limit),
        }
        if on_panel {
            let back = mm(hardware::BLIND_PLATE);
            // the panel's end, and its back face
            let (board, x) = match (left, inset) {
                (true, true) => ("Blind panel L", format!("{et} + {eblind} - {back}")),
                (false, true) => ("Blind panel R", format!("{ew} - {et} - {eblind} + {back}")),
                (true, false) => ("Blind panel L", format!("{eblind} - {back}")),
                (false, false) => ("Blind panel R", format!("{ew} - {eblind} + {back}")),
            };
            let y = if inset { et } else { eback };
            let at = |z: &str| kit.at(&x, y, z);
            hardware::plate_screws(kit, board, at, [0, -1, 0], &cups, et);
            continue;
        }
        // The plates' screw holes in the side the door hangs on: `HW_pitch` apart about each
        // cup's height, `HW_setback` behind the front of the opening (the shelf pins' line).
        // ponytail: a hinge edge on a single divider (three doors or more) gets no plate holes:
        // the next door's hinges could want the same place. A double divider's board is the
        // door's own (#176): door i hangs on divider i's right board or divider i + 1's left.
        let side = match (left, i == 0, i + 1 == count) {
            (true, true, _) if blind[0] => {
                let x = match inset {
                    true => format!("{eblind} + {et}"),
                    false => format!("{eblind} + {er}/2 + {et}/2"),
                };
                Some(("Blind stile L".to_string(), x, -1))
            }
            (false, _, true) if blind[1] => {
                let x = match inset {
                    true => format!("{ew} - {eblind} - {et}"),
                    false => format!("{ew} - {eblind} - {er}/2 - {et}/2"),
                };
                Some(("Blind stile R".to_string(), x, 1))
            }
            (true, true, _) => Some(("Side L".to_string(), et.clone(), -1)),
            (false, _, true) => Some(("Side R".to_string(), format!("{ew} - {et}"), 1)),
            (true, ..) if double => Some((format!("Divider {i} R"), cabinet.cell_x(i as u32), -1)),
            (false, ..) if double => {
                let x = format!("{} - 2*{et}", cabinet.cell_x(i as u32 + 1));
                Some((format!("Divider {} L", i + 1), x, 1))
            }
            _ => None,
        };
        if let Some((board, x, into)) = side {
            let y = format!("{ein} + {}", kit.hw.setback());
            let at = |z: &str| kit.at(&x, &y, z);
            hardware::plate_holes(kit, &board, at, [into, 0, 0], &cups, et);
        }
    }
}

/// What a pocket door (#473) hangs on: its two slides on the pocket wall's face, their screw
/// holes there, and the carrier (the slides' hinge plates and the pinion shaft that keeps them
/// level), a component on a slider joint that goes back into the cabinet.
fn pocket(cabinet: &Cabinet, carrier: &str, right: bool) {
    let Cabinet {
        kit,
        ew,
        eh,
        et,
        er,
        epl,
        ..
    } = cabinet;
    let input = &cabinet.input;
    // the wall's face toward the pocket, the way into the wall and the way into the pocket
    let (wall, face, into, off) = match right {
        false => ("Pocket L", format!("{er} + HW_pocket"), 1, "-"),
        true => ("Pocket R", format!("{ew} - {er} - HW_pocket"), -1, "+"),
    };
    let centre = mm(hardware::POCKET_SLIDE_Z);
    let heights = [
        format!("{epl} + {et} + {centre}"),
        format!("{eh} - {et} - {centre}"),
    ];
    let shaft = input.clear_h - hardware::POCKET_SHAFT;
    let at = |out: f64, y: f64, z: &str| kit.at(&format!("{face} {off} {}", mm(out)), &mm(y), z);
    hardware::pocket_slides(kit, wall, at, into, &heights, input.pocket_slide, shaft);
    kit.open(carrier);
    let middle = format!("{epl} + {et} + {}/2", cabinet.ech);
    hardware::pocket_carrier(kit, carrier, at, &heights, &middle, shaft);
    // The door goes `pocket_in` behind the carcass's front, from where its hinge edge stands
    // before it at 90 degrees.
    let [axis_x, axis_y] = hardware::POCKET_AXIS;
    let before = (input.reveal + input.t + axis_y) - (input.t - axis_x - input.reveal);
    let point = [0.0, -input.d / 2.0, input.h / 2.0];
    let travel = input.pocket_in + before;
    kit.close(carrier, None, "slider", "slide", point, [0, 1, 0], travel);
}

/// Whether door `i` of `count` hinges on its left: alternating from the first, which hinges
/// on its right when `first` is 1. With three doors or more the first hinges on Side L and
/// the last on Side R whatever is asked, so only the doors between hinge on a divider, and
/// `first` is the side the second door hinges on, the rest alternating from it. Inset doors
/// each fill their own compartment, so they alternate from the first as asked.
pub fn hinged_left(i: usize, count: usize, first: usize, inset: bool) -> bool {
    let ends = count >= 3 && !inset;
    match (ends, i) {
        (true, 0) => true,
        (true, i) if i + 1 == count => false,
        _ => (i + first + usize::from(ends)).is_multiple_of(2),
    }
}
