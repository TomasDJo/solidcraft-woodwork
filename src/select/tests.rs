use super::*;
use serde_json::json;

#[test]
fn finds_the_cabinet_of_a_selected_part() {
    let body = |name: &str, x: f64| json!({"name": name, "bbox": {"min": [x, 0, 0], "max": [x + 18.0, 560, 720]}});
    let measure = json!({"bodies": [
        body("Base Side L", 0.0),
        body("Base Side R", 582.0),
        body("Base Door", 0.0),
        body("Base 2 Side L", 600.0),
        body("Base 2 Side R", 1182.0),
        body("Base 2 Door", 600.0),
        body("Worktop", 0.0),
    ]});
    // a face of "Base 2 Door": the longer name, not "Base"
    let design = json!({"selection": [{"type": "face", "body": "Base 2 Door", "index": 3}]});
    let none = json!({});
    let found = cabinet(&picked(&none, &design), &measure).unwrap();
    assert_eq!(found.name, "Base 2");
    assert_eq!((found.min[0], found.max[0]), (600.0, 1200.0));
    assert_eq!(
        parts(&measure, "Base"),
        ["Base Side L", "Base Side R", "Base Door"]
    );
    assert_eq!(picked(&none, &design), ["Base 2 Door"]);

    // the dialog's field, when it holds something, goes before the selection
    let field = json!({"selection": ["Base Side R"]});
    assert_eq!(picked(&field, &design), ["Base Side R"]);
    let field = json!({"selection": [{"type": "edge", "body": "Base Door", "index": 1}]});
    assert_eq!(picked(&field, &design), ["Base Door"]);
    assert_eq!(picked(&json!({"selection": []}), &design), ["Base 2 Door"]);

    // Auto goes by the board: a side or the top, and the origin with anything else or nothing
    let side_of = |body: &str| side(&[body.to_string()], &measure);
    assert_eq!(side_of("Base Side R"), "right");
    assert_eq!(side_of("Base 2 Side L"), "left");
    // a panel counts as the side it stands on
    assert_eq!(side_of("Base Filler R return"), "right");
    assert_eq!(side_of("Base 2 End panel L"), "left");
    // a split corner's top is two boards
    assert_eq!(side_of("Base Top"), "above");
    assert_eq!(side_of("Base Top return"), "above");
    assert_eq!(side(&[], &measure), "origin");
    assert_eq!(side_of("Base 2 Door"), "origin");
    assert_eq!(side_of("Worktop"), "origin");

    let design = json!({"selection": [{"type": "body", "name": "Worktop"}]});
    assert!(cabinet(&picked(&none, &design), &measure).is_err());
    assert!(cabinet(&[], &measure).is_err());
}

#[test]
fn a_cabinet_on_legs_stands_on_the_floor_under_them() {
    let body = |name: &str, z: f64| json!({"name": name, "bbox": {"min": [0, 0, z], "max": [18, 560, 720]}});
    let measure = json!({"bodies": [
        body("A Side L", 100.0), body("A Side R", 100.0), body("A Leg 1", 0.0),
        body("A 2 Side L", 300.0), body("A 2 Side R", 300.0), body("A 2 Leg 1", 200.0),
        body("B Side L", 100.0), body("B Side R", 100.0), body("B Caster 1", 0.0),
    ]});
    assert_eq!(named(&measure, "A").unwrap().min[2], 0.0);
    assert_eq!(named(&measure, "A 2").unwrap().min[2], 200.0);
    assert_eq!(named(&measure, "B").unwrap().min[2], 0.0);
    let next = named(&measure, "A").unwrap().seat("right", 600.0, 560.0).0;
    assert_eq!(next[2], 0.0);
}

fn stands(sides: [Plan; 2], back: Plan) -> Cabinet {
    let both = |i: usize, pick: fn(f64, f64) -> f64| pick(sides[0][i], sides[1][i]);
    Cabinet {
        name: "A".into(),
        min: [both(0, f64::min), both(1, f64::min), 0.0],
        max: [both(2, f64::max), both(3, f64::max), 720.0],
        sides,
        back,
    }
}

#[test]
fn a_cabinet_goes_against_the_side_it_is_placed_on() {
    // a box cabinet square to the axes: 600 wide, back at y = 280
    let base = stands(
        [[0.0, -280.0, 18.0, 280.0], [582.0, -280.0, 600.0, 280.0]],
        [18.0, 262.0, 582.0, 268.0],
    );
    assert_eq!(base.seat("right", 400.0, 560.0), ([800.0, 0.0, 0.0], 0));
    assert_eq!(base.seat("left", 400.0, 560.0), ([-200.0, 0.0, 0.0], 0));
    // on top: left sides and backs flush
    assert_eq!(base.seat("above", 400.0, 300.0), ([200.0, 130.0, 720.0], 0));

    // a right-hand corner cabinet, 900 x 900 and 560 deep: Side R closes its return, which
    // runs forward along the right wall (x = 450) and ends at y = -450
    let corner = stands(
        [
            [-450.0, -110.0, -432.0, 450.0],
            [-110.0, -450.0, 450.0, -432.0],
        ],
        [-432.0, 432.0, 450.0, 450.0],
    );
    // right of it: turned to face into the room, back on the right wall
    assert_eq!(
        corner.seat("right", 400.0, 560.0),
        ([170.0, -650.0, 0.0], -90)
    );
    // left of it: square, along the back wall
    assert_eq!(corner.seat("left", 400.0, 560.0), ([-650.0, 170.0, 0.0], 0));
    // what holds a placed cabinet to it: forward from the end of the return, half the return
    // from the corner cabinet's middle; to the left from the end of its back leg, half its width
    assert_eq!(corner.toward("right"), ([0.0, -1.0, 0.0], "return"));
    assert_eq!(corner.toward("left"), ([-1.0, 0.0, 0.0], "width"));
    assert_eq!(corner.toward("above"), ([0.0, 0.0, 1.0], "height"));
    // a box cabinet is its width across, either way
    assert_eq!(base.toward("right"), ([1.0, 0.0, 0.0], "width"));
    assert_eq!(base.toward("left"), ([-1.0, 0.0, 0.0], "width"));
    // on top of it: a corner cabinet of the same footprint, not turned
    assert_eq!(corner.seat("above", 900.0, 900.0), ([0.0, 0.0, 720.0], 0));

    // the cabinet now standing at the end of that return, facing into the room
    let turned = stands(
        [
            [-110.0, -468.0, 450.0, -450.0],
            [-110.0, -850.0, 450.0, -832.0],
        ],
        [444.0, -832.0, 450.0, -468.0],
    );
    // the run carries on along the wall, and so does a corner cabinet: turned too, its own
    // back in the next corner of the room
    assert_eq!(
        turned.seat("right", 400.0, 560.0),
        ([170.0, -1050.0, 0.0], -90)
    );
    assert_eq!(turned.toward("right"), ([0.0, -1.0, 0.0], "width"));
    assert_eq!(
        turned.seat("right", 900.0, 900.0),
        ([0.0, -1300.0, 0.0], -90)
    );
    // left of it is back towards the corner
    assert_eq!(turned.seat("left", 400.0, 560.0).0[1], -250.0);
    // on top: turned the same way, left sides (y = -450) and backs flush
    assert_eq!(
        turned.seat("above", 400.0, 300.0),
        ([300.0, -650.0, 720.0], -90)
    );

    // the mirror image: a left-hand corner cabinet's return is continued on its left
    let corner = stands(
        [
            [-450.0, -450.0, 110.0, -432.0],
            [432.0, -110.0, 450.0, 450.0],
        ],
        [-450.0, 432.0, 432.0, 450.0],
    );
    assert_eq!(
        corner.seat("left", 400.0, 560.0),
        ([-170.0, -650.0, 0.0], 90)
    );
    assert_eq!(corner.seat("right", 400.0, 560.0), ([650.0, 170.0, 0.0], 0));
}

#[test]
fn picked_parts_resolve_to_their_cabinets_once_and_the_hint_says_so() {
    let cabinets: Vec<String> = ["Base", "Base 2", "Wall 1", "1"]
        .map(crate::kit::prefix)
        .into();
    let picked: Vec<String> = [
        "Base Side L",
        "Base Door",
        "Base 2 Top",
        "HW hinge (Wall 1:1/Wall 1 Door:1/HW hinge:2)",
        "HW hinge",
        "Worktop",
        "1 Shelf 1",
    ]
    .map(String::from)
    .into();
    let (found, skipped) = cabinets_of(&cabinets, &picked, false);
    assert_eq!(found, ["Base", "Base 2", "Wall 1", "1"]);
    assert_eq!(skipped, ["HW hinge", "Worktop"]);
    assert_eq!(
        applies_to(&cabinets, &picked),
        "Applies to 4 cabinets: Base, Base 2, Wall 1, 1; not part of a cabinet: HW hinge, Worktop"
    );
    assert_eq!(
        applies_to(&cabinets, &picked[..2]),
        "Applies to 1 cabinet: Base"
    );
    assert_eq!(applies_to(&cabinets, &[]), "Applies to all cabinets");
    // a cabinet with no file (made before 0.5.0): by its board's name in the hint
    let old: Vec<String> = ["Old 1 Door 2", "Old 1 Side L", "HW slide"]
        .map(String::from)
        .into();
    assert_eq!(
        applies_to(&cabinets, &old),
        "Applies to 1 cabinet: Old 1; not part of a cabinet: HW slide"
    );
}

#[test]
fn the_woodwork_panel_shows_bases_worktops_cabinets_and_drawers_as_a_tree() {
    let measure = json!({"bodies": ["Run Frame_front", "Run Frame_back", "Top", "Top 2",
        "A Side L", "A Side R", "A Drawer 1 Front", "A Drawer 2 Box front",
        "B Side L", "B Door", "B End panel R",
        "C Side L", "C Drawer 1 Front", "C Drawer 2 Front", "Lone Side L", "Lone Top"]});
    let cabinet = |stack: Value| json!({"entry": "cabinet", "params": {"drawer_stack": stack}});
    let parts = [
        (
            "Lone".to_string(),
            json!({"entry": "cabinet", "params": {}}),
        ),
        (
            "A".to_string(),
            cabinet(json!([{"front": 140, "kind": "box"}, {"front": 280, "kind": "box"}])),
        ),
        ("B".to_string(), cabinet(Value::Null)),
        (
            "C".to_string(),
            cabinet(json!([{"front": 200, "kind": "box"}, {"front": 500, "kind": "sled"}])),
        ),
        (
            "Top".to_string(),
            json!({"entry": "worktop", "cabinets": ["A", "B"]}),
        ),
        (
            "Run".to_string(),
            json!({"entry": "base", "cabinets": ["A", "B", "C", "Gone"]}),
        ),
    ];
    let rows = tree(&parts, &measure);
    let got: Vec<String> = (rows.iter())
        .map(|r| {
            format!(
                "{}{} ({}) {}",
                "  ".repeat(r["indent"].as_u64().unwrap() as usize),
                r["name"].as_str().unwrap(),
                r["kind"].as_str().unwrap(),
                r["front"]
            )
        })
        .collect();
    assert_eq!(
        got,
        [
            "Run (base) null",
            "  Top (worktop) null",
            "    A (cabinet) null",
            "      Drawer 1 (drawer) 140",
            "      Drawer 2 (drawer) 280",
            "    B (cabinet) null",
            "      End panel R (end panel) null",
            "  C (cabinet) null",
            "    Drawer 1 (drawer) 200",
            "    Drawer 2 (drawer) 500",
            "Lone (cabinet) null",
        ]
    );
    // what a click selects: the whole object, as its bodies are now
    let ids: Vec<&str> = rows.iter().map(|r| r["id"].as_str().unwrap()).collect();
    // the app refuses a row id with a control character (a tab did, in panel2)
    assert!(
        ids.iter().all(|i| !i.chars().any(char::is_control)),
        "{ids:?}"
    );
    assert_eq!(ids[0], "0|base|Run");
    assert_eq!(ids[3], "3|part|A|A Drawer 1");
    let click = |n: usize| bodies(ids[n].split_once('|').unwrap().1, &measure);
    assert_eq!(click(0), ["Run Frame_front", "Run Frame_back"]);
    assert_eq!(click(1), ["Top", "Top 2"]); // a worktop split to fit the sheet: both pieces
    assert_eq!(
        click(2),
        [
            "A Side L",
            "A Side R",
            "A Drawer 1 Front",
            "A Drawer 2 Box front"
        ]
    );
    assert_eq!(click(4), ["A Drawer 2 Box front"]);
    assert_eq!(click(6), ["B End panel R"]);
    assert_eq!(click(10), ["Lone Side L", "Lone Top"]);
    // Cabinet's Mode Auto edits a whole cabinet picked; one Side L, or a side of two cabinets,
    // is still a new cabinet beside it; a front still edits
    assert_eq!(
        auto(&measure, &click(2)),
        Auto::Edit("A", "the whole cabinet")
    );
    assert_eq!(
        auto(&measure, &click(10)),
        Auto::Edit("Lone", "the whole cabinet")
    );
    let one = |b: &str| auto(&measure, &[b.to_string()]);
    assert_eq!(one("Lone Side L"), Auto::Beside("Lone"));
    assert_eq!(one("B Door"), Auto::Edit("B", "a door"));
    let mut more = click(10);
    more.push("B Side L".into());
    assert_eq!(auto(&measure, &more), Auto::Beside("Lone"));
    assert_eq!(
        Auto::Edit("A", "the whole cabinet").hint(),
        "Auto: editing A (the whole cabinet is picked)"
    );
}
