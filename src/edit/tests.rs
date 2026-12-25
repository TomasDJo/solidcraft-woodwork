use super::*;

/// The blobs of the releases that changed the shape of what a cabinet remembers, each as that
/// release wrote it: 0.5.0 is the release before the handles were split, so its `handles` is
/// the handle of every front of the cabinet, the doors' and the drawer fronts' alike. It was
/// written by the plugin of that release, built and run (a worktree at the tag). Its
/// `metadata` is the blob that release wrote, and its `params` the design's parameters
/// (`document.inspect`), so the fixture rebuilds the cabinet as it was made.
const FIXTURES: [(&str, &str); 3] = [
    ("0.5.0", include_str!("fixtures/0.5.0.json")),
    ("0.8.0", include_str!("fixtures/0.8.0.json")), // made with Units Inches
    // two drawers and a door, then Edit with Doors 0: it remembers the Shelves (1) it had
    ("0.9.0", include_str!("fixtures/0.9.0.json")),
];

/// A fixture: the blob that release wrote, and the design it was made in.
fn fixture(index: usize) -> (Value, Value) {
    let fixture: Value = serde_json::from_str(FIXTURES[index].1).unwrap();
    (
        fixture["metadata"].clone(),
        json!({"params": fixture["params"].clone()}),
    )
}

fn design() -> Value {
    json!({"params": [
        {"name": "A_width", "value": 800.0}, {"name": "A_height", "value": 720.0},
        {"name": "A_2_width", "value": 1.0}, // another cabinet's
    ]})
}

#[test]
fn a_rebuild_lists_what_the_builder_does_not_make_again() {
    // the names `lib.rs`'s `lost` gives it: Woodwork's own, which carry the cabinet's name, are
    // left out there; what is left is the user's
    let made = ["A Side L".to_string(), "A Door".to_string()];
    let have = [
        "A Side L".to_string(),
        "A Door".to_string(),
        "Fillet 1".to_string(),
        "Hole 2".to_string(),
        "Body 7".to_string(),
    ];
    assert_eq!(
        lost(&made, &have),
        ["Fillet 1", "Hole 2", "Body 7"],
        "a rebuild would drop what the builder does not make, and only that"
    );
    assert!(lost(&made, &made).is_empty());
    assert!(lost(&[], &[]).is_empty());
}

#[test]
fn a_user_name_that_looks_like_one_of_woodworks_is_not_exempted() {
    // #297: a name rule over a part of a name cannot tell Woodwork's own from a user's, and a
    // user body or feature called `Spare axis` (or any of these) would be dropped without a
    // word. Woodwork's own are recognised by the cabinet's prefix alone, in `lib.rs`.
    for name in [
        "Spare axis",
        "Spare seat 2",
        "Spare link",
        "HW thing",
        "Spare End panel L",
        "Spare Filler R",
        "Spare frame screw 1",
        "Spare Tool bolt hole 1",
        "Spare hinge cup 1",
    ] {
        assert_eq!(
            lost(&[], &[name.to_string()]),
            [name],
            "`{name}` is the user's, not Woodwork's"
        );
    }
}

#[test]
fn rebuild_anyway_is_the_runs_not_the_cabinets() {
    // per run: not remembered, so the next dialog starts unticked
    let params = json!({"name": "A", "doors": 1, "rebuild_anyway": true});
    let kept = remember("cabinet", &params, "A");
    assert_eq!(
        kept[KEY]["params"],
        json!({"name": "A", "doors": 1}),
        "{kept}"
    );
    // and a merge skips it like the selection: it is no change to the cabinet
    let (_, merged) = merge(
        &kept[KEY],
        &json!({"rebuild_anyway": true, "doors": 2}),
        &json!({}),
    )
    .unwrap();
    assert_eq!(merged["doors"], 2);
    assert_eq!(merged["rebuild_anyway"], json!(null), "{merged}");
}

#[test]
fn a_cabinet_remembers_how_it_was_made() {
    let params = json!({"width": 600, "doors": 2, "place": "right", "match": "selected",
        "_match": {"prefix": "B"}, "name": "A", "line": [{"type": "edge"}], "start_at": "right",
        "offset": 50, "faces": "flip", "width_from_line": true, "_line": {"width": "L - 50 mm"}});
    let kept = remember("cabinet", &params, "A 2");
    let ours = &kept[KEY];
    assert_eq!(ours["entry"], "cabinet");
    // the shape of the params, beside the release that wrote them (#298)
    assert_eq!(ours["spec"], SPEC);
    // under the name it got, and without where it was placed or what it was matched to; the
    // line it stands along stays, for Apply settings to read again (not the expression made
    // from it, which the width parameter keeps)
    assert_eq!(
        ours["params"],
        json!({"width": 600, "doors": 2, "name": "A 2", "line": [{"type": "edge"}],
            "start_at": "right", "offset": 50, "faces": "flip", "width_from_line": true})
    );
}

#[test]
fn an_edit_keeps_what_is_not_changed() {
    let made = remember(
        "cabinet",
        &json!({"width": 600, "shelves": 1, "doors": 2}),
        "A",
    );
    let changes = json!({"shelves": 3, "doors": null, "handles": "keep", "door_handles": "keep", "shelf_pins": "yes",
        "labels": "no", "door_hinge": "right"});
    let (entry, params) = merge(&made[KEY], &changes, &design()).unwrap();
    assert_eq!(entry, "cabinet");
    assert_eq!(params["shelves"], 3);
    assert_eq!(params["doors"], 2); // empty in the dialog: as it was
    assert_eq!(params.get("handles"), None); // keep: as it was, the default
    assert_eq!(params["shelf_pins"], true);
    assert_eq!(params["labels"], false);
    assert_eq!(params["door_hinge"], "right");
    // the width is the design's, where it was changed since, and its parameter is kept
    assert_eq!(params["width"], 800.0);
    assert_eq!(
        params["_existing"],
        json!({"width": 800.0, "height": 720.0})
    );
}

#[test]
fn the_drawer_front_height_and_side_are_kept_or_changed() {
    // made with 140, changed in the design since: the design's value is built again
    let made = remember("cabinet", &json!({"drawers": 3, "drawer_height": 140}), "A");
    let design = json!({"params": [{"name": "A_drawer_height", "value": 160.0}]});
    let (_, params) = merge(&made[KEY], &json!({"doors": 1}), &design).unwrap();
    assert_eq!(
        (&params["drawer_height"], &params["doors"]),
        (&json!(160.0), &json!(1))
    );
    let changes = json!({"drawer_height": 120, "drawers_at": "bottom"});
    let (_, params) = merge(&made[KEY], &changes, &design).unwrap();
    assert_eq!(params["drawer_height"], 120);
    assert_eq!(params["drawers_at"], "bottom");
    assert_eq!(params["_existing"]["drawer_height"], 160.0);
    let (_, params) = merge(&made[KEY], &json!({"drawers_at": "keep"}), &design).unwrap();
    assert_eq!(params.get("drawers_at"), None);
    let corner = remember("corner", &json!({}), "A");
    assert!(merge(&corner[KEY], &json!({"drawer_height": 120}), &design).is_err());
    assert!(merge(&corner[KEY], &json!({"drawers_at": "top"}), &design).is_err());
    // beside doors the empty height was kept as 150: taking the doors away makes them alike
    let mixed = remember("cabinet", &json!({"drawers": 3, "doors": 1}), "A");
    let design = json!({"params": [{"name": "A_drawer_height", "value": 150.0}]});
    let (_, params) = merge(&mixed[KEY], &json!({"doors": 0}), &design).unwrap();
    assert_eq!(params["drawer_height"], 0);
    let changes = json!({"doors": 0, "drawer_height": 140});
    let (_, params) = merge(&mixed[KEY], &changes, &design).unwrap();
    assert_eq!(params["drawer_height"], 140);
    let (_, params) = merge(&mixed[KEY], &json!({"shelves": 2}), &design).unwrap();
    assert_eq!(params["drawer_height"], 150.0);
}

#[test]
fn sizes_come_back_in_mm() {
    let made = remember("cabinet", &crate::units::inches(json!({"width": 24})), "A");
    let design = json!({"params": [{"name": "A_width", "value": 609.6}]});
    let (_, params) = merge(&made[KEY], &json!({}), &design).unwrap();
    assert_eq!(params["width"], 609.6);
    assert_eq!(params["_existing"]["width"], 609.6);
    let design = json!({"params": [{"name": "A_reveal", "value": 2.0}]});
    let (_, params) = merge(&made[KEY], &json!({}), &design).unwrap();
    assert_eq!(params["reveal"], 2.0);
}

#[test]
fn a_field_of_the_other_kind_of_cabinet_is_refused() {
    let corner = remember("corner", &json!({"doors": "none"}), "A");
    let (_, params) = merge(
        &corner[KEY],
        &json!({"corner_doors": "hinged left"}),
        &design(),
    )
    .unwrap();
    assert_eq!(params["doors"], "hinged left");
    assert!(merge(&corner[KEY], &json!({"dividers": 1}), &design()).is_err());
    let cabinet = remember("cabinet", &json!({}), "A");
    assert!(merge(&cabinet[KEY], &json!({"shape": "diagonal"}), &design()).is_err());
    assert!(merge(&cabinet[KEY], &json!({"corner_doors": "none"}), &design()).is_err());
    // design-wide: Woodwork settings and Apply settings change it
    assert!(merge(&cabinet[KEY], &json!({"joints": "dowels"}), &design()).is_err());
    assert!(merge(&cabinet[KEY], &json!({"reveal": 3}), &design()).is_err());
    let (_, params) = merge(&cabinet[KEY], &json!({"width": 500}), &design()).unwrap();
    assert_eq!(params["width"], 500);
    // made before cabinets remembered, or not by this plugin
    assert!(merge(&Value::Null, &json!({}), &design()).is_err());
}

#[test]
fn where_it_stands() {
    // turned a quarter and moved: the list has the translation in the last row
    let transform = json!([
        [0.0, 1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [100.0, 200.0, 300.0, 1.0]
    ]);
    let tree = json!({"components": [
        {"name": "Room", "occurrences": [{"parent": 0}]},
        {"name": "A", "occurrences": [{"parent": 7, "grounded": false, "transform": transform}]},
    ]});
    let (parent, matrix, grounded) = placement(&tree, "A").unwrap();
    assert_eq!(parent, 7);
    assert!(!grounded);
    assert_eq!(
        matrix,
        json!([
            [0.0, -1.0, 0.0, 100.0],
            [1.0, 0.0, 0.0, 200.0],
            [0.0, 0.0, 1.0, 300.0]
        ])
    );
    assert!(placement(&tree, "B").is_err());
}

#[test]
fn boards_keep_their_own_material() {
    let measure = json!({"bodies": [
        {"name": "A Door", "material": "Oak"}, {"name": "A Top", "material": "MDF"},
        {"name": "A Back", "material": "Default"}, {"name": "B Door", "material": "Oak"},
    ]});
    let bodies = ["A Door", "A Top", "A Back"].map(String::from);
    let found = materials(&measure, &bodies);
    assert_eq!(found.len(), 2);
    assert_eq!(found["Oak"], ["A Door"]);
    assert_eq!(found["MDF"], ["A Top"]);
}

#[test]
fn a_cabinet_knows_its_links() {
    // B stands against A and C against B: B's own link holds it to A, C's hangs on it
    let tree = json!({"components": [
        {"name": "A", "occurrences": [{"id": 2}]}, {"name": "B", "occurrences": [{"id": 12}]},
        {"name": "C", "occurrences": [{"id": 22}]}, {"name": "B Door", "occurrences": [{"id": 14}]},
    ]});
    let joints = json!({"joints": [
        {"name": "B link", "a": 2, "b": 12}, {"name": "C link", "a": 12, "b": 22},
        {"name": "B Door hinge", "a": 12, "b": 14},
    ]});
    assert_eq!(
        links(&tree, &joints, "B"),
        [("B link".to_string(), true), ("C link".to_string(), false)]
    );
    assert_eq!(hanging(&tree, &joints, "B"), ["C"]);
    assert_eq!(hanging(&tree, &joints, "A"), ["B"]);
    assert!(links(&tree, &joints, "C").iter().all(|link| link.1));
    assert!(hanging(&tree, &joints, "Gone").is_empty());
}

#[test]
fn fronts_and_the_reveal_survive_an_edit() {
    let made = remember(
        "cabinet",
        &json!({"doors": 2, "fronts": "inset", "reveal": 3}),
        "A",
    );
    // the reveal changed in the design since: the design's value wins, the fronts are kept
    let design = json!({"params": [{"name": "A_reveal", "value": 2.5}]});
    let keep = json!({"fronts": "keep", "shelves": 2});
    let (_, params) = merge(&made[KEY], &keep, &design).unwrap();
    assert_eq!(
        (&params["fronts"], &params["reveal"]),
        (&json!("inset"), &json!(2.5))
    );
    assert_eq!(params["_existing"]["reveal"], 2.5);
    let change = json!({"fronts": "overlay"});
    let (_, params) = merge(&made[KEY], &change, &design).unwrap();
    assert_eq!(
        (&params["fronts"], &params["reveal"]),
        (&json!("overlay"), &json!(2.5))
    );
    // a corner takes its fronts too
    let corner = remember("corner", &json!({}), "A");
    let (_, params) = merge(&corner[KEY], &json!({"fronts": "inset"}), &design).unwrap();
    assert_eq!(params["fronts"], "inset");
}

#[test]
fn the_top_survives_an_edit() {
    let made = remember("cabinet", &json!({"top": "rails", "doors": 2}), "A");
    let (_, params) = merge(&made[KEY], &json!({"top": "keep"}), &design()).unwrap();
    assert_eq!(params["top"], "rails");
    let (_, params) = merge(&made[KEY], &json!({"top": "full"}), &design()).unwrap();
    assert_eq!(params["top"], "full");
    let corner = remember("corner", &json!({}), "A");
    assert!(merge(&corner[KEY], &json!({"top": "rails"}), &design()).is_err());
}

#[test]
fn the_finger_width_is_read_as_its_mode() {
    // The finger width of 0 is "as wide as the boards are thick": the parameter is then the
    // thickness, not a width of its own (#333). Its expression says which it is, and the
    // two are different choices, though the same width today.
    let made = remember("cabinet", &json!({"joints": "finger"}), "A");
    let auto = json!({"params": [
        {"name": "A_finger_width", "value": 18.0, "expression": "A_thickness"},
    ]});
    let (_, params) = merge(&made[KEY], &json!({}), &auto).unwrap();
    assert_eq!(params["finger_width"], 0.0);
    assert_eq!(params["_existing"]["finger_width"], 0.0);
    // a width of its own is that width
    let fixed = json!({"params": [
        {"name": "A_finger_width", "value": 18.0, "expression": "18 mm"},
    ]});
    let (_, params) = merge(&made[KEY], &json!({}), &fixed).unwrap();
    assert_eq!(params["finger_width"], 18.0);
    assert_eq!(params["_existing"]["finger_width"], 18.0);
}

#[test]
fn the_plinth_type_survives_an_edit() {
    for entry in ["cabinet", "corner"] {
        let made = remember(entry, &json!({"plinth": 100, "plinth_type": "legs"}), "A");
        let (_, params) = merge(&made[KEY], &json!({"plinth_type": "keep"}), &design()).unwrap();
        assert_eq!(params["plinth_type"], "legs");
        let (_, params) = merge(&made[KEY], &json!({"plinth_type": "notch"}), &design()).unwrap();
        assert_eq!(params["plinth_type"], "notch");
    }
    let made = remember(
        "cabinet",
        &json!({"plinth": 100, "plinth_type": "casters"}),
        "A",
    );
    let (_, params) = merge(&made[KEY], &json!({"plinth_type": "keep"}), &design()).unwrap();
    assert_eq!(params["plinth_type"], "casters");
}

#[test]
fn the_plinth_set_back_survives_an_edit() {
    let made = remember(
        "cabinet",
        &crate::units::inches(json!({"plinth_setback": 3})),
        "A",
    );
    let (_, params) = merge(&made[KEY], &json!({}), &design()).unwrap();
    assert_eq!(params["plinth_setback"], 76.2);
    // the parameter, where the user may have changed it
    let design = json!({"params": [{"name": "A_plinth_setback", "value": 101.6}]});
    let (_, params) = merge(&made[KEY], &json!({}), &design).unwrap();
    assert_eq!(params["plinth_setback"], 101.6); // Woodwork settings' field, not Edit's
    assert_eq!(params["_existing"]["plinth_setback"], 101.6);
}

#[test]
fn the_wall_mount_is_kept_or_changed() {
    let made = remember(
        "cabinet",
        &crate::units::inches(json!({"wall_mount": "cleat"})),
        "A",
    );
    let design = json!({"params": [{"name": "A_cleat_height", "value": 88.9},
                                   {"name": "A_cleat_thickness", "value": 19.05},
                                   {"name": "A_wall_rail", "value": 0.0}]});
    let (_, params) = merge(&made[KEY], &json!({"wall_mount": "keep"}), &design).unwrap();
    assert_eq!(params["wall_mount"], "cleat");
    // the cleat's sizes come back from the design
    assert_eq!(params["cleat_height"], 88.9);
    assert_eq!(params["cleat_thickness"], 19.05);
    // the steel rail's parameter is known, so a rebuild changes it rather than adds it
    assert_eq!(params["_existing"]["wall_rail"], 0.0);
    let (_, params) = merge(&made[KEY], &json!({"wall_mount": "steel"}), &design).unwrap();
    assert_eq!(params["wall_mount"], "steel");
    // a corner cabinet too, with its return's rail known
    let corner = remember("corner", &json!({}), "A");
    let design = json!({"params": [{"name": "A_wall_rail_return", "value": 0.0}]});
    let (entry, params) = merge(&corner[KEY], &json!({"wall_mount": "rail"}), &design).unwrap();
    assert_eq!(
        (entry.as_str(), &params["wall_mount"]),
        ("corner", &json!("rail"))
    );
    assert_eq!(params["_existing"]["wall_rail_return"], 0.0);
}

#[test]
fn the_hook_hides_what_the_picked_cabinet_does_not_take() {
    // `document.inspect` with body names: a corner C (it has C_return) and a box Base
    let design = json!({
        "bodies": ["C Side L", "C Back return", "Base Side L", "Base Door 1", "F Leg front left", "F Apron L"],
        "params": [{"name": "C_return", "value": 900.0}, {"name": "Base_width", "value": 600.0}],
        "selection": [{"type": "body", "name": "Base Door 1"}],
    });
    let face = |body: &str| json!({"selection": [{"type": "face", "body": body, "index": 2}]});
    let hidden_keys = |reply: Value| {
        let mut reply = reply.as_object().cloned().unwrap_or_default();
        reply.remove("place"); // Auto, in Edit too
        assert!(reply.values().all(|f| f == &json!({"visible": false})));
        reply.keys().cloned().collect::<Vec<_>>()
    };
    let sorted = |keys: &[&[&str]]| {
        let mut all: Vec<String> = keys.concat().into_iter().map(String::from).collect();
        all.sort();
        all
    };
    let box_only = sorted(&[&BOX_ONLY]);
    assert_eq!(
        hidden_keys(hidden(&face("C Back return"), &design)),
        box_only
    );
    // a corner cabinet is getting the wall mount: shown
    assert!(!box_only.contains(&"wall_mount".to_string()));
    let box_cabinet = sorted(&[&CORNER_ONLY]);
    assert_eq!(
        hidden_keys(hidden(&face("Base Side L"), &design)),
        box_cabinet
    );
    // an empty field falls back to the design's selection, as the run does
    assert_eq!(
        hidden_keys(hidden(&json!({"selection": []}), &design)),
        box_cabinet
    );
    // not a cabinet, or nothing selected: everything shown
    assert_eq!(hidden(&face("Sketch body"), &design), json!({}));
    let nothing = json!({"bodies": ["C Side L"], "params": [{"name": "C_return"}]});
    assert_eq!(hidden(&json!({}), &nothing), json!({}));
}

#[test]
fn every_edit_field_a_kind_takes_is_one_merge_takes() {
    let design = json!({});
    let corner = remember("corner", &json!({}), "C");
    let cabinet = remember("cabinet", &json!({}), "B");
    for key in BOX_ONLY {
        let change = json!({ key: 1 });
        assert!(merge(&corner[KEY], &change, &design).is_err(), "{key}");
        assert!(merge(&cabinet[KEY], &change, &design).is_ok(), "{key}");
    }
    for key in CORNER_ONLY {
        let change = json!({ key: "diagonal" });
        assert!(merge(&cabinet[KEY], &change, &design).is_err(), "{key}");
        assert!(merge(&corner[KEY], &change, &design).is_ok(), "{key}");
    }
    // corner_doors are the corner's doors
    let (_, params) = merge(&corner[KEY], &json!({"corner_doors": "none"}), &design).unwrap();
    assert_eq!(params["doors"], "none");
}

#[test]
fn joinery_sizes_come_from_parameters_and_counts_only_tell_kit() {
    let remembered = json!({"entry": "cabinet", "params": {"name": "K", "joints": "dowels"}});
    let design = json!({"params": [
        {"name": "K_joint_spacing", "value": 120.0}, {"name": "K_dowels", "value": 20.0}
    ]});
    let (_, params) = merge(&remembered, &json!({"shelves": 2}), &design).unwrap();
    assert_eq!(params["joints"], "dowels");
    assert_eq!(params["joint_spacing"], 120.0);
    assert!(params.get("dowels").is_none());
    assert_eq!(params["_existing"]["dowels"], 20.0);
}

#[test]
fn holes_from_the_old_joinery_function_become_the_same_joint_at_build() {
    let remembered = json!({"entry": "cabinet", "params": {"name": "K"}, "joinery": "dowel"});
    let (_, params) = merge(&remembered, &json!({"shelves": 2}), &json!({})).unwrap();
    assert_eq!(params["joints"], "dowels");
    let remembered = json!({"entry": "cabinet", "params": {"name": "K", "joints": "none"},
        "joinery": "confirmat"});
    let (_, params) = merge(&remembered, &json!({}), &json!({})).unwrap();
    assert_eq!(params["joints"], "confirmat");
}

#[test]
fn the_dialog_shows_the_cabinet_as_it_is_and_unchanged_builds_nothing() {
    let made = remember(
        "cabinet",
        &json!({"doors": 2, "drawers": 1, "shelf_pins": true,
        "plinth": 100, "plinth_type": "legs", "fronts": "inset", "drawer_height": 140}),
        "A",
    );
    let design = json!({"params": [{"name": "A_drawer_height", "value": 160.0}]});
    let (entry, base) = merge(&made[KEY], &json!({}), &design).unwrap();
    let shown = shown(&entry, &base);
    assert_eq!(shown["doors"], 2);
    assert_eq!(shown["drawer_height"], 160.0); // from the design, not what it remembered
    assert_eq!(
        (&shown["shelf_pins"], &shown["plinth"]),
        (&json!(true), &json!("yes"))
    );
    assert_eq!(shown["fronts"], "inset");
    assert_eq!(shown["labels"], "no");
    // a corner's doors are its corner_doors
    let corner = remember("corner", &json!({"doors": "hinged left"}), "C");
    let (entry, params) = merge(&corner[KEY], &json!({}), &json!({"params": []})).unwrap();
    assert_eq!(edit_shown_doors(&entry, &params), json!("hinged left"));
    // the dialog's values sent back as they are: nothing to build; one change: something
    let mut asis = Map::new();
    for (k, v) in &shown {
        asis.insert(k.clone(), v.clone());
    }
    asis.insert("doors".into(), json!(2.0)); // a number written another way is the same
    asis.insert("plinth".into(), json!(100)); // `settings::edit_plinth` turns Yes into the height
    let (_, params) = merge(&made[KEY], &Value::Object(asis.clone()), &design).unwrap();
    assert!(changed(&params, &base).is_empty());
    asis.insert("drawers".into(), json!(2));
    let (_, params) = merge(&made[KEY], &Value::Object(asis), &design).unwrap();
    assert_eq!(changed(&params, &base), ["drawers"]);
}

#[test]
fn one_cabinet_shows_its_values_and_hides_the_other_kinds_fields() {
    let kept = shown(
        "cabinet",
        &json!({"doors": 1, "drawers": 1, "fronts": "overlay", "joints": "dowels"}),
    );
    let sizes = json!({"width": 450.0, "drawer_height": 180.0});
    let reply = fields("cabinet", &kept, sizes.as_object().unwrap(), SPEC as u64);
    assert_eq!(reply["drawers"], json!({"default": 1}));
    assert_eq!(reply["width"], json!({"default": 450.0}));
    assert_eq!(reply["drawer_height"], json!({"default": 180.0}));
    assert_eq!(reply["corner_doors"], json!({"visible": false}));
    assert_eq!(reply["return"], json!({"visible": false}));
    assert!(reply.get("joints").is_none()); // design-wide: not Edit's
    let corner = shown("corner", &json!({"doors": "hinged left"}));
    let reply = fields("corner", &corner, &Map::new(), SPEC as u64);
    assert_eq!(reply["corner_doors"], json!({"default": "hinged left"}));
    assert_eq!(reply["doors"], json!({"visible": false}));
    // a run leaves out the other kind's fields, which the dialog sends hidden
    let changes = taken(
        "corner",
        &json!({"doors": 0, "corner_doors": "none", "selection": []}),
    );
    assert_eq!(changes, json!({"corner_doors": "none", "selection": []}));
}

fn edit_shown_doors(entry: &str, params: &Value) -> Value {
    shown(entry, params)["corner_doors"].clone()
}

#[test]
fn a_value_left_out_is_the_one_the_dialog_shows() {
    // two doors: Cabinet has no hinge side for them, so none is remembered; Edit shows Left
    let base = json!({"doors": 2});
    assert!(changed(&json!({"doors": 2, "door_hinge": "left"}), &base).is_empty());
    assert_eq!(
        changed(&json!({"doors": 2, "door_hinge": "right"}), &base),
        ["door_hinge"]
    );
}
#[test]
fn a_design_wide_setting_is_refused_not_ignored() {
    let why = design_wide("cabinet", &json!({"joints": "none"})).unwrap_err();
    assert!(
        why.contains("Woodwork setting") && why.contains("Apply settings"),
        "{why}"
    );
    assert!(design_wide("corner", &json!({"finger_width": 20})).is_err());
    // what the Cabinet dialog sends with every Edit, Keep, and the cabinet's own fields pass
    assert!(design_wide(
        "cabinet",
        &json!({"joints": "keep", "material": "Oak", "plinth": "yes", "shelves": 2})
    )
    .is_ok());
}

#[test]
fn the_grip_gap_comes_from_its_parameter() {
    // an inch cabinet with grip edges: the gap as the design has it now
    let made = remember(
        "cabinet",
        &crate::units::inches(json!({"handles": "grip", "grip_gap": 0.75})),
        "A",
    );
    let design = json!({"params": [{"name": "A_grip_gap", "value": 25.4}]});
    let (_, params) = merge(&made[KEY], &json!({}), &design).unwrap();
    assert_eq!(params["grip_gap"], 25.4);
    assert_eq!(params["_existing"]["grip_gap"], 25.4);
}

#[test]
fn the_false_back_comes_from_its_parameter() {
    // an inch cabinet: the distance as the design has it now (0 when taken away)
    let made = remember(
        "cabinet",
        &crate::units::inches(json!({"slide_type": "wood", "false_back": 4.0})),
        "A",
    );
    for mm in [50.8, 0.0] {
        let design = json!({"params": [{"name": "A_false_back", "value": mm}]});
        let (_, params) = merge(&made[KEY], &json!({}), &design).unwrap();
        assert_eq!(params["false_back"], mm);
        assert_eq!(params["_existing"]["false_back"], mm);
    }
}

#[test]
fn edit_starts_at_the_cabinets_shelf_support() {
    // a cabinet on pilaster strips shows strips, not the `pins` fallback (#264)
    for entry in ["cabinet", "corner"] {
        let made = remember(
            entry,
            &json!({"shelf_pins": true, "shelf_support": "strips"}),
            "A",
        );
        let (entry, base) = merge(&made[KEY], &json!({}), &design()).unwrap();
        let reply = fields(&entry, &shown(&entry, &base), &Map::new(), SPEC as u64);
        assert_eq!(reply["shelf_support"], json!({"default": "strips"}));
    }
}

#[test]
fn the_door_handles_go_through_edit() {
    // a chosen value survives `merge` and the dialog shows it; Edit can change it
    let made = remember("cabinet", &json!({"doors": 1, "door_handles": "pull"}), "A");
    let (entry, base) = merge(&made[KEY], &json!({}), &design()).unwrap();
    assert_eq!(base["door_handles"], "pull");
    assert_eq!(shown(&entry, &base)["door_handles"], "pull");
    let reply = fields(&entry, &shown(&entry, &base), &Map::new(), SPEC as u64);
    assert_eq!(reply["door_handles"], json!({"default": "pull"}));
    let (_, params) = merge(&made[KEY], &json!({"door_handles": "knob"}), &design()).unwrap();
    assert_eq!(changed(&params, &base), ["door_handles"]);
    // a cabinet that remembers none shows none (`assumed`)
    let old = remember("cabinet", &json!({"doors": 1}), "A");
    let (entry, base) = merge(&old[KEY], &json!({}), &design()).unwrap();
    let reply = fields(&entry, &shown(&entry, &base), &Map::new(), SPEC as u64);
    assert_eq!(reply["door_handles"], json!({"default": "none"}));
}

#[test]
fn the_hook_starts_place_at_the_cabinets_line() {
    let line = json!([{"type": "external_sketch_curve", "sketch": 1, "id": "l1", "box": [0, 1]}]);
    let params = json!({"name": "A", "doors": 1, "line": line, "start_at": "right", "offset": 40,
        "width_from_line": true, "height_line": [], "faces": "away"});
    let kept = shown("cabinet", &params);
    let reply = fields("cabinet", &kept, &Map::new(), SPEC as u64);
    assert_eq!(reply["place"], json!({"default": "line"}));
    assert_eq!(reply["line"], json!({"default": line}));
    assert_eq!(reply["start_at"], json!({"default": "right"}));
    assert_eq!(reply["offset"], json!({"default": 40}));
    assert_eq!(reply["width_from_line"], json!({"default": true}));
    // placed otherwise: Place Auto, no line field
    let kept = shown("cabinet", &json!({"name": "A", "doors": 1}));
    let reply = fields("cabinet", &kept, &Map::new(), SPEC as u64);
    assert_eq!(reply["place"], json!({"default": "auto"}));
    assert!(
        reply.get("line").is_none() && reply.get("offset").is_none(),
        "{reply}"
    );
}

#[test]
fn a_pick_sent_back_is_the_remembered_one_but_another_is_not() {
    let kept =
        json!([{"type": "edge", "body": "Wall", "index": 4, "box": [0, 1], "point": [1, 2, 3]}]);
    let back = json!([{"type": "edge", "body": "Wall", "index": 4}]);
    assert!(same_pick(&back, &kept));
    assert!(!same_pick(
        &json!([{"type": "edge", "body": "Wall", "index": 5}]),
        &kept
    ));
    assert!(!same_pick(&json!([]), &kept));
    // a fresh click on an edge with the remembered number, but another point (the body's edges
    // were renumbered) is a new pick; one sent back with the same point is not
    let fresh = json!([{"type": "edge", "body": "Wall", "index": 4, "point": [9, 9, 9]}]);
    assert!(!same_pick(&fresh, &kept));
    let echo = json!([{"type": "edge", "body": "Wall", "index": 4, "point": [1, 2, 3]}]);
    assert!(same_pick(&echo, &kept));
}

// The three module tests CodeRabbit asked for on #344 (merged): the run's shared parameter and
// the `_run` it is remembered by. They guard the behaviour that pull request brought, and pass
// with and without the fix that follows it: they are not its coverage.
#[test]
fn the_run_a_height_follows_is_restored_from_the_design() {
    // #332: the run's shared parameter the height follows is read from the design, not
    // remembered: the cabinet of the run keeps following it when a base lowers its height.
    let design = json!({"params": [
        {"name": "Run_A_height", "value": 900.0, "expression": "Top_l1"},
        {"name": "A_height", "value": 702.0, "expression": "Run_A_height - 208 mm"},
    ]});
    let made = remember("cabinet", &json!({"name": "A", "base_lift": 208}), "A");
    let (_, params) = merge(&made[KEY], &json!({}), &design).unwrap();
    assert_eq!(params["_run"], json!({"height": "Run_A_height"}));
    // the height given another value (Edit): the cabinet leaves the run
    let (_, params) = merge(&made[KEY], &json!({"height": 800}), &design).unwrap();
    assert_eq!(params["_run"], json!(null));
    // a cabinet whose height follows nothing: no run
    let design = json!({"params": [{"name": "A_height", "value": 702.0, "expression": "702 mm"}]});
    let (_, params) = merge(&made[KEY], &json!({}), &design).unwrap();
    assert_eq!(params["_run"], json!(null));
}

#[test]
fn the_run_is_not_a_change_of_its_own() {
    // `_run` is the state of the run as the design has it now: it is not a change of the
    // cabinet, so an Edit that changes nothing builds nothing.
    let params = json!({"name": "A", "_run": {"height": "Run_A_height"}});
    let base = json!({"name": "A"});
    assert!(changed(&params, &base).is_empty());
    assert!(changed(&base, &params).is_empty());
}

#[test]
fn the_run_is_not_remembered() {
    // `_run` is read from the design on the next build, not remembered: a cabinet's metadata
    // keeps no trace of the run it was in.
    let params = json!({"name": "A", "base_lift": 208, "_run": {"height": "Run_A_height"}});
    let kept = remember("cabinet", &params, "A");
    assert_eq!(
        kept[KEY]["params"],
        json!({"name": "A", "base_lift": 208}),
        "{kept}"
    );
}

#[test]
fn a_line_is_attached_changed_and_merged_into_what_the_cabinet_remembers() {
    let remembered = json!({"entry": "cabinet", "params": {"name": "A", "doors": 1}});
    let line = json!([{"type": "external_sketch_curve", "sketch": 1, "id": "l1"}]);
    let changes =
        json!({"line": line, "offset": 100, "start_at": "right", "width_from_line": true});
    let (_, params) = merge(&remembered, &changes, &json!({})).unwrap();
    assert_eq!(params["line"], line);
    assert_eq!(
        (params["offset"].clone(), params["start_at"].clone()),
        (json!(100), json!("right"))
    );
    let base = merge(&remembered, &json!({}), &json!({})).unwrap().1;
    let mut moved: Vec<String> = changed(&params, &base);
    moved.sort();
    assert_eq!(moved, ["line", "offset", "start_at", "width_from_line"]);
}

#[test]
fn the_expression_the_height_follows_is_not_a_change_of_its_own() {
    // #346: `_own` is the plugin's own bookkeeping: the height's expression, the one the user
    // wrote. It is not a change: a rebuild whose only difference is it builds nothing, and a
    // height given another value is a change by itself.
    let base = json!({"height": 900.0, "_own": {"height": "Tall - 100 mm"}});
    assert!(changed(&base, &base).is_empty());
    // the expression is another one: still the plugin's own bookkeeping, not a change
    let other = json!({"height": 900.0, "_own": {"height": "Tall - 208 mm"}});
    assert!(changed(&other, &base).is_empty());
    // the height given another value: the expression is not kept, and that is the change
    let typed = json!({"height": 800.0});
    assert_eq!(changed(&typed, &base), ["height"]);
}

#[test]
fn a_cabinet_does_not_remember_the_expression_its_height_follows() {
    // #346: `_own` is the plugin's own bookkeeping, not a value of the user's: it is not
    // remembered on the component.
    let params = json!({"width": 600, "_own": {"height": "Tall - 100 mm"}});
    let kept = remember("cabinet", &params, "A");
    assert_eq!(kept[KEY]["params"], json!({"width": 600, "name": "A"}));
}

#[test]
fn the_height_keeps_the_expression_the_user_wrote() {
    // #346: the design's expression for the height is the user's own: it is kept, so that a
    // base which lowers the height lowers the expression and not the number.
    let design = json!({"params": [
        {"name": "Tall", "value": 1000.0, "expression": "1000 mm"},
        {"name": "A_height", "value": 900.0, "expression": "Tall - 100 mm"},
    ]});
    let remembered = json!({"entry": "cabinet", "params": {"name": "A"}});
    let (_, params) = merge(&remembered, &json!({}), &design).unwrap();
    assert_eq!(params["_own"], json!({"height": "Tall - 100 mm"}));
    // a height with no expression of its own: nothing to keep
    let plain = json!({"params": [
        {"name": "A_height", "value": 900.0, "expression": "900 mm"},
    ]});
    let (_, params) = merge(&remembered, &json!({}), &plain).unwrap();
    assert_eq!(params.get("_own"), None);
}

/// A cabinet made by an older release is brought up to date before it is built again (#298):
/// the handles were one field for every front of it, and the split made two. The doors keep
/// the pull they had.
#[test]
fn a_cabinet_from_an_older_release_keeps_its_door_pull() {
    let (metadata, design) = fixture(0);
    let (entry, params) = merge(&metadata[KEY], &json!({}), &design).unwrap();
    assert_eq!(entry, "cabinet");
    // the doors' handle: the old `handles` was the doors' handle too
    assert_eq!(params["door_handles"], "pull");
    // and the drawer fronts' own, unchanged
    assert_eq!(params["handles"], "pull");
    // and it builds: each door's two pull holes, as that release cut them
    let (commands, _) = crate::cabinet::build(&params).unwrap();
    let names: Vec<String> = commands
        .iter()
        .map(|c| c.1["name"].as_str().unwrap_or("").to_string())
        .collect();
    for door in ["A Door L", "A Door R"] {
        for hole in ["handle 1", "handle 2"] {
            let body = format!("{door} {hole}");
            assert!(names.contains(&body), "{body} is missing: {names:?}");
        }
    }
}

/// A cabinet 0.8.0 made in inches (#408) keeps every size: its remembered inches are mm now, and
/// built again it changes none of its parameters.
#[test]
fn an_inch_cabinet_of_0_8_0_keeps_its_sizes() {
    let (metadata, design) = fixture(1);
    assert_eq!(metadata[KEY]["params"]["width"], 24);
    let (entry, params) = merge(&metadata[KEY], &json!({}), &design).unwrap();
    assert_eq!(
        (&params["units"], &params["unit"]),
        (&json!(null), &json!("in"))
    );
    for (key, mm) in [
        ("width", 609.6),
        ("height", 876.3),
        ("thickness", 19.05),
        ("drawer_height", 139.7),
        ("plinth", 101.6),
        ("reveal", 3.0), // was mm already
    ] {
        assert_eq!(params[key].as_f64(), Some(mm), "{key}");
    }
    assert_eq!(params["_defaults"]["plinth"], 101.6);
    let (commands, _) = crate::cabinet::build(&params).unwrap();
    let written: Vec<_> = commands
        .iter()
        .filter(|c| c.0.starts_with("parameters."))
        .filter(|c| !c.1["name"].as_str().unwrap_or("").starts_with("HW_"))
        .filter(|c| c.1["name"] != "A_dowels") // a count, given again each time
        .collect();
    assert!(written.is_empty(), "{written:?}");
    // Apply settings with what that design stored has nothing to build again
    let stored = json!({"document": {"settings": {"units": "in", "thickness": 19.05, "reveal": 3.0,
        "plinth": 101.6, "back_thickness": 6.35}}});
    let applied = crate::settings::apply(&entry, &params, &stored, false);
    assert!(applied.is_none(), "{:?}", applied.map(|a| a.1));
    // the file Edit reads, from that release too: brought to mm as it is read
    let mut file =
        json!({"entry": "cabinet", "spec": 1, "units": "in", "shown": {"drawer_height": 5.5}});
    crate::units::remembered("_get_blob", &mut file);
    let reply = fields(
        "cabinet",
        file["shown"].as_object().unwrap(),
        &Map::new(),
        1,
    );
    assert_eq!(reply["drawer_height"]["default"], 139.7);
}

/// The first step of the chain: the handles were one field for every front of the cabinet, the
/// doors' and the drawer fronts' alike (#298). A cabinet of a release that already has the
/// field keeps it, and a handle the doors do not take is none for them.
#[test]
fn the_first_step_gives_the_doors_the_handle_they_had() {
    // a cabinet of a release that already has the field: it is left alone (the values differ,
    // so an overwrite would show)
    let split = json!({"handles": "pull", "door_handles": "none"});
    let split = split.as_object().unwrap();
    assert_eq!(migrate(split, 0), *split);
    // the old handle was the doors' handle too
    for handle in ["knob", "pull", "grip", "groove"] {
        let old = json!({"handles": handle});
        let old = old.as_object().unwrap();
        let migrated = migrate(old, 0);
        assert_eq!(migrated["door_handles"], handle);
        // the drawer fronts keep the handle they had: nothing else changes
        assert_eq!(migrated["handles"], handle);
    }
    // a tab is the drawer bottom's own, and the doors never took one
    let tab = json!({"handles": "tab"});
    let tab = tab.as_object().unwrap();
    assert_eq!(migrate(tab, 0)["door_handles"], "none");
    // no handles at all: none
    let none = json!({});
    let none = none.as_object().unwrap();
    assert_eq!(migrate(none, 0)["door_handles"], "none");
    // a handle the doors do not take at all (`fittings::door_handles` would refuse it): none
    let other = json!({"handles": "ring"});
    let other = other.as_object().unwrap();
    assert_eq!(migrate(other, 0)["door_handles"], "none");
}

/// A cabinet of 0.5.0 keeps following the settings after the migration (#298): the door-handle
/// setting is applied to a cabinet that took the old default, and one that chose its own handle
/// keeps it. The migration gives the doors the old handle, but the old default too: without it
/// the migrated handle reads as a choice of the cabinet's own, and Apply settings leaves it
/// alone.
#[test]
fn a_migrated_cabinet_keeps_following_the_settings() {
    let stored = json!({"document": {"settings": {"door_handles": "pull"}}});
    let (metadata, design) = fixture(0);
    // a cabinet of 0.5.0 that took the old default: the handles it had are the default's
    let mut took = metadata.clone();
    took[KEY]["params"]["handles"] = json!("none");
    let (_, params) = merge(&took[KEY], &json!({}), &design).unwrap();
    let (p, changed) = crate::settings::apply("cabinet", &params, &stored, false)
        .expect("Apply settings has the door handle to change");
    assert_eq!(p["door_handles"], "pull", "{p}");
    assert!(changed.contains(&"door_handles".to_string()), "{changed:?}");
    // one that chose its own handle keeps it: it is not the default it was made with
    let (_, params) = merge(&metadata[KEY], &json!({}), &design).unwrap();
    assert_eq!(
        params["door_handles"], "pull",
        "the migration kept the pull"
    );
    let (p, changed) = crate::settings::apply("cabinet", &params, &stored, false)
        .expect("Apply settings has the front style to change");
    assert_eq!(p["door_handles"], "pull", "{p}");
    assert!(
        !changed.contains(&"door_handles".to_string()),
        "{changed:?}"
    );
    // a bottom tab was the drawer bottom's own: the doors' old default is none, so the doors
    // follow the setting too
    let mut tab = metadata.clone();
    tab[KEY]["params"]["handles"] = json!("tab");
    tab[KEY]["params"]["_defaults"]["handles"] = json!("tab");
    let (_, params) = merge(&tab[KEY], &json!({}), &design).unwrap();
    assert_eq!(params["_defaults"]["door_handles"], "none", "{params}");
    let (p, changed) = crate::settings::apply("cabinet", &params, &stored, false)
        .expect("Apply settings has the door handle to change");
    assert_eq!(p["door_handles"], "pull", "{p}");
    assert!(changed.contains(&"door_handles".to_string()), "{changed:?}");
}

/// A cabinet made by a newer Woodwork is refused: this release may read its values wrong
/// (#298).
#[test]
fn a_cabinet_of_a_newer_release_is_refused() {
    let newer = json!({"entry": "cabinet", "spec": SPEC + 1,
        "params": {"name": "A", "doors": 1, "handles": "pull"}});
    let why = merge(&newer, &json!({}), &design()).unwrap_err();
    let spec = SPEC + 1;
    assert_eq!(
        why,
        format!("`A` was made by a newer Woodwork (spec {spec}): update Woodwork to edit it")
    );
    // asked on its own too, before a run that would change several cabinets builds any
    assert_eq!(refuse_newer(&newer), Err(why));
    assert_eq!(refuse_newer(&json!({"params": {"name": "B"}})), Ok(()));
    // a cabinet of this release is at the current spec, and is not refused
    let made = remember("cabinet", &json!({"doors": 1, "handles": "pull"}), "A");
    assert_eq!(made[KEY]["spec"], SPEC);
    assert!(merge(&made[KEY], &json!({}), &design()).is_ok());
}

/// The file the dialog reads is from a release that did not know a field: the chain brings it
/// up to date too, so the dialog shows the truth and does not undo the migration with the
/// value the file did not have (#298).
#[test]
fn the_dialog_shows_the_door_pull_of_an_older_file() {
    let old = json!({"handles": "pull", "doors": 1});
    let reply = fields("cabinet", old.as_object().unwrap(), &Map::new(), 0);
    assert_eq!(reply["door_handles"], json!({"default": "pull"}));
    assert_eq!(reply["handles"], json!({"default": "pull"}));
    // a file of this release has the field already: it is left as it is
    let now = json!({"handles": "pull", "door_handles": "knob"});
    let reply = fields(
        "cabinet",
        now.as_object().unwrap(),
        &Map::new(),
        SPEC as u64,
    );
    assert_eq!(reply["door_handles"], json!({"default": "knob"}));
}

/// The chain runs on a file from the shape it was written in, not from the oldest one (#298): a
/// file of this release is already at this shape, so a field it does not have stays the dialog's
/// default and is not made up from the field the old shape shared it with (a door handle from the
/// drawer fronts' `handles`). Only a file written before this release, with no `spec`, is
/// migrated — the case #356's review asks about. (No cabinet of this release gets here without
/// `door_handles`: `settings::design` gives a new one and `merge` a rebuilt one; it is the file's
/// shape, not the cabinet's, that was assumed to be the oldest.)
#[test]
fn the_dialog_migrates_a_file_from_the_shape_it_was_written_in() {
    let file = json!({"handles": "pull", "drawers": 3, "doors": 0});
    let reply = fields(
        "cabinet",
        file.as_object().unwrap(),
        &Map::new(),
        SPEC as u64,
    );
    assert_eq!(reply["door_handles"], json!({"default": "none"}));
    // a file of a release before the split: the old `handles` was the doors' handle too
    let reply = fields("cabinet", file.as_object().unwrap(), &Map::new(), 0);
    assert_eq!(reply["door_handles"], json!({"default": "pull"}));
}

/// An old cabinet left as it is is not built again: the dialog's file is brought up to date
/// too, so the values it shows are the migrated ones, and the run has nothing to change (#298).
#[test]
fn an_old_cabinet_left_as_it_is_is_not_built_again() {
    let (metadata, design) = fixture(0);
    let old = &metadata[KEY]["params"];
    let (entry, base) = merge(&metadata[KEY], &json!({}), &design).unwrap();
    // the file the dialog reads: what that release's Edit wrote, from the params it remembered
    let file = shown(&entry, old);
    let reply = fields(&entry, &file, &Map::new(), 0);
    assert_eq!(reply["door_handles"], json!({"default": "pull"}));
    // the values the dialog sends back as they are: nothing is built
    let mut asis = Map::new();
    for (k, v) in shown(&entry, &base) {
        asis.insert(k, v);
    }
    // `settings::edit_plinth` turns Yes into the height
    asis.insert("plinth".into(), json!(100));
    // the dialog sends the fields the cabinet does not take too; they are dropped (`taken`)
    let changes = taken(&entry, &Value::Object(asis));
    let (_, params) = merge(&metadata[KEY], &changes, &design).unwrap();
    assert!(
        changed(&params, &base).is_empty(),
        "{:?}",
        changed(&params, &base)
    );
}

/// The file the dialog reads remembers the shape it was written in, as the cabinet does (#298):
/// a file of this release is not migrated again, and one written before this release (no
/// `spec`) is.
#[test]
fn the_file_the_dialog_reads_remembers_its_shape() {
    let file = copy(
        "cabinet",
        &json!({"handles": "pull", "doors": 1}),
        "A",
        std::iter::empty(),
    );
    assert_eq!(file["spec"], json!(SPEC));
    assert_eq!(spec(&file), SPEC as u64);
    // a file written before this release has none: the oldest shape
    let old = json!({"entry": "cabinet", "shown": {"handles": "pull"}});
    assert_eq!(spec(&old), 0);
    assert_eq!(spec(&json!({"spec": 2})), 2);
    assert_eq!(spec(&Value::Null), 0);
}

#[test]
fn a_panels_list_made_before_is_read_as_panel_extras() {
    // #299: the add-ons a cabinet remembers are one list, `extras`; an older cabinet's `panels`
    // are its `panel` extras, one per record
    let panel = json!({"kind": "end", "side": "left", "width": 50});
    let old = json!({"entry": "cabinet", "params": {"name": "A"}, "panels": [panel.clone()]});
    assert_eq!(
        extras(&old),
        [json!({"entry": "panel", "params": panel.clone()})]
    );
    // the list itself is taken as it is, panels in it or not
    let bolts = json!({"entry": "bolts", "params": {"cabinets": ["A", "B"]}});
    let new = json!({"entry": "cabinet", "params": {"name": "A"}, "extras": [bolts.clone()]});
    assert_eq!(extras(&new), [bolts]);
    // neither: nothing remembered
    assert!(extras(&json!({"entry": "cabinet", "params": {"name": "A"}})).is_empty());
}

/// The Drawers function's change (#393): `action` on drawer `n` of cabinet B (0: B's side).
fn drawer(action: &str, n: usize, front: f64, kind: &str) -> Value {
    let pick = match n {
        0 => "B Side L".to_string(),
        n => format!("B Drawer {n} Front"),
    };
    json!({DRAWER: {"action": action, "front": front, "kind": kind, "pick": pick}})
}

#[test]
fn the_drawers_function_adds_changes_and_removes_drawers_in_the_stack() {
    // #393, the issue's example: a 600 x 720 cabinet, 18 mm boards, no plinth, dado runners,
    // 2 mm reveal, no drawers yet. Each step is a run on what the one before remembered.
    let made = remember("cabinet", &json!({"shelves": 0, "slide_type": "wood"}), "B");
    let mut ours = made[KEY].clone();
    let mut step = |changes: Value| {
        let (_, p) = merge(&ours, &changes, &json!({})).unwrap();
        crate::cabinet::checked(&p).unwrap();
        ours = remember("cabinet", &p, "B")[KEY].clone();
        let kept = ours["params"].clone();
        (crate::cabinet::stack_message(&p).unwrap(), kept)
    };
    // the cabinet picked: on top
    step(drawer("top", 0, 240.0, "box"));
    step(drawer("top", 0, 140.0, "box"));
    let (said, _) = step(drawer("above", 2, 140.0, "box"));
    // 720 less three fronts and four reveals
    assert_eq!(
        said,
        "Drawers from the bottom: 240 mm box, 140 mm box, 140 mm box; 192 mm open above."
    );
    // below drawer 2: the two 140s move up
    let (said, _) = step(drawer("below", 2, 160.0, "sled"));
    assert_eq!(
        said,
        "Drawers from the bottom: 240 mm box, 160 mm sled, 140 mm box, 140 mm box; 30 mm open above."
    );
    let (said, kept) = step(drawer("remove", 3, 0.0, "box"));
    assert_eq!(
        said,
        "Drawers from the bottom: 240 mm box, 160 mm sled, 140 mm box; 172 mm open above."
    );
    // the stack's count is the cabinet's Drawers; the change is never remembered
    assert_eq!(kept["drawers"], 3);
    for key in [DRAWER, "_add", "_stacked"] {
        assert!(kept.get(key).is_none(), "{key}");
    }
    // change in place: the sled a 180 box drawer, the one above moving up
    let (said, kept) = step(drawer("change", 2, 180.0, "box"));
    assert_eq!(
        said,
        "Drawers from the bottom: 240 mm box, 180 mm box, 140 mm box; 152 mm open above."
    );
    assert_eq!(
        kept["drawer_stack"][1],
        json!({"front": 180.0, "kind": "box"})
    );
}

#[test]
fn the_drawers_function_refuses_what_it_cannot_do() {
    let made = remember(
        "cabinet",
        &json!({"drawer_stack": [
        {"front": 240, "kind": "box"}, {"front": 140, "kind": "box"}, {"front": 140, "kind": "box"}],
        "slide_type": "wood"}),
        "B",
    );
    let refused = |changes: Value| merge(&made[KEY], &changes, &json!({})).unwrap_err();
    // with the cabinet picked, only Add on top
    assert_eq!(
        refused(drawer("remove", 0, 0.0, "box")),
        "Remove: pick a board of a drawer (its front, a side or the bottom); with the cabinet picked, Add on top"
    );
    assert!(refused(drawer("above", 0, 100.0, "box")).starts_with("Add above: pick a board"));
    assert_eq!(
        refused(drawer("change", 5, 100.0, "box")),
        "drawer 5 is not one of the cabinet's 3 drawers"
    );
    assert_eq!(
        refused(drawer("top", 0, 100.0, "drawer")),
        "Kind must be box or sled"
    );
    // too tall and too low are the build's: the new or changed drawer named
    let (_, p) = merge(&made[KEY], &drawer("top", 0, 300.0, "box"), &json!({})).unwrap();
    assert_eq!(
        crate::cabinet::checked(&p).unwrap_err(),
        "Front height: 300 mm doesn't fit; 190 mm is left"
    );
    let (_, p) = merge(&made[KEY], &drawer("change", 2, 80.0, "box"), &json!({})).unwrap();
    assert_eq!(
        crate::cabinet::checked(&p).unwrap_err(),
        "Front height: at least 102 mm"
    );
    // Cabinet's Drawers beside a stack changes it: one more shares out the 192 mm open above
    // (190 and its reveal), fewer drop the top ones, and no room is refused
    let (_, p) = merge(&made[KEY], &json!({"drawers": 4}), &json!({})).unwrap();
    assert_eq!(p["drawer_stack"][3], json!({"front": 190.0, "kind": "box"}));
    assert_eq!(p["drawers"], 4);
    let mut full = made[KEY].clone();
    full["params"]["drawer_full"] = json!(true);
    let (_, p) = merge(&full, &json!({"drawers": 1}), &json!({})).unwrap();
    assert_eq!(p["drawer_stack"], json!([{"front": 240, "kind": "box"}]));
    // removed by hand: not grown back to fill the cabinet
    assert!(p.get("drawer_full").is_none());
    assert_eq!(
        merge(&made[KEY], &json!({"drawers": 5}), &json!({})).unwrap_err(),
        "Drawers: no room for more; remove a drawer in Drawers first"
    );
    let (_, p) = merge(&made[KEY], &json!({"drawers": 3}), &json!({})).unwrap();
    assert!(p.get("_stacked").is_none());
    // a corner cabinet has no drawer stack
    let corner = remember("corner", &json!({}), "C");
    assert!(merge(&corner[KEY], &drawer("top", 0, 100.0, "box"), &json!({})).is_err());
}

#[test]
fn an_older_cabinets_drawers_become_its_stack() {
    // #393: no `drawer_stack`, two drawers sharing 720 mm: the first change takes them as they
    // are, box drawers, then applies; an Edit without one leaves Drawers as it was.
    let made = remember("cabinet", &json!({"drawers": 2}), "B");
    let (_, p) = merge(&made[KEY], &json!({"shelves": 2}), &json!({})).unwrap();
    assert!(p.get("drawer_stack").is_none());
    let (_, p) = merge(&made[KEY], &drawer("remove", 1, 0.0, "box"), &json!({})).unwrap();
    assert_eq!(p["drawer_stack"], json!([{"front": 357.0, "kind": "box"}]));
    assert_eq!(p["drawers"], 1);
}

#[test]
fn a_stack_from_an_older_cabinet_keeps_its_low_fronts() {
    // #393: a 200 mm inset cabinet's two Auto drawers are 79 mm, under the least height a new
    // drawer takes but room for their boxes: removing one keeps the other as it is
    let made = remember(
        "cabinet",
        &json!({"height": 200, "drawers": 2, "fronts": "inset"}),
        "B",
    );
    let (_, p) = merge(&made[KEY], &drawer("remove", 1, 0.0, "box"), &json!({})).unwrap();
    assert_eq!(p["drawer_stack"], json!([{"front": 79.0, "kind": "box"}]));
    crate::cabinet::checked(&p).unwrap();
}

#[test]
fn the_runner_pitch_an_edit_reads_is_the_designs() {
    // #259: the design's `<Prefix>_runner_pitch` is the pitch the cabinet was built with, and a
    // cabinet without one was built off the grid: 0, not the pitch its params were made with. A
    // grid cabinet rebuilt without drawers has the parameter at 0 (`drawers::build`), so the
    // two read alike here — otherwise converting either to drawers puts one on the grid and
    // leaves the other off it.
    let made = remember("cabinet", &json!({"drawers": 3, "runner_pitch": 64}), "A");
    let (_, params) = merge(&made[KEY], &json!({"doors": 1, "drawers": 0}), &design()).unwrap();
    assert_eq!(params["runner_pitch"], 0);
    assert_eq!(
        params.get("_existing").and_then(|e| e.get("runner_pitch")),
        None
    );
    // a grid cabinet keeps the pitch the design has
    let grid = json!({"params": [{"name": "A_runner_pitch", "value": 64.0}]});
    let (_, params) = merge(&made[KEY], &json!({}), &grid).unwrap();
    assert_eq!(
        (
            &params["runner_pitch"],
            &params["_existing"]["runner_pitch"]
        ),
        (&json!(64.0), &json!(64.0))
    );
}

#[test]
fn the_drawers_function_rounds_a_front_to_the_runner_pitch() {
    // #259 with the stack (#393): a front that is not a whole number of pitches (the front and
    // its reveal) is rounded up, and the run says so; Remove and insert keep the grid. The
    // issue's worked example: 706 mm, pitch 64, fronts 254, 254, 190.
    let made = remember(
        "cabinet",
        &json!({"drawers": 3, "slide_type": "wood",
        "runner_pitch": 64, "height": 706, "plinth": 0, "shelves": 0}),
        "B",
    );
    let grid = json!({"params": [{"name": "B_runner_pitch", "value": 64.0}]});
    let (_, p) = merge(&made[KEY], &drawer("remove", 2, 0.0, "box"), &grid).unwrap();
    assert_eq!(
        p["drawer_stack"],
        json!([{"front": 254.0, "kind": "box"}, {"front": 190.0, "kind": "box"}])
    );
    assert_eq!(p["_stacked"], "");
    let (_, p) = merge(&made[KEY], &drawer("change", 3, 130.0, "box"), &grid).unwrap();
    assert_eq!(p["drawer_stack"][2], json!({"front": 190.0, "kind": "box"}));
    assert_eq!(
        p["_stacked"],
        " Front height: 130 mm rounded to 3 pitches, 190 + 2 mm reveal."
    );
    crate::cabinet::checked(&p).unwrap();
    // a 65 mm pitch: 130 and its reveal are 3 of them
    let made = remember(
        "cabinet",
        &json!({"slide_type": "wood", "runner_pitch": 65,
        "height": 717, "plinth": 0, "shelves": 0}),
        "B",
    );
    let grid = json!({"params": [{"name": "B_runner_pitch", "value": 65.0}]});
    let (_, p) = merge(&made[KEY], &drawer("top", 0, 130.0, "box"), &grid).unwrap();
    assert_eq!(
        p["_stacked"],
        " Front height: 130 mm rounded to 3 pitches, 193 + 2 mm reveal."
    );
    // under the pitches a box needs (two): snapped up to them, not refused
    let (_, p) = merge(&made[KEY], &drawer("top", 0, 50.0, "box"), &grid).unwrap();
    assert_eq!(p["drawer_stack"][0]["front"], 128.0);
    // off the grid (no pitch parameter: built with doors, or slides) nothing is rounded
    let (_, p) = merge(&made[KEY], &drawer("top", 0, 130.0, "box"), &json!({})).unwrap();
    assert_eq!(p["drawer_stack"][0]["front"], 130.0);
}

#[test]
fn every_drawer_stays_in_a_groove_of_the_runner_pitch() {
    // #259: on the grid every drawer's lower edge is whole pitches up from the lowest one's, so
    // its bottom (a box's, or a sled's tongue, `drawers::build`) runs in a groove of the grid,
    // after Add on top (snapped), Add above and below, Remove, and Cabinet's Drawers
    let made = remember(
        "cabinet",
        &json!({"drawers": 3, "slide_type": "wood",
        "runner_pitch": 64, "height": 706, "plinth": 0, "shelves": 0}),
        "B",
    );
    let grid = json!({"params": [{"name": "B_runner_pitch", "value": 64.0}]});
    let on_grid = |p: &Value| {
        let mut below = 0.0;
        for d in p["drawer_stack"].as_array().unwrap() {
            assert!((below / 64.0_f64).fract().abs() < 1e-9, "{p}");
            below += d["front"].as_f64().unwrap() + 2.0;
        }
        crate::cabinet::checked(p).unwrap();
    };
    let mut ours = made[KEY].clone();
    for change in [
        drawer("remove", 2, 0.0, "box"),
        drawer("top", 0, 100.0, "sled"),
        drawer("below", 2, 70.0, "box"),
        drawer("remove", 1, 0.0, "box"),
        json!({"drawers": 4}),
    ] {
        let (_, p) = merge(&ours, &change, &grid).unwrap();
        on_grid(&p);
        ours = remember("cabinet", &p, "B")[KEY].clone();
    }
    // pitches 2 (the 70), 3, 2 (the 100 sled), then the 4 left for Cabinet's fourth drawer
    let fronts: Vec<f64> = (ours["params"]["drawer_stack"].as_array().unwrap().iter())
        .map(|d| d["front"].as_f64().unwrap())
        .collect();
    assert_eq!(fronts, [126.0, 190.0, 126.0, 254.0]);
    assert_eq!(ours["params"]["drawer_stack"][2]["kind"], "sled");
}

#[test]
fn a_front_rounded_past_the_space_left_is_rounded_down_to_fit() {
    // #259, the user's case: a 720 mm cabinet at a 40 mm pitch (17 pitches, 38 mm over), a
    // stack using 13 of them; 165 rounds up to 5 pitches (198), more than the 168 left: it takes
    // the 4 that fit (158) and, filling the stack, the remainder on top too
    let made = remember(
        "cabinet",
        &json!({"slide_type": "wood", "runner_pitch": 40,
        "height": 720, "plinth": 0, "shelves": 0, "drawer_stack": [
        {"front": 158, "kind": "box"}, {"front": 198, "kind": "box"}, {"front": 158, "kind": "box"}]}),
        "B",
    );
    let grid = json!({"params": [{"name": "B_runner_pitch", "value": 40.0}]});
    let (_, p) = merge(&made[KEY], &drawer("above", 3, 165.0, "box"), &grid).unwrap();
    assert_eq!(p["drawer_stack"][3], json!({"front": 158.0, "kind": "box"}));
    assert_eq!(
        p["_stacked"],
        " Front height: 165 mm rounded down to fit to 4 pitches, 158 + 2 mm reveal."
    );
    assert_eq!(
        crate::cabinet::drawers_of(&p).unwrap().fronts[3].0,
        158.0 + 38.0
    );
    // a box needs 3 pitches here (118): with 2 left (8 + 7 used) even its least does not fit,
    // refused, the space left said in whole pitches
    let full = remember(
        "cabinet",
        &json!({"slide_type": "wood", "runner_pitch": 40,
        "height": 720, "plinth": 0, "shelves": 0, "drawer_stack": [
        {"front": 318, "kind": "box"}, {"front": 278, "kind": "box"}]}),
        "B",
    );
    let (_, p) = merge(&full[KEY], &drawer("top", 0, 100.0, "box"), &grid).unwrap();
    assert_eq!(
        crate::cabinet::checked(&p).unwrap_err(),
        "Front height: 118 mm doesn't fit; 78 mm is left"
    );
}

#[test]
fn a_front_rounds_up_by_itself_and_its_reveal() {
    // #259: a front of k pitches is `k * pitch - reveal`: at 40 mm, 151, 156 and 158 are 4
    // pitches (158), 159 is 5 (198); with only 166 left, 159 rounds down to 4 to fit
    let made = remember(
        "cabinet",
        &json!({"slide_type": "wood", "runner_pitch": 40,
        "height": 720, "plinth": 0, "shelves": 0, "drawer_stack": [{"front": 118, "kind": "box"}]}),
        "B",
    );
    let grid = json!({"params": [{"name": "B_runner_pitch", "value": 40.0}]});
    let top = |front: f64| {
        let (_, p) = merge(&made[KEY], &drawer("top", 0, front, "box"), &grid).unwrap();
        p["drawer_stack"][1]["front"].as_f64().unwrap()
    };
    assert_eq!(
        [151.0, 156.0, 158.0, 159.0].map(top),
        [158.0, 158.0, 158.0, 198.0]
    );
    // 13 pitches used of 17 and 38 mm over: 168 open, 166 for a front
    let tight = remember(
        "cabinet",
        &json!({"slide_type": "wood", "runner_pitch": 40,
        "height": 720, "plinth": 0, "shelves": 0, "drawer_stack": [
        {"front": 238, "kind": "box"}, {"front": 278, "kind": "box"}]}),
        "B",
    );
    let (_, p) = merge(&tight[KEY], &drawer("top", 0, 159.0, "box"), &grid).unwrap();
    assert_eq!(p["drawer_stack"][2]["front"], 158.0);
}

#[test]
fn a_changed_drawer_counts_its_front_as_fitted() {
    // #259: a 500 mm cabinet at a 40 mm pitch, remembered fronts 318 and 278 fitted to 318 and
    // 158 (18 mm open): changing drawer 2 to 198 rounds down to the 4 pitches that fit (158),
    // not to what its remembered front would have left
    let made = remember(
        "cabinet",
        &json!({"slide_type": "wood", "runner_pitch": 40,
        "height": 500, "plinth": 0, "shelves": 0, "drawer_stack": [
        {"front": 318, "kind": "box"}, {"front": 278, "kind": "box"}]}),
        "B",
    );
    let grid = json!({"params": [{"name": "B_runner_pitch", "value": 40.0}]});
    let (_, p) = merge(&made[KEY], &drawer("change", 2, 198.0, "box"), &grid).unwrap();
    assert_eq!(p["drawer_stack"][1]["front"], 158.0);
    crate::cabinet::checked(&p).unwrap();
}

#[test]
fn edit_keeps_a_blind_side_and_reads_its_width_from_the_parameter() {
    let made = remember(
        "cabinet",
        &json!({"width": 1200, "blind": "left", "blind_hinge": "panel", "blind_width": 400}),
        "A",
    );
    let design = json!({"params": [{"name": "A_blind_width", "value": 450.0}]});
    let (entry, params) = merge(&made[KEY], &json!({}), &design).unwrap();
    assert_eq!(params["blind"], "left");
    assert_eq!(params["blind_hinge"], "panel");
    assert_eq!(params["blind_width"], 450.0);
    let shown = shown(&entry, &params);
    assert_eq!(shown["blind"], "left");
    assert_eq!(shown["blind_hinge"], "panel");
    assert_eq!(shown["blind_width"], 450.0);
    // a cabinet made before there were blind sides
    assert_eq!(assumed("blind"), Some(json!("none")));
    assert_eq!(assumed("blind_hinge"), Some(json!("stile")));
    assert_eq!(assumed("blind_width"), Some(json!(0)));
}

/// A cabinet of 0.9.0 with drawers and no doors that remembers Shelves 1 (#460): its drawers
/// filled the front then, and still do: Shelves is 0 now, no rail, no shelf.
#[test]
fn drawers_without_doors_of_0_9_0_keep_the_front() {
    let (metadata, design) = fixture(2);
    assert_eq!(metadata[KEY]["params"]["shelves"], 1);
    let (_, params) = merge(&metadata[KEY], &json!({}), &design).unwrap();
    assert_eq!(params["shelves"], 0);
    let (commands, _) = crate::cabinet::build(&params).unwrap();
    let names: Vec<&str> = commands
        .iter()
        .filter_map(|c| c.1["name"].as_str())
        .collect();
    assert!(names.contains(&"A Drawer 2 Front"), "{names:?}");
    assert!(
        !names
            .iter()
            .any(|n| *n == "A Rail" || n.starts_with("A Shelf")),
        "{names:?}"
    );
}

#[test]
fn doors_taken_away_leave_drawers_full_height_unless_shelves_are_given() {
    // #460: a door cabinet with a shelf edited to drawers and no doors: the drawers fill the
    // front, as before; given Shelves, open shelves beside them
    let made = remember("cabinet", &json!({"doors": 1, "shelves": 1}), "A");
    let design = json!({"params": []});
    let changes = json!({"doors": 0, "drawers": 3});
    let (_, params) = merge(&made[KEY], &changes, &design).unwrap();
    assert_eq!(params["shelves"], 0);
    // Shelves as the dialog showed it, unchanged: the same
    let changes = json!({"doors": 0, "drawers": 3, "shelves": 1});
    let (_, params) = merge(&made[KEY], &changes, &design).unwrap();
    assert_eq!(params["shelves"], 0);
    let changes = json!({"doors": 0, "drawers": 3, "shelves": 2});
    let (_, params) = merge(&made[KEY], &changes, &design).unwrap();
    assert_eq!(params["shelves"], 2);
    // already drawers with open shelves: an edit of something else keeps them
    let open = remember("cabinet", &json!({"drawers": 2, "shelves": 2}), "A");
    let (_, params) = merge(&open[KEY], &json!({"drawers_at": "bottom"}), &design).unwrap();
    assert_eq!(params["shelves"], 2);
}

/// Slide type named the slide's kind until #496: a 0.9.0 cabinet on undermount full extension
/// slides (the 0.9.0 fixture, its Slide type set so) gets Slides and Woodwork's undermount full
/// slide, and builds the same commands as it did on the old kind.
#[test]
fn a_0_9_0_cabinet_on_undermount_slides_gets_that_slide() {
    let (mut metadata, design) = fixture(2);
    metadata[KEY]["params"]["slide_type"] = json!("under_full");
    metadata[KEY]["params"]["_defaults"]["slide_type"] = json!("under_full");
    let (_, params) = merge(&metadata[KEY], &json!({}), &design).unwrap();
    assert_eq!(params["slide_type"], "slides");
    assert_eq!(params["slide"], "Drawer slide, undermount full extension");
    assert_eq!(
        params["_defaults"]["slide"],
        "Drawer slide, undermount full extension"
    );
    let (new, _) = crate::cabinet::build(&params).unwrap();
    // as the old kind built it
    let mut old = params.clone();
    old["slide_type"] = json!("under_full");
    old["slide"] = Value::Null;
    let (was, _) = crate::cabinet::build(&old).unwrap();
    assert_eq!(new, was);
    // a cabinet that has a slide already is left alone
    let mut kept = Map::new();
    kept.insert("slide_type".into(), json!("wood"));
    kept.insert("slide".into(), json!("Mine"));
    assert_eq!(migrate(&kept, 3), kept);
}

/// #496: the Edit file names the hardware items that are not Woodwork's default, for the cut
/// list, by type and name only (every hook parses the file).
#[test]
fn the_edit_file_names_the_items_not_woodworks_default() {
    let mut params = json!({"hinge": "Soft hinge", "knob": "Knob"});
    let soft = json!({"type": "Hinge", "name": "Soft hinge", "cup_d": 26.0});
    crate::own::items::resolve(&mut params, &[soft]).unwrap();
    let file = copy("cabinet", &params, "A", std::iter::empty());
    assert_eq!(
        file["items"],
        json!({"hinge": {"type": "Hinge", "name": "Soft hinge"}})
    );
    let file = copy("cabinet", &json!({}), "A", std::iter::empty());
    assert!(file.get("items").is_none());
}
