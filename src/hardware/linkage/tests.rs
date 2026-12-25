use super::*;
use serde_json::{json, Value};

fn woodworks() -> Hinge {
    Hinge::of(&json!(null))
}

#[test]
fn the_built_in_hinge_s_linkage_is_the_worked_example() {
    // #497: 18 mm doors, 2 mm reveal: the door overlays the side 17 mm
    let l = Linkage::new(&woodworks(), 18.0, 17.0);
    assert_eq!(l.d, [[-2.0, -11.0], [-4.0, -2.5]]);
    assert_eq!(l.g, [[17.0, -12.0], [13.5, -2.0]]);
    // the hinge-side edge's corners at 45 and 110 degrees, to 0.1 mm
    let shifts = l.shifts(110).unwrap();
    let corner =
        |deg: usize, y: f64| l.at([-17.0, y], (deg as f64).to_radians().sin_cos(), shifts[deg]);
    let near = |a: P, b: P| dist(a, b) < 0.06;
    assert!(near(corner(45, 0.0), [1.7, -8.0]), "{:?}", corner(45, 0.0));
    assert!(
        near(corner(45, -18.0), [-11.0, -20.7]),
        "{:?}",
        corner(45, -18.0)
    );
    assert!(
        near(corner(110, 0.0), [14.2, -7.1]),
        "{:?}",
        corner(110, 0.0)
    );
    assert!(
        near(corner(110, -18.0), [-2.7, -0.9]),
        "{:?}",
        corner(110, -18.0)
    );
    // it closes at 0 and opens past 110 without locking
    assert_eq!(shifts[0], [0.0, 0.0]);
    assert!(l.shifts(180).is_ok());
}

#[test]
fn the_door_keeps_clear_of_the_side_and_the_next_door() {
    let [across, back] = travel(&woodworks(), 18.0, 2.0, 110.0).unwrap();
    assert_eq!((across.len(), back.len()), (111, 111));
    let l = Linkage::new(&woodworks(), 18.0, 17.0);
    for deg in 1..=110 {
        let gaps = l.gaps(deg as f64, [across[deg], back[deg]], 18.0, 1.0);
        assert!(gaps[0].min(gaps[1]) >= CLEAR, "{deg} {gaps:?}");
    }
}

#[test]
fn a_door_that_hits_is_said_and_a_linkage_that_locks_refused() {
    // a 20 mm mini cup's door meets the next one before 110 degrees: said, not refused
    let mini = Hinge {
        cup_d: 20.0,
        ..woodworks()
    };
    let opened = travel(&mini, 18.0, 2.0, 110.0).unwrap();
    let said = hits(&mini, 18.0, 2.0, &opened).unwrap();
    assert!(
        said.contains("the door hits the side at 98 degrees"),
        "{said}"
    );
    let less = travel(&mini, 18.0, 2.0, 95.0).unwrap();
    assert_eq!(hits(&mini, 18.0, 2.0, &less), None);
    assert_eq!(
        hits(
            &woodworks(),
            18.0,
            2.0,
            &travel(&woodworks(), 18.0, 2.0, 110.0).unwrap()
        ),
        None
    );
    // a 15 mm cup's linkage locks past 110 degrees (Newton no longer settles: no closed
    // linkage there, on any platform): it can't be moved past it at all
    let tiny = Hinge {
        cup_d: 15.0,
        ..woodworks()
    };
    assert!(travel(&tiny, 18.0, 2.0, 100.0).is_ok());
    let refused = travel(&tiny, 18.0, 2.0, 170.0).unwrap_err();
    assert!(refused.contains("its linkage locks at 1"), "{refused}");
    assert!(refused.contains("pick Simple hinge motion"), "{refused}");
    assert!(refused.contains("Arm length"), "{refused}");
    // the plate does not move the door: it only holds the arm on the side (#505: the arm's
    // length does, `a_longer_arm_moves_the_knuckle_and_the_door`)
    let plate = Hinge {
        plate_t: 3.0,
        plate_setback: 45.0,
        ..woodworks()
    };
    assert_eq!(
        travel(&plate, 18.0, 2.0, 110.0),
        travel(&woodworks(), 18.0, 2.0, 110.0)
    );
}

#[test]
fn the_cam_is_as_wide_all_round() {
    // so a follower on either side of its axis gets the same travel
    let [across, back] = travel(&woodworks(), 18.0, 2.0, 110.0).unwrap();
    for t in [&across, &back] {
        let p = profile(t, 0.0);
        assert_eq!(p.len(), 72);
        let r = |q: P| q[0].hypot(q[1]);
        let width = r(p[0]) + r(p[36]);
        for k in 0..36 {
            assert!((r(p[k]) + r(p[k + 36]) - width).abs() < 1e-9, "{k}");
        }
        // under a follower at 0 degrees the radius at d is r0 less the travel at d
        assert!((r(p[0]) - r(p[9]) - (t[45] - t[0])).abs() < 1e-9);
    }
}

#[test]
fn a_real_hinge_door_hangs_on_two_cammed_sliders() {
    let p = json!({"name": "A", "hinge_motion": "real"});
    let kit = Kit::new(&p).unwrap();
    let travel = travel(&kit.hw, 18.0, 2.0, 110.0).unwrap();
    hinge(&kit, "Door", ["X0", "Y0"], "Z", -1, 110.0, &travel, None);
    let (commands, _) = kit.finish(vec![], [1.0, 1.0, 1.0]);
    let named = |name: &str| commands.iter().find(|c| c.1["name"] == name).map(|c| &c.1);
    let x = named("A Door hinge X").unwrap();
    assert_eq!(
        (x["type"].as_str(), x["a"]["z"].clone()),
        (Some("slider"), json!([1, 0, 0]))
    );
    assert_eq!(
        named("A Door hinge Y").unwrap()["b"]["occurrence"],
        "A Door hinge carrier:1"
    );
    // the door's joint keeps its name, on the second carrier
    let door = named("A Door hinge").unwrap();
    assert_eq!(door["a"]["occurrence"], "A Door hinge carrier:1");
    let cams: Vec<&Value> = commands
        .iter()
        .filter(|c| c.0 == "joint.cam")
        .map(|c| &c.1)
        .collect();
    assert_eq!(cams.len(), 2);
    assert_eq!(cams[0]["b"], "A Door hinge X");
    assert_eq!(cams[1]["profile"]["sketch"], "A Door hinge cam Y");
    // the profile's points about the line, 40 mm and more off it
    let spline = commands
        .iter()
        .find(|c| c.0 == "sketch.spline.fit_point")
        .unwrap();
    assert_eq!(spline.1["points"][0][1], "Y0 + 0 mm");
    assert!(spline.1["points"][0][0]
        .as_str()
        .unwrap()
        .starts_with("X0 + "));
}

#[test]
fn each_hinge_s_two_links_turn_on_the_side_and_follow_the_door() {
    // #504: the worked example's links, 19.03 and 17.51 mm between their pins
    let [d, g] = pins(&woodworks());
    let lengths = [0, 1].map(|k| (dist(d[k], g[k]) * 100.0).round() / 100.0);
    assert_eq!(lengths, [19.03, 17.51]);
    let kit = Kit::new(&json!({"name": "A", "hinge_motion": "real"})).unwrap();
    let travel = travel(&kit.hw, 18.0, 2.0, 110.0).unwrap();
    hinge(
        &kit,
        "Door",
        ["X0", "Y0"],
        "Z",
        -1,
        110.0,
        &travel,
        Some("T"),
    );
    let cups = ["Z1".to_string(), "Z2".to_string()];
    links(&kit, "Door", ["X0", "Y0"], -1, &cups, "T");
    let (commands, _) = kit.finish(vec![], [1.0, 1.0, 1.0]);
    // the door's pins in its second cam sketch, off the cup by the hinge edge
    let points: Vec<&Value> = (commands.iter())
        .filter(|c| c.0 == "sketch.point")
        .map(|c| &c.1)
        .collect();
    assert_eq!(
        points,
        [
            &json!({"point": ["X0 + HW_cup_inset - 7.5 mm", "Y0 + T - 11 mm"], "id": "D1"}),
            &json!({"point": ["X0 + HW_cup_inset - 9.5 mm", "Y0 + T - 2.5 mm"], "id": "D2"}),
        ]
    );
    let copies: Vec<&Value> = (commands.iter())
        .filter(|c| c.0 == "occurrence.copy")
        .map(|c| &c.1)
        .collect();
    let what: Vec<(&Value, &Value)> = copies
        .iter()
        .map(|c| (&c["component"], &c["parent"]))
        .collect();
    assert_eq!(
        what[..4],
        [
            (&json!("HW hinge cup"), &json!("A Door")),
            (&json!("HW hinge arm"), &json!("A")),
            (&json!("HW hinge link 19.03 h16"), &json!("A")),
            (&json!("HW hinge link 17.51 h16"), &json!("A")),
        ]
    );
    // the top hinge's (Z2) link 1: its origin at G1, named for its joints
    let link = copies
        .iter()
        .find(|c| c["_as"] == "A Door hinge 1 link 1")
        .unwrap();
    let at: Vec<&Value> = (0..3).map(|r| &link["_matrix"][r][3]).collect();
    assert_eq!(
        at,
        [
            &json!("X0 + HW_cup_inset + 11.5 mm"),
            &json!("Y0 + T - 12 mm"),
            &json!("Z2")
        ]
    );
    let joints: Vec<&Value> = (commands.iter())
        .filter(|c| c.0 == "joint.as_built")
        .map(|c| &c.1)
        .collect();
    assert_eq!(joints.len(), 8);
    let named = |n: &str| *joints.iter().find(|j| j["name"] == n).unwrap();
    let pivot = named("A Door hinge 1 link 1 G");
    assert_eq!(
        (&pivot["type"], &pivot["_b"]),
        (&json!("revolute"), &json!("A Door hinge 1 link 1"))
    );
    let pin = named("A Door hinge 1 link 1 D");
    assert_eq!(pin["type"], "pin_slot");
    assert_eq!(pin["_a"], "A Door hinge 1 link 1");
    assert_eq!(
        (&pin["at"]["sketch"], &pin["at"]["point"]),
        (&json!("A Door hinge cam Y"), &json!("D1"))
    );
}

#[test]
fn a_longer_arm_moves_the_knuckle_and_the_door() {
    // #505: the arm's length scales the knuckle's pins across, so a 70 mm arm opens the door
    // on another path than the 52 mm one, and still opens 110 degrees without hitting
    let mut long = woodworks();
    long.arm_l = 70.0;
    let [short, long_travel] =
        [woodworks(), long.clone()].map(|h| travel(&h, 18.0, 2.0, 110.0).unwrap());
    // into the carcass at 110 degrees: 17.10 mm with the 52 mm arm, 15.06 with the 70 mm one
    let into = [&short, &long_travel].map(|t| (t[1][110] * 100.0).round() / 100.0);
    assert_eq!(into, [17.10, 15.06]);
    assert_eq!(hits(&long, 18.0, 2.0, &long_travel), None);
    let [d, g] = pins(&long);
    let round = |p: P| p.map(|v| (v * 100.0).round() / 100.0);
    assert_eq!(g.map(round), [[15.48, -12.0], [10.77, -2.0]]);
    assert_eq!(d, pins(&woodworks())[0]);
    // its links follow the knuckle: 23 and 20.28 mm between their pins
    let lengths = [0, 1].map(|k| (dist(d[k], g[k]) * 100.0).round() / 100.0);
    assert_eq!(lengths, [23.0, 20.28]);
}
