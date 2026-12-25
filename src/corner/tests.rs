use super::*;
use serde_json::json;

fn named<'a>(commands: &'a Commands, name: &str) -> &'a Value {
    let found = commands.iter().find(|c| c.1["name"] == name);
    &found.unwrap_or_else(|| panic!("no {name}")).1
}

/// A board's box, not the component of the same name.
fn board<'a>(commands: &'a Commands, name: &str) -> &'a Value {
    let found = commands
        .iter()
        .find(|c| c.0 == "solid.box" && c.1["name"] == name);
    &found.unwrap_or_else(|| panic!("no {name}")).1
}

/// Where a hinge's line is in what the door hangs on, x and y, and the way it opens about Z:
/// the two planes its axis is made from, and their order.
fn hinge(commands: &Commands, joint: &str) -> (String, String, i32) {
    let axis = named(commands, &format!("{joint} seat axis"));
    let across = |plane: &Value| plane["plane"]["normal"] == json!([1, 0, 0]);
    let (x, y, turn) = match across(&axis["a"]) {
        true => (&axis["a"], &axis["b"], 1),
        false => (&axis["b"], &axis["a"], -1),
    };
    let at = |plane: &Value, i: usize| plane["plane"]["origin"][i].as_str().unwrap().to_string();
    (at(x, 0), at(y, 1), turn)
}

#[test]
fn an_l_of_boards_with_the_corner_cut_out() {
    let p = json!({"width": 1000, "return": 900, "plinth": 100, "doors": "hinged right"});
    let (commands, summary) = build(&p).unwrap();
    // 2 sides, 2 backs, bottom, top, shelf, 2 plinth boards, 2 doors
    assert_eq!(summary["bodies"].as_array().unwrap().len(), 11);
    assert_eq!(
        summary["size"],
        json!({"width": 1000.0, "height": 720.0, "depth": 900.0})
    );
    assert_eq!(summary["joints"].as_array().unwrap().len(), 2);
    // the second door folds out of the cabinet: about the corner where the two front faces
    // meet, turning towards the room
    // (at 1000 x 900, 560 deep: x = 80, y = -130), and it hangs on the first door
    let (x, y, turn) = hinge(&commands, "Cabinet Door return fold");
    assert_eq!(
        x,
        "Cabinet_depth + Cabinet_reveal + Cabinet_thickness - Cabinet_width/2"
    );
    assert_eq!(
        y,
        "Cabinet_return - Cabinet_depth - Cabinet_reveal - Cabinet_thickness - Cabinet_return/2"
    );
    assert_eq!(turn, 1);
    let fold = named(&commands, "Cabinet Door return fold");
    assert_eq!(fold["a"]["occurrence"], "Cabinet Door:1");
    assert_eq!(fold["b"]["occurrence"], "Cabinet Door return:1");
    // the return's end is the left side, across the front of the footprint
    assert_eq!(
        named(&commands, "Cabinet Side L")["length"],
        "Cabinet_depth"
    );
    let notch = named(&commands, "Cabinet Shelf 1 notch");
    assert_eq!(notch["operation"], "cut");
    assert_eq!(notch["targets"], json!(["Cabinet Shelf 1"]));
    assert_eq!(notch["corner"][0], "Cabinet_depth - Cabinet_width/2");
}

#[test]
fn the_handle_is_on_the_door_that_folds() {
    let handle_on = |doors: &str, part: &str| {
        let p = json!({"doors": doors, "handles": "pull", "door_handles": "pull"});
        let (commands, _) = build(&p).unwrap();
        let wanted = format!("Cabinet {part} handle 1");
        commands.iter().any(|c| c.1["name"] == wanted.as_str())
    };
    // hinged right in a left corner: the back leg's door is on the cabinet, the return's folds
    assert!(handle_on("hinged right", "Door return") && !handle_on("hinged right", "Door"));
    assert!(handle_on("hinged left", "Door") && !handle_on("hinged left", "Door return"));
    // and at the height that is chosen, on both shapes
    for (shape, part) in [("L-shaped", "Door return"), ("diagonal", "Door")] {
        let height = |at: &str| {
            let p = json!({"shape": shape, "doors": "hinged right", "handles": "knob", "door_handles": "knob",
                "handle_position": at});
            let (commands, _) = build(&p).unwrap();
            let hole = named(&commands, &format!("Cabinet {part} handle 1"));
            hole["base"][2].as_str().unwrap().to_string()
        };
        assert_eq!(height("top"), "Cabinet_height - Cabinet_reveal - 100 mm");
        assert_eq!(
            height("middle"),
            "(0 mm + Cabinet_reveal + Cabinet_height - Cabinet_reveal) / 2"
        );
        assert_eq!(height("bottom"), "0 mm + Cabinet_reveal + 100 mm");
    }
    assert!(build(&json!({"doors": "hinged left", "handle_position": "side"})).is_err());
}

#[test]
fn a_right_corner_is_the_mirror_image() {
    let p = json!({"corner": "right", "doors": "hinged left"});
    let (commands, _) = build(&p).unwrap();
    // the return's end is now the right side, and starts `depth` from the right
    assert_eq!(
        named(&commands, "Cabinet Side R")["corner"][0],
        "Cabinet_width - (0 mm) - (Cabinet_depth) - Cabinet_width/2"
    );
    let cup = named(&commands, "Cabinet Door return hinge cup 1");
    assert_eq!(cup["axis"], json!([-1, 0, 0]));
    // hinged at the left end of the back leg: 2 mm in from the left, x = -448 at 900 wide
    let (x, _, turn) = hinge(&commands, "Cabinet Door hinge");
    assert_eq!(
        x,
        "Cabinet_width - (Cabinet_width - Cabinet_reveal) - (0 mm) - Cabinet_width/2"
    );
    assert_eq!(turn, -1);
    // and each joint turns the other way
    assert_eq!(hinge(&commands, "Cabinet Door return fold").2, -1);
}

#[test]
fn a_diagonal_front_is_one_turned_door() {
    let p = json!({"shape": "diagonal", "width": 1000, "return": 900, "plinth": 100,
        "doors": "hinged right", "handles": "knob", "door_handles": "knob"});
    let (commands, summary) = build(&p).unwrap();
    // 2 sides, 2 backs, bottom, top, shelf, plinth, door
    assert_eq!(summary["bodies"].as_array().unwrap().len(), 9);
    assert_eq!(summary["joints"], json!(["Cabinet Door hinge"]));
    // the return's end is as deep as a 45 degree front leaves it
    assert_eq!(
        named(&commands, "Cabinet Side L")["length"],
        "(Cabinet_width - Cabinet_return + Cabinet_depth)"
    );
    // each board's open corner is cut back, picked at mid-thickness
    let cut = named(&commands, "Cabinet Bottom corner");
    assert_eq!(cut["edges"], json!([[482.0, -432.0, 109.0]]));
    assert_eq!(
        cut["distance"],
        "Cabinet_return - Cabinet_depth - 2*Cabinet_thickness"
    );
    let turns: Vec<&Value> = commands
        .iter()
        .filter(|c| c.0 == "occurrence.move")
        .map(|c| &c.1)
        .collect();
    assert_eq!(turns.len(), 2); // plinth and door
    let plinth = commands
        .iter()
        .find(|c| c.0 == "solid.box" && c.1["name"] == "Cabinet Plinth");
    assert_eq!(plinth.unwrap().1["corner"][1], "Cabinet_plinth_setback");
    assert_eq!(turns[1]["angle"], "45 deg");
    // hinged at the back leg's end: the far end of the door, on its front edge
    // (x = 498.586, y = -139.700 at this size), given along the door too, which stands at 45
    let (x, y, turn) = hinge(&commands, "Cabinet Door hinge");
    let along = "(Cabinet_thickness + 2*Cabinet_reveal) + (sqrt(2) * (Cabinet_return - Cabinet_depth)) - 2*(Cabinet_thickness + 2*Cabinet_reveal)";
    // the last digit of a sine differs between platforms, so it is worked out here as there
    let (sin, cos) = 45f64.to_radians().sin_cos();
    let (sin, cos) = (format!("({sin})"), format!("({cos})"));
    let across = "(-Cabinet_reveal - Cabinet_thickness)";
    let start = "(Cabinet_width - Cabinet_return + Cabinet_depth) - Cabinet_width/2";
    assert_eq!(x, format!("{start} + ({along}) * {cos} - {across} * {sin}"));
    assert_eq!(
        y,
        format!("0 mm - Cabinet_return/2 + ({along}) * {sin} + {across} * {cos}")
    );
    assert_eq!(turn, 1);
    let joint = named(&commands, "Cabinet Door hinge");
    assert_eq!(joint["angle"], "45 deg");
    // hinged at the other end the axis points down, and the door's turn about it is the other way
    let p = json!({"shape": "diagonal", "doors": "hinged left"});
    let (other, _) = build(&p).unwrap();
    assert_eq!(hinge(&other, "Cabinet Door hinge").2, -1);
    assert_eq!(named(&other, "Cabinet Door hinge")["angle"], "-45 deg");
    // its own line is along the door, and made before the door is turned
    let own = named(&commands, "Cabinet Door hinge axis");
    assert_eq!(
        own["b"]["plane"]["origin"][1],
        "-Cabinet_reveal - Cabinet_thickness"
    );
    let order: Vec<_> = commands.iter().map(|c| (c.0, &c.1["name"])).collect();
    let made = order.iter().position(|c| *c.1 == "Cabinet Door hinge axis");
    let turned = order.iter().rposition(|c| c.0 == "occurrence.move");
    assert!(made < turned);
    // a return too long for the width leaves no depth at its end
    assert!(build(&json!({"shape": "diagonal", "width": 800, "return": 1300})).is_err());
}

#[test]
fn refuses_bad_input() {
    assert!(build(&json!({"width": 700})).is_err()); // no room beside the return
    assert!(build(&json!({"corner": "middle"})).is_err());
    assert!(build(&json!({"doors": "hinged right", "thickness": 12})).is_err());
    assert!(build(&json!({"height": 200, "shelves": 8})).is_err());
    assert!(build(&json!({"boards": "halves"})).is_err());
    assert!(build(&json!({"boards": "split", "thickness": 15})).is_err());
    // the diagonal's boards stay whole, so no dowels to fit
    assert!(build(&json!({"boards": "split", "thickness": 15, "shape": "diagonal"})).is_ok());
}

#[test]
fn the_corner_follows_where_the_cabinet_is_placed() {
    // against a cabinet's right side only a right corner makes sense
    assert_eq!(hand(&json!({"place": "right"})), Ok("right"));
    assert_eq!(
        hand(&json!({"corner": "auto", "place": "right"})),
        Ok("right")
    );
    for place in ["left", "origin", "above"] {
        assert_eq!(hand(&json!({"place": place})), Ok("left"));
    }
    assert_eq!(hand(&json!({})), Ok("left"));
    // and either can be asked for
    assert_eq!(
        hand(&json!({"corner": "left", "place": "right"})),
        Ok("left")
    );
    assert_eq!(hand(&json!({"corner": "right"})), Ok("right"));
    assert!(hand(&json!({"corner": "up"})).is_err());
    // the builder reads it the same way: the return's end is the right side
    let (commands, _) = build(&json!({"place": "right"})).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Side R")["length"],
        "Cabinet_depth"
    );
}

#[test]
fn the_doors_take_the_reveal() {
    let (commands, _) = build(&json!({"doors": "hinged right", "reveal": 3})).unwrap();
    assert_eq!(named(&commands, "Cabinet_reveal")["expression"], "3 mm");
    // in an inch design, in inches (#466)
    let p = json!({"doors": "hinged right", "reveal": 3.175, "unit": "in"});
    let (inch, _) = build(&p).unwrap();
    assert_eq!(named(&inch, "Cabinet_reveal")["expression"], "0.125 in");
    let door = commands
        .iter()
        .find(|c| c.0 == "solid.box" && c.1["name"] == "Cabinet Door");
    assert_eq!(
        door.unwrap().1["height"],
        "Cabinet_height - 0 mm - 2*Cabinet_reveal"
    );
    // no doors, no parameter
    let (commands, _) = build(&json!({})).unwrap();
    assert!(commands.iter().all(|c| c.1["name"] != "Cabinet_reveal"));
    assert!(build(&json!({"fronts": "overlay"})).is_ok());
    assert!(build(&json!({"doors": "hinged right", "fronts": "flush"})).is_err());
    assert!(build(&json!({"doors": "hinged right", "reveal": 9})).is_err());
}

#[test]
fn inset_bifold_doors_fill_the_opening() {
    // hinged right in a left corner: the pair hangs on the back leg's end
    let p = json!({"doors": "hinged right", "fronts": "inset", "handles": "knob", "door_handles": "knob", "shelves": 1,
        "shelf_pins": true});
    let (commands, _) = build(&p).unwrap();
    let door = board(&commands, "Cabinet Door");
    // a panel inside the carcass's front, the reveal in from the end panel, bottom and top
    assert_eq!(
        door["corner"][1],
        "Cabinet_return - Cabinet_depth + Cabinet_thickness - Cabinet_thickness - Cabinet_return/2"
    );
    assert_eq!(
        door["height"],
        "Cabinet_height - 0 mm - 2*(Cabinet_thickness + Cabinet_reveal)"
    );
    // it runs into the inner corner, behind the return's door
    assert_eq!(
        door["corner"][0],
        "Cabinet_depth - Cabinet_thickness - Cabinet_width/2"
    );
    // hinged on its front edge, at the carcass's front, the reveal in from the end panel
    let (x, y, turn) = hinge(&commands, "Cabinet Door hinge");
    assert_eq!(
        x,
        "Cabinet_width - (Cabinet_thickness + Cabinet_reveal) - Cabinet_width/2"
    );
    assert_eq!(y, "Cabinet_return - Cabinet_depth - Cabinet_return/2");
    assert_eq!(turn, 1);
    // the second folds about the carcass's inner front corner, and stops the reveal short of
    // the first door's face
    let (x, y, _) = hinge(&commands, "Cabinet Door return fold");
    assert_eq!(x, "Cabinet_depth - Cabinet_width/2");
    assert_eq!(y, "Cabinet_return - Cabinet_depth - Cabinet_return/2");
    let second = board(&commands, "Cabinet Door return");
    assert_eq!(
        second["corner"],
        json!([
            "Cabinet_depth - Cabinet_thickness - Cabinet_width/2",
            "(Cabinet_thickness + Cabinet_reveal) - Cabinet_return/2",
            "0 mm + (Cabinet_thickness + Cabinet_reveal)"
        ])
    );
    assert_eq!(
        second["width"],
        "Cabinet_return - Cabinet_depth + Cabinet_thickness - Cabinet_thickness - Cabinet_reveal - (Cabinet_thickness + Cabinet_reveal)"
    );
    // the handle on the second door, the edge distance in from its free end
    let handle = named(&commands, "Cabinet Door return handle 1");
    assert_eq!(
        handle["base"][1],
        "(Cabinet_thickness + Cabinet_reveal) + 50 mm - Cabinet_return/2"
    );
    // the shelf's notch and pin rows start a panel back, clear of the doors; bottom and top
    // stay full
    let notch = named(&commands, "Cabinet Shelf 1 notch");
    assert_eq!(
        notch["corner"][0],
        "Cabinet_depth - Cabinet_thickness - Cabinet_width/2"
    );
    assert_eq!(notch["width"], "Cabinet_return - Cabinet_depth");
    let bottom = named(&commands, "Cabinet Bottom notch");
    assert_eq!(bottom["corner"][0], "Cabinet_depth - Cabinet_width/2");
    // the Back's pins are copied by the pattern its rows share with the other panels'
    let rows = &(commands.iter())
        .find(|c| {
            c.0 == "solid.pattern.rectangular"
                && c.1["features"]
                    .as_array()
                    .unwrap()
                    .contains(&json!("Cabinet Back pins"))
        })
        .unwrap()
        .1;
    assert_eq!(
        rows["spacing2"],
        "Cabinet_depth - Cabinet_thickness - Cabinet_thickness - 74 mm"
    );
    // hinged left, on the return: the return's door is the long one, a panel inside the front
    // up to the back leg's door's back face, hinged at the carcass's front by the reveal in
    // from the end; the back leg's door starts the reveal past the return door's face
    let p = json!({"doors": "hinged left", "fronts": "inset"});
    let (commands, _) = build(&p).unwrap();
    let long = board(&commands, "Cabinet Door return");
    assert_eq!(
        long["corner"][0],
        "Cabinet_depth - Cabinet_thickness - Cabinet_width/2"
    );
    assert_eq!(
        long["width"],
        "Cabinet_return - Cabinet_depth + Cabinet_thickness - (Cabinet_thickness + Cabinet_reveal)"
    );
    assert_eq!(
        board(&commands, "Cabinet Door")["corner"][0],
        "Cabinet_depth - Cabinet_thickness + Cabinet_thickness + Cabinet_reveal - Cabinet_width/2"
    );
    let (x, y, turn) = hinge(&commands, "Cabinet Door return hinge");
    assert_eq!(x, "Cabinet_depth - Cabinet_width/2");
    assert_eq!(y, "(Cabinet_thickness + Cabinet_reveal) - Cabinet_return/2");
    assert_eq!(turn, -1);
    let (x, y, _) = hinge(&commands, "Cabinet Door fold");
    assert_eq!(x, "Cabinet_depth - Cabinet_width/2");
    assert_eq!(y, "Cabinet_return - Cabinet_depth - Cabinet_return/2");
    // without doors there is nothing to inset: the shelves stay as they are
    let p = json!({"fronts": "inset"});
    let (commands, _) = build(&p).unwrap();
    let notch = named(&commands, "Cabinet Shelf 1 notch");
    assert_eq!(notch["corner"][0], "Cabinet_depth - Cabinet_width/2");
}

#[test]
fn an_inset_diagonal_door_fits_between_the_ends() {
    let p = json!({"shape": "diagonal", "doors": "hinged right", "fronts": "inset"});
    let (commands, _) = build(&p).unwrap();
    let door = board(&commands, "Cabinet Door");
    // its front face on the front's line, the reveal from the ends' inner corners
    assert_eq!(
        door["corner"],
        json!([
            "(Cabinet_thickness/sqrt(2) + Cabinet_reveal)",
            "0 mm",
            "0 mm + (Cabinet_thickness + Cabinet_reveal)"
        ])
    );
    assert_eq!(
        door["length"],
        "(sqrt(2) * (Cabinet_return - Cabinet_depth)) - 2*(Cabinet_thickness/sqrt(2) + Cabinet_reveal)"
    );
    // hinged on that front face
    let own = named(&commands, "Cabinet Door hinge axis");
    assert_eq!(own["b"]["plane"]["origin"][1], "0 mm");
    // the shelf's slanted edge a panel further back; the bottom's on the front
    let cut = named(&commands, "Cabinet Shelf 1 corner");
    assert_eq!(
        cut["distance"],
        "Cabinet_return - Cabinet_depth - 2*Cabinet_thickness + sqrt(2)*Cabinet_thickness"
    );
    let cut = named(&commands, "Cabinet Bottom corner");
    assert_eq!(
        cut["distance"],
        "Cabinet_return - Cabinet_depth - 2*Cabinet_thickness"
    );
}

#[test]
fn plinth_types() {
    let count = |commands: &Commands, id: &str| commands.iter().filter(|c| c.0 == id).count();
    let has = |commands: &Commands, name: &str| commands.iter().any(|c| c.1["name"] == name);
    // notched: a toe kick in each end's front bottom corner, no plinth boards; mirrored
    let p = json!({"width": 1000, "return": 900, "plinth": 100, "plinth_type": "notch",
                   "corner": "right"});
    let (commands, _) = build(&p).unwrap();
    assert!(!has(&commands, "Cabinet Plinth") && !has(&commands, "Cabinet Plinth return"));
    // a right corner: the return's end is Side R, across the front
    let notch = named(&commands, "Cabinet Side R notch");
    assert_eq!(notch["targets"], json!(["Cabinet Side R"]));
    assert_eq!(
        [&notch["length"], &notch["width"], &notch["height"]],
        [
            "Cabinet_plinth_setback",
            "Cabinet_thickness",
            "Cabinet_plinth"
        ]
    );
    assert_eq!(
        notch["corner"][0],
        "Cabinet_width - (Cabinet_depth - Cabinet_plinth_setback) - (Cabinet_plinth_setback) - Cabinet_width/2"
    );
    let notch = named(&commands, "Cabinet Side L notch");
    assert_eq!(notch["targets"], json!(["Cabinet Side L"]));
    assert_eq!(
        notch["corner"][1],
        "Cabinet_return - Cabinet_depth - Cabinet_return/2"
    );
    // the set-back is the field's: the L's two boards too
    let p = crate::units::inches(json!({"width": 36, "return": 36, "depth": 22, "plinth": 4,
                   "plinth_setback": 3}));
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_plinth_setback")["expression"],
        "3 in"
    );
    let plinth = named(&commands, "Cabinet Plinth return");
    assert_eq!(
        plinth["corner"][0],
        "Cabinet_depth - Cabinet_plinth_setback - Cabinet_thickness - Cabinet_width/2"
    );
    assert!(build(&json!({"plinth": 100, "plinth_setback": 560})).is_err());
    // the diagonal's too, without its turned plinth
    let p = json!({"shape": "diagonal", "width": 1000, "return": 900, "plinth": 100,
                   "plinth_type": "notch"});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(count(&commands, "component.create"), 0);
    assert!(has(&commands, "Cabinet Side L notch") && has(&commands, "Cabinet Side R notch"));

    // legs: under the corners of the footprint, six under the L, five under the diagonal;
    // the ends and backs stand on them
    let p = json!({"width": 1000, "return": 900, "plinth": 100, "plinth_type": "legs"});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(count(&commands, "solid.cylinder"), 6);
    assert!(!has(&commands, "Cabinet Plinth"));
    let inner = named(&commands, "Cabinet Leg 6");
    assert_eq!(inner["height"], "Cabinet_plinth");
    assert_eq!(
        inner["base"],
        json!([
            "Cabinet_depth - 50 mm - Cabinet_width/2",
            "Cabinet_return - Cabinet_depth + 50 mm - Cabinet_return/2",
            "0 mm"
        ])
    );
    for part in ["Cabinet Side L", "Cabinet Back", "Cabinet Back return"] {
        let board = board(&commands, part);
        assert_eq!(board["corner"][2], "Cabinet_plinth", "{part}");
        assert_eq!(board["height"], "Cabinet_height - Cabinet_plinth", "{part}");
    }
    let p = json!({"shape": "diagonal", "width": 1000, "return": 900, "plinth": 100,
                   "plinth_type": "legs"});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(count(&commands, "solid.cylinder"), 5);
    assert_eq!(count(&commands, "component.create"), 0);

    // casters: at the legs' places, but clear of the ends and backs, screwed into the bottom
    let p = json!({"width": 1000, "return": 900, "plinth": 100, "plinth_type": "casters"});
    let (commands, _) = build(&p).unwrap();
    assert!(!has(&commands, "Cabinet Plinth") && !has(&commands, "Cabinet Leg 1"));
    let wall = named(&commands, "Cabinet Caster 3");
    assert_eq!(
        wall["corner"][0],
        "(Cabinet_thickness + 50 mm) - 40 mm - Cabinet_width/2"
    );
    named(&commands, "Cabinet Caster 6");
    let screws = named(&commands, "Cabinet Bottom caster 4");
    assert_eq!(screws["targets"], json!(["Cabinet Bottom"]));
    assert_eq!(
        board(&commands, "Cabinet Back")["corner"][2],
        "Cabinet_plinth"
    );
    // split: the two at the return's end go into the return's board
    let p = json!({"plinth": 100, "plinth_type": "casters", "boards": "split"});
    let (commands, _) = build(&p).unwrap();
    let screws = named(&commands, "Cabinet Bottom return caster 4");
    assert_eq!(screws["targets"], json!(["Cabinet Bottom return"]));
    named(&commands, "Cabinet Bottom caster 6");
    // the diagonal: five
    let p = json!({"shape": "diagonal", "plinth": 100, "plinth_type": "casters"});
    let (commands, _) = build(&p).unwrap();
    named(&commands, "Cabinet Caster 5");
    assert!(!has(&commands, "Cabinet Caster 6"));
    // too low a plinth is refused, as on the box cabinet
    let p = json!({"plinth": 40, "plinth_type": "casters"});
    assert_eq!(
        build(&p).unwrap_err(),
        "a `Caster, locking` needs a plinth of 50 mm or more: make Plinth / toe kick 50 mm or more"
    );
}

#[test]
fn split_boards_are_two_rectangles_dowelled_together() {
    let p = json!({"boards": "split", "shelves": 1});
    let (commands, summary) = build(&p).unwrap();
    let bodies = summary["bodies"].to_string();
    for part in ["Bottom", "Top", "Shelf 1"] {
        assert!(
            bodies.contains(&format!("\"Cabinet {part} return\"")),
            "{part}"
        );
        assert!(!commands
            .iter()
            .any(|c| c.1["name"] == format!("Cabinet {part} notch")));
        // two dowels through both boards, across the joint
        for n in [1, 2] {
            let dowel = named(&commands, &format!("Cabinet {part} return dowel {n}"));
            assert_eq!(dowel["axis"], json!([0, 1, 0]));
            let targets = [format!("Cabinet {part}"), format!("Cabinet {part} return")];
            assert_eq!(dowel["targets"], json!(targets));
        }
    }
    // the back leg's board over the whole width, behind the joint
    let bottom = board(&commands, "Cabinet Bottom");
    assert_eq!(bottom["length"], "Cabinet_width - 2*Cabinet_thickness");
    assert_eq!(bottom["width"], "Cabinet_depth - Cabinet_thickness");
    assert_eq!(
        bottom["corner"][1],
        "Cabinet_thickness + Cabinet_return - Cabinet_depth - Cabinet_thickness - Cabinet_return/2"
    );
    // the return's in front of it, as deep as the joint is from the front panel
    let ret = board(&commands, "Cabinet Bottom return");
    assert_eq!(ret["length"], "Cabinet_depth - Cabinet_thickness");
    assert_eq!(
        ret["width"],
        "Cabinet_return - Cabinet_depth - Cabinet_thickness"
    );
    let dowel = named(&commands, "Cabinet Bottom return dowel 2");
    assert_eq!(dowel["base"][0], "Cabinet_depth - 40 mm - Cabinet_width/2");
    assert_eq!(dowel["height"], "60 mm");

    // one piece is the L with its notch, as before
    let (whole, _) = build(&json!({"boards": "one piece"})).unwrap();
    assert_eq!(whole, build(&json!({})).unwrap().0);
    named(&whole, "Cabinet Bottom notch");
    assert!(!whole.iter().any(|c| c.0 == "solid.cylinder"));
    // the diagonal's boards stay whole: split is ignored
    let diagonal = json!({"shape": "diagonal", "boards": "split"});
    let (cut, _) = build(&diagonal).unwrap();
    assert_eq!(cut, build(&json!({"shape": "diagonal"})).unwrap().0);
    // a right corner's dowels are mirrored
    let (right, _) = build(&json!({"boards": "split", "corner": "right"})).unwrap();
    let dowel = named(&right, "Cabinet Top return dowel 1");
    assert_eq!(
        dowel["base"][0],
        "Cabinet_width - (Cabinet_thickness + 40 mm) - (0 mm) - Cabinet_width/2"
    );
}

#[test]
fn split_shelves_behind_inset_doors_start_a_panel_back() {
    let p = json!({"boards": "split", "doors": "hinged right", "fronts": "inset"});
    let (commands, _) = build(&p).unwrap();
    let shelf = board(&commands, "Cabinet Shelf 1 return");
    assert_eq!(
        shelf["length"],
        "Cabinet_depth - Cabinet_thickness - Cabinet_thickness"
    );
    assert_eq!(shelf["width"], "Cabinet_return - Cabinet_depth");
    // the bottom does not
    let bottom = board(&commands, "Cabinet Bottom return");
    assert_eq!(bottom["length"], "Cabinet_depth - Cabinet_thickness");
}

#[test]
fn a_french_cleat_along_both_walls() {
    let (commands, summary) = build(&json!({"wall_mount": "cleat"})).unwrap();
    let (tm, h) = ("Cabinet_cleat_thickness", "Cabinet_cleat_height");
    assert_eq!(named(&commands, h)["expression"], "90 mm");
    let z = format!("Cabinet_height - Cabinet_thickness - {h}");
    // along the back wall, its rear face on the wall, under the top, to the back leg's end
    let cleat = board(&commands, "Cabinet Cleat");
    assert_eq!(
        cleat["corner"][1],
        format!("Cabinet_return - {tm} - Cabinet_return/2")
    );
    assert_eq!(cleat["corner"][2], z);
    assert_eq!(cleat["length"], "Cabinet_width - Cabinet_thickness");
    let wall = board(&commands, "Cabinet Wall cleat");
    assert_eq!(wall["corner"][2], format!("{z} + {tm} - {h}"));
    // along the side wall, from behind the return's end to the back wall's cleat
    let cleat = board(&commands, "Cabinet Cleat return");
    assert_eq!(cleat["corner"][0], "0 mm - Cabinet_width/2");
    assert_eq!(
        [&cleat["length"], &cleat["width"]],
        [
            tm,
            "Cabinet_return - Cabinet_thickness - Cabinet_cleat_thickness"
        ]
    );
    // bevelled under the inner face, and the wall's on top at the wall
    let edge = |n: &str, c: &Commands| {
        named(c, &format!("Cabinet {n} bevel"))["edges"][0]["index"].clone()
    };
    assert_eq!(edge("Cleat", &commands), 9);
    assert_eq!(edge("Wall cleat", &commands), 3);
    assert_eq!(edge("Cleat return", &commands), 11);
    assert_eq!(edge("Wall cleat return", &commands), 0);
    assert!(summary["bodies"]
        .to_string()
        .contains("Cabinet Wall cleat return"));
    // the backs stand off the walls by the cleat, between bottom and top, which reach the walls
    let back = board(&commands, "Cabinet Back");
    assert_eq!(
        back["corner"][1],
        format!("Cabinet_return - Cabinet_thickness - {tm} - Cabinet_return/2")
    );
    assert_eq!(back["corner"][2], "0 mm + Cabinet_thickness");
    let back = board(&commands, "Cabinet Back return");
    assert_eq!(back["corner"][0], format!("{tm} - Cabinet_width/2"));
    let top = board(&commands, "Cabinet Top");
    assert_eq!(top["corner"][0], "0 mm - Cabinet_width/2");
    assert_eq!(top["width"], "Cabinet_return - Cabinet_thickness - 0 mm");
    let shelf = board(&commands, "Cabinet Shelf 1");
    assert_eq!(
        shelf["corner"][0],
        format!("(Cabinet_thickness + {tm}) - Cabinet_width/2")
    );
    // inside the back return and the back leg's end
    assert_eq!(
        shelf["length"],
        format!("Cabinet_width - Cabinet_thickness - (Cabinet_thickness + {tm})")
    );
    // a right corner's bevels are mirrored
    let (right, _) = build(&json!({"wall_mount": "cleat", "corner": "right"})).unwrap();
    assert_eq!(edge("Cleat return", &right), 7);
    assert_eq!(edge("Wall cleat return", &right), 2);
}

#[test]
fn a_hanging_rail_or_steel_rails_on_a_corner() {
    let (commands, _) = build(&json!({"wall_mount": "rail", "shape": "diagonal"})).unwrap();
    let rail = board(&commands, "Cabinet Hanging rail return");
    assert_eq!(
        [&rail["length"], &rail["height"]],
        ["Cabinet_thickness", "90 mm"]
    );
    assert!(!commands
        .iter()
        .any(|c| c.0 == "solid.chamfer" && c.1["name"].as_str().unwrap().contains("bevel")));
    // steel: a rail on each wall, no board
    let (commands, _) = build(&json!({"wall_mount": "steel"})).unwrap();
    assert_eq!(
        named(&commands, "Cabinet_wall_rail")["expression"],
        "Cabinet_width"
    );
    assert_eq!(
        named(&commands, "Cabinet_wall_rail_return")["expression"],
        "Cabinet_return"
    );
    assert_eq!(
        board(&commands, "Cabinet Back")["corner"],
        board(&build(&json!({})).unwrap().0, "Cabinet Back")["corner"]
    );
    // the cleats must fit, and the legs stay deep enough for them
    assert!(build(&json!({"wall_mount": "cleat", "height": 190, "shelves": 0})).is_err());
    assert!(
        build(&json!({"wall_mount": "cleat", "depth": 180, "width": 400, "return": 400})).is_err()
    );
    assert!(build(&json!({"wall_mount": "screws"})).is_err());
}

#[test]
fn hinges_on_the_shared_hardware_and_the_pins_grid() {
    // hinged on the back leg's end, Side R in a left corner
    let (commands, _) = build(&json!({"doors": "hinged right"})).unwrap();
    assert!(crate::hardware::used(&commands));
    let cup = named(&commands, "Cabinet Door hinge cup 1");
    assert_eq!(
        [&cup["diameter"], &cup["height"]],
        ["HW_cup_d", "HW_cup_depth"]
    );
    assert!(cup["base"][2]
        .as_str()
        .unwrap()
        .starts_with("0 mm + Cabinet_thickness + HW_pitch/2 + round("));
    assert_eq!(
        cup["base"][0],
        "Cabinet_width - Cabinet_reveal - HW_cup_inset - Cabinet_width/2"
    );
    // the folding door keeps its cups
    named(&commands, "Cabinet Door return hinge cup 2");
    let plate = named(&commands, "Cabinet Side R hinge plate 1.1");
    assert_eq!(plate["axis"], json!([1, 0, 0]));
    assert_eq!(plate["diameter"], "HW_screw_d");
    assert_eq!(
        plate["base"][1],
        "Cabinet_return - Cabinet_depth + HW_setback - Cabinet_return/2"
    );
    assert!(plate["base"][2]
        .as_str()
        .unwrap()
        .ends_with(" - HW_pitch/2"));
    named(&commands, "Cabinet Side R hinge plate 2.2");
    // hinged on the return's end: Side L, from its inner face
    let (commands, _) = build(&json!({"doors": "hinged left"})).unwrap();
    let plate = named(&commands, "Cabinet Side L hinge plate 1.2");
    assert_eq!(plate["axis"], json!([0, -1, 0]));
    assert_eq!(
        plate["base"][0],
        "Cabinet_depth - HW_setback - Cabinet_width/2"
    );
    // inset: a panel further back
    let p = json!({"doors": "hinged left", "fronts": "inset"});
    let (commands, _) = build(&p).unwrap();
    let plate = named(&commands, "Cabinet Side L hinge plate 1.1");
    assert_eq!(
        plate["base"][0],
        "Cabinet_depth - Cabinet_thickness - HW_setback - Cabinet_width/2"
    );
    // mirrored
    let p = json!({"doors": "hinged left", "corner": "right"});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Side L hinge plate 1.1")["axis"],
        json!([-1, 0, 0])
    );
    // the diagonal door: shared cups, no plates on its 45-degree ends
    let p = json!({"shape": "diagonal", "doors": "hinged left"});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Door hinge cup 1")["diameter"],
        "HW_cup_d"
    );
    assert!(!commands
        .iter()
        .any(|c| c.1["name"].to_string().contains("hinge plate")));
}

#[test]
fn a_grip_goes_on_the_door_that_folds() {
    let has = |commands: &Commands, name: &str| commands.iter().any(|c| c.1["name"] == name);
    // the L: the folding door's top edge, along y on the return; its back face is towards the
    // corner (-x in a left corner, +x in a right one, mirrored)
    for (corner, doors, x) in [
        ("left", "hinged right", "Cabinet_depth + Cabinet_reveal - Cabinet_width/2"),
        ("right", "hinged left", "Cabinet_width - (Cabinet_depth + Cabinet_reveal) - (Cabinet_thickness) + Cabinet_thickness - Cabinet_width/2"),
    ] {
        let p = json!({"doors": doors, "handles": "grip", "door_handles": "grip", "corner": corner});
        let (commands, _) = build(&p).unwrap();
        assert!(!has(&commands, "Cabinet Door grip cutter"));
        let cutter = named(&commands, "Cabinet Door return grip cutter");
        assert_eq!(named(&commands, "Cabinet Door return grip turn")["axis"], json!([0, 1, 0]));
        // only the folding door stops the grip gap short of its top (#230)
        let folding = board(&commands, "Cabinet Door return")["height"].clone();
        assert!(folding.as_str().unwrap().ends_with(" - Cabinet_grip_gap)"), "{folding}");
        assert!(!board(&commands, "Cabinet Door")["height"].to_string().contains("grip_gap"));
        assert!(cutter["length"].as_str().unwrap().starts_with("sqrt(2)*"));
        assert_eq!(cutter["center"][0], x, "{corner}");
        // in the middle of the door's length, which is a difference
        assert!(cutter["center"][1].as_str().unwrap().starts_with("Cabinet_reveal + ("));
    }
    // hinged left, the back leg's door folds: along x; a groove on the diagonal's one door,
    // at the bottom of a wall unit
    let p = json!({"doors": "hinged left", "handles": "groove", "door_handles": "groove"});
    let (commands, _) = build(&p).unwrap();
    assert!(has(&commands, "Cabinet Door groove") && !has(&commands, "Cabinet Door return groove"));
    let p = json!({"shape": "diagonal", "doors": "hinged left", "handles": "groove", "door_handles": "groove",
        "plinth": 0, "depth": 320});
    let (commands, _) = build(&p).unwrap();
    let groove = named(&commands, "Cabinet Door groove");
    assert_eq!(groove["axis"], json!([1, 0, 0]));
    assert_eq!(groove["base"][2], "0 mm + Cabinet_reveal + 25 mm");
}

#[test]
fn both_doors_are_grooved() {
    // vertical grooves across each door: along x on the back leg's, along y on the return's
    let p = json!({"doors": "hinged right", "front_style": "vertical"});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Door front grooves")["dir1"],
        json!([1, 0, 0])
    );
    assert_eq!(
        named(&commands, "Cabinet Door return front grooves")["dir1"],
        json!([0, 1, 0])
    );
    // the diagonal's one door, horizontal: up the door; none without doors
    let p = json!({"shape": "diagonal", "doors": "hinged left", "front_style": "horizontal"});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(
        named(&commands, "Cabinet Door front grooves")["dir1"],
        json!([0, 0, 1])
    );
    let p = json!({"front_style": "vertical", "groove_depth": 10});
    let (commands, _) = build(&p).unwrap();
    assert!(!commands.iter().any(|c| c.1.to_string().contains("groove")));
}

#[test]
fn shaker_corner_doors() {
    // the L: each door's own name is the stile with its cups; the diagonal's one door too
    let p = json!({"doors": "hinged right", "front_style": "shaker"});
    let (commands, _) = build(&p).unwrap();
    for part in ["Door", "Door return"] {
        named(&commands, &format!("Cabinet {part} panel"));
        let cup = named(&commands, &format!("Cabinet {part} hinge cup 1"));
        assert_eq!(cup["targets"].as_array().unwrap().len(), 5);
    }
    assert_eq!(
        board(&commands, "Cabinet Door return")["width"],
        "Cabinet_frame_width"
    );
    let p = json!({"shape": "diagonal", "doors": "hinged left", "front_style": "shaker"});
    let (commands, _) = build(&p).unwrap();
    named(&commands, "Cabinet Door rail top");
}

#[test]
fn a_plinth_edited_away_sets_its_parameter_to_0() {
    // as on the box cabinet: a stale height would bring the plinth back on Apply settings
    let p = json!({"plinth": 0, "_existing": {"plinth": 100.0}});
    let (commands, _) = build(&p).unwrap();
    let zero = json!({"name": "Cabinet_plinth", "expression": "0 mm"});
    assert!(commands
        .iter()
        .any(|c| c.0 == "parameters.change" && c.1 == zero));
}

#[test]
fn a_grip_gap_on_corner_doors() {
    // the diagonal door: the gap short of its top (a floor unit) or its bottom (Bottom), the
    // bevel on the new edge
    for (at, edge) in [
        ("top", " - Cabinet_grip_gap)"),
        ("bottom", " + Cabinet_grip_gap"),
    ] {
        let p = json!({"shape": "diagonal", "doors": "hinged left", "handles": "grip", "door_handles": "grip",
            "handle_position": at});
        let (commands, _) = build(&p).unwrap();
        let door = board(&commands, "Cabinet Door");
        assert!(door["height"]
            .as_str()
            .unwrap()
            .ends_with(" - Cabinet_grip_gap)"));
        let corner = door["corner"][2].as_str().unwrap();
        assert_eq!(
            corner.ends_with(" + Cabinet_grip_gap"),
            at == "bottom",
            "{corner}"
        );
        let cutter = named(&commands, "Cabinet Door grip cutter")["center"][2].clone();
        assert!(cutter.as_str().unwrap().ends_with(edge), "{at}: {cutter}");
        // its cups over its own height: the one near the shortened end moves with it
        let n = if at == "top" { 2 } else { 1 };
        let cup = named(&commands, &format!("Cabinet Door hinge cup {n}"))["base"][2].clone();
        assert!(cup.to_string().contains("grip_gap"), "{cup}");
    }
    // the L's folding door: its cups over its shortened height, the first door's as before
    let p = json!({"doors": "hinged right", "handles": "grip", "door_handles": "grip", "handle_position": "bottom"});
    let (commands, _) = build(&p).unwrap();
    let folding = named(&commands, "Cabinet Door return hinge cup 1")["base"][2].clone();
    assert!(folding.to_string().contains("grip_gap"), "{folding}");
    let first = named(&commands, "Cabinet Door hinge cup 1")["base"][2].clone();
    assert!(!first.to_string().contains("grip_gap"), "{first}");
}

#[test]
fn corner_doors_take_the_door_handles() {
    // a corner cabinet has only doors: the door handles, never the drawer handles
    let p = json!({"doors": "hinged right", "handles": "tab", "door_handles": "pull"});
    let (commands, _) = build(&p).unwrap();
    named(&commands, "Cabinet Door return handle 2");
    let p = json!({"shape": "diagonal", "doors": "hinged left", "handles": "knob"});
    let (commands, _) = build(&p).unwrap();
    assert!(!commands
        .iter()
        .any(|c| c.1["name"] == "Cabinet Door handle 1"));
}

#[test]
fn corner_shelves_can_rest_on_pilaster_strips() {
    // #264: both ends and both backs take a dado and a strip at each pin row's line, no pin
    // rows; under each shelf a clip at each face and a pattern of it to the second strip; a
    // split shelf's return piece takes none of its own
    for shape in ["L-shaped", "diagonal"] {
        let p = json!({"shape": shape, "shelves": 2, "shelf_pins": true, "shelf_support": "strips", "boards": "split"});
        let (commands, _) = build(&p).unwrap();
        let names: Vec<&str> = commands
            .iter()
            .filter_map(|c| c.1["name"].as_str())
            .collect();
        assert!(names.iter().all(|n| !n.ends_with(" pins")), "{shape}");
        let dados = names
            .iter()
            .filter(|n| n.contains(" pilaster dado "))
            .count();
        assert_eq!(dados, 8, "{shape}");
        assert!(
            names.contains(&"Cabinet Back return pilaster dado front"),
            "{shape}"
        );
        let clips = names.iter().filter(|n| n.ends_with(" clip")).count();
        assert_eq!(clips, 8, "{shape}"); // 2 shelves x 4 faces
        let strip = commands
            .iter()
            .find(|c| {
                c.1["name"]
                    .as_str()
                    .is_some_and(|n| n.starts_with("Cabinet Back pilaster front ("))
            })
            .unwrap();
        // in the back, which lies along x: 16 along it, 5 into it
        assert_eq!(
            (&strip.1["length"], &strip.1["width"]),
            (&json!("16 mm"), &json!("5 mm")),
            "{shape}"
        );
    }
}

#[test]
fn the_corner_strip_by_the_opening_clears_the_hinge_plates() {
    // The row by the opening stands 68 mm in, 31 past the pin row's 37: on a face along y (the
    // ends' and backs' first row, at the front) the first row moves 31 mm back, on one along x
    // (the second row, by the opening) the spacing is 31 mm shorter. Either corner.
    for corner in ["left", "right"] {
        let p = json!({"shape": "L-shaped", "corner": corner, "corner_doors": "hinged left",
            "shelves": 1, "shelf_pins": true, "shelf_support": "strips"});
        let (commands, _) = build(&p).unwrap();
        let mut faces = 0;
        for c in &commands {
            let Some(name) = c.1["name"].as_str() else {
                continue;
            };
            let Some(row) = name.split(" pilaster dado ").nth(1) else {
                continue;
            };
            // the axis along the face is the one 16 mm across
            let along = usize::from(c.1["width"] == "16 mm");
            let at = c.1["corner"][along].as_str().unwrap();
            let first = if along == 1 { "(31 mm + " } else { "(0 mm + " };
            let row = if row == "front" { 0 } else { 1 };
            assert!(
                at.contains(&format!("{first}{row}*(")),
                "{corner} {name}: {at}"
            );
            assert!(at.contains("- 74 mm - 31 mm))"), "{corner} {name}: {at}");
            faces += 1;
        }
        assert_eq!(faces, 8, "{corner}");
    }
}

#[test]
fn a_corner_hand_hole_is_on_the_door_that_folds() {
    for shape in ["L-shaped", "diagonal"] {
        let p = json!({"shape": shape, "doors": "hinged left", "door_handles": "hand"});
        let (commands, _) = build(&p).unwrap();
        let cuts: Vec<&str> = (commands.iter())
            .filter(|c| c.0 == "solid.extrude")
            .filter_map(|c| c.1["name"].as_str())
            .filter(|n| n.ends_with("hand hole"))
            .collect();
        assert_eq!(cuts.len(), 1, "{shape}: {cuts:?}");
    }
}

#[test]
fn a_hand_hole_is_checked_against_the_corner_door_that_has_it() {
    // 760 mm legs, 560 deep, 50 mm boards, 6 mm reveals: the handled door is 132 mm wide, so an
    // 80 mm slot would shorten to under its height
    for hinge in ["hinged left", "hinged right"] {
        let mut p = json!({"width": 760, "return": 760, "depth": 560, "thickness": 50,
                           "reveal": 6, "doors": hinge, "door_handles": "hand", "hole_height": 80});
        let narrow = "Hand hole: the front is too narrow for the slot";
        assert_eq!(build(&p).unwrap_err(), narrow, "{hinge}");
        p["hole_height"] = json!(60);
        build(&p).unwrap();
    }
}

#[test]
fn a_recessed_box_plinth_gives_a_corner_cabinet_its_plain_board() {
    // #440: the design-wide default must not break corner cabinets
    let has = |commands: &Commands, name: &str| commands.iter().any(|c| c.1["name"] == name);
    let (commands, summary) = build(&json!({"plinth": 100, "plinth_type": "box"})).unwrap();
    assert!(has(&commands, "Cabinet Plinth") && !has(&commands, "Cabinet Plinth front"));
    assert!(summary["message"]
        .as_str()
        .unwrap()
        .contains("plain plinth board"));
    let (_, plain) = build(&json!({"plinth": 100})).unwrap();
    assert!(plain.get("message").is_none());
}

#[test]
fn a_recessed_box_corner_cabinet_skips_the_box_only_joint_checks() {
    // #440: its board fallback takes no pocket screws, so 12 mm boards with screws are fine
    let p = json!({"plinth": 100, "plinth_type": "box", "thickness": 12, "joints": "screws"});
    assert!(build(&p).is_ok());
}

#[test]
fn a_corner_cabinet_takes_fifteen_millimetre_panels_with_doors() {
    // #460
    assert!(build(&json!({"thickness": 15, "doors": "hinged right"})).is_ok());
    let refused = build(&json!({"thickness": 14, "doors": "hinged right"})).unwrap_err();
    assert!(
        refused.contains("needs doors 15 mm or thicker"),
        "{refused}"
    );
}

#[test]
fn real_hinge_moves_the_first_door_on_the_back_leg_only() {
    // #497: the L's first door, hung on the back leg's end, on two cammed sliders; the door that
    // folds, a pair hung on the return and the diagonal door keep the fixed line
    let cams = |extra: Value| {
        let mut p = json!({"width": 1000, "return": 900, "hinge_motion": "real"});
        for (k, v) in extra.as_object().into_iter().flatten() {
            p[k] = v.clone();
        }
        let (commands, _) = build(&p).unwrap();
        (commands
            .iter()
            .filter(|c| c.0 == "joint.cam")
            .map(|c| c.1["a"].clone()))
        .collect::<Vec<_>>()
    };
    let door = json!("Cabinet Door hinge");
    assert_eq!(cams(json!({"doors": "hinged right"})), [door.clone(), door]);
    let (commands, _) = build(
        &json!({"width": 1000, "return": 900, "doors": "hinged right", "hinge_motion": "real"}),
    )
    .unwrap();
    assert_eq!(
        named(&commands, "Cabinet Door return fold")["a"]["occurrence"],
        "Cabinet Door:1"
    );
    assert!(cams(json!({"doors": "hinged left"})).is_empty());
    assert!(cams(json!({"doors": "hinged right", "shape": "diagonal"})).is_empty());
}

#[test]
fn a_real_hinge_l_corner_too_big_for_one_run_falls_back_to_simple() {
    // #497: the fullest L (2400 mm high, 20 shelves, labels) fits one run with Simple, not with
    // Real hinge's carriers and cams: it is made with Simple, never refused
    let p = json!({"width": 1200, "return": 1200, "height": 2400, "shelves": 20, "labels": true,
        "doors": "hinged right", "hinge_motion": "real"});
    let (commands, summary) = build(&p).unwrap();
    assert_eq!(
        summary["hinge_motion"],
        "simple: too many parts for one run"
    );
    assert!(!commands.iter().any(|c| c.0 == "joint.cam"));
    assert!(crate::hardware::cost(&commands) <= 230);
    // a smaller one keeps Real hinge
    let p = json!({"width": 1000, "return": 900, "doors": "hinged right", "hinge_motion": "real"});
    let (commands, summary) = build(&p).unwrap();
    assert!(commands.iter().any(|c| c.0 == "joint.cam"));
    assert_eq!(summary["hinge_motion"], Value::Null);
}

#[test]
fn a_corner_s_pins_and_strips_take_the_cabinet_s_items() {
    // #499: as the box cabinet's
    let pin = json!({"type": "Shelf pin", "name": "Pin", "pin_d": 6.35});
    let p = json!({"shelves": 2, "shelf_pins": true, "_items": {"shelf_pin": pin}});
    let (commands, _) = build(&p).unwrap();
    assert_eq!(named(&commands, "Cabinet Back pins")["diameter"], "6.35 mm");
    let strip =
        json!({"type": "Shelf pilaster strip", "name": "Thin", "strip_w": 12, "strip_t": 4});
    let p = json!({"shelves": 2, "shelf_pins": true, "shelf_support": "strips",
        "_items": {"shelf_pin": strip, "clip": {"type": "Shelf clip", "clip_out": 8, "clip_h": 5}}});
    let (commands, _) = build(&p).unwrap();
    let dado = named(&commands, "Cabinet Back pilaster dado front");
    let sizes = [&dado["length"], &dado["width"]];
    assert!(
        sizes.contains(&&json!("4 mm")) && sizes.contains(&&json!("12 mm")),
        "{dado}"
    );
    let clip = commands
        .iter()
        .find(|c| c.1["name"].as_str().is_some_and(|n| n.ends_with(" clip")))
        .unwrap();
    assert_eq!(clip.1["height"], "5 mm");
}

#[test]
fn a_corner_door_refuses_a_pull_longer_than_the_door() {
    // #500 R1-F1: both shapes' doors, at the top a pull keeps 100 mm from the door's end
    let bar = json!({"pull": {"type": "Pull", "name": "Bar pull", "spacing": 448.0}});
    for shape in ["L-shaped", "diagonal"] {
        let door = |h: f64, items: &Value| {
            let p = json!({"shape": shape, "height": h, "doors": "hinged right",
                           "door_handles": "pull", "handle_position": "top", "_items": items});
            build(&p).map(|_| ())
        };
        let err = door(420.0, &bar).unwrap_err();
        assert!(
            err.contains("a 448 mm pull (Bar pull) doesn't fit the "),
            "{err}"
        );
        assert!(door(720.0, &bar).is_ok(), "{shape}");
        // Woodwork's 128 mm pull fits every height
        for h in (200..=800).step_by(10) {
            let e = door(h as f64, &json!({}));
            assert!(!e.is_err_and(|e| e.contains("mm pull")), "{shape} {h}");
        }
    }
}

#[test]
fn a_corner_s_feet_take_the_leg_and_caster_items() {
    // #501: as on the box cabinet
    let legs = json!({"type": "Adjustable leg", "name": "Slim", "leg_d": 30.0, "leg_inset": 60.0});
    let p = json!({"plinth": 100, "plinth_type": "legs", "_items": {"leg": legs}});
    let (commands, _) = build(&p).unwrap();
    let leg = named(&commands, "Cabinet Leg 4");
    assert_eq!(leg["diameter"], "30 mm");
    assert!(
        leg["base"][0].as_str().unwrap().starts_with("60 mm"),
        "{}",
        leg["base"]
    );
    let caster = json!({"type": "Caster", "name": "Small", "plate": 60.0, "least_plinth": 65.0});
    let p = json!({"plinth": 60, "plinth_type": "casters", "_items": {"caster": caster}});
    assert!(build(&p)
        .unwrap_err()
        .starts_with("a `Small` needs a plinth of 65 mm"));
}

#[test]
fn a_real_hinge_l_corner_s_first_door_shows_its_hinges_links() {
    // #504: on the back leg's door, as on the box cabinet: two hinges, two links each
    let p = json!({"name": "C", "width": 1000, "return": 900, "doors": "hinged right",
        "hinge_motion": "real"});
    let (commands, _) = build(&p).unwrap();
    let links = (commands.iter())
        .filter(|c| c.0 == "joint.as_built" && c.1["name"].as_str().unwrap().contains(" link "))
        .count();
    assert_eq!(links, 8);
    let copied = |model: &str, parent: &str| {
        (commands.iter()).any(|c| {
            c.0 == "occurrence.copy" && c.1["component"] == model && c.1["parent"] == parent
        })
    };
    assert!(copied("HW hinge cup", "C Door"));
    assert!(copied("HW hinge arm", "C"));
    assert!(!copied("HW hinge", "C Door"));
    // too many parts with them: the links are left out, and the run says so
    let p = json!({"width": 1000, "return": 900, "height": 2000, "shelves": 10, "labels": true,
        "doors": "hinged right", "hinge_motion": "real"});
    let (commands, summary) = build(&p).unwrap();
    assert_eq!(
        summary["hinge_motion"],
        "real: hinge links left out, too many parts for one run"
    );
    assert!(commands.iter().any(|c| c.0 == "joint.cam"));
}
