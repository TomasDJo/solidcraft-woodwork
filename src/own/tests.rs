use super::*;
use serde_json::json;

fn walnut() -> Value {
    material(
        &json!({"name": "Walnut", "thickness": 19.0, "sheet_length": 2500.0,
        "sheet_width": 1250.0, "price": 180.0, "grain": true, "store": "Timber Co"}),
    )
    .unwrap()
}

#[test]
fn a_board_is_checked_and_keeps_its_sheet() {
    let w = walnut();
    assert_eq!(material_id(&w), "Walnut 19");
    assert_eq!(w["sheet"], json!([2500.0, 1250.0]));
    assert_eq!(w["grain"], true);
    assert_eq!(w["color"], "#c9b08a");
    let no = |p: Value| material(&p).unwrap_err();
    assert!(no(json!({"name": "", "thickness": 18.0})).starts_with("a board's name is 1 to 40"));
    assert!(no(json!({"name": "a=b", "thickness": 18.0})).contains("without ; or ="));
    assert_eq!(
        no(json!({"name": "X", "thickness": 0.5})),
        "a board's thickness is 1 to 100 mm"
    );
    assert_eq!(
        no(json!({"name": "X", "thickness": 18.0, "sheet_length": 50.0})),
        "a sheet is 100 to 5000 mm each way"
    );
    assert_eq!(
        no(json!({"name": "X", "thickness": 18.0, "price": -1.0})),
        "a price is 0 or more"
    );
    assert_eq!(
        no(json!({"name": "X", "thickness": 18.0, "color": "red"})),
        "`red` is not a color: write it as #rrggbb"
    );
}

#[test]
fn a_hardware_item_is_checked_and_named_by_type_and_size() {
    let h = hardware(
        &json!({"type": "Drawer slide", "size": "500 mm", "maker": "Blum",
        "price": 12.5}),
    )
    .unwrap();
    assert_eq!(hardware_id(&h), "Drawer slide, 500 mm");
    let plain = hardware(&json!({"type": "Hinge"})).unwrap();
    assert_eq!(hardware_id(&plain), "Hinge");
    assert!(hardware(&json!({"type": "Spoon"}))
        .unwrap_err()
        .starts_with("type must be one of Hinge"));
}

#[test]
fn saving_replaces_by_id_and_removing_takes_it_away() {
    let items = saved(MATERIALS, vec![], walnut()).unwrap();
    let mut dearer = walnut();
    dearer["price"] = json!(200.0);
    let items = saved(MATERIALS, items, dearer).unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["price"], 200.0);
    let twelve = material(&json!({"name": "Walnut", "thickness": 12.0})).unwrap();
    let items = saved(MATERIALS, items, twelve).unwrap();
    assert_eq!(items.len(), 2);
    let items = removed(MATERIALS, items, "Walnut 19").unwrap();
    assert_eq!(material_id(&items[0]), "Walnut 12");
    assert!(removed(MATERIALS, items, "Oak 19")
        .unwrap_err()
        .starts_with("nothing saved as `Oak 19`"));
}

#[test]
fn a_list_holds_at_most_its_number_of_items() {
    let full: Vec<Value> = (0..64)
        .map(|i| material(&json!({"name": format!("B{i}"), "thickness": 18.0})).unwrap())
        .collect();
    assert_eq!(
        saved(MATERIALS, full, walnut()).unwrap_err(),
        "Own materials holds at most 64 boards"
    );
}

#[test]
fn the_item_field_lists_new_then_the_saved_items() {
    let hinge = hardware(
        &json!({"type": "Hinge", "maker": "Blum", "article": "71B3550",
        "price": 3.2}),
    )
    .unwrap();
    let listed = choices(HARDWARE, &[hinge], false);
    assert_eq!(listed[0]["const"], "new");
    // Woodwork's own (#496) and the user's, by name: `Hinge` before `Hinge, 35 mm cup`
    let at = |id: &str| listed.iter().position(|c| c["const"] == id).unwrap();
    assert_eq!(at("Hinge") + 1, at("Hinge, 35 mm cup"));
    assert_eq!(listed[at("Hinge")]["title"], "Hinge, Blum 71B3550, 3.2");
    let mut edit = catalogue::builtin(HARDWARE, "Knob").unwrap();
    edit["price"] = json!(1.5);
    let edited = choices(HARDWARE, &[edit], false);
    assert!(edited.iter().any(|c| c["title"] == "Knob (edited), 1.5"));
    let boards = choices(MATERIALS, &[walnut()], false);
    assert_eq!(boards[1]["title"], "Birch plywood 18 mm, 0");
    assert_eq!(boards[4]["title"], "Walnut 19 mm, 180, Timber Co");
    // in an inch design the thickness is in inches
    let inches = choices(MATERIALS, &[walnut()], true);
    assert!(!inches[5]["title"].as_str().unwrap().contains("mm"));
}

#[test]
fn the_material_field_lists_the_boards_then_own_then_none_and_keeps_the_current() {
    let oak18 = material(&json!({"name": "Oak", "thickness": 18.0, "price": 90.0})).unwrap();
    let mats = [walnut(), walnut(), oak18];
    let listed = material_choices(&mats, true, &["Cherry"]);
    let consts: Vec<&str> = listed
        .iter()
        .map(|c| c["const"].as_str().unwrap())
        .collect();
    assert_eq!(
        consts,
        [
            "Birch plywood",
            "MDF",
            "White melamine",
            "Oak",
            "Walnut",
            "Cherry",
            "none"
        ]
    );
}

#[test]
fn the_saved_values_open_the_dialog_with_its_own_fields() {
    let v = values(MATERIALS, &walnut());
    assert_eq!(v["sheet_length"], 2500.0);
    assert!(v.get("sheet").is_none());
}

#[test]
fn the_snapshot_fills_in_what_the_user_has_not() {
    let snapshot = json!([walnut(), {"name": "Cherry", "thickness": 18.0, "price": 150.0}]);
    let mut mine = walnut();
    mine["price"] = json!(190.0);
    let all = merged(MATERIALS, &[mine], &snapshot);
    assert_eq!(all.len(), 2);
    assert_eq!(all[0]["price"], 190.0);
    assert_eq!(all[1]["name"], "Cherry");
    assert_eq!(all[1]["snapshot"], true);
    assert!(board(&all, "Cherry", 18.0).is_some());
}

#[test]
fn a_three_quarter_inch_board_is_found_by_the_cut_lists_tenth() {
    // saved as 19.05 mm (3/4 in), listed by the cut list as 19.1
    let ply = material(&json!({"name": "Maple ply", "thickness": 19.05})).unwrap();
    let all = [ply];
    assert!(board(&all, "Maple ply", 19.1).is_some());
    assert!(board(&all, "Maple ply", 19.05).is_some());
    assert!(board(&all, "Maple ply", 18.0).is_none());
    assert!(board(&all, "Other", 19.1).is_none());
    // with 19 saved after 19.05: 19 finds 19, 19.1 (a 3/4 in row) finds 19.05
    let both = [
        all[0].clone(),
        material(&json!({"name": "Maple ply", "thickness": 19.0})).unwrap(),
    ];
    assert_eq!(board(&both, "Maple ply", 19.0).unwrap()["thickness"], 19.0);
    assert_eq!(board(&both, "Maple ply", 19.1).unwrap()["thickness"], 19.05);
}

#[test]
fn a_name_woodwork_keeps_is_refused_and_never_listed() {
    for name in ["none", "None", "Glass", "softwood timber"] {
        let no = material(&json!({"name": name, "thickness": 18.0})).unwrap_err();
        assert!(no.contains("a name Woodwork keeps"), "{no}");
    }
    // saved before the check: still not in the Material lists, so None is there once
    let old = [
        json!({"name": "none", "thickness": 18.0}),
        json!({"name": "Glass", "thickness": 4.0}),
    ];
    assert!(names(&old).is_empty());
    let listed = material_choices(&old, true, &[]);
    assert_eq!(listed.iter().filter(|c| c["const"] == "none").count(), 1);
}

#[test]
fn an_item_under_one_of_woodworks_names_keeps_its_type() {
    let knob = json!({"type": "Knob", "name": "Hinge, 35 mm cup", "screw_d": 5});
    assert_eq!(
        hardware(&knob).unwrap_err(),
        "`Hinge, 35 mm cup` is one of Woodwork's own Hinges: keep its Type, or give it another Name"
    );
    // its own type: an edit of it
    let hinge = json!({"type": "Hinge", "name": "Hinge, 35 mm cup", "price": 3.2});
    assert_eq!(hardware(&hinge).unwrap()["name"], "Hinge, 35 mm cup");
}

#[test]
fn the_clip_is_the_first_one_you_saved_in_the_list() {
    // #499: as the joinery fasteners (#496): list order, by name, your edit of Woodwork's
    // among yours, whatever order storage has them in
    let clip = |name: &str, out: f64| json!({"type": "Shelf clip", "name": name, "clip_out": out});
    let resolved = |user: &[Value]| {
        let mut p = json!({});
        items::resolve(&mut p, user).unwrap();
        p["_items"]["clip"]["name"].clone()
    };
    let (zed, alpha) = (clip("Zed clip", 8.0), clip("Alpha clip", 9.0));
    assert_eq!(resolved(&[zed.clone(), alpha.clone()]), "Alpha clip");
    let edited = clip("Shelf clip", 7.0);
    assert_eq!(resolved(&[zed.clone(), edited.clone()]), "Shelf clip");
    assert_eq!(resolved(&[zed, alpha, edited]), "Alpha clip");
    // none saved: no clip here, Woodwork's sizes
    assert_eq!(resolved(&[]), Value::Null);
}

#[test]
fn the_joinery_fasteners_are_the_first_of_each_type_you_saved() {
    // #502: as the clip, one each for the confirmat, the screw and the pocket screw
    let user = [
        json!({"type": "Screw", "name": "Zed", "clearance": 4.0}),
        json!({"type": "Screw", "name": "Alpha", "clearance": 4.2}),
        json!({"type": "Confirmat screw", "name": "Short", "length": 40.0}),
    ];
    let mut p = json!({});
    items::resolve(&mut p, &user).unwrap();
    assert_eq!(p["_items"]["screw"]["name"], "Alpha");
    assert_eq!(p["_items"]["confirmat"]["length"], 40.0);
    assert!(p["_items"]["pocket_screw"].is_null());
}

/// #477: a slide's side holes go to its dialog's text and back.
#[test]
fn an_undermount_slides_side_holes_open_the_dialog_as_text() {
    for (holes, text) in [(json!([37.0, 261.0]), "37, 261"), (json!([]), "standard")] {
        let item = json!({"type": "Drawer slide", "name": "Mine", "fitting": "under",
            "holes": holes});
        let shown = values(HARDWARE, &item);
        assert_eq!(shown["holes"], text);
        assert_eq!(
            json!(catalogue::holes(shown["holes"].as_str().unwrap()).unwrap()),
            holes
        );
    }
}
