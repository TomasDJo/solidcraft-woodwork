use super::*;

fn count(commands: &[(&str, Value)], id: &str) -> usize {
    commands.iter().filter(|c| c.0 == id).count()
}

#[test]
fn default_cabinet() {
    let (commands, summary) = build(&json!({})).unwrap();
    // width, height, depth, thickness, back thickness
    assert_eq!(count(&commands, "parameters.add"), 5);
    assert_eq!(commands[0].1["name"], "Cabinet_width");
    assert_eq!(commands[0].1["expression"], "600 mm");
    // 2 sides, bottom, top, 1 shelf, groove cut, its through cut in the sides, back
    assert_eq!(count(&commands, "solid.box"), 8);
    assert_eq!(summary["bodies"].as_array().unwrap().len(), 6);
    assert_eq!(summary["inner"]["width"], 564.0);
    // every size is an expression over the parameters
    let side = &commands.iter().find(|c| c.0 == "solid.box").unwrap().1;
    assert_eq!(side["height"], "Cabinet_height");
    assert_eq!(side["corner"][0], "0 mm - Cabinet_width/2");
    // the history folder holds every feature
    let group = &commands.last().unwrap().1;
    assert_eq!(group["features"].as_array().unwrap().len(), 10);
    // the two seats, where a neighbour stands: the back corners, by the parameters
    let seats: Vec<&Value> = (commands.iter())
        .filter(|c| c.0 == "construct.axis.two_planes")
        .map(|c| &c.1)
        .collect();
    assert_eq!(seats.len(), 2);
    assert_eq!(seats[1]["name"], "Cabinet seat R");
    let corner = [
        &seats[1]["a"]["plane"]["origin"][0],
        &seats[1]["b"]["plane"]["origin"][1],
    ];
    assert_eq!(
        corner,
        [
            "Cabinet_width - Cabinet_width/2",
            "Cabinet_depth - Cabinet_depth/2"
        ]
    );
}

#[test]
fn inches_stay_inches() {
    let p = crate::units::inches(json!({"width": 24, "height": 30, "depth": 22,
                   "thickness": 0.75, "back_thickness": 0.25, "name": "Base 1"}));
    let (commands, summary) = build(&p).unwrap();
    assert_eq!(commands[0].1["name"], "Base_1_width");
    assert_eq!(commands[0].1["expression"], "24 in");
    assert_eq!(summary["inner"]["width"], 609.6 - 2.0 * 19.05);
    // the reveal is mm as 0.8.0 kept it too: a round number of them stays 2 mm
    let p = crate::units::inches(json!({"width": 24, "height": 30, "depth": 22,
                   "thickness": 0.75, "doors": 2, "reveal": 2}));
    let (commands, _) = build(&p).unwrap();
    let reveal = commands.iter().find(|c| c.1["name"] == "Cabinet_reveal");
    assert_eq!(reveal.unwrap().1["expression"], "2 mm");
}

#[test]
fn the_auto_handle_goes_by_the_door_height() {
    // inset in 1240: the door is 1240 - 2 x (18 + 2) = 1200, not over 1200, so a floor
    // unit's knob goes near the top, not in the middle
    let p = json!({"fronts": "inset", "doors": 1, "height": 1240, "handles": "knob", "door_handles": "knob"});
    let (commands, _) = build(&p).unwrap();
    let hole = commands
        .iter()
        .find(|c| c.1["name"] == "Cabinet Door handle 1");
    assert_eq!(
        hole.unwrap().1["base"][2],
        "Cabinet_height - Cabinet_thickness - Cabinet_reveal - 100 mm + 0 mm"
    );
}

#[test]
fn options_add_parts() {
    let p = json!({"back": "overlay", "shelves": 0, "plinth": 100});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(count(&commands, "parameters.add"), 7); // with the plinth and its set-back
    assert_eq!(count(&commands, "solid.box"), 6); // 4 panels, plinth, back

    let p = json!({"shelf_pins": true, "doors": 2, "height": 1200});
    let (commands, summary) = build(&p).unwrap();
    // one pattern copies both sides' pins (a feature each costs time), after both seeds
    assert_eq!(count(&commands, "solid.pattern.rectangular"), 1);
    let rows = named(&commands, "Cabinet pin rows");
    assert_eq!(
        rows["features"],
        json!(["Cabinet Side L pins", "Cabinet Side R pins"])
    );
    let at = |name: &str| commands.iter().position(|c| c.1["name"] == name).unwrap();
    assert!(at("Cabinet Side R pins") < at("Cabinet pin rows"));
    // pin seeds, 3 cups per tall door and a plate's 2 screw holes beside each
    assert_eq!(count(&commands, "solid.cylinder"), 2 + 2 * 3 * 3);
    assert_eq!(summary["bodies"].as_array().unwrap().len(), 8);
    // a divider's pins too
    let p = json!({"shelf_pins": true, "dividers": 1});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(count(&commands, "solid.pattern.rectangular"), 1);
    let rows = named(&commands, "Cabinet pin rows");
    assert_eq!(rows["features"].as_array().unwrap().len(), 3);
}

#[test]
fn plinth_types() {
    let named = |commands: &[(&str, Value)], name: &str| -> Value {
        let found = commands.iter().find(|c| c.1["name"] == name);
        found.map(|c| c.1.clone()).unwrap_or_default()
    };
    // notched sides: no board, a toe kick cut out of each side's front bottom corner
    let p = crate::units::inches(
        json!({"width": 24, "height": 34.5, "depth": 22, "thickness": 0.75,
                   "back_thickness": 0.25, "plinth": 4, "plinth_type": "notch"}),
    );
    let (commands, summary) = build(&p).unwrap();
    assert!(named(&commands, "Cabinet Plinth").is_null());
    assert!(!summary["bodies"].to_string().contains("Plinth"));
    let notch = named(&commands, "Cabinet Side R notch");
    assert_eq!(notch["operation"], "cut");
    assert_eq!(notch["targets"], json!(["Cabinet Side R"]));
    assert_eq!(
        [&notch["length"], &notch["width"], &notch["height"]],
        [
            "Cabinet_thickness",
            "Cabinet_plinth_setback",
            "Cabinet_plinth"
        ]
    );
    assert_eq!(notch["corner"][2], "0 mm");
    let setback = named(&commands, "Cabinet_plinth_setback");
    assert_eq!(setback["expression"], "50 mm"); // 50 mm when the field is left out
    assert_eq!(
        named(&commands, "Cabinet Bottom")["corner"][2],
        "Cabinet_plinth"
    );
    assert!(!named(&commands, "Cabinet Side L notch").is_null());

    // legs: no board, the carcass on four legs at the plinth's height, six when wide
    let p = json!({"plinth": 100, "plinth_type": "legs"});
    let (commands, summary) = build(&p).unwrap();
    assert!(named(&commands, "Cabinet Plinth").is_null());
    assert_eq!(count(&commands, "solid.cylinder"), 4);
    let leg = named(&commands, "Cabinet Leg 4");
    assert_eq!(leg["body_name"], "Cabinet Leg 4");
    assert_eq!(leg["height"], "Cabinet_plinth");
    assert_eq!(leg["base"][2], "0 mm");
    assert!(!summary["bodies"].to_string().contains("Leg")); // not a board
    let side = named(&commands, "Cabinet Side L");
    assert_eq!(side["corner"][2], "Cabinet_plinth");
    assert_eq!(side["height"], "Cabinet_height - Cabinet_plinth");
    let wide = json!({"plinth": 100, "plinth_type": "legs", "width": 1000});
    assert_eq!(count(&build(&wide).unwrap().0, "solid.cylinder"), 6);

    // casters: one body each (a plate and a wheel joined), at the legs' places but clear of
    // the sides, four screw holes each in the bottom panel; six when wide
    let p = json!({"plinth": 100, "plinth_type": "casters"});
    let (commands, summary) = build(&p).unwrap();
    assert!(named(&commands, "Cabinet Plinth").is_null());
    let plate = named(&commands, "Cabinet Caster 4");
    assert_eq!(plate["body_name"], "Cabinet Caster 4");
    assert_eq!(plate["height"], "5 mm");
    assert_eq!(plate["corner"][2], "Cabinet_plinth - 5 mm");
    assert_eq!(
        plate["corner"][0],
        "Cabinet_width - (Cabinet_thickness + 50 mm) - 40 mm - Cabinet_width/2"
    );
    let wheel = named(&commands, "Cabinet Caster 4 wheel");
    assert_eq!(wheel["operation"], "join");
    assert_eq!(wheel["targets"], json!(["Cabinet Caster 4"]));
    let wheel_d = "min(75 mm, Cabinet_plinth - 2 mm)"; // stays under the carcass
    assert_eq!(wheel["diameter"], wheel_d);
    assert_eq!(wheel["base"][2], format!("{wheel_d}/2")); // touches the floor
    let post = named(&commands, "Cabinet Caster 4 post");
    assert_eq!(post["operation"], "join");
    assert_eq!(post["targets"], json!(["Cabinet Caster 4"]));
    assert_eq!(post["base"][2], format!("{wheel_d}/2"));
    assert_eq!(
        post["height"],
        format!("Cabinet_plinth - 3 mm - {wheel_d}/2")
    ); // into the plate
    let holes = named(&commands, "Cabinet Bottom caster 1");
    assert_eq!(holes["operation"], "cut");
    assert_eq!(holes["targets"], json!(["Cabinet Bottom"]));
    assert_eq!(holes["base"][2], "Cabinet_plinth");
    assert_eq!(holes["height"], "min(10 mm, Cabinet_thickness/2 - 1 mm)");
    let screws = named(&commands, "Cabinet Bottom caster 1 screws");
    assert_eq!([&screws["count1"], &screws["count2"]], [2, 2]);
    assert_eq!(count(&commands, "solid.pattern.rectangular"), 4);
    assert!(!summary["bodies"].to_string().contains("Caster")); // not a board
    let side = named(&commands, "Cabinet Side R");
    assert_eq!(side["corner"][2], "Cabinet_plinth");
    let wide = json!({"plinth": 100, "plinth_type": "casters", "width": 1000});
    assert_eq!(
        count(&build(&wide).unwrap().0, "solid.pattern.rectangular"),
        6
    );
    let low = json!({"plinth": 40, "plinth_type": "casters"});
    let err = build(&low).unwrap_err();
    assert_eq!(
        err,
        "a `Caster, locking` needs a plinth of 50 mm or more: make Plinth / toe kick 50 mm or more"
    );
    assert!(build(&json!({"plinth": 50, "plinth_type": "casters"})).is_ok());
    let none = json!({"plinth_type": "casters"}); // no plinth: nothing to refuse
    assert_eq!(
        count(&build(&none).unwrap().0, "solid.pattern.rectangular"),
        0
    );

    // no plinth: the type does nothing; a board is the default
    let none = json!({"plinth_type": "legs"});
    assert_eq!(count(&build(&none).unwrap().0, "solid.cylinder"), 0);
    let board = build(&json!({"plinth": 100})).unwrap().0;
    assert!(!named(&board, "Cabinet Plinth").is_null());
    assert_eq!(named(&board, "Cabinet Side L")["corner"][2], "0 mm");
    assert!(build(&json!({"plinth_type": "plank"})).is_err());
}

#[test]
fn the_plinth_set_back_is_a_parameter() {
    let named = |commands: &[(&str, Value)], name: &str| -> Value {
        let found = commands.iter().find(|c| c.1["name"] == name);
        found.map(|c| c.1.clone()).unwrap_or_default()
    };
    let p = crate::units::inches(json!({"plinth": 4, "plinth_setback": 3}));
    let commands = build(&p).unwrap().0;
    assert_eq!(
        named(&commands, "Cabinet_plinth_setback")["expression"],
        "3 in"
    );
    let board = named(&commands, "Cabinet Plinth");
    assert_eq!(
        board["corner"][1],
        "Cabinet_plinth_setback - Cabinet_depth/2"
    );
    // only while a board or notch uses it
    for p in [
        json!({"plinth": 100, "plinth_type": "legs"}),
        json!({"plinth": 0}),
    ] {
        assert!(named(&build(&p).unwrap().0, "Cabinet_plinth_setback").is_null());
    }
    // an edited cabinet that has it keeps it, also on legs
    let p = json!({"plinth": 100, "plinth_type": "legs", "plinth_setback": 80,
                   "_existing": {"plinth_setback": 50.0}});
    let change = named(&build(&p).unwrap().0, "Cabinet_plinth_setback");
    assert_eq!(change["expression"], "80 mm");
    // up to the depth less a panel, and only checked when used
    let deep = json!({"plinth": 100, "plinth_setback": 560 - 18});
    assert!(build(&deep).is_err());
    assert!(build(&json!({"plinth": 100, "plinth_setback": -1})).is_err());
    assert!(build(&json!({"plinth": 100, "plinth_type": "legs", "plinth_setback": 900})).is_ok());
}

#[test]
fn the_plinth_boards_pocket_is_in_its_back_face_whatever_pocket_face_says() {
    // The plinth's front shows: its pockets are in the back face, so the screw rises toward
    // the front (-Y) from the pocket (#469). Under the bottom, the pocket is in the face that
    // faces away from the toe kick's front too, with Pocket face outside or inside.
    for face in ["outside", "inside"] {
        let p = json!({"plinth": 100, "joints": "pocket", "pocket_face": face});
        let (commands, _) = build(&p).unwrap();
        for side in ["Side L", "Side R"] {
            let pocket = named(&commands, &format!("Cabinet joint {side} Plinth pocket"));
            let axis = pocket["axis"].as_array().unwrap();
            assert!(axis[1].as_f64().unwrap() < 0.0, "{face} {side}: {axis:?}");
        }
        // the bottom keeps Pocket face: under it for outside, over it for inside
        let bottom = named(&commands, "Cabinet joint Side L Bottom pocket");
        let up = bottom["axis"][2].as_f64().unwrap();
        assert_eq!(up > 0.0, face == "outside", "{face}: {up}");
    }
}

#[test]
fn the_plinth_board_is_joined_to_the_sides() {
    // #402: the toekick board's ends meet the sides' inner faces. A domino goes in the middle
    // of its height, half in each board, centred on its thickness.
    let p = json!({"plinth": 100, "joints": "biscuit", "biscuit": "domino"});
    let (commands, _) = build(&p).unwrap();
    let left = named(&commands, "Cabinet joint Side L Plinth biscuit");
    assert_eq!(left["operation"], "cut");
    assert_eq!(left["targets"], json!(["Cabinet Side L", "Cabinet Plinth"]));
    // 2 x 15 mm across the joint, 5 mm thick and 21 mm along the height
    assert_eq!(left["length"], "30 mm");
    assert_eq!(left["width"], "5 mm");
    assert_eq!(left["height"], "21 mm");
    // from the side's inner face, centred on the plinth's thickness and 100 mm height
    assert_eq!(
        left["corner"][0],
        "Cabinet_thickness - 15 mm - Cabinet_width/2"
    );
    assert_eq!(
        left["corner"][1],
        "Cabinet_plinth_setback + Cabinet_thickness/2 - 2.5 mm - Cabinet_depth/2"
    );
    assert_eq!(left["corner"][2], "0 mm + (Cabinet_plinth / 2) - 10.5 mm");
    named(&commands, "Cabinet joint Side R Plinth biscuit");

    // Every method joins it, one fastener in the middle where a row has no room (a toekick is
    // about 100 mm high): a dowel blind in the side.
    let (commands, _) = build(&json!({"plinth": 100, "joints": "dowels"})).unwrap();
    let dowel = named(&commands, "Cabinet joint Side L Plinth dowels");
    assert_eq!(
        dowel["base"][0],
        "Cabinet_thickness - (min(Cabinet_thickness - 5 mm, (Cabinet_dowel_length + 2 mm) / 2)) - Cabinet_width/2"
    );
    assert_eq!(dowel["base"][2], "0 mm + (Cabinet_plinth / 2)");
    assert_eq!(dowel["height"], "Cabinet_dowel_length + 2 mm");

    // A dado grooves the sides and the board grows into them, as the bottom does.
    let (commands, _) = build(&json!({"plinth": 100, "joints": "dado"})).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Plinth")["length"],
        "(Cabinet_width - 2*Cabinet_thickness) + 2*Cabinet_dado_depth"
    );
    let dado = named(&commands, "Cabinet joint Side L Plinth dado");
    assert_eq!(dado["operation"], "cut");

    // A biscuit longer than the toekick is refused rather than cut out through its edges.
    let short = json!({"plinth": 40, "joints": "biscuit"}); // a #20 biscuit is 62 mm
    assert!(build(&short)
        .unwrap_err()
        .starts_with("that biscuit is too long for the plinth board"));
    // A slot as long as the plinth is open at both its edges too: a millimetre stays clear at
    // each end (a 62 mm plinth takes no #20; 64 mm leaves one at each end).
    let exact = json!({"plinth": 62, "joints": "biscuit", "biscuit": "20"});
    assert!(build(&exact)
        .unwrap_err()
        .starts_with("that biscuit is too long for the plinth board"));
    assert!(build(&json!({"plinth": 64, "joints": "biscuit", "biscuit": "20"})).is_ok());

    // A finger wider than half the toekick leaves no finger pair to interleave: refused, with
    // the width that would fit, rather than cut with a zero count (a #402 regression).
    let wide = json!({"plinth": 100, "joints": "finger", "finger_width": 60});
    let err = build(&wide).unwrap_err();
    assert!(
        err.starts_with("`finger_width` 60 mm leaves no finger pair on the plinth board"),
        "{err}"
    );
    // 18 mm fingers (the auto width) fit a 100 mm toekick: two cuts and a shared row.
    let (commands, _) = build(&json!({"plinth": 100, "joints": "finger"})).unwrap();
    named(&commands, "Cabinet Side L finger Plinth");
    named(&commands, "Cabinet Plinth finger Side L");
}

#[test]
fn drawers_replace_shelves() {
    // no Shelves, or 0: the drawers fill the front (#460: Shelves with no doors is open shelves)
    let (commands, summary) = build(&json!({"drawers": 3, "plinth": 100})).unwrap();
    assert_eq!(
        build(&json!({"drawers": 3, "shelves": 0, "plinth": 100}))
            .unwrap()
            .0,
        commands
    );
    let named = |n: &str| {
        commands
            .iter()
            .any(|c| c.1["name"] == format!("Cabinet {n}"))
    };
    assert!(named("Drawer 3 Front") && named("Drawer 3 Bottom") && !named("Shelf 1"));
    // 4 carcass, plinth, back, 3 drawers of 6 parts
    assert_eq!(summary["bodies"].as_array().unwrap().len(), 6 + 3 * 6);
    // a pull is two holes across the middle of each front, 128 mm apart
    let (commands, _) = build(&json!({"drawers": 3, "handles": "pull"})).unwrap();
    assert_eq!(count(&commands, "solid.cylinder"), 6 + 3 * 8); // and 8 slide screw holes a drawer
    let hole = commands
        .iter()
        .find(|c| c.1["name"] == "Cabinet Drawer 1 Front handle 2");
    assert_eq!(
        hole.unwrap().1["base"][0],
        "Cabinet_width/2 + 64 mm - Cabinet_width/2"
    );
    // a knob on a wall unit's door: one hole, low on the opening side
    let (commands, _) =
        build(&json!({"doors": 1, "handles": "knob", "door_handles": "knob", "depth": 320}))
            .unwrap();
    let hole = commands
        .iter()
        .find(|c| c.1["name"] == "Cabinet Door handle 1");
    assert_eq!(
        hole.unwrap().1["base"][2],
        "0 mm + 0 mm + Cabinet_reveal + 100 mm + 0 mm"
    );
    assert!(
        build(&json!({"width": 300, "doors": 2, "handles": "knob", "door_handles": "knob"}))
            .is_err()
    );
    // the position can be chosen instead: the middle of a pull, 100 mm + half of 128 from the end
    let height = |at: &str| {
        let p =
            json!({"doors": 1, "handles": "pull", "door_handles": "pull", "handle_position": at});
        let (commands, _) = build(&p).unwrap();
        let hole = commands
            .iter()
            .find(|c| c.1["name"] == "Cabinet Door handle 1");
        hole.unwrap().1["base"][2].as_str().unwrap().to_string()
    };
    assert_eq!(
        height("top"),
        "Cabinet_height - 0 mm - Cabinet_reveal - 164 mm + -64 mm"
    );
    assert_eq!(
        height("middle"),
        "(0 mm + 0 mm + Cabinet_reveal + Cabinet_height - 0 mm - Cabinet_reveal) / 2 + -64 mm"
    );
    assert_eq!(
        height("bottom"),
        "0 mm + 0 mm + Cabinet_reveal + 164 mm + -64 mm"
    );
    assert_eq!(height("auto"), height("top")); // 560 deep: a floor unit
    assert!(build(
        &json!({"doors": 1, "handles": "knob", "door_handles": "knob", "handle_position": "side"})
    )
    .is_err());
    // drawers take no dividers: hidden, so a value still sent is not used
    let (commands, _) = build(&json!({"drawers": 2, "doors": 2, "dividers": 1})).unwrap();
    assert!(!commands.iter().any(|c| c.1.to_string().contains("Divider")));
    assert!(build(&json!({"drawers": 8, "height": 400})).is_err());
}

#[test]
fn dividers_make_equal_compartments() {
    let p = json!({"width": 1200, "dividers": 2, "shelves": 3, "shelf_pins": true});
    let (commands, summary) = build(&p).unwrap();
    // (1200 - 4 panels of 18) / 3
    assert_eq!(summary["inner"]["width"], 376.0);
    let named = |n: &str| {
        commands
            .iter()
            .find(|c| c.1["name"] == format!("Cabinet {n}"))
    };
    assert!(named("Shelf 3.3").is_some());
    assert!(named("Shelf 4.1").is_none());
    // pins: blind in the sides, through the dividers
    assert_eq!(
        named("Divider 1 pins").unwrap().1["height"],
        "Cabinet_thickness"
    );
    assert!(named("Side L pins").unwrap().1["height"]
        .as_str()
        .unwrap()
        .starts_with("min("));
    // 4 carcass, 2 dividers, 9 shelves, back
    assert_eq!(summary["bodies"].as_array().unwrap().len(), 16);
}

#[test]
fn refuses_bad_input() {
    assert!(build(&json!({"width": 300, "dividers": 5})).is_err());
    assert!(build(&json!({"width": 60})).is_err());
    assert!(build(&json!({"height": 200, "shelves": 8})).is_err());
    assert!(build(&json!({"back": "glass"})).is_err());
    assert!(build(&json!({"width": "wide"})).is_err());
    assert!(build(&json!({"doors": 3})).is_err());
    assert!(build(&json!({"doors": 1, "thickness": 12})).is_err());
    // one door per compartment
    let (commands, _) = build(&json!({"width": 908, "dividers": 2, "doors": 3})).unwrap();
    assert!(commands.iter().any(|c| c.1["name"] == "Cabinet Door 3"));
}

#[test]
fn a_door_hinges_on_its_outer_front_edge() {
    let (commands, summary) = build(&json!({"doors": 2})).unwrap();
    assert_eq!(
        summary["joints"],
        json!(["Cabinet Door L hinge", "Cabinet Door R hinge"])
    );
    let named = |name: &str| &commands.iter().find(|c| c.1["name"] == name).unwrap().1;
    // The hinge line is where two planes meet, in the door and in the cabinet, both by the
    // cabinet's parameters: so it follows a resize. Left door: 2 mm in from the left side.
    // The planes are given outright, so nothing but the axis is added to the design.
    for side in ["", "seat "] {
        let axis = named(&format!("Cabinet Door L hinge {side}axis"));
        let w = "((Cabinet_width - 2*0 mm - 2*Cabinet_reveal - 1*Cabinet_reveal) / 2)";
        let x = format!("0 mm + Cabinet_reveal + ({w} + Cabinet_reveal) * 0 - Cabinet_width/2");
        let y = "-Cabinet_reveal - Cabinet_thickness - Cabinet_depth/2";
        // the order of the planes is the way it opens: this one about -Z
        assert_eq!(
            axis["a"],
            json!({"plane": {"origin": ["0 mm", y, "0 mm"], "normal": [0, 1, 0]}})
        );
        assert_eq!(
            axis["b"],
            json!({"plane": {"origin": [x, "0 mm", "0 mm"], "normal": [1, 0, 0]}})
        );
    }
    // one door hinged on its right instead: the same line at the door's other edge, opening
    // the other way, with the cups there and the handle at the left
    let p = json!({"doors": 1, "door_hinge": "right", "handles": "knob", "door_handles": "knob"});
    let (right, _) = build(&p).unwrap();
    let of = |name: &str| &right.iter().find(|c| c.1["name"] == name).unwrap().1;
    let axis = of("Cabinet Door hinge axis");
    assert_eq!(axis["a"]["plane"]["normal"], json!([1, 0, 0]));
    assert_eq!(
        axis["a"]["plane"]["origin"][0],
        "0 mm + Cabinet_reveal + (((Cabinet_width - 2*0 mm - 2*Cabinet_reveal - 0*Cabinet_reveal) / 1) + Cabinet_reveal) * 0 + ((Cabinet_width - 2*0 mm - 2*Cabinet_reveal - 0*Cabinet_reveal) / 1) - Cabinet_width/2"
    );
    assert!(of("Cabinet Door hinge cup 1")["base"][0]
        .as_str()
        .unwrap()
        .contains("- HW_cup_inset"));
    // the plate's screw holes on Side R, into it, about each cup's height
    let plate = of("Cabinet Side R hinge plate 1.2");
    assert_eq!(plate["axis"], json!([1, 0, 0]));
    assert_eq!(
        crate::kit::cut_into(&right, "Cabinet Side R hinge plate 1.2"),
        json!(["Cabinet Side R"])
    );
    assert!(plate["base"][2]
        .as_str()
        .unwrap()
        .ends_with("* HW_pitch + HW_pitch/2"));
    assert!(right.iter().all(|c| {
        let name = c.1["name"].as_str().unwrap_or_default();
        !name.contains(" hinge plate ")
            || crate::kit::cut_into(&right, name) != json!(["Cabinet Side L"])
    }));
    assert!(of("Cabinet Door handle 1")["base"][0]
        .as_str()
        .unwrap()
        .contains("* 0 + 50 mm"));
    // a pair opens from the middle whatever is asked; of three the end ones hinge on the
    // sides whatever is asked, and the middle one hinges on the side asked (#157)
    let (pair, _) = build(&json!({"doors": 2, "door_hinge": "right"})).unwrap();
    assert_eq!(pair, commands);
    let p = json!({"width": 900, "dividers": 2, "doors": 3, "door_hinge": "right"});
    let (three, _) = build(&p).unwrap();
    let way = |door: usize| {
        let name = format!("Cabinet Door {door} hinge axis");
        let axis = &three
            .iter()
            .find(|c| c.1["name"] == name.as_str())
            .unwrap()
            .1;
        axis["a"]["plane"]["normal"] == json!([1, 0, 0]) // true: hinged on its right
    };
    assert_eq!([way(1), way(2), way(3)], [false, true, true]);
    assert!(build(&json!({"doors": 1, "door_hinge": "top"})).is_err());
    // and the two doors open away from each other
    assert_eq!(
        named("Cabinet Door R hinge axis")["a"]["plane"]["normal"],
        json!([1, 0, 0])
    );
    assert!(commands
        .iter()
        .all(|c| c.0 != "construct.plane.offset" && c.0 != "browser.visibility"));
    let joint = named("Cabinet Door L hinge");
    assert_eq!(
        joint["a"],
        json!({"occurrence": "Cabinet:1", "axis": "Cabinet Door L hinge seat axis"})
    );
    assert_eq!(
        joint["b"],
        json!({"occurrence": "Cabinet Door L:1", "axis": "Cabinet Door L hinge axis"})
    );
    // the axes are folded into the cabinet's history folder
    let group = &commands.last().unwrap().1["features"];
    assert!(group
        .as_array()
        .unwrap()
        .contains(&json!("Cabinet Door L hinge seat axis")));
}

fn named<'a>(commands: &'a [(&str, Value)], n: &str) -> &'a Value {
    let found = (commands.iter()).find(|c| c.1["name"] == n && c.0 != "component.create");
    &found.unwrap_or_else(|| panic!("no {n}")).1
}

#[test]
fn inset_doors_fill_the_opening_less_the_reveal() {
    let p = json!({"fronts": "inset", "doors": 2, "reveal": 3, "handles": "knob", "door_handles": "knob"});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    // the shelves behind the doors
    assert_eq!(input.shelf_d, 560.0 - 12.0 - 6.0 - 18.0);
    let (commands, _) = build(&p).unwrap();
    assert_eq!(named(&commands, "Cabinet_reveal")["expression"], "3 mm");
    // between the sides less a reveal at each end and one between: 2 x 279 of 564
    let w = "((Cabinet_width - 2*Cabinet_thickness - 2*Cabinet_reveal - 1*Cabinet_reveal) / 2)";
    let door = named(&commands, "Cabinet Door R");
    assert_eq!(door["length"], w);
    assert_eq!(
        door["corner"],
        json!([
            format!(
                "Cabinet_thickness + Cabinet_reveal + ({w} + Cabinet_reveal) * 1 - Cabinet_width/2"
            ),
            "0 mm - Cabinet_depth/2", // the front face flush with the carcass
            "0 mm + Cabinet_thickness + Cabinet_reveal"
        ])
    );
    // from on the bottom panel to under the top, a reveal off each
    assert_eq!(
        door["height"],
        "Cabinet_height - Cabinet_thickness - Cabinet_reveal - 0 mm - Cabinet_thickness - Cabinet_reveal"
    );
    // cups and handle from the door's back face, at y = thickness; the hinge on its front edge
    for hole in ["Cabinet Door R hinge cup 1", "Cabinet Door R handle 1"] {
        assert_eq!(
            named(&commands, hole)["base"][1],
            "Cabinet_thickness - Cabinet_depth/2"
        );
    }
    let axis = named(&commands, "Cabinet Door L hinge seat axis");
    assert_eq!(axis["a"]["plane"]["origin"][1], "0 mm - Cabinet_depth/2");
    // the shelf starts behind the doors; the sides stay full depth
    let shelf = named(&commands, "Cabinet Shelf 1");
    assert_eq!(shelf["corner"][1], "Cabinet_thickness - Cabinet_depth/2");
    assert_eq!(
        shelf["width"],
        "((Cabinet_depth - 12 mm - Cabinet_back_thickness) - Cabinet_thickness)"
    );
    assert_eq!(named(&commands, "Cabinet Side L")["width"], "Cabinet_depth");
    assert!(build(&json!({"fronts": "flush"})).is_err());
    assert!(build(&json!({"doors": 1, "reveal": 0.2})).is_err());
    assert!(build(&json!({"doors": 1, "reveal": 7})).is_err());
}

#[test]
fn inset_doors_one_per_compartment() {
    // each door fills its own compartment between the dividers, a reveal off each side
    let p = json!({"fronts": "inset", "width": 900, "dividers": 2, "doors": 3});
    let (commands, _) = build(&p).unwrap();
    let cell = "(((Cabinet_width - 2*Cabinet_thickness) - 2*Cabinet_thickness) / 3)";
    let door = named(&commands, "Cabinet Door 2");
    assert_eq!(door["length"], format!("({cell} - 2*Cabinet_reveal)"));
    assert_eq!(
        door["corner"][0],
        format!("Cabinet_thickness + ({cell} + Cabinet_thickness) * 1 + Cabinet_reveal - Cabinet_width/2")
    );
    // the dividers stand behind the doors
    assert_eq!(
        named(&commands, "Cabinet Divider 1")["corner"][1],
        "Cabinet_thickness - Cabinet_depth/2"
    );
}

#[test]
fn overlay_fronts_take_the_reveal() {
    let (commands, _) = build(&json!({"doors": 2, "reveal": 3})).unwrap();
    assert_eq!(named(&commands, "Cabinet_reveal")["expression"], "3 mm");
    let door = named(&commands, "Cabinet Door L");
    assert_eq!(
        door["length"],
        "((Cabinet_width - 2*0 mm - 2*Cabinet_reveal - 1*Cabinet_reveal) / 2)"
    );
    assert_eq!(
        door["corner"][1],
        "-Cabinet_reveal - Cabinet_thickness - Cabinet_depth/2"
    );
    let (commands, _) = build(&json!({"drawers": 1, "reveal": 3})).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Drawer 1 Front")["length"],
        "Cabinet_width - 2*0 mm - 2*Cabinet_reveal"
    );
    // the default, 2 mm, is a parameter too on a cabinet with fronts, and none without
    let (commands, _) = build(&json!({"drawers": 2})).unwrap();
    assert_eq!(named(&commands, "Cabinet_reveal")["expression"], "2 mm");
    let (commands, _) = build(&json!({})).unwrap();
    assert!(commands.iter().all(|c| c.1["name"] != "Cabinet_reveal"));
}

#[test]
fn inset_drawers() {
    // from the bottom panel to the top one, four reveals between three fronts
    let p = json!({"fronts": "inset", "drawers": 3});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!(input.front_h, (720.0 - 36.0 - 8.0) / 3.0);
    let (commands, _) = build(&p).unwrap();
    let front = named(&commands, "Cabinet Drawer 1 Front");
    assert_eq!(
        front["corner"][2],
        "0 mm + Cabinet_thickness + Cabinet_reveal + (((Cabinet_height - 0 mm - 2*Cabinet_thickness - 4*Cabinet_reveal) / 3) + Cabinet_reveal) * 0"
    );
    assert_eq!(
        front["length"],
        "Cabinet_width - 2*Cabinet_thickness - 2*Cabinet_reveal"
    );
    // the box behind the front, clear of the bottom and the top by 8 mm
    let left = named(&commands, "Cabinet Drawer 1 Left");
    assert_eq!(left["corner"][1], "Cabinet_thickness - Cabinet_depth/2");
    assert_eq!(
        left["height"],
        "(((Cabinet_height - 0 mm - 2*Cabinet_thickness - 4*Cabinet_reveal) / 3) - 2*8 mm)"
    );
    // the slide's point on the front's back face, at its lower edge: 18 + 2 up
    assert_eq!(
        named(&commands, "Cabinet Drawer 1 slide")["at"]["point"],
        json!([0.0, -280.0 + 18.0, 20.0])
    );
}

fn has(commands: &[(&str, Value)], n: &str) -> bool {
    commands.iter().any(|c| c.1["name"] == n)
}

#[test]
fn a_grooved_back_runs_through_the_sides_top_to_bottom() {
    for p in [json!({}), json!({"plinth": 100, "plinth_type": "legs"})] {
        let (commands, _) = build(&p).unwrap();
        let side = named(&commands, "Cabinet Side L");
        let groove = named(&commands, "Cabinet Back groove");
        let through = named(&commands, "Cabinet Back groove through");
        assert_eq!(
            through["targets"],
            json!(["Cabinet Side L", "Cabinet Side R"])
        );
        assert_eq!(through["corner"][2], side["corner"][2]);
        assert_eq!(through["height"], side["height"]);
        assert_eq!(through["corner"][1], groove["corner"][1]);
        assert_eq!(through["width"], groove["width"]);
    }
    assert!(!has(
        &build(&json!({"back": "overlay"})).unwrap().0,
        "Cabinet Back groove through"
    ));
}

#[test]
fn rails_instead_of_a_top() {
    // otherwise a standard cabinet: the shelf and its pins stay (#282)
    let p = json!({"top": "rails", "doors": 2, "shelf_pins": true, "back": "overlay"});
    let (commands, summary) = build(&p).unwrap();
    assert!(!has(&commands, "Cabinet Top") && has(&commands, "Cabinet Shelf 1"));
    let front = named(&commands, "Cabinet Rail front");
    let back = named(&commands, "Cabinet Rail back");
    for rail in [front, back] {
        assert_eq!(rail["width"], "100 mm");
        assert_eq!(rail["height"], "Cabinet_thickness");
        // the top face at the cabinet's height
        assert_eq!(rail["corner"][2], "Cabinet_height - Cabinet_thickness");
    }
    assert_eq!(front["corner"][1], "0 mm - Cabinet_depth/2");
    // in front of the overlaid back
    assert_eq!(
        back["corner"][1],
        "0 mm + (Cabinet_depth - Cabinet_back_thickness) - 100 mm - Cabinet_depth/2"
    );
    // sides, bottom, two rails, shelf, back and two doors
    assert_eq!(summary["bodies"].as_array().unwrap().len(), 9);
    // a grooved back's groove is not cut into a top that is not there
    let (commands, _) = build(&json!({"top": "rails"})).unwrap();
    let groove = named(&commands, "Cabinet Back groove");
    assert!(!groove["targets"]
        .as_array()
        .unwrap()
        .contains(&json!("Cabinet Top")));
    // inset doors stop under the front rail, as under a top
    let p = json!({"top": "rails", "doors": 1, "fronts": "inset"});
    let (commands, _) = build(&p).unwrap();
    let door = named(&commands, "Cabinet Door");
    assert_eq!(
        door["height"],
        "Cabinet_height - Cabinet_thickness - Cabinet_reveal - 0 mm - Cabinet_thickness - Cabinet_reveal"
    );
    // Auto: rails on a floor cabinet, a top with a wall mount; absent a top (made before)
    let rails = |p: Value| !has(&build(&p).unwrap().0, "Cabinet Top");
    assert!(rails(json!({"top": "auto"})));
    assert!(!rails(json!({"top": "auto", "wall_mount": "cleat"})));
    assert!(!rails(json!({})));
    assert!(build(&json!({"top": "sink"})).is_err());
}

#[test]
fn drawers_and_dividers_under_rails_are_as_usual() {
    // full-depth boxes, as under a top (#282: Drawer inside works out the same box)
    let p = |top: &str| json!({"top": top, "drawers": 3});
    let (rails, full) = (build(&p("rails")).unwrap().0, build(&p("full")).unwrap().0);
    for part in ["Cabinet Drawer 1 Left", "Cabinet Drawer 3 Front"] {
        assert_eq!(named(&rails, part), named(&full, part));
    }
    let mut sized = json!({"top": "rails", "drawers": 2, "sizing": "drawer",
                           "drawer_width": 500, "drawer_depth": 450});
    let mut full = sized.clone();
    full["top"] = json!("full");
    from_drawers(&mut sized).unwrap();
    from_drawers(&mut full).unwrap();
    assert_eq!(
        (&sized["width"], &sized["depth"]),
        (&full["width"], &full["depth"])
    );
    // a divider's top end gets one dowel into each rail, the front one behind inset fronts
    let p = json!({"top": "rails", "dividers": 1, "fronts": "inset", "joints_inner": "dowels"});
    let (commands, _) = build(&p).unwrap();
    assert!(has(&commands, "Cabinet Divider 1"));
    let joint = |face: &str| {
        let name = format!("Cabinet joint {face} Divider 1 dowels");
        commands
            .iter()
            .find(|c| c.1["name"] == name.as_str())
            .map(|c| c.1.clone())
    };
    assert!(joint("Top").is_none());
    let front = joint("Rail front").unwrap();
    assert!(
        front
            .to_string()
            .contains("((100 mm - Cabinet_thickness) / 2)"),
        "{front}"
    );
    assert!(joint("Rail back").is_some());
}

#[test]
fn hidden_fields_left_out_take_their_defaults() {
    // The dialog leaves out a field it hides: no back thickness without a back, even where
    // the 6 mm default would be thicker than the panels; no door or front fields without
    // doors or drawers.
    let thin = json!({"back": "none", "thickness": 5});
    assert!(build(&thin).is_ok());
    let p = json!({"back": "groove", "thickness": 5});
    assert!(build(&p).is_err());
    let full = json!({"doors": 0, "door_hinge": "left", "fronts": "overlay", "reveal": 2,
                      "handles": "none", "door_handles": "none", "handle_position": "auto", "back_thickness": 6});
    assert_eq!(build(&json!({})).unwrap().0, build(&full).unwrap().0);
}

#[test]
fn too_many_commands_for_one_run_are_refused() {
    let p = json!({"width": 2400, "height": 2400, "dividers": 10, "doors": 11, "shelves": 4,
                   "shelf_pins": true, "labels": true, "handles": "pull", "door_handles": "pull"});
    let e = build(&p).unwrap_err();
    assert!(e.contains("too many parts"), "{e}");
}

#[test]
fn a_biscuit_longer_than_a_top_rail_over_a_divider_is_refused() {
    // inset 50 mm boards leave 50 mm of the front rail over a divider: a #20 biscuit is 62
    let p = |t: f64, biscuit: &str| {
        json!({"top": "rails", "dividers": 1, "fronts": "inset", "thickness": t,
               "joints_inner": "biscuit", "biscuit": biscuit})
    };
    let e = build(&p(50.0, "20")).unwrap_err();
    assert!(e.contains("too long for a top rail"), "{e}");
    assert!(build(&p(50.0, "domino")).is_ok());
    assert!(build(&p(18.0, "20")).is_ok());
}

#[test]
fn rails_too_shallow_are_refused() {
    // a 6 mm back grooved 12 mm in: 230 - 18 = 212 for the rails, 199 - 18 = 181 is too little
    assert!(build(&json!({"top": "rails", "depth": 230})).is_ok());
    let e = build(&json!({"top": "rails", "depth": 199})).unwrap_err();
    assert!(e.contains("rails would overlap"), "{e}");
}

#[test]
fn back_rails_instead_of_a_back_panel() {
    // #306: two upright 100 mm rails at the back instead of a back panel. 600 x 720 x 560,
    // 18 mm boards, no plinth, a full top: the top rail under the top, the bottom one on the
    // bottom; the shelves stop in front of them.
    let (commands, _) = build(&json!({"back": "rails", "joints": "dowels"})).unwrap();
    assert!(!has(&commands, "Cabinet Back") && !has(&commands, "Cabinet Back groove"));
    let top = named(&commands, "Cabinet Rail back top");
    let bottom = named(&commands, "Cabinet Rail back bottom");
    for rail in [top, bottom] {
        assert_eq!(rail["length"], "(Cabinet_width - 2*Cabinet_thickness)");
        assert_eq!(rail["width"], "Cabinet_thickness");
        assert_eq!(rail["height"], "100 mm");
        assert_eq!(rail["corner"][0], "Cabinet_thickness - Cabinet_width/2");
        // the rear face flush with the sides' back edges
        assert_eq!(
            rail["corner"][1],
            "Cabinet_depth - Cabinet_thickness - Cabinet_depth/2"
        );
    }
    // under the top, and on the bottom
    assert_eq!(
        top["corner"][2],
        "Cabinet_height - Cabinet_thickness - 100 mm"
    );
    assert_eq!(bottom["corner"][2], "0 mm + Cabinet_thickness");
    // the shelves stop in front of the rails: 560 - 18 = 542
    assert_eq!(
        named(&commands, "Cabinet Shelf 1")["width"],
        "(Cabinet_depth - Cabinet_thickness)"
    );
    // one fastener each side into each rail: four joints
    let joints: Vec<&str> = commands
        .iter()
        .filter_map(|c| c.1["name"].as_str())
        .filter(|n| n.contains("joint") && n.contains("Rail back"))
        .collect();
    assert_eq!(joints.len(), 4, "{joints:?}");
    // with top rails the upright rail is the top back rail: no flat one, and its top face
    // is at the cabinet's height
    let (commands, _) = build(&json!({"back": "rails", "top": "rails"})).unwrap();
    assert!(!has(&commands, "Cabinet Rail back"));
    assert_eq!(
        named(&commands, "Cabinet Rail back top")["corner"][2],
        "Cabinet_height - 100 mm"
    );
    // too low for the two rails
    let e = build(&json!({"back": "rails", "height": 235})).unwrap_err();
    assert!(e.contains("too low for back rails"), "{e}");
    assert!(build(&json!({"back": "rails", "height": 236})).is_ok());
    // and behind a wall mount board
    let e = build(&json!({"back": "rails", "wall_mount": "cleat"})).unwrap_err();
    assert!(e.contains("groove or none"), "{e}");
}

#[test]
fn bottom_rails_instead_of_a_bottom_board() {
    // #304: two 100 mm rails at the bottom, front and back, instead of a bottom board, on a
    // cabinet with only drawers.
    let (commands, _) =
        build(&json!({"drawers": 3, "bottom": "rails", "joints": "dowels"})).unwrap();
    assert!(!has(&commands, "Cabinet Bottom"));
    let front = named(&commands, "Cabinet Rail bottom front");
    let back = named(&commands, "Cabinet Rail bottom back");
    for rail in [front, back] {
        assert_eq!(rail["length"], "(Cabinet_width - 2*Cabinet_thickness)");
        assert_eq!(rail["width"], "100 mm");
        assert_eq!(rail["height"], "Cabinet_thickness");
        assert_eq!(rail["corner"][0], "Cabinet_thickness - Cabinet_width/2");
        // the lower faces flush with the sides' lower edges
        assert_eq!(rail["corner"][2], "0 mm");
    }
    assert_eq!(front["corner"][1], "0 mm - Cabinet_depth/2");
    // the back one ends where the shelves' depth ends: 542 - 100 = 442
    assert_eq!(
        back["corner"][1],
        "0 mm + (Cabinet_depth - 12 mm - Cabinet_back_thickness) - 100 mm - Cabinet_depth/2"
    );
    // one fastener each side into each rail: four joints
    let joints: Vec<&str> = commands
        .iter()
        .filter_map(|c| c.1["name"].as_str())
        .filter(|n| n.contains("joint") && n.contains("Rail bottom"))
        .collect();
    assert_eq!(joints.len(), 4, "{joints:?}");
    // the drawers are as they are with a full bottom
    let full = build(&json!({"drawers": 3})).unwrap().0;
    let drawers = |c: &[(&str, Value)]| -> Vec<Value> {
        c.iter()
            .filter(|x| x.1["name"].as_str().is_some_and(|n| n.contains("Drawer")))
            .map(|x| x.1.clone())
            .collect()
    };
    assert_eq!(drawers(&commands), drawers(&full));
    // rails with doors are taken as a full bottom
    let (commands, _) = build(&json!({"drawers": 1, "doors": 1, "bottom": "rails"})).unwrap();
    assert!(has(&commands, "Cabinet Bottom") && !has(&commands, "Cabinet Rail bottom front"));
    // and a plinth is refused
    let e = build(&json!({"drawers": 3, "bottom": "rails", "plinth": 100})).unwrap_err();
    assert!(e.contains("bottom rails need Plinth No"), "{e}");
    // too shallow for the two rails
    let e = build(&json!({"drawers": 3, "bottom": "rails", "depth": 199})).unwrap_err();
    assert!(e.contains("rails would overlap"), "{e}");
}

#[test]
fn an_unknown_bottom_is_refused() {
    // #304: the bottom is a full board or rails; anything else names the two.
    let e = build(&json!({"drawers": 3, "bottom": "half"})).unwrap_err();
    assert!(e.contains("bottom must be full or rails"), "{e}");
}

#[test]
fn a_back_rail_in_a_dado_reaches_into_the_sides() {
    // #306: in a dado the back rail reaches into the sides by the dado depth, as the top
    // rails do: it is as wide as the inside (564) plus that depth at each end (576), and its
    // ends are at the dado's depth (18 - 6 = 12).
    let (commands, _) = build(&json!({"back": "rails", "joints": "dado"})).unwrap();
    let rail = named(&commands, "Cabinet Rail back top");
    assert_eq!(
        rail["length"],
        "(Cabinet_width - 2*Cabinet_thickness) + 2*Cabinet_dado_depth"
    );
    // its ends are at the dado's depth: 18 - 6 = 12 (the corner is on the cabinet's middle)
    assert_eq!(
        rail["corner"][0],
        "Cabinet_thickness - Cabinet_dado_depth - Cabinet_width/2"
    );
    // the dado in each side takes the rail's end: the same depth, at the rail's height
    let dado = named(&commands, "Cabinet joint Side L Rail back top dado");
    assert_eq!(dado["length"], "Cabinet_dado_depth");
    assert_eq!(
        dado["corner"][0],
        "Cabinet_thickness - Cabinet_dado_depth - Cabinet_width/2"
    );
}

#[test]
fn a_back_rail_with_finger_joints_is_butted() {
    // #306: with finger joints the back rails are butted, as a finger joint in the middle of
    // a side would be a closed mortise: the rail is as wide as the inside (564) and reaches no
    // further, and no joint is cut into it.
    let (commands, _) = build(&json!({"back": "rails", "joints": "finger"})).unwrap();
    let rail = named(&commands, "Cabinet Rail back top");
    assert_eq!(rail["length"], "(Cabinet_width - 2*Cabinet_thickness)");
    // flush with the sides' inner faces: no extension at all
    assert_eq!(rail["corner"][0], "Cabinet_thickness - Cabinet_width/2");
    // both rails are there: the one above and the one below
    assert!(has(&commands, "Cabinet Rail back top"));
    assert!(has(&commands, "Cabinet Rail back bottom"));
    // the rails are butted: no cut is made into them. The file's own filter for a joint
    // (`joint` in the name) and the finger cuts, which are named after the boards they join;
    // a label sketch on the rail ("<body> label") is none of them.
    let cuts: Vec<&str> = commands
        .iter()
        .filter_map(|c| c.1["name"].as_str())
        .filter(|n| n.contains("Rail back") && (n.contains("joint") || n.contains("finger")))
        .collect();
    assert!(cuts.is_empty(), "{cuts:?}");
}

#[test]
fn a_divider_over_back_rails_gets_no_joint_to_a_rail_that_is_not_made() {
    // #306: with the back rails the upright Rail back top stands in the flat Rail back's
    // place, so no flat one is made and the divider must not be joined to it: its top end
    // gets the front rail's dowel only, and no fastener is counted for a board that is not
    // there.
    let p = json!({"top": "rails", "back": "rails", "dividers": 1, "fronts": "inset",
                   "joints_inner": "dowels"});
    let (commands, _) = build(&p).unwrap();
    assert!(has(&commands, "Cabinet Rail back top"));
    assert!(!has(&commands, "Cabinet Rail back"));
    let joint = |face: &str| {
        let name = format!("Cabinet joint {face} Divider 1 dowels");
        commands
            .iter()
            .find(|c| c.1["name"] == name.as_str())
            .map(|c| c.1.clone())
    };
    assert!(joint("Rail front").is_some());
    assert!(
        joint("Rail back").is_none(),
        "a joint to a board the build does not make"
    );
}

#[test]
fn the_back_rails_and_the_bottom_rails_meet() {
    // #306 and #304: the flat bottom back rail is not made: the upright back rail stands at
    // the sides' lower edge in its place, as the upright top back rail replaces the flat back
    // rail with top rails.
    let (commands, _) = build(&json!({"back": "rails", "bottom": "rails", "drawers": 3,
                                      "joints": "dowels"}))
    .unwrap();
    assert!(!has(&commands, "Cabinet Rail bottom back"));
    assert!(has(&commands, "Cabinet Rail bottom front"));
    assert!(has(&commands, "Cabinet Rail back top"));
    let back = named(&commands, "Cabinet Rail back bottom");
    assert_eq!(back["corner"][2], "0 mm");
    assert_eq!(back["height"], "100 mm");
    // every joint is into a board that is made: the flat rails are not joined
    let joints: Vec<&str> = commands
        .iter()
        .filter_map(|c| c.1["name"].as_str())
        .filter(|n| n.contains("joint") && n.contains("Rail"))
        .collect();
    assert_eq!(joints.len(), 6, "{joints:?}");
    assert!(
        !joints.iter().any(|n| n.contains("Rail bottom back")),
        "{joints:?}"
    );
}

#[test]
fn drawers_over_doors() {
    // a 150 mm drawer front at the top, the doors below: fronts and 3 reveals fill 870 - 150
    let p = json!({"drawers": 1, "doors": 2, "height": 870, "plinth": 150, "shelf_pins": true});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!(
        (input.front_h, input.drawer_h, input.door_h, input.drawer_z),
        (150.0, 150.0, 564.0, 718.0)
    );
    // the shelf stays, below the rail centred behind the reveal at 716 to 718: 708 - 168
    assert_eq!(input.clear_h, 540.0);
    let (commands, summary) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_drawer_height")["expression"],
        "150 mm"
    );
    let z1 = "Cabinet_height - 0 mm - Cabinet_reveal - 1*(Cabinet_drawer_height + Cabinet_reveal)";
    let rail = format!("{z1} + Cabinet_reveal/2 - Cabinet_thickness/2");
    assert_eq!(named(&commands, "Cabinet Rail")["corner"][2], rail);
    let door = named(&commands, "Cabinet Door L");
    assert_eq!(door["corner"][2], "Cabinet_plinth + 0 mm + Cabinet_reveal");
    assert_eq!(
        door["height"],
        format!("{z1} - Cabinet_plinth - 0 mm - Cabinet_reveal")
    );
    let front = named(&commands, "Cabinet Drawer 1 Front");
    assert_eq!(front["height"], "Cabinet_drawer_height");
    assert_eq!(
        front["corner"][2],
        format!("{z1} + Cabinet_reveal + (Cabinet_drawer_height + Cabinet_reveal) * 0")
    );
    // the upper hinge cup about 100 mm under the doors' top edge, on the pins' grid from the
    // bottom panel (the doors are below the rail); the shelf and pins below the rail
    assert_eq!(
        named(&commands, "Cabinet Door L hinge cup 2")["base"][2],
        crate::hardware::on_grid(
            &format!("{z1} - HW_cup_from_end"),
            "Cabinet_plinth + Cabinet_thickness"
        )
    );
    let pins = named(&commands, "Cabinet pin rows");
    assert!(pins["count1"].as_str().unwrap().contains(&rail));
    assert_eq!(
        named(&commands, "Cabinet Drawer 1 slide")["at"]["point"][2],
        718.0
    );
    assert_eq!(summary["joints"].as_array().unwrap().len(), 3);
    // one door works too; a door left too low, or a front too low for a box, does not
    assert!(build(&json!({"drawers": 2, "doors": 1})).is_ok());
    assert!(build(&json!({"drawers": 1, "doors": 1, "height": 400})).is_err());
    assert!(build(&json!({"drawers": 1, "doors": 1, "drawer_height": 50})).is_err());
    assert!(build(&json!({"drawers": 1, "doors": 1, "drawers_at": "middle"})).is_err());
}

#[test]
fn open_shelves_over_drawers() {
    // #460: Shelves with no doors: the drawers laid out as under a door (two 140 mm fronts from
    // the plinth up, the rail over them), the shelves over the rail, no door and no hinges
    let p = json!({"drawers": 2, "doors": 0, "shelves": 2, "drawers_at": "bottom", "height": 870,
                   "plinth": 150, "drawer_height": 140});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert!(input.mixed);
    assert_eq!(input.drawer_z, 152.0);
    assert_eq!(input.clear_h, 852.0 - 444.0);
    let (commands, _) = build(&p).unwrap();
    let low = "Cabinet_plinth + 0 mm + Cabinet_reveal";
    let z0 = format!("{low} + 2*(Cabinet_drawer_height + Cabinet_reveal)");
    let rail = format!("{z0} - Cabinet_reveal/2 - Cabinet_thickness/2");
    assert_eq!(named(&commands, "Cabinet Rail")["corner"][2], rail);
    assert_eq!(
        named(&commands, "Cabinet Drawer 2 Front")["height"],
        "Cabinet_drawer_height"
    );
    named(&commands, "Cabinet Shelf 2");
    let names: Vec<&str> = commands
        .iter()
        .filter_map(|c| c.1["name"].as_str())
        .collect();
    assert!(
        !names
            .iter()
            .any(|n| n.contains("Door") || n.contains("hinge")),
        "{names:?}"
    );
    // Auto: 150 mm each, as beside doors
    let p = json!({"drawers": 2, "shelves": 1, "height": 870});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!((input.front_h, input.drawer_h), (150.0, 150.0));
    // a drawer stack would drop the shelves and the rail: refused, as with doors
    let stack = json!([{"front": 150, "kind": "box"}, {"front": 150, "kind": "box"}]);
    let err = build(&json!({"shelves": 2, "drawer_stack": stack})).unwrap_err();
    assert_eq!(err, "a drawer stack takes no shelves: set Shelves to 0");
    assert!(build(&json!({"shelves": 0, "drawer_stack": stack})).is_ok());
    assert!(build(&json!({"drawer_stack": stack})).is_ok());
    assert!(build(&json!({"shelves": 2, "drawer_stack": []})).is_ok());
}

#[test]
fn doors_over_drawers() {
    // two 140 mm fronts from the plinth up, the door over them: 720 - 280 - 4 reveals
    let p = json!({"drawers": 2, "doors": 1, "drawers_at": "bottom", "height": 870,
                   "plinth": 150, "drawer_height": 140, "shelf_pins": true});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!((input.door_h, input.drawer_z), (432.0, 152.0));
    // between the rail (426 to 444, behind the reveal at 434 to 436) and the top panel
    assert_eq!(input.clear_h, 852.0 - 444.0);
    let (commands, _) = build(&p).unwrap();
    let low = "Cabinet_plinth + 0 mm + Cabinet_reveal";
    let z0 = format!("{low} + 2*(Cabinet_drawer_height + Cabinet_reveal)");
    let rail = format!("{z0} - Cabinet_reveal/2 - Cabinet_thickness/2");
    assert_eq!(named(&commands, "Cabinet Rail")["corner"][2], rail);
    let door = named(&commands, "Cabinet Door");
    assert_eq!(door["corner"][2], z0);
    assert_eq!(
        door["height"],
        "Cabinet_height - 0 mm - Cabinet_reveal - Cabinet_plinth - 0 mm - Cabinet_reveal - 2*(Cabinet_drawer_height + Cabinet_reveal)"
    );
    assert_eq!(
        named(&commands, "Cabinet Drawer 2 Front")["corner"][2],
        format!("{low} + (Cabinet_drawer_height + Cabinet_reveal) * 1")
    );
    assert_eq!(
        named(&commands, "Cabinet Drawer 2 slide")["at"]["point"][2],
        294.0
    );
    // the hinge cups on the pins' grid from the rail's top face
    assert!(named(&commands, "Cabinet Door hinge cup 1")["base"][2]
        .as_str()
        .unwrap()
        .starts_with(&format!("{rail} + Cabinet_thickness + HW_pitch/2 + round(")));
    // the shelf and the pins start on the rail
    let shelf = named(&commands, "Cabinet Shelf 1");
    assert!(shelf["corner"][2]
        .as_str()
        .unwrap()
        .starts_with(&format!("{rail} + Cabinet_thickness + ")));
    assert_eq!(
        named(&commands, "Cabinet Side L pins")["base"][2],
        format!("{rail} + Cabinet_thickness + 64 mm")
    );
}

#[test]
fn inset_drawers_over_a_door() {
    // inside the opening: the door from 20 up to 548, the 150 front from 550 to 700
    let p = json!({"fronts": "inset", "drawers": 1, "doors": 1});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!((input.door_h, input.drawer_z), (528.0, 550.0));
    assert_eq!(input.clear_h, 540.0 - 18.0); // the rail from 540 up
    let (commands, _) = build(&p).unwrap();
    // the rail stands back behind the fronts, as the shelves do
    let rail = named(&commands, "Cabinet Rail");
    assert_eq!(rail["corner"][1], "Cabinet_thickness - Cabinet_depth/2");
    // the box clears the rail by a panel and 8 mm, as an overlay one does
    let z = "Cabinet_height - Cabinet_thickness - Cabinet_reveal - 1*(Cabinet_drawer_height + Cabinet_reveal) + Cabinet_reveal + (Cabinet_drawer_height + Cabinet_reveal) * 0";
    assert_eq!(
        named(&commands, "Cabinet Drawer 1 Left")["corner"][2],
        format!("{z} + (Cabinet_thickness + 8 mm)")
    );
    // in an inch design the height is in inches
    let p = crate::units::inches(
        json!({"width": 24, "height": 34.5, "depth": 22, "thickness": 0.75,
                   "drawers": 1, "doors": 2, "drawer_height": 6}),
    );
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_drawer_height")["expression"],
        "6 in"
    );
}

#[test]
fn a_graduated_drawer_stack() {
    // the top front is given, the other two share what is left of 720 after 4 reveals
    let p = json!({"drawers": 3, "drawer_height": 140});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!((input.front_h, input.drawer_h), (286.0, 140.0));
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_drawer_height")["expression"],
        "140 mm"
    );
    let rest = "((Cabinet_height - 0 mm - 2*0 mm - 4*Cabinet_reveal - Cabinet_drawer_height) / 2)";
    assert_eq!(named(&commands, "Cabinet Drawer 1 Front")["height"], rest);
    let top = named(&commands, "Cabinet Drawer 3 Front");
    assert_eq!(top["height"], "Cabinet_drawer_height");
    assert_eq!(
        top["corner"][2],
        format!("0 mm + 0 mm + Cabinet_reveal + ({rest} + Cabinet_reveal) * 2")
    );
    assert_eq!(
        named(&commands, "Cabinet Drawer 3 Left")["height"],
        "(Cabinet_drawer_height - 2*(Cabinet_thickness + 8 mm))"
    );
    assert_eq!(
        named(&commands, "Cabinet Drawer 3 slide")["at"]["point"][2],
        2.0 + 2.0 * 288.0
    );
    assert!(!has(&commands, "Cabinet Rail"));
    // inset: the opening less two panels, (684 - 8 - 140) / 2
    let p = json!({"fronts": "inset", "drawers": 3, "drawer_height": 140});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!(input.front_h, 268.0);
    // 0 is all alike, without a parameter, as one drawer is
    for p in [
        json!({"drawers": 3}),
        json!({"drawers": 1, "drawer_height": 140}),
    ] {
        assert!(!has(&build(&p).unwrap().0, "Cabinet_drawer_height"));
    }
    // edited back to all alike: the parameter goes to 0, so the next edit does not take it up
    let p = json!({"drawers": 3, "drawer_height": 0, "_existing": {"drawer_height": 140.0}});
    let (commands, _) = build(&p).unwrap();
    let change = commands.iter().find(|c| c.0 == "parameters.change");
    assert_eq!(
        change.unwrap().1,
        json!({"name": "Cabinet_drawer_height", "expression": "0 mm"})
    );
    assert!(build(&json!({"drawers": 3, "drawer_height": 600})).is_err());
    assert!(build(&json!({"drawers": 3, "drawer_height": -10})).is_err());
}

#[test]
fn a_plinth_edited_away_sets_its_parameter_to_0() {
    // Apply settings and the next Edit take the sizes from the parameters (`edit::merge`), so a
    // height left at 100 would bring the plinth back
    let p = json!({"plinth": 0, "_existing": {"plinth": 100.0}});
    let (commands, _) = build(&p).unwrap();
    let zero = json!({"name": "Cabinet_plinth", "expression": "0 mm"});
    assert!(commands
        .iter()
        .any(|c| c.0 == "parameters.change" && c.1 == zero));
    // a cabinet that never had one makes no parameter
    assert!(!build(&json!({"plinth": 0}))
        .unwrap()
        .0
        .iter()
        .any(|c| c.1["name"] == "Cabinet_plinth"));
}

#[test]
fn a_drawer_front_height_is_auto_or_the_minimum_or_more() {
    // inset drawers only: 100 mm is the lowest; beside doors 18 mm boards need 102 mm
    let p = |dh: f64| build(&json!({"drawers": 3, "fronts": "inset", "drawer_height": dh}));
    assert!(p(0.0).is_ok());
    assert!(p(100.0).is_ok());
    let low = p(99.0).unwrap_err();
    assert!(low.contains("0 (Auto) or at least 100 mm"), "{low}");
    let doors = json!({"drawers": 1, "doors": 1, "drawer_height": 102});
    assert!(build(&doors).is_ok());
    let low = build(&json!({"drawers": 1, "doors": 1, "drawer_height": 101})).unwrap_err();
    assert!(low.contains("at least 102 mm"), "{low}");
    // in inches 4 in, or 4 1/8 in with 3/4 in boards beside doors
    let inch = |dh: f64, doors: u8| {
        build(&crate::units::inches(
            json!({"fronts": "inset", "drawers": 2, "doors": doors,
                      "width": 24, "height": 30, "depth": 22, "thickness": 0.75, "drawer_height": dh}),
        ))
    };
    assert!(inch(4.0, 0).is_ok());
    assert!(inch(3.9, 0).unwrap_err().contains("at least 101.6 mm"));
    assert!(inch(4.125, 2).is_ok());
    assert!(inch(4.0, 2).unwrap_err().contains("at least 104.775 mm"));
    // one drawer alone has no front height to check
    assert!(build(&json!({"drawers": 1, "drawer_height": 50})).is_ok());
}

#[test]
fn drawer_slides_set_the_box_width_and_drill_both_sides() {
    let (commands, _) = build(&json!({"drawers": 2})).unwrap();
    let box_side = named(&commands, "Cabinet Drawer 1 Left");
    assert_eq!(
        box_side["corner"][0],
        "Cabinet_thickness + HW_slide_t - Cabinet_width/2"
    );
    // into the box side from outside, and into the carcass side beside it, as far apart as
    // the slide's length allows (500 mm, the longest that fits)
    let hole = named(
        &commands,
        "Cabinet Drawer 1 Left slide 2 (500 mm, full extension)",
    );
    assert_eq!(hole["axis"], json!([1, 0, 0]));
    assert_eq!(hole["diameter"], "HW_box_screw_d");
    assert!(hole["base"][1]
        .as_str()
        .unwrap()
        .contains("HW_setback + floor((500 mm - 2*HW_setback) / HW_pitch) * HW_pitch"));
    let side = named(&commands, "Cabinet Side R Drawer 2 slide 1");
    assert_eq!(side["axis"], json!([1, 0, 0]));
    assert_eq!(
        crate::kit::cut_into(&commands, "Cabinet Side R Drawer 2 slide 1"),
        json!(["Cabinet Side R"])
    );
    assert_eq!(
        side["base"][2],
        hole["base"][2].as_str().unwrap().replace("* 0", "* 1")
    );
    // 8 drawers still fit in one run, and a box shorter than the slides is refused
    assert!(build(&json!({"drawers": 8, "height": 1400})).is_ok());
    assert!(build(&json!({"drawers": 1, "depth": 230})).is_err());
    assert!(build(&json!({"drawers": 1, "depth": 300})).is_ok());
}

#[test]
fn the_slide_sits_at_the_bottom_the_middle_or_the_top_of_the_box_side() {
    // #279: where the slide sits on the drawer box's side: the middle of its height (as
    // before), its lower edge `SLIDE_EDGE` above the box's lower edge (bottom), or its upper
    // edge that far below the side's top edge (top). The hole in the box side, the one in the
    // carcass side beside it, and the slide's models follow it.
    let place = |position: &str| {
        let (commands, _) = build(&json!({"drawers": 2, "slide_position": position})).unwrap();
        let side = named(&commands, "Cabinet Drawer 1 Left");
        let bz = side["corner"][2].as_str().unwrap().to_string();
        let height = side["height"].as_str().unwrap().to_string();
        // the hole in the box side, and the one in the carcass side beside it
        let hole = |what: &str| {
            let found = (commands.iter())
                .find(|c| c.1["name"].as_str().is_some_and(|n| n.starts_with(what)));
            let found = found.unwrap_or_else(|| panic!("no {what}"));
            found.1["base"][2].as_str().unwrap().to_string()
        };
        (
            bz,
            height,
            hole("Cabinet Drawer 1 Left slide"),
            hole("Cabinet Side L Drawer 1 slide"),
        )
    };
    // the slide's edge is `drawers::SLIDE_EDGE` from the box side's edge, and the slide is
    // as high as its tallest member
    let edge = "5 mm";
    let half = "22.5 mm";
    // the middle of the side's height, as before
    let (bz, height, box_hole, side_hole) = place("middle");
    assert_eq!(box_hole, format!("{bz} + {height}/2"));
    assert_eq!(side_hole, box_hole);
    // the bottom: the slide's lower edge a little above the box's lower edge, or higher when
    // the bottom's groove is deeper than that, so the hole stays clear of the groove
    let (bz, _, box_hole, side_hole) = place("bottom");
    assert_eq!(
        box_hole,
        format!("{bz} + max({edge} + {half}, 10 mm + Cabinet_drawer_bottom + HW_box_screw_d)")
    );
    assert_eq!(side_hole, box_hole);
    // the top: its upper edge that far below the side's top edge, or higher when the bottom's
    // groove would take the hole
    let (bz, height, box_hole, side_hole) = place("top");
    assert_eq!(
        box_hole,
        format!(
            "{bz} + max({height} - {edge} - {half}, 10 mm + Cabinet_drawer_bottom + HW_box_screw_d)"
        )
    );
    assert_eq!(side_hole, box_hole);
    // the slides are on the box's sides only: undermount slides and runners keep their place
    for kind in ["under_full", "wood", "strips"] {
        let (commands, _) = build(&json!({"drawers": 1, "slide_position": "bottom",
            "slide_type": kind}))
        .unwrap();
        let side = (commands.iter()).find(|c| {
            c.1["name"]
                .as_str()
                .is_some_and(|n| n.starts_with("Cabinet Drawer 1 Left slide"))
        });
        assert!(side.is_none(), "{kind}: {side:?}");
    }
}

#[test]
fn the_slide_at_the_top_clears_the_bottom_groove_on_a_short_side() {
    // #279: a side at its minimum height (50 mm) with a bottom of 12 mm is too short for the
    // slide and the groove at once: the groove's band in the side is from `BOTTOM_UP` (10 mm)
    // to the bottom's thickness (22 mm) above the box's lower edge, and the top position's
    // hole (50 - 5 - 22.5 = 22.5 mm) would open into it, where the middle one (25 mm) and
    // the bottom one do not. The top position is lifted clear of the groove, as the bottom
    // one is.
    let place = |position: &str| {
        let (commands, _) = build(&json!({"drawers": 2, "slide_position": position,
            "drawer_side_height": 50, "drawer_bottom": 12}))
        .unwrap();
        let side = named(&commands, "Cabinet Drawer 1 Left");
        let bz = side["corner"][2].as_str().unwrap().to_string();
        let height = side["height"].as_str().unwrap().to_string();
        let hole = (commands.iter())
            .find(|c| {
                c.1["name"]
                    .as_str()
                    .is_some_and(|n| n.starts_with("Cabinet Drawer 1 Left slide"))
            })
            .unwrap_or_else(|| panic!("no slide hole"))
            .1["base"][2]
            .as_str()
            .unwrap()
            .to_string();
        (bz, height, hole)
    };
    // the hole stands a hole's diameter above the groove's top, as at the bottom
    let floor = "10 mm + Cabinet_drawer_bottom + HW_box_screw_d";
    // the middle, as before
    let (bz, height, hole) = place("middle");
    assert_eq!(hole, format!("{bz} + {height}/2"));
    // the bottom, clear of the groove
    let (bz, _, hole) = place("bottom");
    assert_eq!(hole, format!("{bz} + max(5 mm + 22.5 mm, {floor})"));
    // the top: its rule's place, or clear of the groove
    let (bz, height, hole) = place("top");
    assert_eq!(
        hole,
        format!("{bz} + max({height} - 5 mm - 22.5 mm, {floor})")
    );
}

#[test]
fn a_french_cleat_and_its_wall_cleat() {
    let (commands, summary) = build(&json!({"wall_mount": "cleat"})).unwrap();
    let param = |n: &str| named(&commands, n)["expression"].clone();
    assert_eq!(param("Cabinet_cleat_height"), "90 mm");
    assert_eq!(param("Cabinet_cleat_thickness"), "18 mm");
    let (tm, h) = ("Cabinet_cleat_thickness", "Cabinet_cleat_height");
    let cleat = named(&commands, "Cabinet Cleat");
    let wall = named(&commands, "Cabinet Wall cleat");
    let top_z = "Cabinet_height - Cabinet_thickness";
    for (board, z) in [
        (cleat, format!("{top_z} - {h}")),
        (wall, format!("{top_z} - {h} + {tm} - {h}")),
    ] {
        // between the sides, its rear face on theirs, under the top
        assert_eq!(
            [&board["length"], &board["width"], &board["height"]],
            ["(Cabinet_width - 2*Cabinet_thickness)", tm, h]
        );
        assert_eq!(
            board["corner"][1],
            format!("Cabinet_depth - {tm} - Cabinet_depth/2")
        );
        assert_eq!(board["corner"][2], z);
    }
    // bevelled by their thickness: the cabinet's under its front, the wall's on top at the wall
    let bevel = named(&commands, "Cabinet Cleat bevel");
    assert_eq!(
        bevel["edges"],
        json!([{"body": "Cabinet Cleat", "index": 9}])
    );
    assert_eq!(bevel["distance"], tm);
    let bevel = named(&commands, "Cabinet Wall cleat bevel");
    assert_eq!(bevel["edges"][0]["index"], 3);
    // both are boards of the cabinet
    assert!(summary["bodies"].to_string().contains("Cabinet Wall cleat"));
    // the back's groove moves forward by the cleat: shelves follow
    let groove = named(&commands, "Cabinet Back groove");
    assert_eq!(
        groove["corner"][1],
        format!("Cabinet_depth - {tm} - Cabinet_back_thickness - Cabinet_depth/2")
    );
    assert_eq!(
        named(&commands, "Cabinet Shelf 1")["width"],
        format!("(Cabinet_depth - {tm} - Cabinet_back_thickness)")
    );
    // a cleat in inches
    let p = crate::units::inches(
        json!({"width": 24, "height": 30, "depth": 12, "thickness": 0.75,
                   "back_thickness": 0.25, "wall_mount": "cleat", "cleat_height": 3.5,
                   "cleat_thickness": 0.75}),
    );
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_cleat_height")["expression"],
        "3.5 in"
    );
}

#[test]
fn a_hanging_rail() {
    let p = json!({"wall_mount": "rail", "back": "none"});
    let (commands, _) = build(&p).unwrap();
    let rail = named(&commands, "Cabinet Hanging rail");
    assert_eq!(
        [&rail["width"], &rail["height"]],
        ["Cabinet_thickness", "90 mm"]
    );
    assert_eq!(
        rail["corner"][2],
        "Cabinet_height - Cabinet_thickness - 90 mm"
    );
    assert_eq!(count(&commands, "solid.chamfer"), 0);
    assert!(!has(&commands, "Cabinet_cleat_height"));
    // no back: the shelves stop in front of the rail
    assert_eq!(
        named(&commands, "Cabinet Shelf 1")["width"],
        "(Cabinet_depth - Cabinet_thickness)"
    );
    // in a groove: the back right in front of it
    let (commands, _) = build(&json!({"wall_mount": "rail"})).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Back")["corner"][1],
        "Cabinet_depth - Cabinet_thickness - Cabinet_back_thickness - Cabinet_depth/2"
    );
}

#[test]
fn no_wall_mount_is_as_before() {
    let plain = build(&json!({})).unwrap().0;
    assert_eq!(build(&json!({"wall_mount": "none"})).unwrap().0, plain);
    // the groove stays 12 mm from the rear
    assert_eq!(
        named(&plain, "Cabinet Back")["corner"][1],
        "Cabinet_depth - 12 mm - Cabinet_back_thickness - Cabinet_depth/2"
    );
    assert!(build(&json!({"wall_mount": "screws"})).is_err());
}

#[test]
fn a_back_in_a_rabbet_is_flush_with_the_rear_and_cut_into_the_sides_and_bottom() {
    // #288: the back's own volume cut out of the carcass, open to the rear (a millimetre past
    // it), the shelves stopping at the back's front face; sides keep the full depth
    let (commands, _) = build(&json!({"back": "rabbet", "top": "full"})).unwrap();
    let rabbet = named(&commands, "Cabinet Back rabbet");
    let back = named(&commands, "Cabinet Back");
    assert_eq!(rabbet["corner"], back["corner"]);
    assert_eq!(
        back["corner"][1],
        "Cabinet_depth - Cabinet_back_thickness - Cabinet_depth/2"
    );
    assert_eq!(rabbet["width"], "Cabinet_back_thickness + 1 mm");
    assert_eq!(back["width"], "Cabinet_back_thickness");
    assert!(rabbet["targets"]
        .as_array()
        .unwrap()
        .contains(&json!("Cabinet Top")));
    assert!(!has(&commands, "Cabinet Back groove"));
    let side = named(&commands, "Cabinet Side L");
    assert_eq!(side["width"], "Cabinet_depth");
    // with top rails the back runs up to the sides' tops and no top is cut
    let (commands, _) = build(&json!({"back": "rabbet", "top": "rails"})).unwrap();
    let rabbet = named(&commands, "Cabinet Back rabbet");
    assert!(!rabbet["targets"]
        .as_array()
        .unwrap()
        .contains(&json!("Cabinet Top")));
    assert!(named(&commands, "Cabinet Back")["height"]
        .as_str()
        .unwrap()
        .ends_with("+ min(Cabinet_thickness/2, 10 mm) + Cabinet_thickness"));
    // not behind a wall mount board, which would stand where the back is
    for mount in ["cleat", "rail"] {
        let error = build(&json!({"wall_mount": mount, "back": "rabbet"})).unwrap_err();
        assert!(error.contains("groove or none"), "{error}");
    }
}

#[test]
fn a_wall_mount_board_is_refused_behind_an_overlaid_back() {
    for mount in ["cleat", "rail"] {
        let p = json!({"wall_mount": mount, "back": "overlay"});
        let error = build(&p).unwrap_err();
        assert!(error.contains("groove or none"), "{error}");
    }
    // steel needs no board
    assert!(build(&json!({"wall_mount": "steel", "back": "overlay"})).is_ok());
}

#[test]
fn cleats_that_do_not_fit_are_refused() {
    // 2*H - T = 162 mm fits 200 - 36; 2*100 - 18 does not
    let low =
        |h: f64| json!({"wall_mount": "cleat", "height": 200, "shelves": 0, "cleat_height": h});
    assert!(build(&low(90.0)).is_ok());
    assert!(build(&low(100.0)).unwrap_err().contains("do not fit"));
    let p = json!({"wall_mount": "cleat", "cleat_height": 18});
    assert!(build(&p).unwrap_err().contains("taller"));
    let p = json!({"wall_mount": "cleat", "cleat_thickness": 4});
    assert!(build(&p).unwrap_err().contains("6 to 50"));
    let p = json!({"wall_mount": "rail", "height": 120, "shelves": 0});
    assert!(build(&p).unwrap_err().contains("hanging rail"));
}

#[test]
fn a_steel_rail_is_a_parameter_the_cut_list_reads() {
    let (commands, _) = build(&json!({"wall_mount": "steel", "back": "overlay"})).unwrap();
    let rail = named(&commands, "Cabinet_wall_rail");
    assert_eq!(rail["expression"], "Cabinet_width");
    assert!(rail["comment"]
        .as_str()
        .unwrap()
        .contains("steel wall rail"));
    // nothing modelled, the back where it was
    let plain = build(&json!({"back": "overlay"})).unwrap().0;
    assert_eq!(count(&commands, "solid.box"), count(&plain, "solid.box"));
    // an edit away from steel sets it to 0; one that keeps it leaves it alone
    let existing = json!({"width": 600.0, "height": 720.0, "depth": 560.0, "thickness": 18.0,
                          "back_thickness": 6.0, "wall_rail": 600.0});
    let away = build(&json!({"_existing": existing})).unwrap().0;
    let change = named(&away, "Cabinet_wall_rail");
    assert_eq!(change["expression"], "0 mm");
    assert_eq!(count(&away, "parameters.add"), 0);
    let kept = build(&json!({"_existing": existing, "wall_mount": "steel"}))
        .unwrap()
        .0;
    assert!(!has(&kept, "Cabinet_wall_rail"));
    // a cabinet that never had one gets none
    assert!(!has(&plain, "Cabinet_wall_rail"));
}

#[test]
fn drawer_boxes_take_their_board_and_bottom_thickness() {
    let p = json!({"drawers": 2, "drawer_thickness": 18, "drawer_bottom": 9});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_drawer_thickness")["expression"],
        "18 mm"
    );
    assert_eq!(
        named(&commands, "Cabinet_drawer_bottom")["expression"],
        "9 mm"
    );
    let (t, b) = ("Cabinet_drawer_thickness", "Cabinet_drawer_bottom");
    assert_eq!(named(&commands, "Cabinet Drawer 1 Left")["length"], t);
    assert_eq!(named(&commands, "Cabinet Drawer 1 Box back")["width"], t);
    let bottom = named(&commands, "Cabinet Drawer 1 Bottom");
    assert_eq!(bottom["height"], b);
    // in its groove (#247): 6 mm into each side
    assert!(bottom["length"]
        .as_str()
        .unwrap()
        .ends_with(&format!(" - 2*{t} + 2*6 mm")));
    // 12 and 6 mm by default; no parameters without boxes
    let (commands, _) = build(&json!({"drawers": 1})).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_drawer_thickness")["expression"],
        "12 mm"
    );
    assert_eq!(
        named(&commands, "Cabinet_drawer_bottom")["expression"],
        "6 mm"
    );
    assert!(!has(
        &build(&json!({"doors": 1})).unwrap().0,
        "Cabinet_drawer_thickness"
    ));
    // the slides' screws need 10 mm of side
    assert!(build(&json!({"drawers": 1, "drawer_thickness": 8})).is_err());
    assert!(build(&json!({"drawers": 1, "drawer_bottom": 25})).is_err());
}

#[test]
fn wooden_runners_run_the_bottom_in_grooves_in_the_sides() {
    let p = json!({"drawers": 2, "slide_type": "wood"});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_runner_depth")["expression"],
        "6 mm"
    );
    assert_eq!(
        named(&commands, "Cabinet_runner_play")["expression"],
        "1 mm"
    );
    // the bottom under the box, into each groove less the play; the box's boards on it
    let bottom = named(&commands, "Cabinet Drawer 1 Bottom");
    let out = "Cabinet_thickness - Cabinet_runner_depth + Cabinet_runner_play";
    assert_eq!(bottom["length"], format!("Cabinet_width - 2*({out})"));
    let left = named(&commands, "Cabinet Drawer 1 Left");
    assert_eq!(
        left["height"]
            .as_str()
            .unwrap()
            .matches("Cabinet_drawer_bottom")
            .count(),
        1
    );
    // a groove in each side per drawer, the bottom's thickness and the play round it
    for side in [
        "Side L runner 1",
        "Side R runner 1",
        "Side L runner 2",
        "Side R runner 2",
    ] {
        let groove = named(&commands, &format!("Cabinet {side}"));
        assert_eq!(groove["operation"], "cut");
        assert_eq!(
            groove["height"],
            "Cabinet_drawer_bottom + 2*Cabinet_runner_play"
        );
    }
    // no slide holes or models; the drawer comes out two thirds of its box's depth, which runs
    // from a reveal before the carcass to the back (#257)
    assert!(!commands.iter().any(|c| c.1.to_string().contains("HW_")));
    let limit = commands.iter().find(|c| c.0 == "joint.limits").unwrap();
    assert_eq!(
        limit.1["max"],
        ((560.0 - 12.0 - 6.0 + 2.0) * 2.0 / 3.0_f64).round()
    );
    // beside doors and inset too; a groove too deep for the sides is refused
    assert!(build(&json!({"drawers": 1, "doors": 1, "slide_type": "wood"})).is_ok());
    assert!(build(&json!({"drawers": 2, "fronts": "inset", "slide_type": "wood"})).is_ok());
    assert!(build(&json!({"drawers": 1, "slide_type": "wood", "runner_depth": 13})).is_err());
}

#[test]
fn a_shallow_cabinet_takes_drawers_on_200_mm_slides() {
    // #460: 260 deep, the box 232 (260 less the back's 18 and 10 behind it) takes 200 mm slides,
    // which pull out their length; their holes whole pitches apart
    let (commands, _) = build(&json!({"drawers": 2, "depth": 260})).unwrap();
    let models = commands
        .iter()
        .filter(|c| c.1.to_string().contains("HW slide drawer 200 mm"))
        .count();
    assert!(models > 0);
    let limit = commands.iter().find(|c| c.0 == "joint.limits").unwrap();
    assert_eq!(limit.1["max"], 200.0);
    // shallower than a 200 mm slide and 3 mm behind it: refused, naming the shortest
    let e = build(&json!({"drawers": 1, "depth": 230})).unwrap_err();
    assert!(e.contains("200 mm"), "{e}");
}

#[test]
fn runner_drawers_stop_against_the_back_and_slides_keep_their_room() {
    // #257: with no slide stops the box runs to the back's front face, so a push lands on the
    // back; on slides it stays BOX_BEHIND short of it
    let depth = |p: Value| {
        let (commands, _) = build(&p).unwrap();
        named(&commands, "Cabinet Drawer 1 Bottom")["width"]
            .as_str()
            .unwrap()
            .to_string()
    };
    for kind in ["wood", "strips"] {
        let overlay = depth(json!({"drawers": 2, "slide_type": kind}));
        assert!(
            overlay.ends_with("+ 0 mm - (-Cabinet_reveal))") && !overlay.contains("10 mm"),
            "{kind}: {overlay}"
        );
        let inset = depth(json!({"drawers": 2, "fronts": "inset", "slide_type": kind}));
        assert!(
            inset.ends_with("+ Cabinet_thickness - (Cabinet_thickness))"),
            "{kind}: {inset}"
        );
    }
    assert!(depth(json!({"drawers": 2})).contains("- 10 mm"));
}

#[test]
fn runner_drawers_have_a_false_back_in_front_of_the_box_back() {
    // #258, #290: on dado and strip runners, between the sides, as high as them, its back face
    // `false_back` (120 mm) from the box's back end; drawers on slides have none
    for slide in ["wood", "strips"] {
        let (commands, _) = build(&json!({"drawers": 2, "slide_type": slide})).unwrap();
        assert_eq!(
            named(&commands, "Cabinet_false_back")["expression"],
            "120 mm"
        );
        for i in [1, 2] {
            let stop = named(&commands, &format!("Cabinet Drawer {i} False back"));
            let left = named(&commands, &format!("Cabinet Drawer {i} Left"));
            assert_eq!(stop["width"], "Cabinet_drawer_thickness", "{slide}");
            assert_eq!(stop["height"], left["height"], "{slide}");
            assert_eq!(stop["corner"][2], left["corner"][2], "{slide}");
            let y = stop["corner"][1].as_str().unwrap();
            assert!(
                y.contains("- Cabinet_false_back - Cabinet_drawer_thickness"),
                "{slide}: {y}"
            );
        }
        // 0 is none
        let (commands, _) =
            build(&json!({"drawers": 2, "slide_type": slide, "false_back": 0})).unwrap();
        assert!(!has(&commands, "Cabinet Drawer 1 False back"), "{slide}");
        assert!(!has(&commands, "Cabinet_false_back"), "{slide}");
    }
    let (commands, _) = build(&json!({"drawers": 2})).unwrap();
    assert!(!has(&commands, "Cabinet Drawer 1 False back"));
    // a shallow cabinet's 154 mm box: the false back 70 mm from its back leaves 18 mm boards
    // 48 mm inside, 12 mm ones 60 mm; one nearer than a board is refused
    for slide in ["wood", "strips"] {
        let p = |bt: f64, fb: f64| json!({"depth": 170, "drawers": 2, "slide_type": slide, "drawer_thickness": bt, "false_back": fb});
        assert!(build(&p(18.0, 70.0)).is_err(), "{slide}");
        assert!(build(&p(12.0, 70.0)).is_ok(), "{slide}");
        assert!(build(&p(12.0, 6.0)).is_err(), "{slide}");
    }
}

#[test]
fn strip_runners_carry_the_bottom_on_a_strip_on_each_side() {
    let p = json!({"drawers": 2, "slide_type": "strips"});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_strip_thickness")["expression"],
        "12 mm"
    );
    assert_eq!(
        named(&commands, "Cabinet_strip_height")["expression"],
        "18 mm"
    );
    // no groove, so no groove depth
    assert!(!has(&commands, "Cabinet_runner_depth"));
    // the box the play clear of each side (#285), the strips under the bottom's ends
    let left = named(&commands, "Cabinet Drawer 1 Left");
    assert!(left["corner"][0]
        .as_str()
        .unwrap()
        .contains("Cabinet_thickness + Cabinet_runner_play"));
    let bottom = named(&commands, "Cabinet Drawer 1 Bottom");
    let out = "Cabinet_thickness + Cabinet_runner_play";
    assert_eq!(bottom["length"], format!("Cabinet_width - 2*({out})"));
    // a strip on each side per drawer, a body, under the bottom
    for side in [
        "Side L strip 1",
        "Side R strip 1",
        "Side L strip 2",
        "Side R strip 2",
    ] {
        let strip = named(&commands, &format!("Cabinet {side}"));
        assert!(
            strip.get("operation").is_none() || strip["operation"] == "new",
            "{strip}"
        );
        assert_eq!(strip["length"], "Cabinet_strip_thickness");
        assert_eq!(strip["height"], "Cabinet_strip_height");
    }
    assert!(!commands
        .iter()
        .any(|c| c.1["name"].as_str().is_some_and(|n| n.contains(" runner "))));
    // no slide holes or models
    assert!(!commands.iter().any(|c| c.1.to_string().contains("HW_")));
    // the bottom goes up by the strip's height less BOX_CLEAR, so the strip clears what is below
    let rise = "max(0 mm, Cabinet_strip_height - 8 mm)";
    assert!(
        bottom["corner"][2].as_str().unwrap().contains(rise),
        "{}",
        bottom["corner"]
    );
    assert!(
        left["height"]
            .as_str()
            .unwrap()
            .contains("Cabinet_strip_height"),
        "{}",
        left["height"]
    );
    // strips too thin are refused, and play that leaves the bottom nothing to bear on
    assert!(build(&json!({"drawers": 1, "slide_type": "strips", "strip_thickness": 3})).is_err());
    let bare = json!({"drawers": 1, "slide_type": "strips", "runner_play": 12});
    assert!(build(&bare).is_err());
}

#[test]
fn the_runner_strips_stop_short_of_the_front() {
    // #261: the strips start a set-back behind the front, so the face of the carcass stays
    // clean with an empty slot; the drawer's bottom still reaches past them.
    let (commands, _) = build(&json!({"drawers": 2, "slide_type": "strips"})).unwrap();
    for side in [
        "Side L strip 1",
        "Side R strip 1",
        "Side L strip 2",
        "Side R strip 2",
    ] {
        let strip = named(&commands, &format!("Cabinet {side}"));
        assert_eq!(
            strip["corner"][1], "(0 mm + 20 mm) - Cabinet_depth/2",
            "{side}"
        );
        assert_eq!(
            strip["width"], "((Cabinet_depth - 12 mm - Cabinet_back_thickness) - 20 mm)",
            "{side}"
        );
    }
    // the box's bottom still reaches in front of the strips, and its box is in front of them
    let bottom = named(&commands, "Cabinet Drawer 1 Bottom");
    assert_eq!(bottom["corner"][1], "-Cabinet_reveal - Cabinet_depth/2");
    assert_eq!(
        named(&commands, "Cabinet Drawer 1 Box front")["corner"][1],
        "-Cabinet_reveal - Cabinet_depth/2"
    );
}

#[test]
fn the_dado_runner_grooves_stop_short_of_the_front() {
    // #261: the grooves start a set-back behind the front, the drawer's own and the grid's, so
    // the face of the carcass stays clean with an empty slot; the bottom runs in them only
    // behind its travel, notched in front, so the groove's end is the drawer's stop.
    for p in [
        json!({"drawers": 2, "slide_type": "wood"}),
        json!({"drawers": 2, "slide_type": "wood", "runner_pitch": 64}),
    ] {
        let (commands, _) = build(&p).unwrap();
        for side in ["Side L runner 1", "Side R runner 1"] {
            let groove = named(&commands, &format!("Cabinet {side}"));
            assert_eq!(
                groove["corner"][1], "(0 mm + 20 mm) - Cabinet_depth/2",
                "{side}"
            );
            // out through the sides' back edges, so the drawer goes in from the back
            assert_eq!(
                groove["width"], "(Cabinet_depth - 0 mm - 20 mm + 1 mm)",
                "{side}"
            );
        }
        let limit = commands.iter().find(|c| c.0 == "joint.limits").unwrap();
        let travel = limit.1["max"].as_f64().unwrap();
        for side in ["L", "R"] {
            let notch = named(&commands, &format!("Cabinet Drawer 1 Bottom notch {side}"));
            assert_eq!(notch["operation"], "cut");
            // its inner edge the play off the carcass side's inside face, as the box's sides
            let out = "Cabinet_thickness - Cabinet_runner_depth + Cabinet_runner_play";
            assert_eq!(
                notch["length"],
                format!("Cabinet_thickness - ({out}) + 1 mm + Cabinet_runner_play")
            );
            if side == "R" {
                assert_eq!(
                    notch["corner"][0],
                    "Cabinet_width - Cabinet_thickness - Cabinet_runner_play - Cabinet_width/2"
                );
            }
            assert_eq!(
                notch["corner"][1],
                "-Cabinet_reveal - Cabinet_thickness - 1 mm - Cabinet_depth/2"
            );
            // up to the tongue the bottom keeps in the groove at full travel (542 deep inside,
            // 20 mm set-back), from the back's face, so a depth edit keeps the tongue
            let tongue = 542.0 - 20.0 - travel;
            assert_eq!(
                notch["width"],
                format!(
                    "(0 mm + (Cabinet_depth - 12 mm - Cabinet_back_thickness) - {tongue} mm) - (-Cabinet_reveal - Cabinet_thickness - 1 mm)"
                )
            );
        }
    }
    // a box so shallow that its bottom would keep no tongue in the grooves is refused
    let p = json!({"drawers": 1, "slide_type": "wood", "depth": 200, "thickness": 50,
        "back_thickness": 50, "fronts": "inset", "wall_mount": "cleat", "cleat_thickness": 50,
        "false_back": 0});
    let e = build(&p).unwrap_err();
    assert!(e.contains("too shallow for dado runners"), "{e}");
}

#[test]
fn friction_drawers_run_on_a_board_under_each() {
    // #460: no slides, groove or strips: each box slides on a board across the opening under
    // it (`<Cabinet> Runner board <n>`, a panel thick), the box the opening less the play
    // a side, out two thirds of its depth, stopped by the back; no least slide depth. The
    // lowest runs on the carcass bottom, no board; the boards are joined to the sides as fixed
    // shelves are.
    let p = json!({"drawers": 3, "slide_type": "friction", "joints_inner": "dowels"});
    let (commands, _) = build(&p).unwrap();
    assert!(!has(&commands, "Cabinet Runner board 1"));
    for n in [2, 3] {
        let board = named(&commands, &format!("Cabinet Runner board {n}"));
        assert_eq!(board["corner"][0], "Cabinet_thickness - Cabinet_width/2");
        assert_eq!(board["length"], "Cabinet_width - 2*Cabinet_thickness");
        assert_eq!(board["height"], "Cabinet_thickness");
        for side in ["Side L", "Side R"] {
            let joint = format!("Cabinet joint {side} Runner board {n}");
            assert!(
                commands.iter().any(|c| c.1.to_string().contains(&joint)),
                "{joint}"
            );
        }
    }
    // a panel thick whatever the panel, so a dado sized for the panel fits it: 16 mm panels
    let p = json!({"drawers": 2, "slide_type": "friction", "thickness": 16,
        "joints_inner": "dado"});
    let (commands, _) = build(&p).unwrap();
    assert!(!commands
        .iter()
        .any(|c| c.1.to_string().contains("strip_height")));
    let board = named(&commands, "Cabinet Runner board 2");
    assert_eq!(board["height"], "Cabinet_thickness");
    let dado = "Cabinet joint Side L Runner board 2 dado";
    assert!(named(&commands, dado)["height"]
        .as_str()
        .unwrap()
        .contains("Cabinet_thickness"));
    // too little room under the next drawer's board names the panel thickness, not the hidden
    // strip height
    let stack = json!([{"front": 100, "kind": "box"}, {"front": 100, "kind": "box"}]);
    let p = json!({"drawer_stack": stack, "slide_type": "friction", "thickness": 50,
        "fronts": "inset"});
    let e = build(&p).unwrap_err();
    assert!(e.contains("lower the panel thickness"), "{e}");
    assert!(!e.contains("strip"), "{e}");
    // no negative play (the box wider than the opening), and the runner boards' own run
    // (from `STOP` behind the front) has room for the joints' edge distances
    let p = json!({"drawers": 2, "slide_type": "friction", "runner_play": -1});
    let e = build(&p).unwrap_err();
    assert_eq!(e, "the runner play must be 0 or more");
    let p = json!({"drawers": 2, "slide_type": "friction", "fronts": "inset", "depth": 200,
        "false_back": 0, "joints_inner": "dowels", "joint_edge": 75});
    let e = build(&p).unwrap_err();
    assert!(
        e.contains("joint_edge") && e.contains("runner boards"),
        "{e}"
    );
    // the lowest keeps its board where no full bottom is under it: over doors (on the rail),
    // on bottom rails
    for p in [
        json!({"drawers": 2, "doors": 1, "slide_type": "friction"}),
        json!({"drawers": 2, "bottom": "rails", "slide_type": "friction"}),
    ] {
        let (commands, _) = build(&p).unwrap();
        assert!(has(&commands, "Cabinet Runner board 1"), "{p}");
    }
    let p = json!({"drawers": 2, "doors": 1, "drawers_at": "bottom", "slide_type": "friction"});
    assert!(!has(&build(&p).unwrap().0, "Cabinet Runner board 1"));
    for part in ["Side L strip 1", "Side L runner 1"] {
        assert!(!has(&commands, &format!("Cabinet {part}")), "{part}");
    }
    assert!(!commands.iter().any(|c| c.1.to_string().contains("HW_")));
    assert!(!commands
        .iter()
        .any(|c| c.1.to_string().contains("strip_thickness")));
    assert_eq!(
        named(&commands, "Cabinet Drawer 1 Left")["corner"][0],
        "Cabinet_thickness + Cabinet_runner_play - Cabinet_width/2"
    );
    let limit = commands.iter().find(|c| c.0 == "joint.limits").unwrap();
    assert_eq!(
        limit.1["max"],
        ((560.0 - 12.0 - 6.0 + 2.0) * 2.0 / 3.0_f64).round()
    );
    // shallower than the shortest slide: built
    let p = json!({"drawers": 1, "slide_type": "friction", "depth": 200, "false_back": 0});
    assert!(build(&p).is_ok());
    // nothing stops them at the back without a back board, as on dado runners
    let p = json!({"drawers": 2, "slide_type": "friction", "back": "none"});
    let message = build(&p).unwrap().1["message"].to_string();
    assert!(message.contains("fit a stop block"), "{message}");
}

#[test]
fn dado_runner_drawers_with_no_back_board_say_nothing_stops_them() {
    // #261: the grooves run out at the back, so only a back board stops a drawer pushed shut;
    // with Back rails or None the run says so (built all the same)
    let said = |back: &str| {
        let p = json!({"drawers": 2, "slide_type": "wood", "back": back});
        let (_, summary) = build(&p).unwrap();
        summary["message"].as_str().unwrap_or_default().to_string()
    };
    for back in ["rails", "none"] {
        assert!(
            said(back).contains("fit a stop block"),
            "{back}: {}",
            said(back)
        );
    }
    assert_eq!(said("groove"), "");
    let p = json!({"drawers": 2, "back": "none"});
    assert!(build(&p).unwrap().1.get("message").is_none());
}

#[test]
fn a_strip_runner_box_stands_at_the_cabinet_sides_and_reaches_the_strip_above() {
    // #285: the box's sides stand close to the cabinet's sides, the opening less the runner's
    // play on each side, and reach up to just under the strip above (the next drawer's strip
    // is a kicker, so a drawer pulled out does not tip); the top drawer's reach up to just
    // under the top. The front's height stays as it is.
    let (commands, _) = build(&json!({"drawers": 2, "slide_type": "strips"})).unwrap();
    // the sides at the opening, the play off each side
    let left = named(&commands, "Cabinet Drawer 1 Left");
    assert_eq!(
        left["corner"][0],
        "Cabinet_thickness + Cabinet_runner_play - Cabinet_width/2"
    );
    assert_eq!(
        named(&commands, "Cabinet Drawer 1 Right")["corner"][0],
        "Cabinet_thickness + Cabinet_runner_play \
         + ((Cabinet_width - 2*Cabinet_thickness) - 2*Cabinet_runner_play) \
         - Cabinet_drawer_thickness - Cabinet_width/2"
    );
    // the first drawer's sides up to just under the second drawer's strip, which is level with
    // the top of the first front (#444): the front's height less the box's lift over the
    // cabinet's bottom and the strip, the play under the strip above and the bottom's board
    assert_eq!(
        left["height"],
        "(((Cabinet_height - 0 mm - 2*0 mm - 3*Cabinet_reveal) / 2) \
         - (Cabinet_thickness + 8 mm) - max(0 mm, Cabinet_strip_height - 8 mm) \
         - Cabinet_runner_play - Cabinet_drawer_bottom)"
    );
    // the second box has no board under it: its bottom goes up by the strip less the reveal
    let second = named(&commands, "Cabinet Drawer 2 Bottom")["corner"][2].to_string();
    let lift = "(8 mm - Cabinet_reveal) + max(0 mm, Cabinet_strip_height - 8 mm)";
    assert!(second.contains(lift), "{second}");
    // the top drawer's sides up to just under the top, or the rail above the drawers
    let top = named(&commands, "Cabinet Drawer 2 Left");
    assert!(
        top["height"]
            .as_str()
            .unwrap()
            .starts_with("((Cabinet_height - Cabinet_thickness) - Cabinet_runner_play) - ("),
        "{:?}",
        top["height"]
    );
    // the front's height stays as it is: the same as on dado runners
    let (other, _) = build(&json!({"drawers": 2, "slide_type": "wood"})).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Drawer 1 Front")["height"],
        named(&other, "Cabinet Drawer 1 Front")["height"]
    );
    // the side and back height settings still cap the boards
    let (capped, _) = build(&json!({"drawers": 2, "slide_type": "strips",
                                    "drawer_side_height": 100, "drawer_back_height": 80}))
    .unwrap();
    assert!(named(&capped, "Cabinet Drawer 1 Left")["height"]
        .as_str()
        .unwrap()
        .ends_with(", Cabinet_drawer_side_height)"));
    assert!(named(&capped, "Cabinet Drawer 1 Box back")["height"]
        .as_str()
        .unwrap()
        .ends_with(", Cabinet_drawer_back_height)"));
    // strips too tall for the boxes are refused: for the fronts below the top drawer, and for
    // the top drawer's box under the top
    let error = build(&json!({"drawers": 2, "slide_type": "strips", "height": 210,
                               "strip_height": 60, "runner_play": 11}))
    .unwrap_err();
    // the message says how much room is missing and what to change: the strip height, or the
    // cabinet's height (the drawers alone, their fronts sharing what is left of the top one's)
    assert!(
        error.contains("less room under the next drawer's strip"),
        "{error}"
    );
    assert!(error.contains("43 mm short of the 50 mm"), "{error}");
    assert!(
        error.contains("lower the strip height or make the cabinet taller"),
        "{error}"
    );
    // the same cabinet on dado runners keeps its geometry and builds
    assert!(build(&json!({"drawers": 2, "slide_type": "wood", "height": 210})).is_ok());
}

#[test]
fn the_lower_drawers_need_room_under_the_next_drawers_strip() {
    // The room under the next drawer's strip grows with the drawer front height when the
    // drawers are with the doors (every front alike), and with the cabinet's height when they
    // are alone (their fronts share what is left of the top one's): the message names the one.
    let error = build(&json!({"drawers": 2, "doors": 1, "drawers_at": "bottom",
                              "slide_type": "strips", "strip_height": 60,
                              "drawer_height": 102}))
    .unwrap_err();
    assert!(
        error.contains("less room under the next drawer's strip"),
        "{error}"
    );
    assert!(error.contains("33 mm short of the 50 mm"), "{error}");
    assert!(
        error.contains("lower the strip height or raise the drawer front height"),
        "{error}"
    );
    // the drawers alone: the cabinet's height is what grows their fronts
    let error = build(&json!({"drawers": 2, "slide_type": "strips", "height": 210,
                               "strip_height": 60, "runner_play": 11}))
    .unwrap_err();
    assert!(
        error.contains("lower the strip height or make the cabinet taller"),
        "{error}"
    );
}

#[test]
fn the_room_under_the_top_is_measured_from_the_drawers() {
    // #285: the room under the top is measured from the drawers' lower edge, which is at the
    // top of the cabinet when the drawers are over the doors: 14 mm of room for the top
    // drawer's box is refused.
    let p = json!({"drawers": 1, "doors": 1, "drawers_at": "top", "slide_type": "strips",
                   "strip_height": 60, "drawer_height": 115});
    let error = build(&p).unwrap_err();
    assert!(error.contains("less room under the top"), "{error}");
    // the message says how much room is missing and what to change: the strip height or the
    // drawer front height, the room grows with the latter here
    assert!(error.contains("36 mm short of the 50 mm"), "{error}");
    assert!(
        error.contains("lower the strip height or raise the drawer front height"),
        "{error}"
    );
    // the same cabinet with the drawers at the bottom is refused too: the room is under the
    // rail there
    let p = json!({"drawers": 1, "doors": 1, "drawers_at": "bottom", "slide_type": "strips",
                   "strip_height": 60, "drawer_height": 115});
    let error = build(&p).unwrap_err();
    assert!(error.contains("less room under the rail"), "{error}");
    assert!(error.contains("28 mm short of the 50 mm"), "{error}");
    assert!(
        error.contains("lower the strip height or raise the drawer front height"),
        "{error}"
    );
    // and one with room for the box builds
    let p = json!({"drawers": 2, "doors": 1, "drawers_at": "top", "slide_type": "strips",
                   "strip_height": 20, "drawer_height": 115});
    assert!(build(&p).is_ok());
}

#[test]
fn the_drawers_that_share_their_fronts_need_a_taller_cabinet() {
    // The room under the top grows with the cabinet's height when the drawers share their
    // fronts (Auto), so the message names that and not the drawer front height.
    let error = build(&json!({"drawers": 1, "slide_type": "strips", "height": 150,
                              "strip_height": 60}))
    .unwrap_err();
    assert!(error.contains("less room under the top"), "{error}");
    assert!(
        error.contains("lower the strip height or make the cabinet taller"),
        "{error}"
    );
}

#[test]
fn the_top_drawers_box_reaches_the_top_and_not_the_others_height() {
    // #285: the top drawer has no strip above it, so its sides reach up to just under the top
    // (or under the rail), not as high as the drawers below it: with three drawers the top
    // box is taller than the ones below it, and it stays under the top panel.
    let (commands, _) = build(&json!({"drawers": 3, "slide_type": "strips"})).unwrap();
    let top = named(&commands, "Cabinet Drawer 3 Left");
    assert!(
        top["height"]
            .as_str()
            .unwrap()
            .starts_with("((Cabinet_height - Cabinet_thickness) - Cabinet_runner_play) - ("),
        "{:?}",
        top["height"]
    );
}

#[test]
fn the_side_of_a_finger_jointed_integrated_front_stays_behind_the_front_above() {
    // #343: with an integrated front and finger joints the side runs forward through the
    // front's depth: the front's top edge cuts off what of it stands above, so the side's
    // forward section (the fingers) is as tall as its own front.
    let (commands, _) = build(&json!({"drawers": 2, "slide_type": "strips",
                                      "drawer_front": "integrated",
                                      "drawer_joints": "finger"}))
    .unwrap();
    let front = named(&commands, "Cabinet Drawer 1 Box front");
    let side = named(&commands, "Cabinet Drawer 1 Left");
    let notch = named(&commands, "Cabinet Drawer 1 Left notch");
    assert_eq!(notch["operation"], "cut");
    assert_eq!(notch["targets"], json!(["Cabinet Drawer 1 Left"]));
    // the notch at the front's top edge, over the front's depth, as tall as the side is above it
    let top = format!(
        "{} + {}",
        front["corner"][2].as_str().unwrap(),
        front["height"].as_str().unwrap()
    );
    assert_eq!(notch["corner"][2], top);
    assert_eq!(notch["length"], "Cabinet_drawer_thickness");
    assert_eq!(notch["width"], "Cabinet_thickness");
    assert_eq!(
        notch["height"],
        format!(
            "max(0.001 mm, ({} + {}) - {top})",
            side["corner"][2].as_str().unwrap(),
            side["height"].as_str().unwrap()
        )
    );
    // the right side too, and the sides of a cabinet without finger joints whole
    assert!(commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet Drawer 1 Right notch"));
    let (plain, _) = build(&json!({"drawers": 2, "slide_type": "strips",
                                   "drawer_front": "integrated"}))
    .unwrap();
    assert!(!plain
        .iter()
        .any(|c| c.1["name"] == "Cabinet Drawer 1 Left notch"));
}

#[test]
fn the_room_under_the_top_is_less_with_a_grip_edge_at_the_bottom() {
    // #343: a grip edge at the bottom of the drawer fronts raises them, and their boxes with
    // them, so the room under the top is that much less: the check must use the base the
    // boxes are made at, or a cabinet passes it and its top box side is under 50 mm.
    let p = json!({"drawers": 2, "slide_type": "strips", "height": 300, "strip_height": 60,
                   "handles": "grip", "handle_position": "bottom"});
    let error = build(&p).unwrap_err();
    assert!(error.contains("less room under the top"), "{error}");
    assert!(error.contains("4 mm short of the 50 mm"), "{error}");
    // the same cabinet with the grip edge at the top keeps the room the check sees
    let mut top = p.clone();
    top["handle_position"] = json!("top");
    assert!(build(&top).is_ok());
}

#[test]
fn strip_runners_sized_from_the_drawers_inside_leave_room_for_the_play() {
    // #267, #285: the box stands the play (1 mm) off each side, so 672 mm inside takes 12 mm
    // box sides, 1 mm and an 18 mm panel each side: 734 mm. The strips are under the bottom,
    // so their thickness does not count.
    let mut p = json!({"drawers": 2, "slide_type": "strips", "sizing": "drawer",
                       "drawer_width": 672, "drawer_depth": 500});
    from_drawers(&mut p).unwrap();
    assert_eq!(p["width"], json!(672.0 + 2.0 * (12.0 + 1.0 + 18.0)));
    // a thicker strip from Woodwork settings does not widen it
    p["strip_thickness"] = json!(20);
    from_drawers(&mut p).unwrap();
    assert_eq!(p["width"], json!(672.0 + 2.0 * (12.0 + 1.0 + 18.0)));
}

#[test]
fn a_false_back_taken_away_sets_its_parameter_to_0() {
    // a cabinet built again with False back 0 keeps `false_back` and sets it to 0
    let p = json!({"drawers": 2, "slide_type": "wood", "false_back": 0,
                   "_existing": {"false_back": 120.0}});
    let (commands, _) = build(&p).unwrap();
    let change = commands
        .iter()
        .find(|c| c.0 == "parameters.change" && c.1["name"] == "Cabinet_false_back");
    assert_eq!(change.unwrap().1["expression"], "0 mm");
    assert!(!has(&commands, "Cabinet Drawer 1 False back"));
}

#[test]
fn a_big_false_back_distance_still_sizes_from_the_inside() {
    // the trial depth must not refuse it: 960 mm behind a 672 mm space
    let mut p = json!({"drawers": 2, "slide_type": "wood", "sizing": "drawer",
                       "drawer_width": 672, "drawer_depth": 672, "false_back": 960});
    from_drawers(&mut p).unwrap();
    assert!(build(&p).is_ok());
}

#[test]
fn runner_drawers_sized_from_the_inside_in_front_of_the_false_back() {
    // #290: the asked inside depth ends at the false back's front face, so the box is deeper
    // by the false back's board and its distance from the box's back; none: as before
    let depth = |fb: Option<f64>| {
        let mut p = json!({"drawers": 2, "slide_type": "wood", "sizing": "drawer",
                           "drawer_width": 672, "drawer_depth": 672});
        if let Some(fb) = fb {
            p["false_back"] = json!(fb);
        }
        from_drawers(&mut p).unwrap();
        p["depth"].as_f64().unwrap()
    };
    assert_eq!(depth(None), depth(Some(0.0)) + 120.0);
    assert_eq!(depth(Some(50.0)), depth(Some(0.0)) + 50.0);
}

#[test]
fn a_cabinet_sized_from_its_drawers_inside() {
    // 16 x 16 Gridfinity bins: 672 mm inside; 12 mm box sides, 12.7 mm slides, 18 mm panels,
    // 10 mm behind the box and a 6 mm back 12 mm in from the rear
    let mut p = json!({"drawers": 3, "sizing": "drawer", "drawer_width": 672, "drawer_depth": 672});
    from_drawers(&mut p).unwrap();
    assert_eq!(
        (&p["width"], &p["depth"], &p["sizing"]),
        (&json!(757.4), &json!(724.0), &json!("drawer"))
    );
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert!((input.shelf_d - 10.0 - 2.0 * 12.0 - 672.0).abs() < 1e-9);
    // an integrated front (#163) is no box board: one 12 mm board less in the depth
    p["drawer_front"] = json!("integrated");
    from_drawers(&mut p).unwrap();
    assert_eq!(p["depth"], json!(712.0));
    // wooden runners leave 1 mm a side instead of a slide
    let mut p = crate::units::inches(
        json!({"drawers": 1, "slide_type": "wood", "thickness": 0.75,
                       "sizing": "drawer", "drawer_width": 20, "drawer_depth": 18}),
    );
    from_drawers(&mut p).unwrap();
    let w = 20.0 * 25.4 + 2.0 * (12.0 + 1.0 + 19.05);
    assert!(
        (p["width"].as_f64().unwrap() - w).abs() < 1e-5,
        "{}",
        p["width"]
    );
    // on runners the box reaches the back (#257): no 10 mm behind it, and it starts a 2 mm
    // reveal before an overlay carcass, so the shelves are that much shallower than the box
    for kind in ["wood", "strips"] {
        let mut p = json!({"drawers": 3, "slide_type": kind, "sizing": "drawer",
                           "drawer_width": 672, "drawer_depth": 672, "false_back": 0});
        from_drawers(&mut p).unwrap();
        let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
        assert!(
            (input.shelf_d - (672.0 + 2.0 * 12.0 - 2.0)).abs() < 1e-9,
            "{kind}: {}",
            input.shelf_d
        );
    }
    // undermount: 42 mm and the panels; the shortest slide that holds the box, 3 mm behind it
    let mut p = json!({"drawers": 2, "slide_type": "under_full", "sizing": "drawer",
                       "drawer_width": 500, "drawer_depth": 400});
    from_drawers(&mut p).unwrap();
    assert_eq!(p["width"], json!(578.0));
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!((input.slide.1.as_str(), input.shelf_d), ("450 mm", 453.0));
    // outside sizing is left alone; no drawers are refused; with Match selected (Sizing is
    // hidden then) it is outside sizing
    let mut p = json!({"drawers": 1, "width": 600});
    from_drawers(&mut p).unwrap();
    assert_eq!(p["width"], 600);
    assert!(from_drawers(&mut json!({"sizing": "drawer"})).is_err());
    let mut p = json!({"drawers": 1, "sizing": "drawer", "_match": {"values": {}}, "width": 600});
    from_drawers(&mut p).unwrap();
    assert_eq!(
        (&p["width"], &p["sizing"]),
        (&json!(600), &json!("outside"))
    );
}

#[test]
fn undermount_slides_make_the_box_to_fit_them() {
    let p = json!({"drawers": 2, "slide_type": "under_full", "drawer_thickness": 16});
    let (commands, _) = build(&p).unwrap();
    // 42 mm narrower inside than the opening; as long as the slide (542 mm inside: 500)
    let front = named(&commands, "Cabinet Drawer 1 Box front");
    assert_eq!(front["length"], "((Cabinet_width - 2*Cabinet_thickness) - 42 mm + 2*Cabinet_drawer_thickness) - 2*Cabinet_drawer_thickness");
    assert_eq!(named(&commands, "Cabinet Drawer 1 Left")["width"], "500 mm");
    // the bottom 13 mm up, the back notched at both lower corners, a hook hole by each
    let bottom = named(&commands, "Cabinet Drawer 1 Bottom");
    assert!(
        bottom["corner"][2].as_str().unwrap().ends_with(" + 13 mm"),
        "{bottom}"
    );
    for k in [1, 2] {
        let notch = named(&commands, &format!("Cabinet Drawer 1 Box back notch {k}"));
        assert_eq!(notch["operation"], "cut");
        assert_eq!(notch["length"], "35 mm");
    }
    let hook = named(
        &commands,
        "Cabinet Drawer 1 Box back Left slide 1 (500 mm, undermount full extension)",
    );
    assert_eq!(
        (&hook["diameter"], &hook["height"]),
        (&json!("6 mm"), &json!("10 mm"))
    );
    // a runner model under each side, no side-mount holes or members; full travel
    let runners: Vec<_> = (commands.iter())
        .filter(|c| c.0 == "occurrence.copy" && c.1["component"] == "HW slide under 500 mm")
        .collect();
    assert_eq!(runners.len(), 4);
    assert!(!commands.iter().any(|c| c.1["component"]
        .as_str()
        .is_some_and(|m| m.starts_with("HW slide drawer"))));
    assert!(!commands
        .iter()
        .any(|c| c.1.to_string().contains("HW_slide_t")));
    let limit = commands.iter().find(|c| c.0 == "joint.limits").unwrap();
    assert_eq!(limit.1["max"], 500.0);
    // box sides over 16 mm are refused
    let thick = json!({"drawers": 1, "slide_type": "under_full", "drawer_thickness": 18});
    assert!(build(&thick).unwrap_err().contains("16 mm"));
}

#[test]
fn undermount_slides_screw_a_profile_to_the_carcass_sides() {
    // #400: two lengths, the holes where a side-mount slide's are, 14.5 mm over the box's
    // lower edge (the flange's middle)
    for depth in [560, 400] {
        let p = |kind: &str| json!({"drawers": 1, "depth": depth, "slide_type": kind});
        let (under, _) = build(&p("under_full")).unwrap();
        let (side, _) = build(&p("full")).unwrap();
        for side_name in ["Side L", "Side R"] {
            let holes = |commands: &[(&str, serde_json::Value)]| -> Vec<serde_json::Value> {
                (commands.iter())
                    .filter(|c| {
                        c.1["name"]
                            .as_str()
                            .is_some_and(|n| n.contains("Drawer 1 slide"))
                    })
                    .filter(|c| c.1["name"].as_str().is_some_and(|n| n.contains(side_name)))
                    .map(|c| c.1.clone())
                    .collect()
            };
            let (u, s) = (holes(&under), holes(&side));
            assert_eq!((u.len(), s.len()), (2, 2), "{u:?}");
            for (u, s) in u.iter().zip(&s) {
                assert_eq!(u["base"][0], s["base"][0]);
                assert_eq!(u["base"][1], s["base"][1]);
                assert!(
                    u["base"][2].as_str().unwrap().ends_with(" + 14.5 mm"),
                    "{u}"
                );
                assert_eq!(u["diameter"], "HW_screw_d");
            }
        }
        let length = if depth == 560 { 500 } else { 350 };
        let model = format!("HW slide under profile {length} mm");
        let profiles = (under.iter())
            .filter(|c| c.0 == "occurrence.copy" && c.1["component"] == model.as_str())
            .count();
        assert_eq!(profiles, 2);
    }
}

#[test]
fn many_undermount_drawers_keep_their_holes_without_the_models() {
    // #400: the carcass holes take commands, so a full cabinet loses its hardware models, not
    // the holes, and the run says so
    let p = json!({"drawers": 8, "height": 1400, "slide_type": "under_full"});
    let (commands, summary) = build(&p).unwrap();
    assert_eq!(
        summary["hardware_models"],
        "left out: too many parts for one run"
    );
    let holes = (commands.iter())
        .filter(|c| c.1["diameter"] == "HW_screw_d")
        .count();
    assert_eq!(holes, 8 * 4);
}

#[test]
fn drawer_boxes_take_finger_joints() {
    let p = json!({"drawers": 2, "drawer_joints": "finger"});
    let (commands, _) = build(&p).unwrap();
    // the front and back run through the sides, as wide as the box
    let front = named(&commands, "Cabinet Drawer 1 Box front");
    assert_eq!(
        front["length"],
        "((Cabinet_width - 2*Cabinet_thickness) - 2*HW_slide_t)"
    );
    // four corners, a cut in each board at each, and two patterns up the box
    let cuts = (commands.iter()).filter(|c| {
        (c.1["name"].as_str())
            .is_some_and(|n| n.starts_with("Cabinet Drawer 1 ") && n.contains(" finger "))
    });
    assert_eq!(cuts.count(), 8);
    let side = named(&commands, "Cabinet Drawer 1 Left finger Box front");
    assert_eq!(side["operation"], "cut");
    assert_eq!(side["targets"], json!(["Cabinet Drawer 1 Left"]));
    let pattern = named(&commands, "Cabinet Drawer 1 fingers 2");
    assert_eq!(pattern["features"].as_array().unwrap().len(), 4);
    assert_eq!(pattern["dir1"], json!([0, 0, 1]));
    // without: as before
    let (commands, _) = build(&json!({"drawers": 2})).unwrap();
    assert!(!commands
        .iter()
        .any(|c| c.1.to_string().contains(" finger ")));
    assert!(build(&json!({"drawers": 1, "drawer_joints": "dovetail"})).is_err());
}

#[test]
fn grip_edges_and_finger_grooves() {
    let named = |commands: &Commands, name: &str| {
        let found = commands.iter().find(|c| c.1["name"] == name);
        found.unwrap_or_else(|| panic!("no {name}")).1.clone()
    };
    // a groove: a 20 mm half round along a drawer front's top, on its front face, 25 mm down,
    // a millimetre past both ends; no handle holes
    let (commands, _) = build(&json!({"drawers": 2, "handles": "groove"})).unwrap();
    assert!(!commands
        .iter()
        .any(|c| c.1["name"].as_str().unwrap_or("").contains("handle")));
    let groove = named(&commands, "Cabinet Drawer 2 Front groove");
    assert_eq!(groove["axis"], json!([1, 0, 0]));
    assert_eq!(groove["diameter"], "20 mm");
    assert_eq!(groove["targets"], json!(["Cabinet Drawer 2 Front"]));
    let base = groove["base"].as_array().unwrap();
    assert!(base[0]
        .as_str()
        .unwrap()
        .starts_with("0 mm + Cabinet_reveal - 1 mm"));
    assert!(base[2].as_str().unwrap().ends_with(" - 25 mm"));
    assert!(groove["height"].as_str().unwrap().ends_with(" + 2 mm"));
    // a grip edge: a square on the back of the top edge, turned 45 degrees about it and cut
    // away, on a floor unit's door (auto: the top) and a wall unit's (the bottom)
    let edge = |p: Value| {
        let (commands, _) = build(&p).unwrap();
        let cutter = named(&commands, "Cabinet Door grip cutter");
        let turn = named(&commands, "Cabinet Door grip turn");
        assert_eq!(turn["origin"], cutter["center"]);
        assert_eq!(
            (turn["axis"].clone(), turn["angle"].clone()),
            (json!([1, 0, 0]), json!("45 deg"))
        );
        let cut = named(&commands, "Cabinet Door grip");
        assert_eq!(cut["target"], "Cabinet Door");
        assert_eq!(cut["tools"], json!(["Cabinet Door grip"]));
        assert_eq!(cutter["width"], "sqrt(2)*(Cabinet_thickness - 6 mm)");
        assert_eq!(
            cutter["center"][1],
            "-Cabinet_reveal - Cabinet_thickness + Cabinet_thickness - Cabinet_depth/2"
        );
        cutter["center"][2].as_str().unwrap().to_string()
    };
    // the door stops the grip gap short of its grip edge (#230): the bevel is on that edge
    let top = edge(json!({"doors": 1, "handles": "grip", "door_handles": "grip"}));
    let wall = edge(json!({"doors": 1, "handles": "grip", "door_handles": "grip", "depth": 320}));
    assert_eq!(wall, "0 mm + 0 mm + Cabinet_reveal + Cabinet_grip_gap");
    assert!(
        top.starts_with("0 mm + 0 mm + Cabinet_reveal + (Cabinet_height - "),
        "{top}"
    );
    assert!(top.ends_with(" - Cabinet_grip_gap)"), "{top}");
    // a grip edge in the middle: refused
    let why = build(
        &json!({"doors": 1, "handles": "grip", "door_handles": "grip", "handle_position": "middle"}),
    );
    assert!(why.unwrap_err().contains("not the middle"));
    assert_eq!(
        edge(
            json!({"doors": 1, "handles": "grip", "door_handles": "grip", "handle_position": "bottom", "depth": 320})
        ),
        wall
    );
    // a tall wall unit's door on auto: still the bottom edge (a knob would go in the middle)
    let tall = json!({"doors": 1, "handles": "grip", "door_handles": "grip", "depth": 320, "height": 1500});
    assert_eq!(edge(tall), wall);
    // the front must keep wood behind a grip: over 6 mm for a bevel, 10 mm for a groove
    let thin = |handles: &str, t: f64| {
        let p = json!({"drawers": 2, "handles": handles, "thickness": t, "back_thickness": 3});
        build(&p).is_ok()
    };
    assert!(
        !thin("grip", 6.0) && thin("grip", 8.0) && !thin("groove", 10.0) && thin("groove", 12.0)
    );
    assert!(thin("knob", 6.0));
    assert!(build(&json!({"doors": 1, "handles": "rail", "door_handles": "rail"})).is_err());
}

#[test]
fn an_integrated_drawer_front_is_the_box_front() {
    // #163: no front of its own; the box's front takes the separate front's height, depth and
    // handle holes, overlay or inset; #223: but only the box's width, its edges flush with the
    // box sides, so their fingers stay open
    for fronts in ["overlay", "inset"] {
        let base = json!({"drawers": 2, "handles": "pull", "fronts": fronts});
        let (separate, _) = build(&base).unwrap();
        let mut p = base.clone();
        p["drawer_front"] = json!("integrated");
        let (commands, _) = build(&p).unwrap();
        assert!(!commands
            .iter()
            .any(|c| c.1["name"] == "Cabinet Drawer 1 Front"));
        let (front, own) = (
            named(&separate, "Cabinet Drawer 1 Front"),
            named(&commands, "Cabinet Drawer 1 Box front"),
        );
        for key in ["width", "height"] {
            assert_eq!(own[key], front[key], "{fronts} {key}");
        }
        assert_eq!(own["corner"][1], front["corner"][1], "{fronts}");
        assert_eq!(own["corner"][2], front["corner"][2], "{fronts}");
        let left = named(&commands, "Cabinet Drawer 1 Left");
        assert_eq!(own["corner"][0], left["corner"][0], "{fronts}");
        let box_w = "((Cabinet_width - 2*Cabinet_thickness) - 2*HW_slide_t)";
        assert_eq!(own["length"], box_w, "{fronts}");
        assert_eq!(
            crate::kit::cut_into(&commands, "Cabinet Drawer 1 Box front handle 2"),
            json!(["Cabinet Drawer 1 Box front"])
        );
        // the sides stay at box size, behind the front
        let side = |c: &[(&str, Value)]| named(c, "Cabinet Drawer 1 Left").clone();
        assert_eq!(side(&commands), side(&separate));
        // the bottom starts at the front's back face, as the sides do, and runs 6 mm into its
        // groove in the front (#247): no slot under the front
        let bottom = named(&commands, "Cabinet Drawer 1 Bottom");
        let (at, side_at) = (
            bottom["corner"][1].as_str().unwrap().to_string(),
            side(&commands)["corner"][1]
                .as_str()
                .unwrap()
                .replace("-Cabinet_reveal", ""),
        );
        assert!(
            at.contains("- 6 mm") && at.replace(" - 6 mm", "").ends_with(&side_at),
            "{fronts} {at}"
        );
    }
    // finger-jointed: the sides run forward through the front, the front cut where they go
    let p = json!({"drawers": 2, "drawer_front": "integrated", "drawer_joints": "finger"});
    let (commands, _) = build(&p).unwrap();
    let side = named(&commands, "Cabinet Drawer 1 Left");
    assert_eq!(
        side["corner"][1],
        "-Cabinet_reveal - Cabinet_thickness - Cabinet_depth/2"
    );
    let cut = named(&commands, "Cabinet Drawer 1 Box front finger Left");
    assert_eq!(cut["targets"], json!(["Cabinet Drawer 1 Box front"]));
    assert_eq!(cut["width"], "Cabinet_thickness");
    assert!(build(&json!({"drawers": 1, "drawer_front": "applied"})).is_err());
    // a pull's holes must fit the narrower integrated front (#223); a separate one is wider
    let pull = |w: f64, front: &str| {
        build(&json!({"width": w, "drawers": 2, "handles": "pull", "drawer_front": front})).is_ok()
    };
    assert!(!pull(180.0, "integrated") && pull(240.0, "integrated") && pull(180.0, "separate"));
    // the box as the slide type makes it (#285): on strips the box is the opening less the
    // play, so a 212 mm cabinet's box is 174 wide and a narrower one is refused
    let strips = json!({"width": 212, "drawers": 2, "handles": "pull", "drawer_front": "integrated",
                        "slide_type": "strips", "strip_thickness": 30});
    assert!(build(&strips).is_ok());
    let mut narrow = strips.clone();
    narrow["width"] = json!(180);
    assert!(build(&narrow).is_err());
    let mut runners = strips.clone();
    runners["slide_type"] = json!("wood");
    assert!(build(&runners).is_ok());
}

#[test]
fn doors_hinge_on_the_sides_and_only_the_middle_ones_on_a_divider() {
    use super::doors::hinged_left;
    let ways = |count: usize, first: usize| -> Vec<bool> {
        (0..count)
            .map(|i| hinged_left(i, count, first, false))
            .collect()
    };
    // one door as asked, a pair from the middle, more: the end doors on the sides
    assert_eq!((ways(1, 0), ways(1, 1)), (vec![true], vec![false]));
    assert_eq!(ways(2, 0), [true, false]);
    // and the doors between start on the side asked: right, the middle of three on its right
    assert_eq!(ways(3, 0), [true, true, false]);
    assert_eq!(ways(3, 1), [true, false, false]);
    assert_eq!(ways(4, 0), [true, true, false, false]);
    assert_eq!(ways(5, 1), [true, false, true, false, false]);
    // 3 overlay doors over 2 dividers: the middle door's hinges are half overlay (cranked
    // 9.5 mm, its cups named so for the cut list), the end doors' plain ones on the sides,
    // with their plates' holes
    let p = json!({"width": 900, "dividers": 2, "doors": 3});
    let (commands, _) = build(&p).unwrap();
    let cups = |door: &str| -> Vec<String> {
        let all = commands.iter().filter(|c| c.0 == "solid.cylinder");
        let start = format!("Cabinet {door} hinge cup ");
        let names = all.filter_map(|c| c.1["name"].as_str());
        names
            .filter(|n| n.starts_with(&start))
            .map(String::from)
            .collect()
    };
    assert_eq!(
        cups("Door 2"),
        [
            "Cabinet Door 2 hinge cup 1 (half overlay)",
            "Cabinet Door 2 hinge cup 2 (half overlay)"
        ]
    );
    assert_eq!(
        cups("Door 1"),
        ["Cabinet Door 1 hinge cup 1", "Cabinet Door 1 hinge cup 2"]
    );
    assert_eq!(cups("Door 3").len(), 2);
    let models = crate::hardware::wanted(&commands);
    assert!(models.contains(
        &crate::hardware::hinge::Hinge::of(&json!(null)).model(crate::hardware::HALF_OVERLAY)
    ));
    let plates = |side: &str| {
        let all = commands.iter().filter(|c| {
            c.1["name"]
                .as_str()
                .unwrap_or_default()
                .contains(" hinge plate ")
        });
        all.filter(|c| {
            crate::kit::cut_into(&commands, c.1["name"].as_str().unwrap()) == json!([side])
        })
        .count()
    };
    assert_eq!((plates("Cabinet Side L"), plates("Cabinet Side R")), (4, 4));
    // inset doors fill their compartments: they alternate from the first as before, with no
    // half overlay, and the third hangs on a divider, so Side R gets no plate holes
    let inset_ways: Vec<bool> = (0..3).map(|i| hinged_left(i, 3, 0, true)).collect();
    assert_eq!(inset_ways, [true, false, true]);
    let (inset, _) =
        build(&json!({"width": 900, "dividers": 2, "doors": 3, "fronts": "inset"})).unwrap();
    let inset_plates = |side: &str| {
        let all = inset.iter().filter(|c| {
            c.1["name"]
                .as_str()
                .unwrap_or_default()
                .contains(" hinge plate ")
        });
        all.filter(|c| crate::kit::cut_into(&inset, c.1["name"].as_str().unwrap()) == json!([side]))
            .count()
    };
    assert_eq!(inset_plates("Cabinet Side R"), 0);
    assert!(inset.iter().all(|c| !c.1["name"]
        .as_str()
        .unwrap_or("")
        .ends_with("(half overlay)")));
}

#[test]
fn grooved_fronts() {
    let named = |commands: &Commands, name: &str| {
        let found = commands.iter().find(|c| c.1["name"] == name);
        found.unwrap_or_else(|| panic!("no {name}")).1.clone()
    };
    // vertical: one square cut up the door's whole height, 2 x 3 mm deep from a millimetre in
    // front of its face, then a pattern across, the count and pitch over the door's width
    let p = json!({"doors": 1, "front_style": "vertical"});
    let (commands, _) = build(&p).unwrap();
    assert!(commands
        .iter()
        .any(|c| c.0 == "parameters.add" && c.1["name"] == "Cabinet_groove_spacing"));
    let cut = named(&commands, "Cabinet Door front groove");
    assert_eq!(
        (cut["operation"].clone(), cut["targets"].clone()),
        (json!("cut"), json!(["Cabinet Door"]))
    );
    assert_eq!(cut["length"], "2*Cabinet_groove_depth");
    assert_eq!(cut["width"], "Cabinet_groove_depth + 1 mm");
    assert!(cut["height"].as_str().unwrap().ends_with(" + 2 mm"));
    assert_eq!(
        cut["corner"][1],
        "-Cabinet_reveal - Cabinet_thickness - 1 mm - Cabinet_depth/2"
    );
    let row = named(&commands, "Cabinet Door front grooves");
    assert_eq!(row["features"], json!(["Cabinet Door front groove"]));
    assert_eq!(row["dir1"], json!([1, 0, 0]));
    let strips = row["count1"].as_str().unwrap();
    assert!(
        strips.starts_with("max(round((")
            && strips.ends_with(") / Cabinet_groove_spacing), 2) - 1")
    );
    // horizontal on drawers, round: a half-round cylinder along each front, repeated upwards
    let p = json!({"drawers": 2, "front_style": "horizontal", "groove_shape": "round"});
    let (commands, _) = build(&p).unwrap();
    let cut = named(&commands, "Cabinet Drawer 1 Front front groove");
    assert_eq!(
        (cut["axis"].clone(), cut["diameter"].clone()),
        (json!([1, 0, 0]), json!("2*Cabinet_groove_depth"))
    );
    assert_eq!(
        named(&commands, "Cabinet Drawer 2 Front front grooves")["dir1"],
        json!([0, 0, 1])
    );
    // V (#182): a triangle sketched square to the groove at its start, a millimetre in front of
    // the face, 3 mm deep and 2 x 3 wide there, extruded up the door as a cut, then patterned
    let p = json!({"doors": 1, "front_style": "vertical", "groove_shape": "v"});
    let (commands, _) = build(&p).unwrap();
    let sketch = named(&commands, "Cabinet Door front groove V");
    assert_eq!(sketch["plane"]["y_dir"], json!([0, 1, 0]));
    assert_eq!(
        sketch["plane"]["x_dir"],
        json!([1, 0, 0]),
        "its normal up the door"
    );
    let i = commands
        .iter()
        .position(|c| c.1["name"] == "Cabinet Door front groove V")
        .unwrap();
    assert_eq!(
        commands[i + 1].1["points"],
        json!([
            ["-(Cabinet_groove_depth + 1 mm)", "-1 mm"],
            ["0 mm", "Cabinet_groove_depth"],
            ["Cabinet_groove_depth + 1 mm", "-1 mm"]
        ])
    );
    let cut = named(&commands, "Cabinet Door front groove");
    assert_eq!(
        (
            cut["sketch"].clone(),
            cut["operation"].clone(),
            cut["targets"].clone()
        ),
        (
            json!("Cabinet Door front groove V"),
            json!("cut"),
            json!(["Cabinet Door"])
        )
    );
    assert!(cut["distance"].as_str().unwrap().ends_with(" + 2 mm"));
    let row = named(&commands, "Cabinet Door front grooves");
    assert_eq!(row["features"], json!(["Cabinet Door front groove"]));
    // horizontal on a drawer: the sketch's normal along the front's width
    let p = json!({"drawers": 1, "front_style": "horizontal", "groove_shape": "v"});
    let (commands, _) = build(&p).unwrap();
    let sketch = named(&commands, "Cabinet Drawer 1 Front front groove V");
    assert_eq!(sketch["plane"]["x_dir"], json!([0, 0, -1]));
    assert!(build(&json!({"doors": 1, "front_style": "vertical", "groove_shape": "w"})).is_err());
    // flat: none, and no parameters
    let (commands, _) = build(&json!({"doors": 1})).unwrap();
    assert!(!commands.iter().any(|c| c.1.to_string().contains("groove_")));
    // a groove clear of the hinge cups behind it (18 - 13 - 1), and spaced to fit
    let fits = |p: Value| build(&p).is_ok();
    assert!(fits(
        json!({"doors": 1, "front_style": "vertical", "groove_depth": 4})
    ));
    assert!(!fits(
        json!({"doors": 1, "front_style": "vertical", "groove_depth": 4.5})
    ));
    assert!(fits(
        json!({"drawers": 1, "front_style": "vertical", "groove_depth": 8})
    ));
    assert!(!fits(
        json!({"doors": 1, "front_style": "vertical", "groove_spacing": 10})
    ));
    assert!(!fits(json!({"doors": 1, "front_style": "fluted"})));
    // no fronts: nothing to groove, so a depth too deep for a front is not refused
    assert!(fits(json!({"front_style": "vertical", "groove_depth": 10})));
}

#[test]
fn double_dividers_give_each_door_its_own_board() {
    // 3 overlay doors on 2 double dividers (#176): each divider is two boards side by side, so
    // every door covers a whole board: plain hinges, and the middle door's plates go into the
    // board it hangs on
    let p = json!({"width": 900, "dividers": 2, "doors": 3, "double_dividers": true, "shelf_pins": true});
    let (commands, summary) = build(&p).unwrap();
    let cell = "(((Cabinet_width - 2*Cabinet_thickness) - 4*Cabinet_thickness) / 3)";
    // (900 - 6 boards of 18) / 3
    assert_eq!(summary["inner"]["width"], 264.0);
    assert_eq!(
        named(&commands, "Cabinet Divider 1 L")["corner"][0],
        format!("Cabinet_thickness + ({cell} + 2*Cabinet_thickness) * 1 - 2*Cabinet_thickness - Cabinet_width/2")
    );
    assert_eq!(
        named(&commands, "Cabinet Divider 2 R")["corner"][0],
        format!("Cabinet_thickness + ({cell} + 2*Cabinet_thickness) * 2 - Cabinet_thickness - Cabinet_width/2")
    );
    assert!(commands.iter().all(|c| c.1["name"] != "Cabinet Divider 1"));
    let names: Vec<&str> = commands
        .iter()
        .filter_map(|c| c.1["name"].as_str())
        .collect();
    assert!(names.iter().all(|n| !n.ends_with("(half overlay)")));
    let models = crate::hardware::wanted(&commands);
    assert!(!models.contains(
        &crate::hardware::hinge::Hinge::of(&json!(null)).model(crate::hardware::HALF_OVERLAY)
    ));
    let plates = |board: &str| {
        let all = commands.iter().filter(|c| {
            c.1["name"]
                .as_str()
                .unwrap_or_default()
                .contains(" hinge plate ")
        });
        all.filter(|c| {
            crate::kit::cut_into(&commands, c.1["name"].as_str().unwrap()) == json!([board])
        })
        .count()
    };
    // Door 2 hinges on its left (the default): divider 1's right board
    let boards = [
        "Side L",
        "Divider 1 L",
        "Divider 1 R",
        "Divider 2 L",
        "Side R",
    ];
    let counts = boards.map(|b| plates(&format!("Cabinet {b}")));
    assert_eq!(counts, [4, 0, 4, 0, 4]);
    // each board carries shelves on its outer face: blind pin holes
    assert_ne!(
        named(&commands, "Cabinet Divider 1 L pins")["height"],
        "Cabinet_thickness"
    );
    // where the doors do not meet on every divider, or inset, the dividers stay single
    for p in [
        json!({"width": 900, "dividers": 2, "doors": 2, "double_dividers": true}),
        json!({"width": 900, "dividers": 2, "doors": 3, "double_dividers": true, "fronts": "inset"}),
    ] {
        let (commands, _) = build(&p).unwrap();
        named(&commands, "Cabinet Divider 1");
    }
}

#[test]
fn a_bottom_tab_sticks_out_under_the_front() {
    // #181, #247: the drawer's bottom is its lowest part, at the front's lower edge, the front
    // and the box standing on it; it runs on past the front as the tab, `tab_width` wide (a
    // parameter, capped by the box) with rounded corners; no notch, no groove, no handle holes
    let has = |c: &[(&str, Value)], n: &str| c.iter().any(|c| c.1["name"] == n);
    let any = |c: &[(&str, Value)], word: &str| {
        c.iter()
            .any(|c| c.1["name"].as_str().unwrap_or("").contains(word))
    };
    let p = json!({"drawers": 2, "handles": "tab", "tab_width": 150});
    let (commands, _) = build(&p).unwrap();
    assert!(!any(&commands, "handle") && !any(&commands, "notch"));
    assert!(!any(&commands, "Bottom groove") && !has(&commands, "Cabinet Drawer 1 Tab"));
    assert_eq!(
        named(&commands, "Cabinet_tab_width")["expression"],
        "150 mm"
    );
    // the same drawer stack inset without a tab: the front keeps its lower edge and loses the
    // bottom's thickness on top of it, so front and bottom are as high as the plain front
    let (plain, _) = build(&json!({"drawers": 2, "fronts": "inset"})).unwrap();
    let (front, was) = (
        named(&commands, "Cabinet Drawer 1 Front"),
        named(&plain, "Cabinet Drawer 1 Front"),
    );
    let bottom = named(&commands, "Cabinet Drawer 1 Bottom");
    assert_eq!(bottom["corner"][2], was["corner"][2]);
    assert_eq!(
        front["corner"][2],
        format!(
            "{} + Cabinet_drawer_bottom",
            was["corner"][2].as_str().unwrap()
        )
    );
    assert_eq!(
        front["height"],
        format!(
            "({} - Cabinet_drawer_bottom)",
            was["height"].as_str().unwrap()
        )
    );
    // the bottom from the front's face to the box's back, as wide as the front (#284), the
    // box's boards standing on it
    assert_eq!(bottom["corner"][1], front["corner"][1]);
    assert_eq!(
        (&bottom["corner"][0], &bottom["length"]),
        (&front["corner"][0], &front["length"])
    );
    let left = named(&commands, "Cabinet Drawer 1 Left");
    assert_eq!(
        left["corner"][2],
        format!(
            "{} + Cabinet_drawer_bottom",
            bottom["corner"][2].as_str().unwrap()
        )
    );
    for part in ["1", "2", "corner 1", "corner 2"] {
        let piece = named(&commands, &format!("Cabinet Drawer 1 Bottom tab {part}"));
        assert_eq!(piece["operation"], "join");
        assert_eq!(piece["targets"], json!(["Cabinet Drawer 1 Bottom"]));
        assert_eq!(piece["height"], bottom["height"]);
    }
    let piece = named(&commands, "Cabinet Drawer 1 Bottom tab 1");
    assert!(piece["length"]
        .as_str()
        .unwrap()
        .starts_with("min(Cabinet_tab_width, "));
    // 12 mm past the front's face, with a cove cut along it from below (#256): a 12 mm
    // cylinder across the part past the front, its axis under the underside, at most 3 mm
    // (half the bottom) deep
    let tip = named(&commands, "Cabinet Drawer 1 Bottom tab 2")["corner"][1].clone();
    assert!(tip.as_str().unwrap().contains(" - 12 mm"), "{tip}");
    let cove = named(&commands, "Cabinet Drawer 1 Bottom tab cove");
    assert_eq!(
        (cove["operation"].clone(), cove["axis"].clone()),
        (json!("cut"), json!([1, 0, 0]))
    );
    assert_eq!(cove["targets"], json!(["Cabinet Drawer 1 Bottom"]));
    assert_eq!(cove["diameter"], "2*6 mm");
    let z = cove["base"][2].as_str().unwrap();
    assert!(
        z.ends_with(" - 6 mm + min(3 mm, Cabinet_drawer_bottom/2)"),
        "{z}"
    );
    assert!(cove["base"][1].as_str().unwrap().contains(" - 6 mm"));
    // inset whatever Fronts says (overlay here, the default), also integrated and on runners
    for extra in [
        json!({"drawer_front": "integrated"}),
        json!({"slide_type": "wood"}),
    ] {
        let mut p = json!({"drawers": 2, "handles": "tab"});
        p.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let (commands, _) = build(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
        assert!(has(&commands, "Cabinet Drawer 1 Bottom tab 1"), "{p}");
        assert!(
            !any(&commands, "Box back notch") && !any(&commands, "Bottom groove"),
            "{p}"
        );
    }
    // not with undermount runners or strips under the bottom, nor drawers over doors on a rail
    for p in [
        json!({"drawers": 2, "handles": "tab", "slide_type": "under_full", "drawer_thickness": 15}),
        json!({"drawers": 2, "handles": "tab", "slide_type": "strips"}),
        json!({"drawers": 1, "doors": 1, "handles": "tab", "drawers_at": "top"}),
    ] {
        assert!(build(&p).is_err(), "{p}");
    }
    assert!(
        build(&json!({"drawers": 1, "doors": 1, "handles": "tab", "drawers_at": "bottom"})).is_ok()
    );
    // doors take no tab; a thin front takes one; the width has its bounds
    let (commands, _) = build(&json!({"doors": 2, "handles": "tab"})).unwrap();
    assert!(!any(&commands, " tab"));
    let thin = |t: f64| {
        let p = json!({"drawers": 2, "handles": "tab", "thickness": t, "back_thickness": 3});
        build(&p).is_ok()
    };
    assert!(thin(8.0) && thin(10.0) && thin(12.0));
    assert!(build(&json!({"drawers": 2, "handles": "tab", "tab_width": 30})).is_err());
    // two narrow doors beside the drawers' tabs: no door handles (the default) need no room;
    // a knob on each does
    assert!(build(&json!({"width": 300, "doors": 2, "handles": "tab"})).is_ok());
    let p = json!({"width": 300, "doors": 2, "handles": "tab", "door_handles": "knob"});
    assert!(build(&p).is_err());
    // integrated, the bottom is the box front's width, which is the box's (#284)
    let (commands, _) =
        build(&json!({"drawers": 2, "handles": "tab", "drawer_front": "integrated"})).unwrap();
    let (bottom, front) = (
        named(&commands, "Cabinet Drawer 1 Bottom"),
        named(&commands, "Cabinet Drawer 1 Box front"),
    );
    assert_eq!(
        (&bottom["corner"][0], &bottom["length"]),
        (&front["corner"][0], &front["length"])
    );
    // a low front with a thick bottom leaves a box side under the slides' 45 mm members: the
    // bottom stays as wide as the box, clear of them
    let p =
        json!({"height": 315, "plinth": 0, "drawers": 4, "handles": "tab", "drawer_bottom": 19});
    let (commands, _) = build(&p).unwrap();
    let (bottom, left) = (
        named(&commands, "Cabinet Drawer 1 Bottom"),
        named(&commands, "Cabinet Drawer 1 Left"),
    );
    assert_eq!(bottom["corner"][0], left["corner"][0]);
}

#[test]
fn shaker_fronts() {
    let named = |commands: &Commands, name: &str| {
        let found = (commands.iter()).find(|c| c.1["name"] == name && c.0 != "component.create");
        found.unwrap_or_else(|| panic!("no {name}")).1.clone()
    };
    // a door hinged left: its own name is the left stile, with the cups; the right stile, the
    // rails between them and the panel in a groove cut through the four frame boards
    let p = json!({"doors": 1, "handles": "knob", "door_handles": "knob", "front_style": "shaker"});
    let (commands, summary) = build(&p).unwrap();
    let stile = named(&commands, "Cabinet Door");
    assert_eq!(stile["length"], "Cabinet_frame_width");
    let other = named(&commands, "Cabinet Door stile");
    assert!(other["corner"][0]
        .as_str()
        .unwrap()
        .contains(" - Cabinet_frame_width"));
    let rail = named(&commands, "Cabinet Door rail top");
    assert!(rail["length"]
        .as_str()
        .unwrap()
        .ends_with(" - 2*Cabinet_frame_width"));
    let panel = named(&commands, "Cabinet Door panel");
    assert_eq!(panel["width"], "Cabinet_panel_thickness");
    let groove = named(&commands, "Cabinet Door groove");
    assert_eq!(groove["operation"], "cut");
    assert_eq!(groove["corner"], panel["corner"]);
    let frame = json!([
        "Cabinet Door",
        "Cabinet Door stile",
        "Cabinet Door rail bottom",
        "Cabinet Door rail top"
    ]);
    assert_eq!(groove["targets"], frame);
    // every hole into the door cuts all five boards; the cups land in the stile
    let five = json!([
        "Cabinet Door",
        "Cabinet Door stile",
        "Cabinet Door rail bottom",
        "Cabinet Door rail top",
        "Cabinet Door panel"
    ]);
    assert_eq!(
        named(&commands, "Cabinet Door hinge cup 1")["targets"],
        five
    );
    assert_eq!(named(&commands, "Cabinet Door handle 1")["targets"], five);
    let bodies = summary["bodies"].to_string();
    assert!(bodies.contains("Cabinet Door panel") && bodies.contains("Cabinet Door rail bottom"));
    // hinged right: the right stile keeps the door's name
    let p = json!({"doors": 1, "door_hinge": "right", "front_style": "shaker"});
    let (commands, _) = build(&p).unwrap();
    assert!(named(&commands, "Cabinet Door")["corner"][0]
        .as_str()
        .unwrap()
        .contains(" - Cabinet_frame_width"));
    // drawer fronts too low for a frame and its panel (2 x 60 + 60) stay flat; tall ones get it
    let (commands, _) = build(&json!({"drawers": 4, "front_style": "shaker"})).unwrap();
    assert!(!commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet Drawer 1 Front panel"));
    // a narrow front too: 296 wide for a 150 mm frame (2 x 150 + 60)
    let p = json!({"width": 300, "drawers": 1, "front_style": "shaker", "frame_width": 150});
    let (commands, _) = build(&p).unwrap();
    assert!(!commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet Drawer 1 Front panel"));
    let (commands, _) = build(&json!({"drawers": 2, "front_style": "shaker"})).unwrap();
    named(&commands, "Cabinet Drawer 2 Front panel");
    // refused: a narrow door, a thick panel, a grip edge
    let fits = |p: Value| build(&p).is_ok();
    assert!(!fits(
        json!({"width": 300, "doors": 2, "front_style": "shaker"})
    ));
    assert!(!fits(
        json!({"doors": 1, "front_style": "shaker", "panel_thickness": 14})
    ));
    assert!(!fits(
        json!({"doors": 1, "front_style": "shaker", "handles": "grip", "door_handles": "grip"})
    ));
    assert!(!fits(
        json!({"doors": 1, "front_style": "shaker", "frame_width": 50})
    ));
}

#[test]
fn glass_fronts() {
    let named = |commands: &Commands, name: &str| {
        let found = (commands.iter()).find(|c| c.1["name"] == name && c.0 != "component.create");
        found.unwrap_or_else(|| panic!("no {name}")).1.clone()
    };
    // a 4 mm pane in the frame, in the panel's place; holes leave it out; the drawer front
    // over the door gets one too
    let p = json!({"doors": 1, "drawers": 1, "height": 900, "drawer_height": 250,
        "handles": "knob", "door_handles": "knob", "handle_position": "top", "front_style": "glass"});
    let (commands, _) = build(&p).unwrap();
    let pane = named(&commands, "Cabinet Door glass");
    assert_eq!(pane["width"], "4 mm");
    assert!(pane["corner"][1]
        .as_str()
        .unwrap()
        .contains("(Cabinet_thickness - 4 mm)/2"));
    assert_eq!(named(&commands, "Cabinet Door groove")["width"], "4 mm");
    assert!(!commands.iter().any(|c| c.1["name"] == "Cabinet Door panel"));
    let cup = named(&commands, "Cabinet Door hinge cup 1");
    assert!(!cup["targets"].to_string().contains("glass"));
    assert_eq!(cup["targets"].as_array().unwrap().len(), 4);
    named(&commands, "Cabinet Drawer 1 Front glass");
    assert!(!commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet Drawer 1 Front panel"));
    // its knob goes in the middle of the top rail, across the front's middle, not into the
    // pane; Bottom: the bottom rail
    let knob = named(&commands, "Cabinet Drawer 1 Front handle 1");
    let z = knob["base"][2].as_str().unwrap().to_string();
    assert!(z.ends_with(" - Cabinet_frame_width/2"), "{z}");
    assert_eq!(knob["base"][0], "Cabinet_width/2 + 0 mm - Cabinet_width/2");
    assert!(!knob["targets"].to_string().contains("glass"));
    let p = json!({"drawers": 2, "handles": "pull", "handle_position": "bottom",
        "front_style": "glass"});
    let (commands, _) = build(&p).unwrap();
    let pull = named(&commands, "Cabinet Drawer 1 Front handle 1");
    assert!(pull["base"][2]
        .as_str()
        .unwrap()
        .ends_with(" + Cabinet_frame_width/2"));
    // in the middle it would go through the glass: refused; Auto takes the top rail
    let p = json!({"drawers": 2, "handles": "knob", "handle_position": "middle",
        "front_style": "glass"});
    let why = build(&p).unwrap_err();
    assert!(why.contains("through the glass"), "{why}");
    let p = json!({"drawers": 2, "handles": "knob", "handle_position": "auto",
        "front_style": "glass"});
    let (commands, _) = build(&p).unwrap();
    let knob = named(&commands, "Cabinet Drawer 2 Front handle 1");
    assert!(knob["base"][2]
        .as_str()
        .unwrap()
        .ends_with(" - Cabinet_frame_width/2"));
    // no handle holes, or fronts too low for a frame (flat): the middle is fine
    assert!(
        build(&json!({"drawers": 2, "handle_position": "middle", "front_style": "glass"})).is_ok()
    );
    let p = json!({"drawers": 4, "handles": "knob", "front_style": "glass"});
    assert!(build(&p).is_ok());
    // a front too low for a frame stays flat, with no pane
    let (commands, _) = build(&json!({"drawers": 4, "front_style": "glass"})).unwrap();
    assert!(!commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet Drawer 1 Front glass"));
    // a bottom tab's glass drawer front stands on the bottom (#247): no notch in it
    let p = json!({"drawers": 2, "handles": "tab", "front_style": "glass"});
    let (commands, _) = build(&p).unwrap();
    assert!(!commands
        .iter()
        .any(|c| c.1["name"].as_str().unwrap_or("").contains("notch")));
    assert!(build(
        &json!({"doors": 1, "front_style": "glass", "handles": "groove", "door_handles": "groove"})
    )
    .is_err());
}

#[test]
fn drawer_sides_and_back_can_be_lower() {
    // #221: the sides 100 mm and the back 80, capped by the box and the sides; the front full
    let p = json!({"drawers": 2, "drawer_side_height": 100, "drawer_back_height": 80});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_drawer_side_height")["expression"],
        "100 mm"
    );
    let height = |part: &str| {
        named(&commands, &format!("Cabinet Drawer 1 {part}"))["height"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let (side, back, front) = (height("Left"), height("Box back"), height("Box front"));
    assert!(side.starts_with("min(") && side.ends_with(", Cabinet_drawer_side_height)"));
    assert_eq!(height("Right"), side);
    // the back is capped by the box, not the sides (#242)
    assert!(back.ends_with(", Cabinet_drawer_back_height)") && !back.contains("side_height"));
    assert!(!front.contains("_height)"), "{front}");
    // the slides' holes in the middle of the lower side
    let hole = named(
        &commands,
        "Cabinet Drawer 1 Left slide 1 (500 mm, full extension)",
    );
    assert!(hole["base"][2]
        .as_str()
        .unwrap()
        .contains(&format!("{side}/2")));
    // 0: full height, no parameters
    let (plain, _) = build(&json!({"drawers": 2})).unwrap();
    assert!(!has(&plain, "Cabinet_drawer_side_height"));
    assert!(!has(&plain, "Cabinet_drawer_back_height"));
    // under 50 mm is refused; taller than the box or the sides is capped, not refused, so Edit
    // of a cabinet whose parameter was raised still builds
    assert!(build(&json!({"drawers": 2, "drawer_side_height": 40})).is_err());
    assert!(build(&json!({"drawers": 2, "drawer_back_height": 40})).is_err());
    for p in [
        json!({"drawers": 2, "drawer_side_height": 900}),
        json!({"drawers": 2, "drawer_side_height": 100, "drawer_back_height": 120}),
    ] {
        let (commands, _) = build(&p).unwrap_or_else(|e| panic!("{p}: {e}"));
        let left = named(&commands, "Cabinet Drawer 1 Left")["height"].to_string();
        assert!(left.contains("min("), "{left}");
    }
    // a back taller than the sides (#242), butted and finger-jointed: as tall as asked, and a
    // finger-jointed back's corner fingers only over the sides' height, whole above them
    for joints in ["none", "finger"] {
        let p = json!({"drawers": 2, "drawer_side_height": 100, "drawer_back_height": 200,
                       "drawer_joints": joints});
        let (commands, _) = build(&p).unwrap();
        let height = |part: &str| {
            named(&commands, &format!("Cabinet Drawer 1 {part}"))["height"]
                .as_str()
                .unwrap()
                .to_string()
        };
        let (side, back) = (height("Left"), height("Box back"));
        assert!(!back.contains("side_height"), "{back}");
        if joints == "finger" {
            let cut = height("Box back finger Left");
            let run = format!("min({side}, Cabinet_drawer_back_height)");
            assert!(cut.contains(&run) && !cut.contains(&back), "{cut}");
        }
    }
    // finger-jointed too (#233): the back is lower, its corner fingers laid out over its own
    // height in a pair of rows of their own, the front corners' over the sides'
    let p = json!({"drawers": 3, "drawer_height": 140, "drawer_back_height": 98, "drawer_joints": "finger"});
    let (fingered, _) = build(&p).unwrap();
    assert!(has(&fingered, "Cabinet_drawer_back_height"));
    for i in 1..=3 {
        let part = |board: &str| {
            named(&fingered, &format!("Cabinet Drawer {i} {board}"))["height"].clone()
        };
        let back = part("Box back").as_str().unwrap().to_string();
        assert_eq!(
            back,
            format!(
                "min({}, Cabinet_drawer_back_height)",
                part("Left").as_str().unwrap()
            )
        );
        let cut = named(
            &fingered,
            &format!("Cabinet Drawer {i} Box back finger Left"),
        );
        assert!(
            cut["height"].as_str().unwrap().contains(&back),
            "{}",
            cut["height"]
        );
        let front = named(
            &fingered,
            &format!("Cabinet Drawer {i} Box front finger Left"),
        );
        assert!(!front["height"]
            .as_str()
            .unwrap()
            .contains("drawer_back_height"));
        assert!(has(&fingered, &format!("Cabinet Drawer {i} fingers 4")));
    }
    // finger joints over the lower sides, the back as high
    let p = json!({"drawers": 2, "drawer_side_height": 100, "drawer_joints": "finger"});
    let (fingered, _) = build(&p).unwrap();
    let rows = fingered
        .iter()
        .filter(|c| c.0 == "solid.pattern.rectangular");
    assert!(rows
        .filter(|c| c.1["name"].as_str().unwrap().contains(" fingers "))
        .all(|c| c.1["count1"]
            .as_str()
            .unwrap()
            .contains("Cabinet_drawer_side_height")));
}

#[test]
fn grip_edges_follow_handle_position_and_leave_a_gap() {
    let named = |commands: &Commands, name: &str| {
        let found = (commands.iter()).find(|c| c.1["name"] == name && c.0 != "component.create");
        found.unwrap_or_else(|| panic!("no {name}")).1.clone()
    };
    // a drawer front with a grip edge: the grip gap short of its top, its box with it, and the
    // bevel on the new top edge; the gap is a parameter
    let p = json!({"drawers": 2, "handles": "grip"});
    let (commands, _) = build(&p).unwrap();
    assert!(commands
        .iter()
        .any(|c| c.0 == "parameters.add" && c.1["name"] == "Cabinet_grip_gap"));
    let front = named(&commands, "Cabinet Drawer 1 Front");
    assert!(front["height"]
        .as_str()
        .unwrap()
        .ends_with(" - Cabinet_grip_gap)"));
    let side = named(&commands, "Cabinet Drawer 1 Left");
    assert!(side["height"]
        .as_str()
        .unwrap()
        .contains(" - Cabinet_grip_gap)"));
    let cutter = named(&commands, "Cabinet Drawer 1 Front grip cutter");
    let z = cutter["center"][2].as_str().unwrap();
    assert!(z.ends_with(" - Cabinet_grip_gap)"), "{z}");
    // Handle position Bottom: the bottom edge, the front starting the gap higher; a groove too
    let p = json!({"drawers": 2, "handles": "grip", "handle_position": "bottom"});
    let (commands, _) = build(&p).unwrap();
    let front = named(&commands, "Cabinet Drawer 1 Front");
    assert!(front["corner"][2]
        .as_str()
        .unwrap()
        .ends_with(" + Cabinet_grip_gap"));
    let z = named(&commands, "Cabinet Drawer 1 Front grip cutter")["center"][2].clone();
    assert!(z.as_str().unwrap().ends_with(" + Cabinet_grip_gap"), "{z}");
    let p = json!({"drawers": 2, "handles": "groove", "handle_position": "bottom"});
    let (commands, _) = build(&p).unwrap();
    let groove = named(&commands, "Cabinet Drawer 1 Front groove");
    assert!(groove["base"][2].as_str().unwrap().ends_with(" + 25 mm"));
    assert!(!commands
        .iter()
        .any(|c| c.1.to_string().contains("grip_gap")));
    // refused: a grip edge in the middle of a drawer front, a gap out of range, or one that
    // leaves too little of a front
    let refused = |p: Value| build(&p).is_err();
    assert!(refused(
        json!({"drawers": 2, "handles": "grip", "handle_position": "middle"})
    ));
    assert!(refused(
        json!({"drawers": 2, "handles": "grip", "grip_gap": 60})
    ));
    assert!(refused(
        json!({"drawers": 7, "height": 720, "handles": "grip", "grip_gap": 30})
    ));
    // a drawer box under the gap must still fit: six fronts of 118 less 20 leave less than the
    // 102 mm a box takes behind an 18 mm front
    assert!(refused(json!({"drawers": 6, "handles": "grip"})));
    assert!(!refused(json!({"drawers": 6, "handles": "groove"})));
    // a 110 mm top front's box would be under 50 mm after the gap
    let low = json!({"drawers": 2, "drawer_height": 110, "handles": "grip"});
    assert!(refused(low));
    // a grip edge's door with horizontal grooves: they are spread over the shortened door
    let p =
        json!({"doors": 1, "handles": "grip", "door_handles": "grip", "front_style": "horizontal"});
    let (commands, _) = build(&p).unwrap();
    let row = named(&commands, "Cabinet Door front grooves");
    assert!(
        row["spacing1"]
            .as_str()
            .unwrap()
            .contains(" - Cabinet_grip_gap)"),
        "{row}"
    );
    // a groove in the middle stays allowed (on the top edge)
    assert!(
        build(&json!({"drawers": 2, "handles": "groove", "handle_position": "middle"})).is_ok()
    );
}

#[test]
fn doors_and_drawers_pick_their_own_handles() {
    let named = |commands: &Commands, name: &str| {
        let found = (commands.iter()).find(|c| c.1["name"] == name && c.0 != "component.create");
        found.unwrap_or_else(|| panic!("no {name}")).1.clone()
    };
    let has = |commands: &Commands, name: &str| commands.iter().any(|c| c.1["name"] == name);
    let p = |handles: &str, door_handles: &str| {
        json!({"doors": 1, "drawers": 1, "height": 900, "drawer_height": 250, "drawers_at": "bottom",
            "handles": handles, "door_handles": door_handles})
    };
    // a bottom tab on the drawer and a knob on the door
    let (commands, _) = build(&p("tab", "knob")).unwrap();
    assert!(has(&commands, "Cabinet Drawer 1 Bottom tab 1"));
    assert!(has(&commands, "Cabinet Door handle 1") && !has(&commands, "Cabinet Door handle 2"));
    assert!(!has(&commands, "Cabinet Drawer 1 Front handle 1"));
    // a pull on the drawer, none on the door
    let (commands, _) = build(&p("pull", "none")).unwrap();
    assert!(has(&commands, "Cabinet Drawer 1 Front handle 2"));
    assert!(!has(&commands, "Cabinet Door handle 1"));
    // a grip edge on the door only: its gap on the door, the drawer front its full height
    let (commands, _) = build(&p("tab", "grip")).unwrap();
    assert!(has(&commands, "Cabinet Door grip") && !has(&commands, "Cabinet Drawer 1 Front grip"));
    let door = named(&commands, "Cabinet Door");
    assert!(door["height"]
        .as_str()
        .unwrap()
        .contains("Cabinet_grip_gap"));
    let front = named(&commands, "Cabinet Drawer 1 Front");
    assert!(!front["height"].as_str().unwrap().contains("grip_gap"));
    // and on the drawer only
    let (commands, _) = build(&p("grip", "knob")).unwrap();
    assert!(!has(&commands, "Cabinet Door grip") && has(&commands, "Cabinet Drawer 1 Front grip"));
    assert!(!named(&commands, "Cabinet Door")["height"]
        .to_string()
        .contains("grip_gap"));
    // the doors take no bottom tab
    assert!(build(&p("none", "tab")).is_err());
    // a shaker front refuses a grip edge only on the kind of front that has it: the drawers'
    // with drawers, the doors' with doors
    let shaker = |doors: u32, drawers: u32, handles: &str, door_handles: &str| {
        let p = json!({"doors": doors, "drawers": drawers, "front_style": "shaker",
            "handles": handles, "door_handles": door_handles});
        build(&p).is_ok()
    };
    assert!(shaker(0, 2, "pull", "grip") && !shaker(0, 2, "grip", "pull"));
    assert!(shaker(1, 0, "grip", "knob") && !shaker(1, 0, "knob", "grip"));
}

#[test]
fn shelves_can_rest_on_pilaster_strips() {
    // #264: a dado and a strip at the front and back of each face carrying shelves, both faces
    // of a divider, no pin rows; four clips under each shelf (a clip and a 2 x 2 pattern)
    let p = json!({"width": 900, "dividers": 1, "shelves": 2, "shelf_pins": true, "shelf_support": "strips"});
    let (commands, _) = build(&p).unwrap();
    let names: Vec<&str> = commands
        .iter()
        .filter_map(|c| c.1["name"].as_str())
        .collect();
    assert!(names.iter().all(|n| !n.ends_with(" pins")));
    let dados: Vec<&&str> = names
        .iter()
        .filter(|n| n.contains(" pilaster dado "))
        .collect();
    // two sides with one face, the divider with two: 4 faces, front and back
    assert_eq!(dados.len(), 8, "{dados:?}");
    assert!(names.contains(&"Cabinet Divider 1 pilaster dado back right"));
    let strip = commands
        .iter()
        .find(|c| {
            c.1["name"]
                .as_str()
                .is_some_and(|n| n.starts_with("Cabinet Side L pilaster front ("))
        })
        .unwrap();
    assert_eq!(
        (&strip.1["length"], &strip.1["width"]),
        (&json!("5 mm"), &json!("16 mm"))
    );
    assert!(strip.1.get("operation").is_none());
    let dado = named(&commands, "Cabinet Side L pilaster dado front");
    assert_eq!(dado["targets"], json!(["Cabinet Side L"]));
    // the Side L dado goes into the side, from its inner face
    assert_eq!(
        dado["corner"][0],
        "Cabinet_thickness - 5 mm - Cabinet_width/2"
    );
    let clips = commands
        .iter()
        .filter(|c| c.1["name"].as_str().is_some_and(|n| n.ends_with(" clip")));
    assert_eq!(clips.count(), 4); // 2 compartments x 2 shelves
    let pattern = named(&commands, "Cabinet Shelf 1.1 clips");
    assert_eq!(
        (&pattern["count1"], &pattern["count2"]),
        (&json!(2), &json!(2))
    );
    // the models are hidden from measures
    assert!(crate::hardware::is_model(
        "Cabinet Side L pilaster front (652 mm)"
    ));
    assert!(crate::hardware::is_model("Cabinet Shelf 1.1 clip (3)"));
    // pin holes as before, and fixed shelves take neither
    let (pins, _) = build(&json!({"shelves": 2, "shelf_pins": true})).unwrap();
    assert!(pins.iter().all(|c| !c.1.to_string().contains("pilaster")));
    let (fixed, _) = build(&json!({"shelves": 2, "shelf_support": "strips"})).unwrap();
    assert!(fixed.iter().all(|c| !c.1.to_string().contains("pilaster")));
    assert!(build(&json!({"shelf_pins": true, "shelf_support": "rails"})).is_err());
}

#[test]
fn the_drawer_bottom_sits_in_a_groove() {
    // #247: 6 mm into the four boards round it, 10 mm up from their lower edge, cut by one box
    // the bottom's size; the bottom that much larger; on undermount slides at their 13 mm
    let (commands, _) = build(&json!({"drawers": 2})).unwrap();
    let (groove, bottom) = (
        named(&commands, "Cabinet Drawer 1 Bottom groove"),
        named(&commands, "Cabinet Drawer 1 Bottom"),
    );
    let boards =
        ["Left", "Right", "Box front", "Box back"].map(|b| format!("Cabinet Drawer 1 {b}"));
    assert_eq!(groove["targets"], json!(boards));
    for key in ["corner", "length", "width", "height"] {
        assert_eq!(groove[key], bottom[key], "{key}");
    }
    let side = named(&commands, "Cabinet Drawer 1 Left");
    let up = format!("{} + 10 mm", side["corner"][2].as_str().unwrap());
    assert_eq!(bottom["corner"][2], up);
    assert!(bottom["width"].as_str().unwrap().ends_with(" + 2*6 mm"));
    // integrated and finger-jointed too: the same four boards
    for extra in [
        json!({"drawer_front": "integrated"}),
        json!({"drawer_joints": "finger"}),
    ] {
        let mut p = json!({"drawers": 2});
        p.as_object_mut()
            .unwrap()
            .extend(extra.as_object().unwrap().clone());
        let (commands, _) = build(&p).unwrap();
        assert_eq!(
            named(&commands, "Cabinet Drawer 1 Bottom groove")["targets"],
            json!(boards)
        );
    }
    let p = json!({"drawers": 2, "slide_type": "under_full", "drawer_thickness": 15});
    let (commands, _) = build(&p).unwrap();
    let bottom = named(&commands, "Cabinet Drawer 1 Bottom");
    assert!(bottom["corner"][2].as_str().unwrap().ends_with(" + 13 mm"));
    assert!(commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet Drawer 1 Bottom groove"));
    // an integrated front keeps 3 mm outside the groove; a separate front has no groove
    let thin =
        json!({"drawers": 2, "drawer_front": "integrated", "thickness": 6, "back_thickness": 3});
    assert!(build(&thin)
        .unwrap_err()
        .contains("at least 9 mm thick for the bottom's groove"));
    assert!(build(&json!({"drawers": 2, "thickness": 6, "back_thickness": 3})).is_ok());
    // on runners and strips the bottom carries the box: no groove
    for slide in ["wood", "strips"] {
        let (commands, _) = build(&json!({"drawers": 2, "slide_type": slide})).unwrap();
        assert!(
            !commands
                .iter()
                .any(|c| c.1["name"] == "Cabinet Drawer 1 Bottom groove"),
            "{slide}"
        );
    }
}

#[test]
fn the_front_strip_clears_the_hinge_plates() {
    // A plate is `PLATE_SIZE` 40 deep, centred on its screw holes `HW_setback` (37) behind the
    // opening's front; the front strip's dado starts 3 mm behind it, on every board a door
    // hangs on: sides, a double divider's boards, overlay and inset.
    let plate_back = fittings::PIN_SETBACK + crate::hardware::PLATE_SIZE[1] / 2.0;
    let pins = fittings::Pins::of(&json!(null), crate::hardware::PLATE_SIZE[1]);
    assert_eq!(pins.front - fittings::STRIP[0] / 2.0, plate_back + 3.0);
    let strips = json!({"shelves": 2, "shelf_pins": true, "shelf_support": "strips"});
    let cases = [
        json!({"doors": 2}),
        json!({"doors": 1, "fronts": "inset"}),
        json!({"width": 900, "dividers": 2, "doors": 3}),
        json!({"width": 900, "dividers": 2, "doors": 3, "double_dividers": true}),
        json!({"width": 900, "dividers": 2, "doors": 3, "double_dividers": true, "fronts": "inset"}),
    ];
    for mut p in cases {
        p.as_object_mut()
            .unwrap()
            .extend(strips.as_object().unwrap().clone());
        let (commands, _) = build(&p).unwrap();
        let mut boards = 0;
        for c in &commands {
            let Some(board) = c.1["name"]
                .as_str()
                .and_then(|n| n.strip_suffix(" hinge plate 1.1"))
            else {
                continue;
            };
            boards += 1;
            // the plate's line, `HW_setback` behind the front: the strip's middle 68 mm behind it
            let y = c.1["base"][1].as_str().unwrap();
            let want = y.replace("HW_setback", "68 mm - 16 mm/2");
            let dados: Vec<&Value> = (commands.iter())
                .filter(|d| {
                    (d.1["name"].as_str())
                        .is_some_and(|n| n.starts_with(&format!("{board} pilaster dado front")))
                })
                .map(|d| &d.1)
                .collect();
            assert!(!dados.is_empty(), "{board} {p}");
            for dado in dados {
                assert_eq!(dado["corner"][1], want, "{board} {p}");
            }
        }
        assert!(boards >= 1, "{p}");
    }
}

#[test]
fn pilaster_strips_need_a_deep_enough_shelf() {
    // the front strip 68 mm in, the back one 37 mm from the back, 16 wide: 121 mm at the least;
    // inset fronts on a groove back as thick as the panels leave a 168 mm cabinet 120
    let p = json!({"depth": 168, "fronts": "inset", "back": "groove", "back_thickness": 18, "shelves": 1, "shelf_pins": true});
    assert!(build(&p).is_ok());
    let mut strips = p.clone();
    strips["shelf_support"] = json!("strips");
    let err = build(&strips).err().unwrap();
    assert!(err.contains("121 mm"), "{err}");
    strips["depth"] = json!(169);
    assert!(build(&strips).is_ok());
}

#[test]
fn a_boards_holes_are_cut_together_at_the_end() {
    // a tall door has four hinges: eight plate holes in its side, which one at a time cost
    // more each (a cut grows with the holes the board has), so a 2100 mm cabinet ran out of time
    let p = json!({"height": 2100, "doors": 2, "drawers": 1, "handles": "knob"});
    let (commands, _) = build(&p).unwrap();
    let combines: Vec<&Value> = (commands.iter())
        .filter(|c| c.0 == "solid.combine" && c.1["target"] == "Cabinet Side L")
        .map(|c| &c.1)
        .collect();
    assert_eq!(combines.len(), 1);
    let tools = combines[0]["tools"].as_array().unwrap();
    let plates = tools
        .iter()
        .filter(|t| t.as_str().unwrap().contains(" hinge plate "));
    assert_eq!(plates.count(), 8); // and the drawer slide's screw holes
    assert_eq!(combines[0]["operation"], "cut");
    let plate = &(commands.iter())
        .find(|c| c.1["name"] == "Cabinet Side L hinge plate 4.2")
        .unwrap()
        .1;
    assert_eq!(plate["body_name"], "Cabinet Side L hinge plate 4.2");
    assert!(plate.get("operation").is_none());
    // after every other cut: the joints' and pins' many cuts are cheaper before it
    let at = |id: &str| commands.iter().position(|c| c.0 == id);
    assert!(
        at("solid.combine")
            > commands
                .iter()
                .rposition(|c| c.0 == "solid.pattern.rectangular")
    );
    // a board's only hole is cut as it is made
    let knob = &(commands.iter())
        .find(|c| c.1["name"] == "Cabinet Drawer 1 Front handle 1")
        .unwrap()
        .1;
    assert_eq!(knob["operation"], "cut");
    assert_eq!(knob["targets"], json!(["Cabinet Drawer 1 Front"]));
    assert!(knob.get("body_name").is_none());
}

#[test]
fn screws_on_hidden_sides_screws_a_hidden_side_and_keeps_the_joint_of_a_shown_one() {
    // The sides' joints: a side a neighbour hides is screwed through, a side that shows keeps
    // the chosen joint (pocket screws here), so no screw head shows outside (#305).
    let p = json!({"name": "K", "joints": "pocket", "screw_hidden": true,
        "_hidden": {"left": false, "right": true}});
    let (commands, _) = build(&p).unwrap();
    // the left side shows: a pocket in the bottom's face
    assert_eq!(
        named(&commands, "K joint Side L Bottom pocket")["targets"],
        json!(["K Bottom"])
    );
    // the right side is hidden: a screw through it, from outside
    let clear = named(&commands, "K joint Side R Bottom screws");
    assert_eq!(clear["targets"], json!(["K Side R"]));
    assert_eq!(clear["diameter"], "4.5 mm");
    // both kinds are counted for the cut list
    let added = |name: &str| {
        (commands.iter())
            .find(|c| c.0 == "parameters.add" && c.1["name"] == name)
            .map(|c| c.1["expression"].as_str().unwrap_or_default().to_string())
    };
    assert!(added("K_pocket_screws").is_some());
    assert!(added("K_screws").is_some());
    // the sizes the two methods take are made, once
    assert!(added("K_joint_spacing").is_some());
    assert!(added("K_joint_edge").is_some());
    // no `_hidden`: both sides show, so both keep the pocket screws
    let (commands, _) =
        build(&json!({"name": "K", "joints": "pocket", "screw_hidden": true})).unwrap();
    named(&commands, "K joint Side L Bottom pocket");
    named(&commands, "K joint Side R Bottom pocket");
    assert!(commands
        .iter()
        .all(|c| c.1["name"] != "K joint Side R Bottom screws"));
    // unticked: a hidden side is no reason to screw it
    let (commands, _) = build(&json!({"name": "K", "joints": "pocket",
        "_hidden": {"left": true, "right": true}}))
    .unwrap();
    named(&commands, "K joint Side R Bottom pocket");
    assert!(commands
        .iter()
        .all(|c| c.1["name"] != "K joint Side R Bottom screws"));
    // over dowels the hidden side is screwed too; finger joints have no side to change
    let (commands, _) = build(
        &json!({"name": "K", "joints": "dowels", "screw_hidden": true,
        "_hidden": {"left": true, "right": false}}),
    )
    .unwrap();
    named(&commands, "K joint Side L Bottom screws");
    let (commands, _) = build(
        &json!({"name": "K", "joints": "finger", "screw_hidden": true,
        "_hidden": {"left": true, "right": true}}),
    )
    .unwrap();
    assert!(commands.iter().all(|c| !c.0.contains("screws")
        && !c.1["name"].as_str().is_some_and(|n| n.ends_with(" screws"))));
}

#[test]
fn screws_on_hidden_sides_changes_only_the_carcass_sides() {
    // The bottom and back rails and the plinth board keep the chosen joint, whatever the
    // sides' neighbours hide (#305, #469).
    let hidden = json!({"left": true, "right": true});
    let plinth = json!({"name": "K", "joints": "pocket", "screw_hidden": true, "plinth": 100,
        "back": "rails", "_hidden": hidden});
    let rails = json!({"name": "K", "joints": "pocket", "screw_hidden": true, "plinth": 0,
        "bottom": "rails", "drawers": 2, "doors": 0, "_hidden": hidden});
    for (p, part) in [
        (&plinth, "Plinth"),
        (&plinth, "Rail back top"),
        (&rails, "Rail bottom front"),
    ] {
        let (commands, _) = build(p).unwrap();
        for side in ["Side L", "Side R"] {
            named(&commands, &format!("K joint {side} {part} pocket"));
            assert!(
                commands
                    .iter()
                    .all(|c| c.1["name"] != format!("K joint {side} {part} screws").as_str()),
                "{side} {part}"
            );
        }
    }
    let (commands, _) = build(&plinth).unwrap();
    // the sides into the bottom are the ones that change
    named(&commands, "K joint Side L Bottom screws");
}

fn stacked(stack: Value, more: Value) -> Value {
    let mut p = json!({"shelves": 0, "slide_type": "wood", "drawer_stack": stack});
    p.as_object_mut()
        .unwrap()
        .extend(more.as_object().unwrap().clone());
    p
}

#[test]
fn a_drawer_stack_puts_each_front_at_its_own_height() {
    // #393: 240, 160 (a sled), 140 from the lowest front's lower edge up, a reveal between
    let p = stacked(
        json!([{"front": 240, "kind": "box"}, {"front": 160, "kind": "sled"}, {"front": 140, "kind": "box"}]),
        json!({}),
    );
    let (commands, _) = build(&p).unwrap();
    let front = |n: usize| named(&commands, &format!("Cabinet Drawer {n} Front"));
    assert_eq!(front(1)["height"], "240 mm");
    assert_eq!(front(2)["height"], "160 mm");
    assert_eq!(
        front(3)["corner"][2],
        "0 mm + 0 mm + Cabinet_reveal + (240 mm + Cabinet_reveal) * 1 + (160 mm + Cabinet_reveal) * 1"
    );
    // the joint's point: the front's lower edge, 2 + 240 + 2 + 160 + 2
    let slides: Vec<&Value> = (commands.iter())
        .filter(|c| c.0 == "joint.as_built" && c.1["name"] == "Cabinet Drawer 3 slide")
        .map(|c| &c.1)
        .collect();
    assert_eq!(slides[0]["at"]["point"][2], 406.0);
    // the sled has no box, the box drawers have theirs
    assert!(has(&commands, "Cabinet Drawer 1 Left") && !has(&commands, "Cabinet Drawer 2 Left"));
}

#[test]
fn a_sled_runs_on_a_tongue_in_the_grooves_and_sits_in_a_dado_in_its_front() {
    // #393: an 18 mm bottom, its edges rabbeted from below to a tongue as thick as a box
    // drawer's bottom (6 mm), as wide as the groove is deep; across the front's back in a dado
    // half the front deep, as high as the bottom
    let p = stacked(json!([{"front": 200, "kind": "sled"}]), json!({}));
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_sled_bottom")["expression"],
        "18 mm"
    );
    let bottom = named(&commands, "Cabinet Drawer 1 Bottom");
    assert_eq!(bottom["height"], "Cabinet_sled_bottom");
    let rabbet = named(&commands, "Cabinet Drawer 1 Bottom rabbet L");
    assert_eq!(rabbet["operation"], "cut");
    assert_eq!(rabbet["length"], "Cabinet_runner_depth + 1 mm");
    assert_eq!(
        rabbet["height"],
        "Cabinet_sled_bottom - Cabinet_drawer_bottom + 1 mm"
    );
    let dado = named(
        &commands,
        "Cabinet joint Drawer 1 Front Drawer 1 Bottom dado",
    );
    assert_eq!(dado["targets"], json!(["Cabinet Drawer 1 Front"]));
    assert_eq!(dado["width"], "Cabinet_thickness/2");
    assert_eq!(dado["height"], "Cabinet_sled_bottom");
    // the groove round the tongue, the play above and below it
    let groove = named(&commands, "Cabinet Side L runner 1");
    assert_eq!(
        groove["height"],
        "Cabinet_drawer_bottom + 2*Cabinet_runner_play"
    );
    assert!(groove["corner"][2]
        .as_str()
        .unwrap()
        .ends_with("+ Cabinet_sled_bottom - Cabinet_drawer_bottom - Cabinet_runner_play"));
    // on strips it rests on them at full thickness: no rabbet
    let strips = stacked(
        json!([{"front": 200, "kind": "sled"}]),
        json!({"slide_type": "strips"}),
    );
    let (commands, _) = build(&strips).unwrap();
    assert!(
        !has(&commands, "Cabinet Drawer 1 Bottom rabbet L")
            && has(&commands, "Cabinet Side L strip 1")
    );
}

#[test]
fn a_drawer_stack_refuses_what_does_not_fit() {
    let three = json!([{"front": 240, "kind": "box"}, {"front": 140, "kind": "box"}, {"front": 140, "kind": "box"}]);
    let mut p = stacked(three.clone(), json!({}));
    // a 300 drawer added on top: 720 less 520 and five reveals leaves 190 for it
    p["drawer_stack"]
        .as_array_mut()
        .unwrap()
        .push(json!({"front": 300, "kind": "box"}));
    p["_add"] = json!(3);
    assert_eq!(
        checked(&p).unwrap_err(),
        "Front height: 300 mm doesn't fit; 190 mm is left"
    );
    // the least front height, as Drawer front height's: 100 mm, here more for a box behind an
    // overlay front of 18 mm boards
    p["drawer_stack"][3]["front"] = json!(80);
    assert_eq!(checked(&p).unwrap_err(), "Front height: at least 102 mm");
    // a cabinet made lower than its stack, no drawer added: fitted, not refused (`fit`)
    let low = stacked(three.clone(), json!({"height": 500}));
    let (_, summary) = build(&low).unwrap();
    assert_eq!(
        summary["drawers"],
        "Drawers: top drawer 140 → 112 mm to fit"
    );
    assert_eq!(summary["drawer_stack"][2]["front"], 112.0);
    // three drawers in 260 mm: the top one goes, the one below grows to fill the room
    let short = stacked(three.clone(), json!({"height": 300}));
    let (_, summary) = build(&short).unwrap();
    assert_eq!(
        summary["drawers"],
        "Drawers: top drawer removed, drawer 2 140 → 102 mm, drawer 1 240 → 192 mm"
    );
    // the top one gone leaves room to spare: the one below grows into it
    let spare = stacked(
        json!([{"front": 102, "kind": "box"}, {"front": 102, "kind": "box"}, {"front": 300, "kind": "box"}]),
        json!({"height": 300}),
    );
    let (_, summary) = build(&spare).unwrap();
    assert_eq!(
        summary["drawers"],
        "Drawers: top drawer removed, drawer 2 grown to 192 mm"
    );
    // a full stack in a taller cabinet: its top drawer grows with it
    let full = stacked(
        json!([{"front": 240, "kind": "box"}, {"front": 472, "kind": "box"}]),
        json!({"height": 750, "drawer_full": true}),
    );
    let (_, summary) = build(&full).unwrap();
    assert_eq!(
        summary["drawers"],
        "Drawers: top drawer 472 → 504 mm to fill"
    );
    // only a single drawer at its least that does not fit is refused
    let tiny = stacked(
        json!([{"front": 140, "kind": "box"}]),
        json!({"height": 100}),
    );
    assert_eq!(
        checked(&tiny).unwrap_err(),
        "a drawer at its least, 102 mm, doesn't fit: make the cabinet taller"
    );
    // a sled on metal slides, and doors beside a stack
    let sled = json!([{"front": 200, "kind": "sled"}]);
    assert_eq!(
        checked(&stacked(sled.clone(), json!({"slide_type": "full"}))).unwrap_err(),
        "a sled has no sides for slides: use Dado runners or Strip runners (Woodwork settings, Drawers)"
    );
    assert!(checked(&stacked(three, json!({"doors": 1})))
        .unwrap_err()
        .contains("takes no doors"));
}

#[test]
fn drawers_without_a_stack_build_from_the_one_their_fields_give() {
    // #393: one path. Drawers 3 with a 140 mm top front: the stack worked out from the two
    // fields, all box, the same expressions as before (the lower two share what is left)
    let (commands, _) = build(&json!({"drawers": 3, "drawer_height": 140})).unwrap();
    let share = "((Cabinet_height - 0 mm - 2*0 mm - 4*Cabinet_reveal - Cabinet_drawer_height) / 2)";
    let front = |n: usize| named(&commands, &format!("Cabinet Drawer {n} Front"));
    assert_eq!(front(1)["height"], share);
    assert_eq!(front(3)["height"], "Cabinet_drawer_height");
    assert_eq!(
        front(3)["corner"][2],
        format!("0 mm + 0 mm + Cabinet_reveal + ({share} + Cabinet_reveal) * 2")
    );
    let p = json!({"drawers": 3, "drawer_height": 140});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!(
        input.fronts(),
        vec![(286.0, false), (286.0, false), (140.0, false)]
    );
}

#[test]
fn a_sled_on_strips_is_checked_by_its_bottom_and_a_framed_front_takes_its_dado() {
    // #393: a sled has no box sides, so the strips' room for them is not its check; its bottom
    // must stand within its front
    let strips = json!({"slide_type": "strips", "strip_height": 60, "sled_bottom": 40});
    // 26 mm up (a board and 8 mm), 52 more on the strips, and the 40 mm bottom
    let low = stacked(json!([{"front": 110, "kind": "sled"}]), strips.clone());
    assert_eq!(
        checked(&low).unwrap_err(),
        "a sled's front must be at least 118 mm for its bottom: make it taller, or lower the sled bottom or the strip height"
    );
    let fits = stacked(json!([{"front": 120, "kind": "sled"}]), strips.clone());
    assert!(checked(&fits).is_ok());
    // one over another drawer has no board under it (#444): 98 mm will do
    let over = |front: f64| {
        let drawers = json!([{"front": 150, "kind": "box"}, {"front": front, "kind": "sled"}]);
        checked(&stacked(drawers, strips.clone())).is_ok()
    };
    assert!(over(98.0) && !over(97.0));
    // a lowest box with too little room names its front, as a stack's fronts do not grow with
    // the cabinet
    let tall = json!({"slide_type": "strips", "strip_height": 30});
    let error = checked(&stacked(json!([{"front": 102, "kind": "box"}]), tall)).unwrap_err();
    assert!(
        error.contains("3 mm short") && error.contains("or raise the drawer front height"),
        "{error}"
    );
    // a stack's top drawer on strips never reaches into the top
    let full = stacked(json!([{"front": 300, "kind": "box"}]), strips);
    let (commands, _) = build(&full).unwrap();
    let side = named(&commands, "Cabinet Drawer 1 Left")["height"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        side.contains("min(") && side.contains("Cabinet_height - Cabinet_thickness"),
        "{side}"
    );
    // a Shaker front is its frame's boards: the dado goes into them
    let framed = stacked(
        json!([{"front": 200, "kind": "sled"}]),
        json!({"front_style": "shaker"}),
    );
    let (commands, _) = build(&framed).unwrap();
    let dado = named(
        &commands,
        "Cabinet joint Drawer 1 Front Drawer 1 Bottom dado",
    );
    assert!(
        dado["targets"]
            .as_array()
            .unwrap()
            .contains(&json!("Cabinet Drawer 1 Front rail bottom")),
        "{dado}"
    );
}

#[test]
fn the_runner_pitch_puts_the_drawers_on_a_grid() {
    // #259's worked example: pitch 64, reveal 2, 18 mm boards, overlay, no plinth, 3 drawers.
    // The height is 2 + 11 * 64 = 706 mm, so 11 pitches; k_min is ceil(104 / 64) = 2; Auto
    // splits 11 into 4, 4 and 3 from the bottom, the fronts 254, 254 and 190 mm at z 2, 258
    // and 514. 11 grooves up each side, the first at 27 (2 + 26 - 1), 8 mm high (6 + 2 mm of
    // play), one pitch apart: 4 commands a cabinet instead of 2 a drawer.
    let p = json!({"drawers": 3, "slide_type": "wood", "runner_pitch": 64,
                   "height": 706, "plinth": 0});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!(&input.pitches[..3], &[4, 4, 3], "{:?}", input.pitches);
    assert_eq!(input.runner_pitch, 64.0);
    assert_eq!(input.drawer_z, 2.0);
    assert_eq!(input.front_h, 3.0 * 64.0 - 2.0);
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_runner_pitch")["expression"],
        "64 mm"
    );
    // each front: its pitches less the reveal, from the pitches below it
    let drawer = |i: usize| named(&commands, &format!("Cabinet Drawer {i} Front")).clone();
    let reveal = "Cabinet_reveal";
    let pitch = "Cabinet_runner_pitch";
    assert_eq!(drawer(1)["height"], format!("(4*{pitch} - {reveal})"));
    assert_eq!(drawer(2)["height"], format!("(4*{pitch} - {reveal})"));
    assert_eq!(drawer(3)["height"], format!("(3*{pitch} - {reveal})"));
    // the fronts below in runs of one height (`drawers::build`'s `places`)
    let four = format!("((4*{pitch} - {reveal}) + {reveal})");
    assert_eq!(
        drawer(1)["corner"][2],
        format!("0 mm + 0 mm + Cabinet_reveal + ((4*{pitch} - {reveal}) + {reveal}) * 0")
    );
    assert_eq!(
        drawer(2)["corner"][2],
        format!("0 mm + 0 mm + Cabinet_reveal + {four} * 1")
    );
    assert_eq!(
        drawer(3)["corner"][2],
        format!("0 mm + 0 mm + Cabinet_reveal + {four} * 2")
    );
    // one groove a side, cut once, then a pattern up the side: 11 of them, one pitch apart
    for side in ["Side L", "Side R"] {
        let cut = named(&commands, &format!("Cabinet {side} runner 1"));
        assert_eq!(cut["operation"], "cut");
        assert_eq!(
            cut["corner"][2],
            "0 mm + 0 mm + Cabinet_reveal + (Cabinet_thickness + 8 mm) - Cabinet_runner_play"
        );
        assert_eq!(
            cut["height"],
            "Cabinet_drawer_bottom + 2*Cabinet_runner_play"
        );
        let pattern = named(&commands, &format!("Cabinet {side} runners"));
        assert_eq!(pattern["count1"], 11);
        assert_eq!(pattern["spacing1"], pitch);
        assert_eq!(
            pattern["features"],
            json!([format!("Cabinet {side} runner 1")])
        );
        assert_eq!(pattern["dir1"], json!([0, 0, 1]));
        // no groove of a drawer's own: the pattern has them all
        assert!(!has(&commands, &format!("Cabinet {side} runner 2")));
    }
    // the boxes still stand on their bottoms
    assert_eq!(
        named(&commands, "Cabinet Drawer 3 Left")["height"],
        format!(
            "(((3*{pitch} - {reveal}) - 2*(Cabinet_thickness + 8 mm)) - Cabinet_drawer_bottom)"
        )
    );
}

#[test]
fn a_runner_pitch_turned_off_sets_its_parameter_to_0() {
    // #259: a cabinet built with a pitch, then built again with 0, writes the parameter to 0:
    // Edit reads the design's parameters (`edit::SIZES`), so a stale 64 would bring the grid
    // back and could then refuse the height the user thought was free.
    let p = json!({"drawers": 3, "slide_type": "wood", "runner_pitch": 0,
                   "_existing": {"runner_pitch": 64.0}});
    let (commands, _) = build(&p).unwrap();
    let zero = json!({"name": "Cabinet_runner_pitch", "expression": "0 mm"});
    assert!(commands
        .iter()
        .any(|c| c.0 == "parameters.change" && c.1 == zero));
    assert!(!commands
        .iter()
        .any(|c| c.0 == "parameters.add" && c.1["name"] == "Cabinet_runner_pitch"));
    // a cabinet that never had a pitch makes no parameter at all
    let (plain, _) = build(&json!({"drawers": 3, "slide_type": "wood"})).unwrap();
    assert!(!plain.iter().any(|c| c.1["name"] == "Cabinet_runner_pitch"));
}

#[test]
fn a_cabinet_built_again_without_drawers_sets_its_runner_pitch_to_0() {
    // #259: a grid cabinet rebuilt with no drawers (doors only) makes no boxes, and the pitch
    // reset must not go with them: Edit reads the design's parameters (`edit::SIZES`), so a
    // stale 64 would bring the grid back when drawers are added again, and could then refuse
    // the height the user thought was free.
    let p = json!({"doors": 1, "slide_type": "wood", "_existing": {"runner_pitch": 64.0}});
    let (commands, _) = build(&p).unwrap();
    let zero = json!({"name": "Cabinet_runner_pitch", "expression": "0 mm"});
    assert!(commands
        .iter()
        .any(|c| c.0 == "parameters.change" && c.1 == zero));
    assert!(!commands
        .iter()
        .any(|c| c.0 == "parameters.add" && c.1["name"] == "Cabinet_runner_pitch"));
    // a cabinet with no drawers that never had a pitch makes no parameter at all
    let (plain, _) = build(&json!({"doors": 1, "slide_type": "wood"})).unwrap();
    assert!(!plain.iter().any(|c| c.1["name"] == "Cabinet_runner_pitch"));
    // and a drawer cabinet back on slides is off the grid (`input`): 0 too
    let slides = json!({"drawers": 2, "slide_type": "full", "_existing": {"runner_pitch": 64.0}});
    let (commands, _) = build(&slides).unwrap();
    assert!(commands
        .iter()
        .any(|c| c.0 == "parameters.change" && c.1 == zero));
}

#[test]
fn the_runner_pitch_grooves_stand_on_the_drawers_own_bottom() {
    // #259: the grooves start where the first slot's bottom does, less the play, so a bottom
    // tab (no lift under it) and a grip edge at the bottom (whose gap raises the front and its
    // box) put them where each drawer's own groove is, one pitch apart.
    let groove = |p: Value| {
        let (commands, _) = build(&p).unwrap();
        let bottom = named(&commands, "Cabinet Drawer 1 Bottom")["corner"][2]
            .as_str()
            .unwrap_or_default()
            .to_string();
        // without the first drawer's `(its height + reveal) * 0`, no fronts below it
        let bottom = match bottom.find(") * 0") {
            Some(k) => {
                let start = bottom[..k].rfind(" + ((").unwrap_or(k);
                format!("{}{}", &bottom[..start], &bottom[k + 5..])
            }
            None => bottom,
        };
        let cut = named(&commands, "Cabinet Side L runner 1")["corner"][2]
            .as_str()
            .unwrap_or_default()
            .to_string();
        (bottom, cut)
    };
    // an ordinary overlay cabinet: the bottom the lift over the front's lower edge
    let (bottom, cut) = groove(
        json!({"drawers": 3, "slide_type": "wood", "runner_pitch": 64,
                                      "height": 706, "plinth": 0}),
    );
    assert_eq!(
        cut,
        format!("{bottom} - Cabinet_runner_play"),
        "{bottom} / {cut}"
    );
    // a bottom tab: the bottom is the drawer's lowest part, at the front's lower edge
    let (bottom, cut) = groove(
        json!({"drawers": 3, "slide_type": "wood", "runner_pitch": 64,
                                      "height": 422, "plinth": 0, "handles": "tab"}),
    );
    assert_eq!(
        cut,
        format!("{bottom} - Cabinet_runner_play"),
        "{bottom} / {cut}"
    );
    assert!(!bottom.contains("8 mm"), "{bottom}");
    // a grip edge at the bottom: the gap raises the front and its box, the grooves with them
    let (bottom, cut) = groove(
        json!({"drawers": 3, "slide_type": "wood", "runner_pitch": 64,
                                      "height": 706, "plinth": 0, "handles": "grip",
                                      "handle_position": "bottom"}),
    );
    assert!(bottom.contains("Cabinet_grip_gap"), "{bottom}");
    assert_eq!(
        cut,
        format!("{bottom} - Cabinet_runner_play"),
        "{bottom} / {cut}"
    );
}

#[test]
fn a_height_off_the_runner_pitch_grid_keeps_its_remainder_at_the_top() {
    // #259: whole pitches from the bottom up, the rest at the top. 720 mm is 11 pitches of 64
    // and 14 mm over (720 - 2 - 704): the full drawers' top one takes it (190 + 14 = 204), and
    // the grooves stay 11, one a pitch. Not refused, whatever the height.
    let p = json!({"drawers": 3, "slide_type": "wood", "runner_pitch": 64,
                   "height": 720, "plinth": 0});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!((input.slots, input.topup), (11, 14.0));
    assert_eq!(input.fronts()[2].0, 204.0);
    let (commands, _) = build(&p).unwrap();
    assert_eq!(named(&commands, "Cabinet Side L runners")["count1"], 11);
    assert_eq!(
        named(&commands, "Cabinet Drawer 3 Front")["height"],
        "(3*Cabinet_runner_pitch - Cabinet_reveal + (Cabinet_height - 0 mm - 2*0 mm - Cabinet_reveal - 11*Cabinet_runner_pitch))"
    );
    // a stack with room to spare keeps the remainder open; one less than a pitch from full
    // takes it on its top drawer
    let stack = |fronts: &[f64]| {
        let all: Vec<Value> = fronts
            .iter()
            .map(|f| json!({"front": f, "kind": "box"}))
            .collect();
        json!({"slide_type": "wood", "runner_pitch": 64, "height": 720, "plinth": 0,
               "shelves": 0, "drawer_stack": all})
    };
    let input_of = |p: &Value| {
        let kit = Kit::new(p).unwrap();
        let input = input::read(&kit, p).unwrap();
        (
            input.fronts().iter().map(|f| f.0).collect::<Vec<f64>>(),
            input.full,
        )
    };
    assert_eq!(
        input_of(&stack(&[254.0, 254.0])),
        (vec![254.0, 254.0], false)
    );
    assert_eq!(
        input_of(&stack(&[254.0, 254.0, 190.0])),
        (vec![254.0, 254.0, 204.0], true)
    );
    // an empty carcass with a pitch has its grooves too, waiting for drawers
    let empty = json!({"slide_type": "wood", "runner_pitch": 60, "height": 720, "plinth": 0,
                       "shelves": 0});
    let (commands, _) = build(&empty).unwrap();
    assert_eq!(named(&commands, "Cabinet Side L runners")["count1"], 11);
}

#[test]
fn the_runner_pitch_sets_the_top_drawers_front() {
    // #259: a Drawer front height must be a whole number of pitches less the reveal, and at
    // least k_min pitches (2 here): 190 is 3 pitches less the reveal, 200 is off the grid.
    let mut p = json!({"drawers": 3, "slide_type": "wood", "runner_pitch": 64,
                       "height": 706, "plinth": 0});
    p["drawer_height"] = json!(190);
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    // it is the top drawer's: 3 pitches, the rest 8 split evenly below it
    assert_eq!(&input.pitches[..3], &[4, 4, 3], "{:?}", input.pitches);
    p["drawer_height"] = json!(200);
    assert_eq!(
        build(&p).unwrap_err(),
        "with a runner pitch of 64 mm the drawer front height must be 0 (Auto) or a whole number of pitches less the reveal, such as 190 or 254 mm"
    );
    // a front under the box's two pitches is refused the same way
    p["drawer_height"] = json!(126 - 64);
    assert!(build(&p).unwrap_err().contains("such as 126 or 190 mm"));
    // 190 needs 3 pitches and the other two 2 each: 7 is not enough
    let mut short = json!({"drawers": 3, "slide_type": "wood", "runner_pitch": 64,
                           "height": 450, "plinth": 0});
    short["drawer_height"] = json!(190);
    let input = input::read(&Kit::new(&short).unwrap(), &short).unwrap();
    assert_eq!(&input.pitches[..3], &[2, 2, 3]);
    short["height"] = json!(322);
    assert_eq!(
        build(&short).unwrap_err(),
        "too low for that many drawers: each needs 2 pitches of 64 mm here"
    );
}

#[test]
fn too_many_drawers_for_the_runner_pitch() {
    // #259: 6 drawers need at least 12 pitches; 706 mm is 11.
    let p = json!({"drawers": 6, "slide_type": "wood", "runner_pitch": 64,
                   "height": 706, "plinth": 0});
    assert_eq!(
        build(&p).unwrap_err(),
        "too low for that many drawers: each needs 2 pitches of 64 mm here"
    );
    // 12 pitches of 64 and the reveal: 770 mm
    let p = json!({"drawers": 6, "slide_type": "wood", "runner_pitch": 64,
                   "height": 770, "plinth": 0});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!(&input.pitches[..6], &[2, 2, 2, 2, 2, 2]);
    assert_eq!(input.runner_pitch, 64.0);
}

#[test]
fn no_runner_pitch_builds_as_before() {
    // #259: a pitch of 0 is off, and a pitch with slides or beside doors is not used: the
    // cabinet is exactly as it was, with no `runner_pitch` parameter and no pattern.
    let off = build(&json!({"drawers": 3, "slide_type": "wood", "plinth": 0}))
        .unwrap()
        .0;
    let zero = build(&json!({"drawers": 3, "slide_type": "wood", "plinth": 0,
                             "runner_pitch": 0}))
    .unwrap()
    .0;
    assert_eq!(json!(off), json!(zero));
    for p in [
        json!({"drawers": 3, "slide_type": "full", "runner_pitch": 64, "plinth": 0}),
        json!({"drawers": 2, "doors": 1, "slide_type": "wood", "runner_pitch": 64,
               "height": 706, "plinth": 0}),
    ] {
        let plain = {
            let mut plain = p.clone();
            plain.as_object_mut().unwrap().remove("runner_pitch");
            build(&plain).unwrap().0
        };
        let (commands, _) = build(&p).unwrap();
        assert_eq!(json!(plain), json!(commands), "{p}");
        assert!(!has(&commands, "Cabinet_runner_pitch"), "{p}");
        assert!(
            !commands.iter().any(|c| c.0 == "solid.pattern.rectangular"),
            "{p}"
        );
    }
}

#[test]
fn a_runner_pitch_under_32_mm_is_refused() {
    // #259: a pitch of 1 to 31 mm has no room for a groove and a box at once.
    for pitch in [1, 20, 31] {
        let p = json!({"drawers": 2, "slide_type": "wood", "runner_pitch": pitch, "height": 400});
        assert_eq!(
            build(&p).unwrap_err(),
            "the runner pitch must be 0 (off) or 32 mm or more",
            "{pitch}"
        );
    }
}

#[test]
fn a_drawer_stack_on_the_runner_pitch() {
    // #259 with a stack (#393): fronts a whole number of pitches less the reveal, the grooves
    // every pitch over the full height whatever the stack; a front off the grid refused; a
    // sled's bottom lower by what it is thicker, its tongue in the same grooves; the least
    // front is the pitches a box needs (126 mm here)
    let p = |stack: Value| {
        json!({"slide_type": "wood", "runner_pitch": 64, "height": 706, "plinth": 0,
               "shelves": 0, "drawer_stack": stack})
    };
    let stack = json!([{"front": 254, "kind": "box"}, {"front": 126, "kind": "sled"}]);
    let (commands, _) = build(&p(stack)).unwrap();
    let pattern = named(&commands, "Cabinet Side L runners");
    assert_eq!(pattern["count1"], 11);
    assert!(!has(&commands, "Cabinet Side L runner 2"));
    assert_eq!(
        named(&commands, "Cabinet Drawer 2 Bottom")["corner"][2],
        "0 mm + 0 mm + Cabinet_reveal + (254 mm + Cabinet_reveal) * 1 + (Cabinet_thickness + 8 mm) - (Cabinet_sled_bottom - Cabinet_drawer_bottom)"
    );
    let off = json!([{"front": 254, "kind": "box"}, {"front": 150, "kind": "box"}]);
    assert_eq!(
        build(&p(off)).unwrap().1["drawers"],
        "Drawers: top drawer 150 → 190 mm to fill"
    );
    // a front under a box's two pitches is snapped up to them, not refused
    let mut low = p(json!([{"front": 62, "kind": "box"}]));
    low["_add"] = json!(0);
    assert_eq!(build(&low).unwrap().1["drawer_stack"][0]["front"], 126.0);
    // inset fronts leave 8 mm under a box's bottom, less than an 18 mm sled's is lower
    let mut inset = p(json!([{"front": 126, "kind": "sled"}]));
    inset["fronts"] = json!("inset");
    inset["height"] = json!(742);
    assert!(checked(&inset)
        .unwrap_err()
        .starts_with("on the runner grid a sled's bottom stands 12 mm lower"));
}

#[test]
fn a_stack_is_fitted_to_its_room() {
    // #393: 720 mm of room, 2 mm reveals, 102 mm the least front
    let fit = |fronts: &[f64], room: f64, full: bool| {
        input::fit(fronts, room, 2.0, &[102.0; 8], full, 0.0)
    };
    // the open space first: 240 + 140 + 8 leaves 332, 300 less still fits
    assert_eq!(fit(&[240.0, 140.0], 420.0, false).unwrap(), [240.0, 140.0]);
    // then the fronts from the top down, each to its least: 30 too tall (386 in 356), the top
    // 140 to 110
    assert_eq!(fit(&[240.0, 140.0], 356.0, false).unwrap(), [240.0, 110.0]);
    // more than the top can give: it goes to 102, the one below takes the rest
    assert_eq!(fit(&[240.0, 140.0], 300.0, false).unwrap(), [192.0, 102.0]);
    // not even every drawer at its least (228 too tall, 214 to give): the top one goes, and the
    // two left fit as above
    assert_eq!(
        fit(&[240.0, 140.0, 140.0], 300.0, false).unwrap(),
        [192.0, 102.0]
    );
    // the top one gone leaves room to spare: the one below grows to fill it
    assert_eq!(
        fit(&[102.0, 102.0, 300.0], 300.0, false).unwrap(),
        [102.0, 192.0]
    );
    // a single drawer at its least that does not fit
    assert!(fit(&[140.0], 100.0, false).is_none());
    // more room: a full stack's top drawer grows, else the open space does
    assert_eq!(fit(&[240.0, 140.0], 400.0, true).unwrap(), [240.0, 154.0]);
    assert_eq!(fit(&[240.0, 140.0], 400.0, false).unwrap(), [240.0, 140.0]);
}

#[test]
fn a_stack_on_the_runner_pitch_is_fitted_in_whole_pitches() {
    // #259: 64 mm pitches, 2 mm reveal, the least front 126 (two pitches): 2 pitches too many
    // take the top drawer from 5 to 3 pitches; 5 too many take it to 2 and the next one 4 to 3;
    // a full stack's top drawer grows by whole pitches
    let fit = |fronts: &[f64], room: f64, full: bool| {
        input::fit(fronts, room, 2.0, &[126.0; 8], full, 64.0)
    };
    // 4 + 5 pitches in 7 (450 mm of room)
    assert_eq!(fit(&[254.0, 318.0], 450.0, false).unwrap(), [254.0, 190.0]);
    // 4 + 5 in 4: both to their least, 2 + 2; in 3 the top one goes and the bottom one fills
    assert_eq!(fit(&[254.0, 318.0], 258.0, false).unwrap(), [126.0, 126.0]);
    assert_eq!(fit(&[254.0, 318.0], 194.0, false).unwrap(), [190.0]);
    // 4 + 5 in 6: the top one gives its 3 spare pitches
    assert_eq!(fit(&[254.0, 318.0], 386.0, false).unwrap(), [254.0, 126.0]);
    assert_eq!(fit(&[254.0, 190.0], 706.0, true).unwrap(), [254.0, 446.0]);
    // a stack on a cabinet that a pitch reaches later is snapped and fitted (`read`)
    let p = json!({"slide_type": "wood", "runner_pitch": 64, "height": 706, "plinth": 0,
        "shelves": 0, "drawer_stack": [{"front": 300, "kind": "box"}, {"front": 300, "kind": "box"}, {"front": 140, "kind": "box"}]});
    let (_, summary) = build(&p).unwrap();
    // 300 is 5 pitches (318), 140 is 3 (190): 13 in 11, the top one gives its 1 spare, the
    // middle one 1
    assert_eq!(
        summary["drawer_stack"],
        json!([{"front": 318.0, "kind": "box"}, {"front": 254.0, "kind": "box"}, {"front": 126.0, "kind": "box"}])
    );
}

/// A worktop's torsion box (#380): 2420 x 120 x 1200, skins over the sides, a front board and a
/// frame back, 12 dividers 192 apart from 201 and 5 cross dividers 192 apart from 201.
fn torsion(more: Value) -> Value {
    let mut p = json!({
        "name": "Bench box", "width": 2420, "height": 120, "depth": 1200, "dividers": 12,
        "shelves": 0, "back": "frame", "back_thickness": 18, "joints": "dowels",
        "joints_inner": "dowels", "_front": true, "_skins": true,
        "_divider_at": [201, 393, 585, 777, 969, 1161, 1353, 1545, 1737, 1929, 2121, 2313],
        "_cross_at": [201, 393, 585, 777, 969],
    });
    for (k, v) in more.as_object().unwrap() {
        p[k] = v.clone();
    }
    p
}

#[test]
fn a_front_board_and_a_frame_back_close_the_box() {
    let (commands, summary) = build(&torsion(json!({}))).unwrap();
    let bodies = summary["bodies"].as_array().unwrap();
    // 2 skins, 4 frame boards, 12 dividers, 13 x 5 cross dividers
    assert_eq!(bodies.len(), 2 + 4 + 12 + 65);
    // the front board between the sides and the skins, a panel thick
    let front = named(&commands, "Bench box Front");
    assert_eq!(front["corner"][1], "0 mm - Bench_box_depth/2");
    assert_eq!(front["length"], "(Bench_box_width - 2*Bench_box_thickness)");
    assert_eq!(front["width"], "Bench_box_thickness");
    assert_eq!(
        front["height"],
        "(Bench_box_height - 0 mm - 2*Bench_box_thickness)"
    );
    // the frame back is a board of the carcass, a panel thick: no back panel's parameter
    let back = named(&commands, "Bench box Back");
    assert_eq!(back["width"], "Bench_box_thickness");
    assert!(commands
        .iter()
        .all(|c| c.1["name"] != "Bench_box_back_thickness"));
    // joined to the sides and the skins by the carcass's method: one dowel in the middle of
    // the 84 mm high ends (no room for a row), rows along the skins
    let end = named(&commands, "Bench box joint Side L Front dowels");
    assert_eq!(
        end["targets"],
        json!(["Bench box Side L", "Bench box Front"])
    );
    named(&commands, "Bench box joint Bottom Front dowels");
    named(&commands, "Bench box joint Top Back dowels");
    // the dividers start behind the front board and end at the back's
    let divider = named(&commands, "Bench box Divider 1");
    assert_eq!(
        divider["corner"][1],
        "Bench_box_thickness - Bench_box_depth/2"
    );
    assert_eq!(
        divider["width"],
        "((Bench_box_depth - Bench_box_thickness) - Bench_box_thickness)"
    );
}

#[test]
fn skins_lie_over_the_sides() {
    let (commands, _) = build(&torsion(json!({}))).unwrap();
    let top = named(&commands, "Bench box Top");
    assert_eq!(top["length"], "Bench_box_width");
    assert_eq!(top["corner"][0], "0 mm - Bench_box_width/2");
    let side = named(&commands, "Bench box Side L");
    assert_eq!(side["corner"][2], "0 mm + Bench_box_thickness");
    assert_eq!(
        side["height"],
        "(Bench_box_height - 0 mm - 2*Bench_box_thickness)"
    );
    // the sides' ends into the skins
    named(&commands, "Bench box joint Top Side L dowels");
    named(&commands, "Bench box joint Bottom Side R dowels");
    // in a dado the sides reach into the skins
    let (commands, _) = build(&torsion(json!({"joints": "dado"}))).unwrap();
    let side = named(&commands, "Bench box Side L");
    assert_eq!(
        side["height"],
        "(Bench_box_height - 0 mm - 2*Bench_box_thickness) + Bench_box_dado_depth + Bench_box_dado_depth"
    );
}

#[test]
fn dividers_placed_from_the_left() {
    let (commands, _) = build(&torsion(json!({}))).unwrap();
    let param = |n: &str| named(&commands, n)["expression"].clone();
    assert_eq!(param("Bench_box_divider_1"), "201 mm");
    assert_eq!(param("Bench_box_divider_12"), "2313 mm");
    // divider k's centre is its parameter
    let third = named(&commands, "Bench box Divider 3");
    assert_eq!(
        third["corner"][0],
        "Bench_box_divider_3 + Bench_box_thickness/2 - Bench_box_thickness - Bench_box_width/2"
    );
    // more than the dialog's 10 dividers
    assert!(count(&commands, "solid.box") >= 12);
    let err = build(&json!({"dividers": 12})).unwrap_err();
    assert_eq!(err, "dividers must be 0 to 10");
    // no doors or shelves with them, and one centre a divider
    let err = build(&torsion(json!({"shelves": 1}))).unwrap_err();
    assert!(err.contains("take no doors, drawers or shelves"), "{err}");
    let err = build(&torsion(json!({"dividers": 11}))).unwrap_err();
    assert!(err.contains("each divider's centre"), "{err}");
}

#[test]
fn cross_dividers_run_between_the_dividers() {
    let (commands, _) = build(&torsion(json!({}))).unwrap();
    // in the first compartment, from the left side to divider 1
    let first = named(&commands, "Bench box Cross divider 1.2");
    assert_eq!(
        first["corner"][0],
        "Bench_box_thickness - Bench_box_width/2"
    );
    assert_eq!(
        first["length"],
        "(Bench_box_divider_1 - Bench_box_thickness/2 - (Bench_box_thickness))"
    );
    assert_eq!(
        first["corner"][1],
        "Bench_box_cross_2 - Bench_box_thickness/2 - Bench_box_depth/2"
    );
    // the last, to the right side
    let last = named(&commands, "Bench box Cross divider 13.5");
    assert!(last["length"]
        .as_str()
        .unwrap()
        .starts_with("(Bench_box_width - Bench_box_thickness - ("));
    // each end into the side or divider by the inside's method, one cut a compartment's end
    // and a pattern of it front to back
    let cut = named(
        &commands,
        "Bench box joint Divider 1 Cross divider 2.1 dowels",
    );
    assert_eq!(cut["targets"].as_array().unwrap().len(), 1 + 5);
    let row = (commands.iter())
        .find(|c| {
            c.0 == "solid.pattern.rectangular"
                && c.1["features"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("Bench box joint Divider 1 Cross divider 2.1 dowels"))
        })
        .unwrap();
    assert_eq!(row.1["dir1"], json!([0, 1, 0]));
    assert_eq!(row.1["spacing1"], "(Bench_box_cross_2 - Bench_box_cross_1)");
    assert_eq!(row.1["count1"], "5");
    // the two ends' dowels in a divider do not meet: the one from its right a quarter along
    let left = named(
        &commands,
        "Bench box joint Divider 1 Cross divider 1.1 dowels",
    );
    let right = named(
        &commands,
        "Bench box joint Divider 1 Cross divider 2.1 dowels",
    );
    assert!(left["base"][2].as_str().unwrap().contains("/ 2"));
    assert!(right["base"][2].as_str().unwrap().contains("/ 4"));
    // within one run: the dividers' and cross dividers' joints in few patterns
    assert!(
        crate::hardware::cost(&commands) <= 200,
        "{}",
        commands.len()
    );
    // in dados: a groove a compartment's end, and its pattern
    let (commands, _) = build(&torsion(json!({"joints_inner": "dado"}))).unwrap();
    named(
        &commands,
        "Bench box joint Side L Cross divider 1.1 dado row",
    );
}

/// How many slots each of `boards` gets: a slot box's own and its pattern's copies, for each
/// slot whose targets name the board (a pattern copy cuts another compartment's cross divider,
/// but the same front, back or side).
fn slots_in(commands: &[(&str, Value)], boards: &[&str]) -> Vec<usize> {
    let slots: Vec<&Value> = (commands.iter())
        .filter(|c| c.0 == "solid.box" && c.1["operation"] == "cut")
        .map(|c| &c.1)
        .filter(|a| {
            a["name"]
                .as_str()
                .is_some_and(|n| n.contains("lot ") && !n.contains("end"))
        })
        .collect();
    let copies = |name: &str| {
        (commands.iter())
            .filter(|c| c.0 == "solid.pattern.rectangular")
            .find(|c| c.1["features"][0] == name)
            .map_or(1, |c| c.1["count1"].as_u64().unwrap_or(1) as usize)
    };
    (boards.iter())
        .map(|b| {
            let board = json!(format!("Bench box {b}"));
            (slots.iter())
                .filter(|a| a["targets"].as_array().unwrap().contains(&board))
                .map(|a| copies(a["name"].as_str().unwrap()))
                .sum()
        })
        .collect()
}

#[test]
fn openings_tunnel_through_the_ribs() {
    // an egg-crate, as a worktop's torsion box is: 7 compartments between 6 dividers 192
    // apart (6 of 174 mm inside, the last 1232), 6 rows between the 5 cross dividers (5 of
    // 174, the last 204): front, back, sides
    let crate_ = |choice: &str| {
        torsion(json!({"_openings": choice, "_crate": true, "dividers": 6,
                       "_divider_at": [201, 393, 585, 777, 969, 1161]}))
    };
    let boards = ["Front", "Back", "Side L", "Side R"];
    for (choice, counts) in [
        ("none", [0, 0, 0, 0]),
        ("front", [7, 0, 0, 0]),
        ("back", [0, 7, 0, 0]),
        ("sides", [0, 0, 6, 6]),
        ("both", [7, 7, 0, 0]),
        ("front_sides", [7, 0, 6, 6]),
        ("back_sides", [0, 7, 6, 6]),
        ("all", [7, 7, 6, 6]),
    ] {
        let (commands, _) = build(&crate_(choice)).unwrap();
        assert_eq!(slots_in(&commands, &boards), counts, "{choice}");
        // a front or back tunnel goes on through every cross divider, a side one through every
        // divider
        let open = |name: &str, board: &str| {
            (commands.iter()).any(|c| {
                c.1["name"] == name && c.1["targets"].as_array().unwrap().contains(&json!(board))
            })
        };
        assert_eq!(
            open("Bench box Slot 1", "Bench box Cross divider 3"),
            counts[0] + counts[1] > 0,
            "{choice}"
        );
        assert_eq!(
            open("Bench box Side slot 1", "Bench box Divider 5"),
            counts[2] > 0,
            "{choice}"
        );
    }
    let (commands, _) = build(&crate_("all")).unwrap();
    let slot = named(&commands, "Bench box Slot 1");
    // through the whole depth, the clear height less the margin at the bottom and the top
    assert_eq!(slot["width"], "Bench_box_depth");
    assert_eq!(
        slot["height"],
        "((Bench_box_height - 0 mm - 2*Bench_box_thickness) - 2*Bench_box_opening_margin)"
    );
    assert_eq!(
        named(&commands, "Bench box Slot 1 end R")["diameter"],
        slot["height"]
    );
    assert_eq!(named(&commands, "Bench box Slots 1")["count1"], 6);
    named(&commands, "Bench box Slot 7");
    let side = named(&commands, "Bench box Side slot 1");
    assert_eq!(side["length"], "Bench_box_width");
    assert_eq!(
        named(&commands, "Bench box Side slots 1")["dir1"],
        json!([0, 1, 0])
    );
    named(&commands, "Bench box Side slot 6");
    // a wider last compartment gets its own
    let wider = json!({"_openings": "front", "_divider_at": (0..12).map(|k| 154 + 192 * k).collect::<Vec<_>>()});
    named(&build(&torsion(wider)).unwrap().0, "Bench box Slot 13");
}

#[test]
fn a_cabinet_without_them_is_as_before() {
    // no front board, cross divider, slot or divider parameter on a dialog's cabinet
    let (commands, _) = build(&json!({"dividers": 2, "shelves": 0})).unwrap();
    let names: Vec<&str> = commands
        .iter()
        .filter_map(|c| c.1["name"].as_str())
        .collect();
    assert!(names
        .iter()
        .all(|n| !n.contains("Front") && !n.contains("Cross") && !n.contains("_divider_")));
}

// Each internal option on its own, on a dialog's cabinet (#380): meant to become Cabinet fields.

#[test]
fn skins_alone_put_the_top_and_bottom_over_the_sides() {
    let (commands, _) = build(&json!({"shelves": 0, "joints": "dowels", "_skins": true})).unwrap();
    assert_eq!(named(&commands, "Cabinet Top")["length"], "Cabinet_width");
    assert_eq!(
        named(&commands, "Cabinet Bottom")["length"],
        "Cabinet_width"
    );
    let side = named(&commands, "Cabinet Side L");
    assert_eq!(
        side["height"],
        "(Cabinet_height - 0 mm - 2*Cabinet_thickness)"
    );
    named(&commands, "Cabinet joint Bottom Side L dowels");
}

#[test]
fn a_front_board_alone_closes_the_front() {
    // a low box (a plinth box, say), with a slot into it
    let p = json!({"height": 150, "shelves": 0, "_front": true, "_openings": "front"});
    let (commands, summary) = build(&p).unwrap();
    assert!(summary["bodies"]
        .as_array()
        .unwrap()
        .contains(&json!("Cabinet Front")));
    let front = named(&commands, "Cabinet Front");
    assert_eq!(front["length"], "(Cabinet_width - 2*Cabinet_thickness)");
    // its slot: the one compartment, 564 mm wide inside
    named(&commands, "Cabinet Slot 1");
    // the shelves' depth starts behind it
    let (commands, _) = build(&json!({"_front": true})).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Shelf 1")["corner"][1],
        "Cabinet_thickness - Cabinet_depth/2"
    );
}

#[test]
fn a_frame_back_alone_is_a_board_of_the_carcass() {
    let (commands, _) =
        build(&json!({"shelves": 0, "joints": "dowels", "back": "frame", "back_thickness": 18}))
            .unwrap();
    let back = named(&commands, "Cabinet Back");
    assert_eq!(back["width"], "Cabinet_thickness");
    assert_eq!(
        back["corner"][1],
        "Cabinet_depth - Cabinet_thickness - Cabinet_depth/2"
    );
    named(&commands, "Cabinet joint Side R Back dowels");
}

#[test]
fn placed_dividers_alone_stand_where_given() {
    let p = json!({"width": 1000, "shelves": 0, "dividers": 3, "_divider_at": [250, 450, 700]});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_divider_3")["expression"],
        "700 mm"
    );
    assert_eq!(
        named(&commands, "Cabinet Divider 2")["corner"][0],
        "Cabinet_divider_2 + Cabinet_thickness/2 - Cabinet_thickness - Cabinet_width/2"
    );
    let err = build(&json!({"dividers": 2, "doors": 3, "_divider_at": [250, 500]})).unwrap_err();
    assert!(err.contains("take no doors, drawers or shelves"), "{err}");
}

#[test]
fn cross_dividers_alone_make_a_pigeonhole_grid() {
    let p = json!({"shelves": 0, "dividers": 1, "joints_inner": "dowels", "_cross_at": [150, 300]});
    let (commands, summary) = build(&p).unwrap();
    let bodies = summary["bodies"].as_array().unwrap();
    for part in [
        "Cross divider 1.1",
        "Cross divider 1.2",
        "Cross divider 2.1",
        "Cross divider 2.2",
    ] {
        assert!(bodies.contains(&json!(format!("Cabinet {part}"))), "{part}");
    }
    // between the left side and the divider, the even compartments' width
    let cross = named(&commands, "Cabinet Cross divider 1.1");
    assert_eq!(
        cross["length"],
        "(((Cabinet_width - 2*Cabinet_thickness) - 1*Cabinet_thickness) / 2)"
    );
    // one cut a compartment's end, a pattern of it front to back
    named(
        &commands,
        "Cabinet joint Divider 1 Cross divider 2.1 dowels",
    );
}

#[test]
fn finger_joints_are_refused_where_three_boards_meet() {
    for p in [
        torsion(json!({"joints": "finger"})),
        json!({"shelves": 0, "joints": "finger", "_front": true}),
        json!({"shelves": 0, "joints": "finger", "back": "frame", "back_thickness": 18}),
    ] {
        let err = build(&p).unwrap_err();
        assert!(
            err.starts_with("finger joints can't join a front board"),
            "{err}"
        );
    }
    // skins alone, or ribs: two boards a corner, as in any cabinet
    assert!(build(&json!({"shelves": 0, "joints": "finger", "_skins": true})).is_ok());
}

#[test]
fn cross_dividers_with_no_divider_take_the_inside_joint() {
    let p = json!({"shelves": 0, "joints_inner": "dowels", "_cross_at": [150, 300]});
    let (commands, _) = build(&p).unwrap();
    named(&commands, "Cabinet joint Side L Cross divider 1.1 dowels");
    assert!(commands.iter().any(|c| c.1["name"] == "Cabinet_dowels"));
}

#[test]
fn the_dividers_depth_check_counts_the_front_board() {
    // 200 deep, a frame back: 182 behind the back's front, 164 behind a front board too
    let p = json!({"depth": 200, "shelves": 0, "dividers": 1, "joints_inner": "dowels",
                   "joint_edge": 80, "back": "frame", "back_thickness": 18});
    assert!(build(&p).is_ok());
    let mut p = p;
    p["_front"] = json!(true);
    let err = build(&p).unwrap_err();
    assert!(err.starts_with("`joint_edge` leaves no room"), "{err}");
}

#[test]
fn a_slot_as_long_as_it_is_high_is_none() {
    // a 210 mm box: a 134 mm high slot, as long as a 174 mm compartment's (134): none
    let (commands, _) = build(&torsion(json!({"height": 210, "_openings": "front"}))).unwrap();
    assert!(commands.iter().all(|c| c.1["name"] != "Bench box Slot 1"));
}

#[test]
fn the_lowest_box_has_no_room_for_a_slot() {
    // 76 mm: 40 mm between the skins, nothing left after 20 mm at the top and the bottom
    let (commands, _) = build(&torsion(json!({"height": 76, "_openings": "all"}))).unwrap();
    assert!(commands
        .iter()
        .all(|c| !c.1["name"].as_str().unwrap_or("").contains("lot 1")));
}

#[test]
fn cross_dividers_on_both_sides_of_a_divider_refuse_what_would_meet() {
    let err = build(&torsion(json!({"joints_inner": "dado", "dado_depth": 8}))).unwrap_err();
    assert!(err.starts_with("`dado_depth`: cross dividers"), "{err}");
    let err = build(&torsion(json!({"joints_inner": "biscuit"}))).unwrap_err();
    assert!(
        err.starts_with("biscuits can't join cross dividers"),
        "{err}"
    );
    // a row of them too, with a small joint edge
    let more = json!({"joints_inner": "biscuit", "joint_edge": 5});
    assert!(build(&torsion(more))
        .unwrap_err()
        .starts_with("biscuits can't"));
    assert!(build(&torsion(json!({"joints_inner": "dado"}))).is_ok());
}

#[test]
fn the_opening_margin_sets_the_slots_gap() {
    let p = torsion(json!({"_openings": "front", "_opening_margin": 15}));
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Bench_box_opening_margin")["expression"],
        "15 mm"
    );
    let slot = named(&commands, "Bench box Slot 1");
    assert!(slot["corner"][2]
        .as_str()
        .unwrap()
        .contains("+ Bench_box_opening_margin"));
    // the last compartment, 80 mm: a 50 mm slot, shorter than its 54 mm height: none
    assert!(commands.iter().all(|c| c.1["name"] != "Bench box Slot 13"));
    // no slots, no parameter
    let (commands, _) = build(&torsion(json!({}))).unwrap();
    assert!(commands
        .iter()
        .all(|c| c.1["name"] != "Bench_box_opening_margin"));
}

#[test]
fn a_sled_takes_a_much_lower_front_than_a_box_drawer() {
    // #393: a sled's least front is its bottom and 5 mm under and over it, 28 mm with the 18 mm
    // bottom; its bottom stands 5 mm over the front's lower edge (the lowest one over an overlay
    // cabinet's bottom panel), its own groove round its tongue
    let two = json!([{"front": 240, "kind": "box"}, {"front": 28, "kind": "sled"}]);
    let (commands, _) = build(&stacked(two, json!({}))).unwrap();
    let front = named(&commands, "Cabinet Drawer 2 Front")["corner"][2]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        named(&commands, "Cabinet Drawer 2 Bottom")["corner"][2],
        format!("{front} + 5 mm")
    );
    let lower = stacked(
        json!([{"front": 240, "kind": "box"}, {"front": 27, "kind": "sled"}]),
        json!({}),
    );
    assert!(checked(&lower)
        .unwrap_err()
        .starts_with("a sled's front must be at least 28 mm"));
    // at the bottom of an overlay cabinet it clears the bottom panel: 18 + 1 - 2 under it
    let lowest = stacked(json!([{"front": 28, "kind": "sled"}]), json!({}));
    assert!(checked(&lowest)
        .unwrap_err()
        .starts_with("a sled's front must be at least 40 mm"));
    // on a 40 mm pitch one pitch (38) holds a sled: its tongue in the slot's groove, 6 mm under
    // the front's top
    let p = json!({"slide_type": "wood", "runner_pitch": 40, "height": 720, "plinth": 0,
        "shelves": 0, "drawer_stack": [{"front": 118, "kind": "box"}, {"front": 20, "kind": "sled"}]});
    let (_, summary) = build(&p).unwrap();
    assert_eq!(
        summary["drawer_stack"][1],
        json!({"front": 38.0, "kind": "sled"})
    );
    // the fit shrinks a sled to its own least, not a box drawer's
    let fit = input::fit(
        &[240.0, 140.0],
        240.0 + 2.0 + 28.0 + 4.0,
        2.0,
        &[102.0, 28.0],
        false,
        0.0,
    );
    assert_eq!(fit.unwrap(), [240.0, 28.0]);
}

#[test]
fn a_runner_pitch_keeps_its_rules_without_drawers_and_in_inches() {
    // #259: an empty carcass with grooves checks the groove against its boards
    let thin = json!({"thickness": 6, "back_thickness": 6, "shelves": 0, "slide_type": "wood",
        "runner_pitch": 64});
    assert!(checked(&thin)
        .unwrap_err()
        .starts_with("the runner groove must be"));
    // a front saved to 1e-6 mm keeps its pitch count: 4 pitches of 70 less 2, a hair over
    let p = json!({"slide_type": "wood", "runner_pitch": 70, "height": 720, "plinth": 0,
        "shelves": 0, "drawer_stack": [{"front": 278.00005, "kind": "box"}]});
    let (_, summary) = build(&p).unwrap();
    assert_eq!(summary["drawer_stack"][0]["front"], 278.0);
}

#[test]
fn a_blind_side_is_closed_by_a_panel_and_the_doors_take_the_rest() {
    // Auto: the blind width follows the depth, no parameter of its own (#461)
    let p = json!({"width": 1200, "blind": "left", "doors": 1});
    let (commands, _) = build(&p).unwrap();
    assert!(!has(&commands, "Cabinet_blind_width"));
    let blind = "(Cabinet_depth + 75 mm)";
    let panel = named(&commands, "Cabinet Blind panel L");
    assert_eq!(panel["length"], blind);
    // in the door's plane, its face flush with the door's
    assert_eq!(
        panel["corner"][1],
        named(&commands, "Cabinet Door")["corner"][1]
    );
    assert_eq!(panel["height"], named(&commands, "Cabinet Door")["height"]);
    let door = named(&commands, "Cabinet Door");
    assert_eq!(
        door["length"],
        format!("(((Cabinet_width - {blind}) - 2*0 mm - 2*Cabinet_reveal - 0*Cabinet_reveal) / 1)")
    );
    // hinged on its left: the plates go into the stile behind the gap, with half overlay hinges
    assert!(has(&commands, "Cabinet Door hinge cup 1 (half overlay)"));
    assert!(has(&commands, "Cabinet Blind stile L"));
    assert!(has(&commands, "Cabinet Blind stile L hinge plate 1.1"));
    assert!(!has(&commands, "Cabinet Side L hinge plate 1.1"));
    // the shelf stands behind the stile
    let shelf = named(&commands, "Cabinet Shelf 1");
    assert_eq!(shelf["corner"][1], "62 mm - Cabinet_depth/2");
    // hinged on the other side: no stile, and the shelf as on any cabinet
    let p = json!({"width": 1200, "blind": "left", "doors": 1, "door_hinge": "right"});
    let (commands, _) = build(&p).unwrap();
    assert!(!has(&commands, "Cabinet Blind stile L"));
    assert!(has(&commands, "Cabinet Side R hinge plate 1.1"));
    assert_eq!(
        named(&commands, "Cabinet Shelf 1")["corner"][1],
        "0 mm - Cabinet_depth/2"
    );
}

#[test]
fn both_ends_blind_at_a_width_of_their_own() {
    let p = json!({"unit": "in", "width": 1651, "height": 762, "depth": 558.8, "thickness": 19.05,
                   "back_thickness": 6.35, "blind": "both", "blind_width": 381, "doors": 2});
    let input = input::read(&Kit::new(&p).unwrap(), &p).unwrap();
    assert_eq!(input.blind_w, 15.0 * 25.4);
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_blind_width")["expression"],
        "15 in"
    );
    for side in ["L", "R"] {
        assert!(has(&commands, &format!("Cabinet Blind panel {side}")));
        assert!(has(
            &commands,
            &format!("Cabinet Blind stile {side} hinge plate 1.1")
        ));
        assert!(!has(
            &commands,
            &format!("Cabinet Side {side} hinge plate 1.1")
        ));
    }
    assert_eq!(
        named(&commands, "Cabinet Door L")["length"],
        "(((Cabinet_width - 2*Cabinet_blind_width) - 2*0 mm - 2*Cabinet_reveal - 1*Cabinet_reveal) / 2)"
    );
    // back to Auto on an edit: the parameter goes to 0, as the drawer front height's
    let mut p = p;
    p["blind_width"] = json!(0);
    p["width"] = json!(2032);
    p["_existing"] = json!({"blind_width": 381.0});
    let (commands, _) = build(&p).unwrap();
    let change = (commands.iter())
        .find(|c| c.0 == "parameters.change" && c.1.to_string().contains("Cabinet_blind_width"));
    assert!(change.unwrap().1.to_string().contains("\"0 in\""));
}

#[test]
fn a_blind_panel_is_joined_by_the_insides_method() {
    let base = json!({"width": 1200, "blind": "left", "doors": 1});
    for method in ["dowels", "confirmat", "screws", "cam", "pocket", "biscuit"] {
        // overlay, the panel is in front of the carcass: only the stile is joined into it
        let overlay: &[&str] = &["Bottom Blind stile L", "Top Blind stile L"];
        let inset: &[&str] = &[
            "Side L Blind panel L",
            "Bottom Blind panel L",
            "Top Blind panel L",
            "Blind panel L Blind stile L",
        ];
        for (fronts, joints) in [("overlay", overlay), ("inset", inset)] {
            let mut p = base.clone();
            p["joints_inner"] = json!(method);
            p["biscuit"] = json!("10"); // the default #20 is longer than the stile
            p["fronts"] = json!(fronts);
            let (commands, _) = build(&p).unwrap();
            for joint in joints {
                let name = format!("Cabinet joint {joint}");
                assert!(
                    commands
                        .iter()
                        .any(|c| c.1["name"].as_str().is_some_and(|n| n.starts_with(&name))),
                    "{method}: {joint}"
                );
            }
        }
    }
    // in a dado, inset, the panel reaches into the side, the stile into the panel
    let mut p = base.clone();
    p["fronts"] = json!("inset");
    p["joints_inner"] = json!("dado");
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Blind panel L")["length"],
        "(Cabinet_depth + 75 mm) + Cabinet_dado_depth"
    );
    assert_eq!(
        named(&commands, "Cabinet Blind stile L")["width"],
        "60 mm + Cabinet_dado_depth"
    );
    // overlay, the stile into the bottom and the top
    let mut p = base;
    p["joints_inner"] = json!("dado");
    let (commands, _) = build(&p).unwrap();
    let high = named(&commands, "Cabinet Blind stile L")["height"].to_string();
    assert!(high.contains("2*Cabinet_dado_depth"), "{high}");
}

#[test]
fn what_a_blind_side_refuses() {
    let why = |p: Value| build(&p).unwrap_err();
    // Auto on the default width leaves nothing for the doors
    let said = why(json!({"blind": "right", "doors": 1}));
    assert!(said.contains("635 mm a side, leaves 0 mm"), "{said}");
    assert_eq!(crate::settings::problem(&said, false).0, "blind_width");
    let said = why(json!({"width": 1200, "blind": "left", "drawers": 2}));
    assert_eq!(crate::settings::problem(&said, false).0, "blind");
    assert!(why(json!({"width": 1800, "blind": "left", "dividers": 1})).contains("dividers"));
    assert!(why(json!({"width": 1200, "blind": "left", "blind_width": 40})).contains("50 mm more"));
    assert!(why(
        json!({"width": 1200, "depth": 170, "back_thickness": 18, "blind": "left", "doors": 1})
    )
    .contains("shallow"));
    assert!(why(json!({"width": 1200, "blind": "top"})).contains("blind must be"));
    // a stale blind width on a cabinet with no blind side is not used
    assert!(build(&json!({"blind": "none", "blind_width": 5000})).is_ok());
}

#[test]
fn a_thick_panel_takes_no_door_hinged_behind_it() {
    let p = |t: f64| json!({"width": 1200, "blind": "left", "doors": 1, "thickness": t});
    let said = build(&p(32.0)).unwrap_err();
    assert!(said.contains("30 mm or less"), "{said}");
    assert!(build(&p(30.0)).is_ok());
}

#[test]
fn a_biscuit_longer_than_the_blind_stile_is_refused() {
    let p = |biscuit: &str| json!({"width": 1200, "blind": "left", "doors": 1, "joints_inner": "biscuit", "biscuit": biscuit});
    let said = build(&p("20")).unwrap_err();
    assert!(said.contains("the blind stile"), "{said}");
    assert!(build(&p("10")).is_ok());
}

#[test]
fn a_door_can_hinge_on_the_blind_panel() {
    let base = json!({"width": 1200, "blind": "left", "doors": 1, "blind_hinge": "panel"});
    let with = |more: Value| {
        let mut p = base.clone();
        (p.as_object_mut().unwrap()).extend(more.as_object().unwrap().clone());
        build(&p)
    };
    let (commands, _) = with(json!({})).unwrap();
    assert!(!has(&commands, "Cabinet Blind stile L"));
    let blind = "(Cabinet_depth + 75 mm)";
    assert_eq!(named(&commands, "Cabinet Blind panel L")["length"], blind);
    // its cups are a blind corner hinge's, without the model, and the plate's screws go into the
    // panel's back, 21.5 mm from its end
    assert!(has(&commands, "Cabinet Door hinge cup 1 (blind corner)"));
    let copied = |commands: &Commands| commands.iter().any(|c| c.0 == "occurrence.copy");
    assert!(!copied(&commands));
    let plate = named(&commands, "Cabinet Blind panel L hinge plate 1.1").to_string();
    assert!(plate.contains(&format!("{blind} - 21.5 mm")), "{plate}");
    assert_eq!(
        named(&commands, "Cabinet Shelf 1")["corner"][1],
        "30 mm - Cabinet_depth/2"
    );
    // inset, beside the panel, which is in the opening
    let (commands, _) = with(json!({"fronts": "inset"})).unwrap();
    let plate = named(&commands, "Cabinet Blind panel L hinge plate 1.1").to_string();
    assert!(
        plate.contains(&format!("Cabinet_thickness + {blind} - 21.5 mm")),
        "{plate}"
    );
    // hinged on the other side it is on the side, with the usual hinges
    let (commands, _) = with(json!({"door_hinge": "right"})).unwrap();
    assert!(has(&commands, "Cabinet Side R hinge plate 1.1") && copied(&commands));
    assert!(!has(&commands, "Cabinet Blind panel L hinge plate 1.1"));
    assert!(has(&commands, "Cabinet Door hinge cup 1"));
    // a pair between two blind ends
    let (commands, _) = with(json!({"width": 1800, "blind": "both", "doors": 2})).unwrap();
    for side in ["L", "R"] {
        assert!(has(
            &commands,
            &format!("Cabinet Blind panel {side} hinge plate 2.2")
        ));
    }
    // what the hinge does not take
    let said = with(json!({"thickness": 25})).unwrap_err();
    assert_eq!(
        crate::settings::problem(&said, false).0,
        "thickness",
        "{said}"
    );
    let said = with(json!({"blind_width": 80})).unwrap_err();
    assert_eq!(
        crate::settings::problem(&said, false).0,
        "blind_width",
        "{said}"
    );
    let said = with(json!({"fronts": "inset", "reveal": 6})).unwrap_err();
    assert_eq!(crate::settings::problem(&said, false).0, "reveal", "{said}");
    assert!(with(json!({"blind_hinge": "divider"})).is_err());
}

/// The hand hole's commands on `part`: the sketch's plane origin, the slot and the cut.
fn hand_hole<'a>(commands: &'a [(&str, Value)], part: &str) -> [&'a Value; 3] {
    let name = format!("Cabinet {part} hand hole");
    let at = |id: &str, name: &str| {
        let found = commands
            .iter()
            .position(|c| c.0 == id && c.1["name"] == name);
        found.unwrap_or_else(|| panic!("no {id} {name}"))
    };
    let sketch = at("sketch.create", &format!("{name} sketch"));
    [
        &commands[sketch].1["plane"]["origin"],
        &commands[sketch + 1].1,
        &commands[at("solid.extrude", &name)].1,
    ]
}

#[test]
fn a_hand_hole_is_a_slot_through_the_front() {
    let p = json!({"drawers": 2, "handles": "hand"});
    let (commands, _) = build(&p).unwrap();
    let [origin, line, cut] = hand_hole(&commands, "Drawer 1 Front");
    // auto on a drawer: a whole slot 25 mm below the top edge
    let z = origin[2].as_str().unwrap();
    assert!(z.ends_with("- 25 mm - Cabinet_hole_height/2"), "{z}");
    // two lines and two arcs a drawer
    assert_eq!(count(&commands, "sketch.line"), 4);
    assert_eq!(count(&commands, "sketch.arc.center_point"), 4);
    assert_eq!(line["points"][0][1], "Cabinet_hole_height/2");
    // a narrow front shortens it: 30 mm of front stay on each side
    let end = line["points"][1][0].as_str().unwrap();
    assert!(end.starts_with("(min(Cabinet_hole_length, "), "{end}");
    assert!(end.contains(" - 60 mm) - Cabinet_hole_height)/2"), "{end}");
    assert_eq!(cut["operation"], "cut");
    assert_eq!(cut["targets"], json!(["Cabinet Drawer 1 Front"]));
    // no screw holes, so no handle in the hardware
    assert!(!commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet Drawer 1 Front handle 1"));
}

#[test]
fn the_hand_hole_goes_by_the_handle_position() {
    let z = |position: &str| {
        let p = json!({"doors": 1, "door_handles": "hand", "handle_position": position});
        let (commands, _) = build(&p).unwrap();
        let [origin, ..] = hand_hole(&commands, "Door");
        origin[2].as_str().unwrap().to_string()
    };
    assert!(
        z("top").ends_with(" - 25 mm - Cabinet_hole_height/2"),
        "{}",
        z("top")
    );
    assert!(
        z("bottom").ends_with(" + 25 mm + Cabinet_hole_height/2"),
        "{}",
        z("bottom")
    );
    // the edges: the slot is centred on the door's own top or bottom, so half of it cuts
    let (top, bottom) = (z("top edge"), z("bottom edge"));
    assert_eq!(z("top"), format!("{top} - 25 mm - Cabinet_hole_height/2"));
    assert_eq!(
        z("bottom"),
        format!("{bottom} + 25 mm + Cabinet_hole_height/2")
    );
    // a door's auto is the middle
    assert_eq!(z("auto"), z("middle"));
    assert!(
        z("middle").starts_with(&format!("{bottom} + (")),
        "{}",
        z("middle")
    );
    // every other handle takes the two edges as top and bottom
    let knob = |position: &str| {
        let p = json!({"doors": 1, "door_handles": "knob", "handle_position": position});
        let (commands, _) = build(&p).unwrap();
        let hole = commands
            .iter()
            .find(|c| c.1["name"] == "Cabinet Door handle 1");
        hole.unwrap().1["base"][2].clone()
    };
    assert_eq!(knob("top edge"), knob("top"));
    assert_eq!(knob("bottom edge"), knob("bottom"));
}

#[test]
fn a_hand_hole_radius_makes_a_rounded_rectangle() {
    let p = |radius: f64| json!({"doors": 1, "door_handles": "hand", "hole_radius": radius});
    let drawn = |radius: f64| {
        let (commands, _) = build(&p(radius)).unwrap();
        [
            count(&commands, "sketch.line"),
            count(&commands, "sketch.arc.center_point"),
        ]
    };
    assert_eq!(drawn(5.0), [4, 4]);
    // half the height or more is fully round: two lines and two arcs
    for radius in [0.0, 15.0, 40.0] {
        assert_eq!(drawn(radius), [2, 2], "{radius}");
    }
}

#[test]
fn what_a_hand_hole_refuses() {
    let why = |p: Value| build(&p).unwrap_err();
    let low = "Hand hole: the front is too low for the slot; pick Top edge or Bottom edge";
    // three drawers in 330 mm: fronts of about 107 mm, and an 80 mm slot 25 down needs 115
    let mut tall = json!({"drawers": 3, "height": 330, "plinth": 0, "handles": "hand"});
    tall["hole_height"] = json!(80);
    assert_eq!(why(tall.clone()), low);
    tall["handle_position"] = json!("top edge");
    build(&tall).unwrap();
    let framed = "Hand hole: a Shaker front takes it at Top edge or Bottom edge only";
    for style in ["shaker", "glass"] {
        let mut p = json!({"doors": 1, "door_handles": "hand", "front_style": style});
        assert_eq!(why(p.clone()), framed);
        p["handle_position"] = json!("bottom edge");
        let (commands, _) = build(&p).unwrap();
        // the notch is cut in every board of the frame it reaches
        let [.., cut] = hand_hole(&commands, "Door");
        assert!(cut["targets"].as_array().unwrap().len() > 1);
    }
    let p = json!({"doors": 1, "door_handles": "hand", "hole_length": 40, "hole_height": 40});
    assert_eq!(why(p), "the hand hole length must be more than its height");
}

#[test]
fn a_hand_hole_is_checked_against_each_compartments_inset_door() {
    // three inset doors on two double-counted boards: each 134 mm, not the 150 the front splits
    // into, so an 80 mm slot would shorten to under its height
    let mut p = json!({"width": 494, "thickness": 18, "dividers": 2, "doors": 3, "fronts": "inset",
                       "door_handles": "hand", "hole_height": 80});
    let narrow = "Hand hole: the front is too narrow for the slot";
    assert_eq!(build(&p).unwrap_err(), narrow);
    p["hole_height"] = json!(60);
    build(&p).unwrap();
}

/// The worked example of #473.
fn pocket_doors(more: Value) -> Value {
    let mut p = json!({"width": 900, "height": 720, "depth": 560, "doors": 2, "reveal": 3,
        "shelves": 1, "shelf_pins": true, "fronts": "pocket"});
    for (key, value) in more.as_object().unwrap() {
        p[key] = value.clone();
    }
    p
}

/// An expression of the example's sizes, in mm.
fn example_mm(expression: &Value) -> f64 {
    let mut text = expression.as_str().unwrap().replace(" mm", "");
    for (name, value) in [
        ("Cabinet_width", "900"),
        ("Cabinet_height", "720"),
        ("Cabinet_depth", "560"),
        ("Cabinet_back_thickness", "6"),
        ("Cabinet_thickness", "18"),
        ("Cabinet_reveal", "3"),
        ("HW_pocket_cup_inset", "33"),
        ("HW_pocket", "63.5"),
    ] {
        text = text.replace(name, value);
    }
    fn sum(s: &mut std::iter::Peekable<std::str::Chars>) -> f64 {
        let mut total = product(s);
        while let Some(op @ ('+' | '-')) = s.peek().copied() {
            s.next();
            let next = product(s);
            total += if op == '+' { next } else { -next };
        }
        total
    }
    fn product(s: &mut std::iter::Peekable<std::str::Chars>) -> f64 {
        let mut total = atom(s);
        while let Some(op @ ('*' | '/')) = s.peek().copied() {
            s.next();
            let next = atom(s);
            total = if op == '*' {
                total * next
            } else {
                total / next
            };
        }
        total
    }
    fn atom(s: &mut std::iter::Peekable<std::str::Chars>) -> f64 {
        if s.peek() == Some(&'(') {
            s.next();
            let inside = sum(s);
            assert_eq!(s.next(), Some(')'));
            return inside;
        }
        if s.peek() == Some(&'-') {
            s.next();
            return -atom(s);
        }
        let mut number = String::new();
        while let Some(c) = s.peek().filter(|c| c.is_ascii_digit() || **c == '.') {
            number.push(*c);
            s.next();
        }
        number.parse().unwrap()
    }
    let text: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    (sum(&mut text.chars().peekable()) * 1000.0).round() / 1000.0
}

/// A board's corner from the front left bottom one, and its size.
fn example_board(commands: &Commands, name: &str) -> [f64; 6] {
    let args = &(commands.iter())
        .find(|c| c.0 == "solid.box" && c.1["name"] == name)
        .unwrap_or_else(|| panic!("no {name}"))
        .1;
    let at = |i: usize| example_mm(&args["corner"][i]);
    [
        at(0) + 450.0,
        at(1) + 280.0,
        at(2),
        example_mm(&args["length"]),
        example_mm(&args["width"]),
        example_mm(&args["height"]),
    ]
}

fn slide_limits(commands: &Commands) -> Vec<f64> {
    (commands.iter())
        .filter(|c| c.0 == "joint.limits")
        .filter(|c| c.1["joint"].as_str().unwrap().ends_with(" Carrier slide"))
        .map(|c| (c.1["max"].as_f64().unwrap() * 10.0).round() / 10.0)
        .collect()
}

#[test]
fn pocket_doors_go_between_the_sides_and_their_walls() {
    let (commands, summary) = build(&pocket_doors(json!({}))).unwrap();
    // overlay at the sides, inside the bottom and the top, which they slide in between
    let door = example_board(&commands, "Cabinet Door L");
    assert_eq!(door, [3.0, -21.0, 21.0, 445.5, 18.0, 678.0]);
    let walls = ["L", "R"].map(|k| example_board(&commands, &format!("Cabinet Pocket {k}")));
    assert_eq!(walls[0], [66.5, 0.0, 18.0, 18.0, 542.0, 684.0]);
    assert_eq!(walls[1], [815.5, 0.0, 18.0, 18.0, 542.0, 684.0]);
    // the shelf between the walls
    let shelf = (commands.iter()).find(|c| c.1["name"] == "Cabinet Shelf 1");
    let shelf = &shelf.unwrap().1;
    assert_eq!(example_mm(&shelf["length"]), 731.0);
    assert_eq!(example_mm(&shelf["corner"][0]) + 450.0, 84.5);
    assert_eq!(summary["inner"]["width"], 731.0);
    // four screw holes a slide, the slides level with the middles of the hinge pairs
    let holes = |start: &str| -> Vec<[f64; 3]> {
        (commands.iter())
            .filter(|c| c.0 == "solid.cylinder")
            .filter(|c| c.1["name"].as_str().unwrap().starts_with(start))
            .map(|c| {
                let at = [0, 1, 2].map(|i| example_mm(&c.1["base"][i]));
                [at[0] + 450.0, at[1] + 280.0, at[2]].map(|v| (v * 1000.0).round() / 1000.0)
            })
            .collect()
    };
    let slides = holes("Cabinet Pocket L slide ");
    let row = [28.7, 147.0, 373.775, 497.675];
    let expected: Vec<[f64; 3]> = [203.0, 517.0]
        .iter()
        .flat_map(|z| row.map(|y| [66.5, y, *z]))
        .collect();
    assert_eq!(slides, expected);
    assert!(commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet Pocket L slide 1.1 (20 in, shaft 455 mm)"));
    let cups: Vec<f64> = holes("Cabinet Door L hinge cup ")
        .iter()
        .map(|c| c[2])
        .collect();
    assert_eq!(cups, [91.0, 315.0, 405.0, 629.0]);
    assert_eq!((cups[0] + cups[1]) / 2.0, slides[0][2]);
    assert_eq!((cups[2] + cups[3]) / 2.0, slides[4][2]);
    assert_eq!(holes("Cabinet Door R hinge cup ")[0][0], 897.0 - 33.0);
    // nothing in the sides: the hinges and the shelf pins are on the pocket walls
    let names: Vec<&str> = commands
        .iter()
        .filter_map(|c| c.1["name"].as_str())
        .collect();
    assert!(!names.iter().any(|n| n.contains("hinge plate")));
    assert!(names.contains(&"Cabinet Pocket L pins") && !names.contains(&"Cabinet Side L pins"));
    // 22 mm from where the open door stands before the front, then in: 39.1 mm proud of it
    assert_eq!(slide_limits(&commands), [428.4, 428.4]);
    // each door turns a quarter on its carrier, whatever Hinge opening says
    let turns = (commands.iter())
        .filter(|c| c.0 == "joint.limits" && c.1["joint"].as_str().unwrap().ends_with(" hinge"))
        .map(|c| c.1["max"].as_f64().unwrap());
    assert_eq!(turns.collect::<Vec<_>>(), [90.0, 90.0]);
    let hinge = (commands.iter()).find(|c| c.1["name"] == "Cabinet Door L hinge");
    assert_eq!(
        hinge.unwrap().1["a"]["occurrence"],
        "Cabinet Door L Carrier:1"
    );
}

#[test]
fn pocket_doors_ignore_the_hinge_item_and_real_hinge() {
    let (plain, _) = build(&pocket_doors(json!({}))).unwrap();
    // a cup too deep for the boards on an ordinary door, and Real hinge
    let (commands, summary) = build(&pocket_doors(json!({
        "hinge_motion": "real",
        "_items": {"hinge": {"name": "Deep", "cup_d": 35.0, "cup_depth": 25.0}},
    })))
    .unwrap();
    assert_eq!(commands, plain);
    assert!(summary.get("hinge_motion").is_none(), "{summary}");
}

#[test]
fn a_hinge_items_plate_depth_moves_no_pocket_wall_strip() {
    let hinged = |plate_d: f64, depth: f64, fronts: &str| {
        build(&pocket_doors(json!({
            "shelf_support": "strips", "depth": depth, "fronts": fronts,
            "_items": {"hinge": hinge_item("Mine", json!({"plate_d": plate_d}))},
        })))
        .map(|built| built.0)
    };
    assert_eq!(hinged(20.0, 560.0, "pocket"), hinged(60.0, 560.0, "pocket"));
    assert!(hinged(60.0, 560.0, "pocket").is_ok());
    // an overlay door's strips still stand behind its own plate
    assert_ne!(
        hinged(20.0, 560.0, "overlay"),
        hinged(60.0, 560.0, "overlay")
    );
}

#[test]
fn a_pocket_door_with_a_handle_stops_before_it() {
    // a pull: 445.5 - 50 - 15 in, 65 mm proud; a grip edge and a hand hole go all the way
    for (handles, travel) in [
        ("pull", 402.5),
        ("knob", 402.5),
        ("grip", 428.4),
        ("groove", 428.4),
        ("hand", 428.4),
    ] {
        let p = pocket_doors(json!({"door_handles": handles}));
        let (commands, _) = build(&p).unwrap();
        assert_eq!(slide_limits(&commands), [travel, travel], "{handles}");
    }
    // deep enough to hide the door: level with the cabinet's front, 445.5 in
    let (commands, _) = build(&pocket_doors(json!({"depth": 700}))).unwrap();
    assert_eq!(slide_limits(&commands), [467.5, 467.5]);
    assert!(commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet Pocket L slide 1.1 (22 in, shaft 455 mm)"));
}

#[test]
fn one_pocket_door_has_one_wall_on_its_hinge_side() {
    for (hinge, wall, other, x) in [("left", "L", "R", 84.5), ("right", "R", "L", 18.0)] {
        for pins in [true, false] {
            let p = pocket_doors(
                json!({"doors": 1, "width": 500, "door_hinge": hinge, "shelf_pins": pins, "joints_inner": "dowels"}),
            );
            let (commands, summary) = build(&p).unwrap();
            let bodies = summary["bodies"].to_string();
            assert!(bodies.contains(&format!("Cabinet Pocket {wall}\"")));
            assert!(!bodies.contains(&format!("Cabinet Pocket {other}\"")));
            assert_eq!(summary["inner"]["width"], 500.0 - 18.0 - 84.5);
            let shelf = commands.iter().find(|c| c.1["name"] == "Cabinet Shelf 1");
            let corner = shelf.unwrap().1["corner"][0].clone();
            assert_eq!(example_mm(&corner) + 450.0, x);
            // the shelf's joints and pins are in the wall and the other side
            let all = json!(commands).to_string();
            let on = |board: &str| all.contains(&format!("Cabinet {board} pins"));
            assert_eq!(on(&format!("Pocket {wall}")), pins);
            assert_eq!(on(&format!("Side {other}")), pins);
            assert!(!on(&format!("Side {wall}")));
            let joint = |board: &str| all.contains(&format!("joint {board} Shelf 1"));
            assert_eq!(joint(&format!("Pocket {wall}")), !pins);
            assert!(!joint(&format!("Side {wall}")));
        }
    }
}

#[test]
fn pocket_doors_refuse_what_they_do_not_fit() {
    for (more, message) in [
        (json!({"drawers": 1}), "pocket doors take no drawers yet: set Drawers to 0, or Fronts to Overlay"),
        (json!({"dividers": 1}), "pocket doors take no dividers yet: set Dividers to 0, or Fronts to Overlay"),
        (json!({"blind": "left", "width": 1500}), "pocket doors take no blind side yet: set Blind side to None, or Fronts to Overlay"),
        (json!({"doors": 0}), "pocket doors need Doors 1 or 2"),
        (json!({"doors": 1}), "a pocket door must be higher than it is wide: this one is 894 mm x 678 mm"),
        (json!({"depth": 332}), "pocket doors need a cabinet at least 333 mm deep"),
        (json!({"thickness": 16}), "pocket doors need boards of 18 to 19.1 mm"),
        (json!({"thickness": 20}), "pocket doors need boards of 18 to 19.1 mm"),
        (json!({"reveal": 1.5}), "pocket doors need a Reveal of 2 mm or more"),
        (json!({"height": 2000, "width": 1400}), "a pocket door is at most 660 mm wide: this one is 695.5 mm x 1958 mm"),
        (json!({"front_style": "glass"}), "a pocket door's hinge cups would cut into its glass: set Frame width in Woodwork settings to 61 mm or more"),
        (json!({"height": 640}), "a pocket door's height must be 641 to 1829 mm: this one is 445.5 mm x 598 mm"),
        (json!({"height": 1880}), "a pocket door's height must be 641 to 1829 mm: this one is 445.5 mm x 1838 mm"),
        // KV's 24 in door: its inner hinge cups would run into each other
        (json!({"height": 650, "reveal": 2}), "a pocket door's height must be 641 to 1829 mm: this one is 447 mm x 610 mm"),
        // the door as built, a grip gap lower than its opening
        (json!({"height": 720, "door_handles": "grip", "grip_gap": 37.5}), "a pocket door's height must be 641 to 1829 mm: this one is 445.5 mm x 640.5 mm"),
        (json!({"height": 700, "width": 656, "doors": 1, "door_handles": "grip"}), "a pocket door must be higher than it is wide: this one is 650 mm x 638 mm"),
        (json!({"height": 900, "door_handles": "grip", "grip_gap": 38}), "the grip gap must be 37 mm or less with pocket doors: a hinge cup would come too close to the door's edge"),
    ] {
        assert_eq!(build(&pocket_doors(more)).unwrap_err(), message);
    }
    assert!(build(&pocket_doors(json!({"depth": 333}))).is_ok());
    assert!(build(&pocket_doors(json!({"thickness": 19.05, "reveal": 2}))).is_ok());
    assert!(build(&pocket_doors(
        json!({"door_handles": "grip", "grip_gap": 37})
    ))
    .is_ok());
    assert!(build(&pocket_doors(json!({"height": 683}))).is_ok()); // a 641 mm door
}

#[test]
fn a_framed_pocket_doors_cups_are_in_its_stile_alone() {
    // 40 mm wide, 33 in: they reach the edge a 60 mm frame's panel has in its groove
    let (commands, _) = build(&pocket_doors(json!({"front_style": "shaker"}))).unwrap();
    let targets: Vec<_> = (commands.iter())
        .filter(|c| c.0 == "solid.cylinder")
        .filter(|c| {
            c.1["name"]
                .as_str()
                .unwrap()
                .starts_with("Cabinet Door L hinge cup ")
        })
        .map(|c| c.1["targets"].clone())
        .collect();
    assert_eq!(targets, vec![json!(["Cabinet Door L"]); 4]);
    let glass = json!({"front_style": "glass", "frame_width": 61});
    assert!(build(&pocket_doors(glass)).is_ok());
}

#[test]
fn pocket_walls_carry_the_shelf_strips() {
    let strips = json!({"shelf_pins": true, "shelf_support": "strips"});
    let one = json!({"doors": 1, "width": 500, "shelf_pins": true, "shelf_support": "strips"});
    for (more, with, without) in [
        (strips, ["Pocket L", "Pocket R"], ["Side L", "Side R"]),
        (one, ["Pocket L", "Side R"], ["Side L", "Pocket R"]),
    ] {
        let (commands, _) = build(&pocket_doors(more)).unwrap();
        let all = json!(commands).to_string();
        let dado = |board: &str| all.contains(&format!("Cabinet {board} pilaster dado front"));
        assert!(with.iter().all(|b| dado(b)), "{with:?}");
        assert!(!without.iter().any(|b| dado(b)), "{without:?}");
    }
}

#[test]
fn recessed_box_plinth_sides_reach_the_rear_boards_outside_edge() {
    // #440: four boards, the front and the sides mitred; the sides run to the rear board's
    // outside face, not to its inside one.
    let (commands, summary) = build(&json!({"plinth": 100, "plinth_type": "box"})).unwrap();
    let names: Vec<_> = commands
        .iter()
        .filter_map(|c| c.1["body_name"].as_str())
        .collect();
    for side in ["front", "left", "right", "rear"] {
        assert!(
            names.contains(&format!("Cabinet Plinth {side}").as_str()),
            "{side}"
        );
    }
    assert!(!names.contains(&"Cabinet Plinth"));
    // the sketches' outlines, a plan polygon each
    let lines: Vec<&Value> = commands
        .iter()
        .filter(|c| c.0 == "sketch.line")
        .map(|c| &c.1)
        .collect();
    assert_eq!(lines.len(), 3);
    let left = &lines[1]["points"];
    let rear = commands
        .iter()
        .find(|c| c.1["name"] == "Cabinet Plinth rear")
        .unwrap();
    // the side's rear corners are at the depth the rear board's outside face is at
    let depth = left[2][1].as_str().unwrap();
    assert_eq!(left[3][1], depth);
    assert_eq!(
        rear.1["corner"][1],
        format!("{depth} - Cabinet_thickness - Cabinet_depth/2")
    );
    assert_eq!(rear.1["length"], "Cabinet_width - 2*Cabinet_thickness");
    // the front mitres: the front board's inside corners are a thickness in and back
    let front = &lines[0]["points"];
    assert_eq!(front[3][0], "Cabinet_thickness");
    assert_eq!(front[3][1], "Cabinet_plinth_setback + Cabinet_thickness");
    assert_eq!(left[1], front[3]);
    // the sides stand on the plinth, as on legs, and the box is a body of the cabinet
    assert_eq!(summary["bodies"].as_array().unwrap().len(), 10);
    // a shallow one is refused
    assert!(build(&json!({"plinth": 100, "plinth_type": "box", "depth": 100})).is_err());
}

#[test]
fn the_recessed_box_rear_board_is_joined_into_the_side_boards() {
    // #440: dowels from Plinth left and right into its ends, none up from the bottom
    for back in ["groove", "rabbet", "overlay"] {
        let p = json!({"plinth": 100, "plinth_type": "box", "back": back, "joints": "dowels"});
        let (commands, _) = build(&p).unwrap();
        let said = |what: &str| commands.iter().any(|c| c.1.to_string().contains(what));
        for side in ["left", "right"] {
            let joint = format!("Cabinet joint Plinth {side} Plinth rear dowels");
            assert!(said(&joint), "{back}: {joint}");
        }
        assert!(!said("Bottom Plinth rear"), "{back}");
    }
    // no plinth, no depth check
    let shallow = build(&json!({"plinth_type": "box", "depth": 300, "plinth_setback": 250}));
    assert!(shallow.is_ok(), "{:?}", shallow.err());
}

#[test]
fn the_recessed_box_plinth_is_screwed_under_dado_and_finger_joints() {
    // #440: its boards do not reach into the face board, so a groove or fingers would be empty
    for method in ["dado", "finger"] {
        let p = json!({"plinth": 100, "plinth_type": "box", "joints": method});
        let (commands, summary) = build(&p).unwrap();
        let names: Vec<&str> = commands
            .iter()
            .filter_map(|c| c.1["name"].as_str())
            .collect();
        let plinth = |n: &&&str| n.contains("Plinth") && n.contains("joint");
        assert!(
            !names.iter().filter(plinth).any(|n| n.ends_with(method)),
            "{method}"
        );
        assert!(
            names.contains(&"Cabinet joint Plinth left Plinth rear screws"),
            "{method}"
        );
        assert!(
            names.contains(&"Cabinet joint Bottom Plinth front screws"),
            "{method}"
        );
        let rear = commands
            .iter()
            .find(|c| c.1["name"] == "Cabinet Plinth rear")
            .unwrap();
        assert_eq!(rear.1["length"], "Cabinet_width - 2*Cabinet_thickness");
        assert!(
            summary["message"].as_str().unwrap().contains("is screwed"),
            "{method}"
        );
    }
    // the carcass's own joints stay dado, and a box plinth with other joints says nothing
    let p = json!({"plinth": 100, "plinth_type": "box", "joints": "dado"});
    let (commands, _) = build(&p).unwrap();
    assert!(commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet joint Side L Bottom dado"));
    let (_, summary) =
        build(&json!({"plinth": 100, "plinth_type": "box", "joints": "dowels"})).unwrap();
    assert!(summary.get("message").is_none());
}

#[test]
fn a_low_recessed_box_plinth_refuses_a_biscuit_that_does_not_fit() {
    let low = json!({"plinth": 50, "plinth_type": "box", "joints": "biscuit", "biscuit": "20"});
    assert!(build(&low)
        .unwrap_err()
        .starts_with("that biscuit is too long for the plinth board"));
    assert!(build(
        &json!({"plinth": 64, "plinth_type": "box", "joints": "biscuit", "biscuit": "20"})
    )
    .is_ok());
}

#[test]
fn the_recessed_box_plinth_sides_are_pocket_screwed_up_into_the_carcass_sides() {
    // #440: a screw or confirmat from inside a carcass side into its end grain is undrivable
    for method in ["screws", "confirmat", "dado", "finger"] {
        let p = json!({"plinth": 100, "plinth_type": "box", "joints": method});
        let (commands, summary) = build(&p).unwrap();
        let names: Vec<&str> = commands
            .iter()
            .filter_map(|c| c.1["name"].as_str())
            .collect();
        for (side, board) in [("L", "left"), ("R", "right")] {
            let joint = format!("Cabinet joint Side {side} Plinth {board}");
            assert!(
                names.contains(&format!("{joint} pocket").as_str()),
                "{method} {joint}"
            );
            for wrong in ["screws", "confirmat", "confirmats"] {
                assert!(
                    !names
                        .iter()
                        .any(|n| n.starts_with(&joint) && n.contains(wrong)),
                    "{method} {wrong}"
                );
            }
        }
        assert!(summary["message"]
            .as_str()
            .unwrap()
            .contains("pocket screws up into the sides"));
    }
    // other joints keep their method: the rear board's ends, dowels all round
    let p = json!({"plinth": 100, "plinth_type": "box", "joints": "dowels"});
    let (commands, summary) = build(&p).unwrap();
    assert!(commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet joint Side L Plinth left dowels"));
    assert!(summary.get("message").is_none());
}

#[test]
fn the_recessed_box_plinth_needs_room_for_its_runs_and_labels_its_mitred_boards() {
    // thickness 18, depth 200: a set-back of 150 leaves under four panels; 128 just enough
    let box_plinth = |setback: f64, joints: &str| {
        let p = json!({"plinth": 100, "plinth_type": "box", "depth": 200, "plinth_setback": setback,
                       "joints": joints});
        build(&p).map(|_| ())
    };
    assert!(box_plinth(150.0, "none")
        .unwrap_err()
        .contains("recessed box plinth needs a depth"));
    assert!(box_plinth(128.0, "none").is_ok());
    // dowels: the side boards' run is 36 mm, under a row's room: one fastener in the middle
    assert!(box_plinth(128.0, "dowels").is_ok());
    assert!(box_plinth(50.0, "dowels").is_ok());
    // a narrow cabinet builds too (its front's run is 78 mm; bottom rails take no plinth, so
    // none to test there; the width minimum comes before a run too short for one fastener)
    for width in [150.0, 100.0] {
        let p = json!({"plinth": 100, "plinth_type": "box", "width": width, "joints": "dowels"});
        assert!(build(&p).is_ok(), "{width}");
    }
    // a biscuit's slot must fit a short run too: #20 is 62 mm, the front's run 28 mm
    let wide = |joints: &str, biscuit: &str| {
        let p = json!({"plinth": 100, "plinth_type": "box", "width": 100, "joints": joints,
                       "biscuit": biscuit});
        build(&p).map(|_| ())
    };
    let refused = wide("biscuit", "20").unwrap_err();
    assert!(
        refused.starts_with("that biscuit is too long for the plinth front board"),
        "{refused}"
    );
    assert!(wide("dowels", "20").is_ok());
    // every board of it has its label when labels are on, the mitred ones too
    let (commands, _) =
        build(&json!({"plinth": 100, "plinth_type": "box", "labels": true})).unwrap();
    for side in ["front", "left", "right", "rear"] {
        let label = format!("Cabinet Plinth {side} label");
        assert!(
            commands.iter().any(|c| c.1["name"] == label.as_str()),
            "{label}"
        );
    }
}

#[test]
fn a_drawer_with_no_front_shows_the_boxs_own_front() {
    // #433: no `Front` board; the box front is the face, drilled for the handle
    let none = json!({"drawers": 2, "drawer_front": "none", "handles": "pull"});
    let (commands, _) = build(&none).unwrap();
    let has = |name: &str| commands.iter().any(|c| c.1["name"] == name);
    assert!(!has("Cabinet Drawer 1 Front") && !has("Cabinet Drawer 2 Front"));
    assert!(has("Cabinet Drawer 1 Box front") && has("Cabinet Drawer 2 Box front"));
    // two pull holes through the box front, as deep as the box board is thick
    let holes: Vec<&Value> = (commands.iter())
        .filter(|c| {
            c.1["name"]
                .as_str()
                .is_some_and(|n| n.contains("Drawer 1 Box front handle"))
        })
        .map(|c| &c.1)
        .collect();
    assert!(holes.len() >= 2, "{holes:?}");
    assert!(
        holes
            .iter()
            .any(|h| h["height"] == "Cabinet_drawer_thickness"),
        "{holes:?}"
    );
    // the same cabinet with a separate front (and keys absent) keeps it
    let (separate, _) = build(&json!({"drawers": 2, "handles": "pull"})).unwrap();
    assert!(separate
        .iter()
        .any(|c| c.1["name"] == "Cabinet Drawer 1 Front"));
    // no grip edge, groove or tab into a plain box board, nor a bad choice
    for handles in ["grip", "groove", "tab"] {
        let p = json!({"drawers": 2, "drawer_front": "none", "handles": handles});
        assert!(build(&p).is_err(), "{handles}");
    }
    assert!(build(&json!({"drawers": 2, "drawer_front": "wrong"})).is_err());
}

#[test]
fn a_drawer_with_no_front_is_sized_by_the_boxs_own_front() {
    // #433: the pull and the hand hole must fit the box front, not the front a box would have
    let narrow = |front: &str| {
        let p = json!({"width": 220, "drawers": 1, "drawer_front": front, "handles": "pull"});
        build(&p).map(|_| ())
    };
    assert!(narrow("integrated").is_ok());
    assert!(narrow("none").unwrap_err().contains("too narrow for pulls"));
    let low = |front: &str| {
        let p = json!({"drawers": 6, "drawer_front": front, "handles": "hand",
                       "handle_position": "top", "hole_height": 40});
        build(&p).map(|_| ())
    };
    assert!(low("separate").is_ok(), "{:?}", low("separate"));
    assert!(
        low("none").unwrap_err().contains("too low"),
        "{:?}",
        low("none")
    );
    // on strip runners the box front is shorter (74.667 mm for six drawers, tests/test_drawers.py)
    let strips = |hole: f64| {
        let p = json!({"drawers": 6, "drawer_front": "none", "handles": "hand", "slide_type": "strips",
                       "handle_position": "top", "hole_height": hole});
        build(&p).map(|_| ())
    };
    assert!(strips(39.0).is_ok(), "{:?}", strips(39.0));
    assert!(strips(40.0).unwrap_err().contains("too low"));
}

#[test]
fn a_drawer_with_no_front_checks_each_face_by_what_it_is() {
    // #433: a short box front cannot hold a handle 40 mm from its edge
    let short = |at: &str| {
        let p = json!({"height": 106, "drawers": 1, "drawer_front": "none", "slide_type": "wood",
                       "drawer_bottom": 19, "handles": "knob", "handle_position": at});
        build(&p).map(|_| ())
    };
    assert!(short("top").unwrap_err().contains("box's front is too low"));
    assert!(short("bottom")
        .unwrap_err()
        .contains("box's front is too low"));
    assert!(short("middle").is_ok(), "{:?}", short("middle"));
    // finger-jointed corners: the pull's holes (a 5 mm hole at +-64) clear them from 157 mm
    let pulled = |width: f64, front: &str| {
        let p = json!({"width": width, "drawers": 1, "drawer_front": front, "handles": "pull",
                       "drawer_joints": "finger"});
        build(&p).map(|_| ())
    };
    assert!(pulled(215.0, "none")
        .unwrap_err()
        .contains("too narrow for pulls"));
    assert!(pulled(225.0, "none").is_ok());
    // a sled keeps its front: its hand hole and pull are checked on that, not a box face
    let stack = json!([{"front": 240, "kind": "box"}, {"front": 100, "kind": "sled"}]);
    let hand = json!({"drawer_stack": stack, "slide_type": "wood", "drawer_front": "none",
                      "handles": "hand", "handle_position": "top"});
    assert!(build(&hand).is_ok(), "{:?}", build(&hand).err());
    let sleds = json!([{"front": 200, "kind": "sled"}]);
    let pull = json!({"width": 180, "drawer_stack": sleds, "slide_type": "wood",
                      "drawer_front": "none", "handles": "pull"});
    assert!(build(&pull).is_ok(), "{:?}", build(&pull).err());
    // and keeps its Shaker frame, as under separate fronts
    let shaker = |front: &str| {
        let p = json!({"drawer_stack": [{"front": 240, "kind": "sled"}], "slide_type": "wood",
                       "front_style": "shaker", "drawer_front": front});
        let (commands, _) = build(&p).unwrap();
        commands
            .iter()
            .filter(|c| c.1.to_string().contains("Drawer 1 Front"))
            .count()
    };
    assert_eq!(shaker("none"), shaker("separate"));
    assert!(shaker("none") > 1);
    // a plain box face is not framed: a glass style's middle knob is fine on it
    let glass = json!({"drawers": 2, "drawer_front": "none", "front_style": "glass",
                       "handles": "knob", "handle_position": "middle"});
    assert!(build(&glass).is_ok(), "{:?}", build(&glass).err());
}

#[test]
fn a_hand_hole_is_cut_through_the_box_front_when_a_drawer_has_no_front() {
    // #433
    let p = json!({"drawers": 1, "drawer_front": "none", "handles": "hand"});
    let (commands, _) = build(&p).unwrap();
    let cut = named(&commands, "Cabinet Drawer 1 Box front hand hole");
    assert_eq!(cut["operation"], "cut");
    assert_eq!(cut["distance"], "Cabinet_drawer_thickness + 1 mm");
    assert!(!commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet Drawer 1 Front hand hole"));
}

#[test]
fn fifteen_millimetre_panels_take_doors_and_their_hinge_cups() {
    // #460: the 13 mm cup and a 2 mm skin: 15 mm is the least, 14 and 12 are refused
    let (commands, _) = build(&json!({"thickness": 15, "doors": 2})).unwrap();
    // the cups are cut `HW_cup_depth` (13 mm, from the shared parameters) deep: not through
    const { assert!(crate::fittings::CUP_DEPTH + 2.0 <= 15.0) };
    let cups = commands.iter().filter(|c| {
        c.1["name"]
            .as_str()
            .is_some_and(|n| n.contains("hinge cup"))
    });
    assert!(cups.clone().count() >= 2);
    assert!(cups.into_iter().all(|c| c.1["height"] == "HW_cup_depth"));
    for t in [14.0, 12.0] {
        let refused = build(&json!({"thickness": t, "doors": 2})).unwrap_err();
        assert!(
            refused.contains("needs doors 15 mm or thicker"),
            "{t} {refused}"
        );
    }
    assert!(build(&json!({"thickness": 12, "doors": 0})).is_ok());
}

/// #496: a cabinet that names no items (made before) builds as one with Woodwork's, found as a
/// run finds them; every number stays today's.
#[test]
fn a_cabinet_without_items_builds_as_one_with_woodworks() {
    let old = json!({"doors": 2, "drawers": 2, "shelf_pins": true, "plinth": 100,
        "plinth_type": "legs", "handles": "knob", "door_handles": "pull"});
    let mut named = old.clone();
    for (key, _, item, _) in crate::own::items::FIELDS {
        named[key] = json!(item);
    }
    named["slide_type"] = json!("slides");
    crate::own::items::resolve(&mut named, &[]).unwrap();
    assert_eq!(named["_items"]["hinge"]["cup_d"], 35.0);
    assert_eq!(build(&old).unwrap().0, build(&named).unwrap().0);
}

/// A Hinge item with Woodwork's measurements but those given (#497).
fn hinge_item(name: &str, sizes: Value) -> Value {
    let mut item = json!({"type": "Hinge", "name": name, "cup_d": 35.0, "cup_depth": 13.0,
        "boring": 5.0, "cup_from_end": 100.0, "plate_setback": 37.0, "plate_t": 8.5,
        "plate_d": 40.0, "plate_h": 48.0, "arm_l": 52.0});
    for (k, v) in sizes.as_object().into_iter().flatten() {
        item[k] = v.clone();
    }
    item
}

#[test]
fn the_hinge_item_sizes_the_cups_and_the_plate_holes() {
    // #497's worked example: a 720 x 600 one-door cabinet, a 26 mm cup 11 deep, 4 mm in
    let narrow = hinge_item(
        "Narrow",
        json!({"cup_d": 26.0, "cup_depth": 11.0, "boring": 4.0,
        "plate_setback": 40.0, "cup_from_end": 120.0}),
    );
    let p = json!({"doors": 1, "_items": {"hinge": narrow}});
    let (commands, _) = build(&p).unwrap();
    let cup = named(&commands, "Cabinet Door hinge cup 1");
    assert_eq!(
        (&cup["diameter"], &cup["height"]),
        (&json!("26 mm"), &json!("11 mm"))
    );
    // centred 17 mm in from the hinge edge, 120 mm from the door's ends (then on the grid)
    assert!(
        cup["base"][0].as_str().unwrap().contains("+ 17 mm"),
        "{}",
        cup["base"]
    );
    assert!(
        cup["base"][2].as_str().unwrap().contains("+ 120 mm"),
        "{}",
        cup["base"]
    );
    let plate = named(&commands, "Cabinet Side L hinge plate 1.1");
    assert!(
        plate["base"][1].as_str().unwrap().contains("+ 40 mm"),
        "{}",
        plate["base"]
    );
    // and its models are named by its sizes
    let models = crate::hardware::wanted(&commands);
    assert!(
        models.contains(&"HW hinge 26x11 p8.5x40x48 a52".to_string()),
        "{models:?}"
    );
    // Woodwork's hinge keeps the shared parameters, so Parameters still changes every cup
    let (commands, _) = build(&json!({"doors": 1})).unwrap();
    let cup = named(&commands, "Cabinet Door hinge cup 1");
    assert_eq!(
        (&cup["diameter"], &cup["height"]),
        (&json!("HW_cup_d"), &json!("HW_cup_depth"))
    );
    assert!(cup["base"][0].as_str().unwrap().contains("HW_cup_inset"));
    assert!(cup["base"][2].as_str().unwrap().contains("HW_cup_from_end"));
    assert!(crate::hardware::wanted(&commands).contains(&"HW hinge".to_string()));
}

#[test]
fn a_hinge_cup_deeper_than_the_door_is_refused_by_name() {
    let deep = hinge_item("Deep", json!({"cup_depth": 16.0}));
    let p = json!({"doors": 1, "thickness": 16, "_items": {"hinge": deep}});
    let refused = build(&p).unwrap_err();
    assert_eq!(refused, "a 16 mm deep hinge cup (`Deep`) needs doors 18 mm or thicker: make Panel thickness 18 mm or more, or pick a hinge with a shallower cup");
    let p = json!({"doors": 1, "thickness": 18, "_items": {"hinge": deep}});
    assert!(build(&p).is_ok());
}

#[test]
fn real_hinge_doors_move_on_cams_and_simple_ones_as_before() {
    let cams = |p: &Value| {
        let (commands, summary) = build(p).unwrap();
        let n = commands.iter().filter(|c| c.0 == "joint.cam").count();
        (commands, summary, n)
    };
    // Simple, and a cabinet made before the setting, turn about the fixed line
    let (before, _, n) = cams(&json!({"doors": 2}));
    assert_eq!(n, 0);
    assert_eq!(
        cams(&json!({"doors": 2, "hinge_motion": "simple"})).0,
        before
    );
    // Real hinge: each door on two sliders, each cammed off the door's own joint
    let (commands, summary, n) = cams(&json!({"doors": 2, "hinge_motion": "real"}));
    assert_eq!(n, 4);
    for door in ["Door L", "Door R"] {
        let slider = named(&commands, &format!("Cabinet {door} hinge X"));
        assert_eq!(slider["type"], "slider");
        // the joint people drive keeps its name and its limit
        let limits = commands
            .iter()
            .find(|c| c.0 == "joint.limits" && c.1["joint"] == format!("Cabinet {door} hinge"));
        assert_eq!(limits.unwrap().1["max"], 110.0);
    }
    assert_eq!(
        summary["joints"],
        json!(["Cabinet Door L hinge", "Cabinet Door R hinge"])
    );
    // an inset door keeps the fixed line: the linkage is a full overlay hinge's
    assert_eq!(
        cams(&json!({"doors": 2, "fronts": "inset", "hinge_motion": "real"})).2,
        0
    );
    // a door that hits on the way is built, and the run says where
    let p = json!({"doors": 1, "hinge_motion": "real", "hinge_angle": "165"});
    let (_, summary) = build(&p).unwrap();
    let said = summary["hinge_motion"].as_str().unwrap_or_default();
    assert!(said.contains("the door hits"), "{summary}");
    let p = json!({"doors": 1, "hinge_motion": "real"});
    assert!(build(&p).unwrap().1.get("hinge_motion").is_none());
}

#[test]
fn too_many_parts_for_real_hinge_fall_back_to_simple() {
    // #497: a cabinet that builds today is never refused for Real hinge
    let p = json!({"doors": 2, "height": 2000, "shelves": 8, "labels": true, "dividers": 1,
        "double_dividers": true, "hinge_motion": "real"});
    let (commands, summary) = build(&p).unwrap();
    assert_eq!(
        summary["hinge_motion"],
        "simple: too many parts for one run"
    );
    assert!(!commands.iter().any(|c| c.0 == "joint.cam"));
    assert_eq!(summary["hardware_models"], Value::Null);
}

#[test]
fn the_shelf_pin_item_sizes_the_holes() {
    // #499: a 1/4 in pin (6.35 mm), and one with other rows: the holes and the shelves follow
    let pin = |d: f64, setback: f64, pitch: f64| {
        json!({"shelves": 2, "shelf_pins": true, "_items": {"shelf_pin": {"type": "Shelf pin",
            "name": "Pin", "pin_d": d, "pin_setback": setback, "pin_pitch": pitch}}})
    };
    let (commands, _) = build(&pin(6.35, 37.0, 32.0)).unwrap();
    let hole = named(&commands, "Cabinet Side L pins");
    assert_eq!(hole["diameter"], "6.35 mm");
    assert!(
        hole["base"][1].as_str().unwrap().contains("+ 37 mm"),
        "{}",
        hole["base"]
    );
    let rows = commands
        .iter()
        .find(|c| {
            c.0 == "solid.pattern.rectangular" && c.1["name"].as_str().unwrap().contains("pin rows")
        })
        .unwrap();
    assert_eq!(rows.1["spacing1"], "32 mm");
    // Woodwork's pin is as before
    let (before, _) = build(&json!({"shelves": 2, "shelf_pins": true})).unwrap();
    assert_eq!(named(&before, "Cabinet Side L pins")["diameter"], "5 mm");
    assert_eq!(build(&pin(5.0, 37.0, 32.0)).unwrap().0, before);
    // rows 40 in, every 25 mm: the holes, their pattern and the shelves on them
    let (commands, _) = build(&pin(5.0, 40.0, 25.0)).unwrap();
    let hole = named(&commands, "Cabinet Side L pins");
    assert!(
        hole["base"][1].as_str().unwrap().contains("+ 40 mm"),
        "{}",
        hole["base"]
    );
    assert!(serde_json::to_string(&commands)
        .unwrap_or_default()
        .contains("* 25 mm + 2.5 mm"));
}

#[test]
fn the_strip_and_clip_items_size_the_dados_strips_and_clips() {
    // #499's worked example: a 12 x 4 strip with 8 x 5 clips
    let p = json!({"shelves": 2, "shelf_pins": true, "shelf_support": "strips", "_items": {
        "shelf_pin": {"type": "Shelf pilaster strip", "name": "Thin", "strip_w": 12, "strip_t": 4},
        "clip": {"type": "Shelf clip", "name": "Small", "clip_out": 8, "clip_h": 5}}});
    let (commands, _) = build(&p).unwrap();
    let size =
        |v: &Value| [&v["length"], &v["width"]].map(|s| s.as_str().unwrap_or("").to_string());
    let dado = named(&commands, "Cabinet Side L pilaster dado front");
    assert_eq!(size(dado), ["4 mm", "12 mm"]);
    let strip = commands
        .iter()
        .find(|c| {
            c.1["name"]
                .as_str()
                .is_some_and(|n| n.starts_with("Cabinet Side L pilaster front ("))
        })
        .unwrap();
    assert_eq!(size(&strip.1), ["4 mm", "12 mm"]);
    let clip = named(&commands, "Cabinet Shelf 1 clip");
    assert_eq!(size(clip), ["8 mm", "12 mm"]);
    assert_eq!(clip["height"], "5 mm");
    // the front strip 3 mm behind the hinge plate: 37 + 20 + 3 + 6 in
    assert!(
        dado["corner"][1]
            .as_str()
            .unwrap()
            .contains("+ 66 mm - 12 mm/2"),
        "{}",
        dado["corner"]
    );
}

#[test]
fn the_pull_item_spaces_its_holes() {
    // #500: a 160 mm pull's holes 80 either side of the handle's middle, its 4 mm screws
    let p = json!({"drawers": 1, "width": 600, "handles": "pull", "_items": {
        "pull": {"type": "Pull", "name": "Long", "spacing": 160.0, "screw_d": 4.0},
        "knob": {"type": "Knob", "name": "Small", "screw_d": 3.0}}});
    let (commands, _) = build(&p).unwrap();
    let hole = |n: usize| named(&commands, &format!("Cabinet Drawer 1 Front handle {n}"));
    assert!(
        hole(1)["base"][0]
            .as_str()
            .unwrap()
            .contains("/2 + -80 mm -"),
        "{}",
        hole(1)["base"]
    );
    assert!(
        hole(2)["base"][0]
            .as_str()
            .unwrap()
            .contains("/2 + 80 mm -"),
        "{}",
        hole(2)["base"]
    );
    assert_eq!(hole(1)["diameter"], "4 mm");
    // a knob takes its own screw
    let mut knob = p.clone();
    knob["handles"] = json!("knob");
    let (commands, _) = build(&knob).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Drawer 1 Front handle 1")["diameter"],
        "3 mm"
    );
    // Woodwork's pull as before
    let (before, _) = build(&json!({"drawers": 1, "width": 600, "handles": "pull"})).unwrap();
    let base = named(&before, "Cabinet Drawer 1 Front handle 2")["base"][0].clone();
    assert!(base.as_str().unwrap().contains("/2 + 64 mm -"), "{base}");
}

#[test]
fn a_pull_longer_than_its_front_is_refused() {
    // #500 R1-F1: a pull that doesn't fit its front would silently lose its holes
    let pull =
        |spacing: f64| json!({"pull": {"type": "Pull", "name": "Bar pull", "spacing": spacing}});
    let drawer = |w: f64| {
        let p = json!({"drawers": 1, "width": w, "handles": "pull", "_items": pull(320.0)});
        build(&p).map(|_| ())
    };
    let err = drawer(320.0).unwrap_err();
    assert!(
        err.starts_with("a 320 mm pull (Bar pull) doesn't fit the "),
        "{err}"
    );
    assert!(
        err.ends_with(" mm drawer fronts: pick a shorter pull or knobs"),
        "{err}"
    );
    assert!(drawer(600.0).is_ok());
    // a door keeps 100 mm above a pull at the top: a 300 mm pull fits a 396 mm door (a 400
    // high cabinet's) only in the middle
    let door = |at: &str| {
        let p = json!({"doors": 1, "height": 400, "door_handles": "pull", "handle_position": at,
                       "_items": pull(300.0)});
        build(&p).map(|_| ())
    };
    let err = door("top").unwrap_err();
    assert!(
        err.contains("a 300 mm pull (Bar pull) doesn't fit the "),
        "{err}"
    );
    assert!(
        err.ends_with(" mm doors: pick a shorter pull or knobs, or Handle position Middle"),
        "{err}"
    );
    assert!(door("bottom").is_err());
    assert!(door("middle").is_ok(), "{:?}", door("middle"));
}

#[test]
fn woodwork_s_pull_fits_every_front_it_is_allowed_on() {
    let refused = |p: Value| build(&p).is_err_and(|e| e.contains("mm pull"));
    for w in (100..=400).step_by(5) {
        for front in ["separate", "integrated", "none"] {
            let p = json!({"width": w, "drawers": 1, "drawer_front": front, "handles": "pull"});
            assert!(!refused(p), "{w} {front}");
        }
    }
    for h in (200..=800).step_by(5) {
        for at in ["auto", "top", "middle", "bottom"] {
            let p = json!({"height": h, "doors": 1, "door_handles": "pull", "handle_position": at});
            assert!(!refused(p), "{h} {at}");
        }
    }
}

#[test]
fn the_leg_and_caster_items_size_and_place_the_feet() {
    // #501: a 600 x 560 cabinet on 30 mm legs, 60 in: centred 60 from each outside edge
    let legs =
        json!({"type": "Adjustable leg", "name": "Slim leg", "leg_d": 30.0, "leg_inset": 60.0});
    let p = json!({"plinth": 100, "plinth_type": "legs", "_items": {"leg": legs}});
    let (commands, _) = build(&p).unwrap();
    let leg = |n: usize| named(&commands, &format!("Cabinet Leg {n}")).clone();
    assert_eq!(leg(1)["diameter"], "30 mm");
    assert_eq!(
        leg(1)["base"],
        json!(["60 mm - Cabinet_width/2", "60 mm - Cabinet_depth/2", "0 mm"])
    );
    assert_eq!(
        [&leg(4)["base"][0], &leg(4)["base"][1]],
        [
            "Cabinet_width - 60 mm - Cabinet_width/2",
            "Cabinet_depth - 60 mm - Cabinet_depth/2"
        ]
    );
    // the caster example: a `Caster, 50 mm` under a 100 mm plinth
    let caster = json!({"type": "Caster", "name": "Caster, 50 mm", "plate": 60.0, "plate_screws": 44.0,
                        "screw_d": 3.0, "wheel_d": 50.0, "least_plinth": 65.0});
    let on = |plinth: f64| {
        let p = json!({"plinth": plinth, "plinth_type": "casters", "_items": {"caster": caster}});
        build(&p)
    };
    let (commands, _) = on(100.0).unwrap();
    let plate = named(&commands, "Cabinet Caster 1");
    assert_eq!(
        [&plate["length"], &plate["width"], &plate["height"]],
        ["60 mm", "60 mm", "5 mm"]
    );
    assert_eq!(
        named(&commands, "Cabinet Caster 1 post")["diameter"],
        "15 mm"
    );
    let wheel = named(&commands, "Cabinet Caster 1 wheel");
    assert_eq!(wheel["diameter"], "min(50 mm, Cabinet_plinth - 2 mm)");
    assert!(
        wheel["height"].as_str().unwrap().starts_with("16.66"),
        "{}",
        wheel["height"]
    );
    assert_eq!(
        named(&commands, "Cabinet Bottom caster 1")["diameter"],
        "3 mm"
    );
    let screws = named(&commands, "Cabinet Bottom caster 1 screws");
    assert_eq!(
        [&screws["spacing1"], &screws["spacing2"]],
        ["44 mm", "44 mm"]
    );
    // under its Least plinth it is refused, naming it
    assert_eq!(
        on(60.0).unwrap_err(),
        "a `Caster, 50 mm` needs a plinth of 65 mm or more: make Plinth / toe kick 65 mm or more"
    );
    assert!(on(65.0).is_ok());
    // a 150 mm plate stays under the bottom panel: its middle half of it in from the side
    let big = json!({"type": "Caster", "name": "Big", "plate": 150.0, "plate_screws": 120.0});
    let p = json!({"plinth": 100, "plinth_type": "casters", "_items": {"caster": big}});
    let (commands, _) = build(&p).unwrap();
    let plate = named(&commands, "Cabinet Caster 1");
    assert_eq!(
        plate["corner"][0],
        "(Cabinet_thickness + 75 mm) - 75 mm - Cabinet_width/2"
    );
}
