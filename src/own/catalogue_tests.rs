use super::*;
use crate::own::items::*;
use crate::own::{hardware, hardware_id, removed, HARDWARE, MATERIALS};
use serde_json::json;

fn named(name: &str) -> Value {
    builtin(HARDWARE, name).unwrap()
}

#[test]
fn woodworks_items_are_todays_numbers() {
    // nothing changes for a design until an item is edited (#496)
    use crate::fittings as f;
    let hinge = named("Hinge, 35 mm cup");
    assert_eq!(hinge["cup_d"], f::CUP_D);
    assert_eq!(hinge["cup_depth"], f::CUP_DEPTH);
    assert_eq!(
        f::CUP_D / 2.0 + hinge["boring"].as_f64().unwrap(),
        f::CUP_CENTRE
    );
    assert_eq!(hinge["plate_t"], crate::hardware::PLATE_SIZE[0]);
    assert_eq!(hinge["plate_d"], crate::hardware::PLATE_SIZE[1]);
    assert_eq!(hinge["plate_h"], crate::hardware::PLATE_SIZE[2]);
    assert_eq!(hinge["arm_l"], crate::hardware::ARM_SIZE[1]);
    let pin = named("Shelf pin, 5 mm");
    assert_eq!(
        [
            pin["pin_d"].clone(),
            pin["pin_setback"].clone(),
            pin["pin_pitch"].clone()
        ],
        [json!(f::PIN_D), json!(f::PIN_SETBACK), json!(f::PITCH)]
    );
    assert_eq!(named("Shelf pilaster strip")["strip_w"], f::STRIP[0]);
    assert_eq!(named("Shelf clip")["clip_out"], f::CLIP[0]);
    assert_eq!(named("Pull, 128 mm")["spacing"], f::PULL);
    assert_eq!(named("Knob")["screw_d"], f::HANDLE_D);
    assert_eq!(named("Adjustable leg")["leg_d"], f::LEG_D);
    let caster = named("Caster, locking");
    assert_eq!(caster["plate"], f::CASTER_PLATE);
    assert_eq!(caster["least_plinth"], f::CASTER_MIN);
    assert_eq!(
        named("Connector bolt, M6")["bolt_hole"],
        crate::base::BOLT_D
    );
    // the slides' mm lengths, and their kinds as Slide type names them
    let side: Vec<f64> = crate::hardware::SLIDES
        .iter()
        .filter(|s| s.0.ends_with("mm"))
        .map(|s| s.1)
        .collect();
    assert_eq!(
        named("Drawer slide, full extension")["lengths"],
        json!(side)
    );
    let under: Vec<f64> = crate::hardware::UNDER
        .iter()
        .filter(|s| s.0.ends_with("mm"))
        .map(|s| s.1)
        .collect();
    assert_eq!(
        named("Drawer slide, undermount full extension")["lengths"],
        json!(under)
    );
    for kind in ["partial", "full", "over", "under_partial", "under_full"] {
        let slide = named(slide_of_kind(kind).unwrap());
        assert_eq!(slide_kind(&slide), kind);
    }
    assert_eq!(slide_of_kind("wood"), None);
}

#[test]
fn an_item_is_found_in_the_users_list_then_woodworks_then_as_remembered() {
    let mut edit = named("Hinge, 35 mm cup");
    edit["price"] = json!(3.2);
    let mine =
        hardware(&json!({"type": "Hinge", "name": "Soft hinge", "cup_depth": 11.5})).unwrap();
    let user = [edit, mine];
    assert_eq!(
        find(&user, "Hinge, 35 mm cup", &Value::Null).unwrap()["price"],
        3.2
    );
    assert_eq!(
        find(&[], "Hinge, 35 mm cup", &Value::Null).unwrap()["price"],
        0.0
    );
    assert_eq!(
        find(&user, "Soft hinge", &Value::Null).unwrap()["cup_depth"],
        11.5
    );
    // removed since: what the cabinet was built with, under that name only
    let gone = user[1].clone();
    assert_eq!(find(&[], "Soft hinge", &gone).unwrap()["cup_depth"], 11.5);
    assert!(find(&[], "Soft hinge", &named("Knob")).is_none());
    assert!(find(&[], "Spoon", &Value::Null).is_none());
    // a measurement an item lacks (saved by #481) is Woodwork's for its type
    let old = json!({"type": "Hinge", "name": "Old hinge", "price": 2.0});
    let mut p = json!({"hinge": "Old hinge", "knob": "Knob"});
    resolve(&mut p, &[old, user[1].clone()]).unwrap();
    assert_eq!(p["_items"]["hinge"]["cup_d"], 35.0);
    assert_eq!(p["_items"]["hinge"]["price"], 2.0);
    assert_eq!(p["_items"]["knob"]["name"], "Knob");
    // what a cabinet was built with, the item removed since
    let mut again = p.clone();
    resolve(&mut again, &[]).unwrap();
    assert_eq!(again["_items"]["hinge"]["price"], 2.0);
    // an unknown name, or an item of another type, is refused
    let mut p = json!({"hinge": "Spoon"});
    assert_eq!(
        resolve(&mut p, &[]).unwrap_err(),
        "unknown hinge `Spoon`: save it in Woodwork settings, Hardware, first"
    );
    let mut p = json!({"hinge": "Knob"});
    assert!(resolve(&mut p, &[]).is_err());
    // a cabinet made before #496 names none: nothing to find
    let mut p = json!({"doors": 2});
    resolve(&mut p, &[]).unwrap();
    assert_eq!(p["_items"], json!({}));
}

#[test]
fn the_list_shows_every_item_by_name_an_edit_marked() {
    let mut edit = named("Knob");
    edit["price"] = json!(1.5);
    let user = [
        json!({"type": "Pull", "name": "Bar pull", "size": "", "price": 4.0}),
        json!({"type": "Hinge", "name": "Soft hinge", "size": "", "price": 3.0}),
        json!({"type": "Hinge", "name": "Blind hinge", "size": "", "price": 5.0}),
        edit,
    ];
    let all = listed(HARDWARE, &user);
    let ids: Vec<String> = all.iter().map(hardware_id).collect();
    // Woodwork's and yours together, by name whatever their type
    assert_eq!(all.len(), builtins().len() + 3);
    let mut sorted = ids.clone();
    sorted.sort_by_key(|i| i.to_lowercase());
    assert_eq!(ids, sorted);
    assert_eq!(ids[..2], ["Adjustable leg", "Bar pull"]);
    let knob = all.iter().find(|i| hardware_id(i) == "Knob").unwrap();
    assert_eq!(
        (knob["edited"].clone(), knob["price"].clone()),
        (json!(true), json!(1.5))
    );
    // a field lists its types only
    let hinges: Vec<String> = of_types(&user, &["Hinge"])
        .iter()
        .map(hardware_id)
        .collect();
    assert_eq!(hinges, ["Blind hinge", "Hinge, 35 mm cup", "Soft hinge"]);
    // Own materials: by name too
    let boards = listed(MATERIALS, &[]);
    assert_eq!(crate::own::material_id(&boards[0]), "Birch plywood 18");
    assert_eq!(crate::own::material_id(&boards[3]), "White melamine 18");
}

#[test]
fn woodworks_item_is_not_removed_but_an_edit_of_it_is() {
    let no = removed(HARDWARE, vec![], "Hinge, 35 mm cup").unwrap_err();
    assert_eq!(no, "`Hinge, 35 mm cup` is one of Woodwork's own: Edit it to change it, or Copy it to make one of yours");
    assert!(removed(MATERIALS, vec![], "MDF 18")
        .unwrap_err()
        .contains("one of Woodwork's own"));
    let edit = named("Hinge, 35 mm cup");
    assert_eq!(
        removed(HARDWARE, vec![edit], "Hinge, 35 mm cup").unwrap(),
        Vec::<Value>::new()
    );
}

#[test]
fn lengths_are_read_in_mm_or_inches() {
    assert_eq!(lengths("300, 350,400 ").unwrap(), [300.0, 350.0, 400.0]);
    assert_eq!(lengths("18 in, 500 mm").unwrap(), [457.2, 500.0]);
    assert_eq!(lengths("25o").unwrap_err(),
        "Lengths: `25o` is not a length; write lengths in mm separated by commas, such as `300, 350, 400`");
    assert_eq!(
        lengths("100").unwrap_err(),
        "Lengths: `100` is not 150 to 1200 mm"
    );
    assert!(lengths("").is_err());
}

#[test]
fn an_items_measurements_are_its_types_within_bounds() {
    let hinge = hardware(&json!({"type": "Hinge", "cup_d": 26.0, "pin_d": 3.0})).unwrap();
    assert_eq!(
        (hinge["cup_d"].clone(), hinge["cup_depth"].clone()),
        (json!(26.0), json!(13.0))
    );
    assert!(hinge.get("pin_d").is_none());
    assert_eq!(
        hardware(&json!({"type": "Hinge", "cup_d": 45.0})).unwrap_err(),
        "Cup diameter must be 20 to 40 mm"
    );
    let under = json!({"type": "Drawer slide", "fitting": "under", "extension": "over"});
    assert_eq!(
        hardware(&under).unwrap_err(),
        "an undermount slide is partial or full extension"
    );
    let slide = hardware(
        &json!({"type": "Drawer slide", "fitting": "under", "extension": "partial",
        "lengths": "300, 400"}),
    )
    .unwrap();
    assert_eq!(slide["lengths"], json!([300.0, 400.0]));
    assert_eq!(slide["recess"], 13.0);
    assert!(slide.get("side_clear").is_none());
    assert_eq!(slide_kind(&slide), "under_partial");
    // a caster's screws stay inside its plate
    let caster = json!({"type": "Caster", "plate": 50.0, "plate_screws": 45.0});
    assert_eq!(
        hardware(&caster).unwrap_err(),
        "Plate screws apart must be 20 to 40 mm"
    );
    // a type without measurements has none
    let washer = hardware(&json!({"type": "Washer", "price": 0.1})).unwrap();
    assert!(washer.get("length").is_none());
}

#[test]
fn saving_past_64_kib_is_refused() {
    let item = json!({"type": "Hinge", "name": "x".repeat(60), "link": "y".repeat(500)});
    let many = vec![item; 100];
    assert!(crate::own::fits(&many[..50], &json!([])).is_ok());
    assert_eq!(
        crate::own::fits(&many, &json!(many.clone())).unwrap_err(),
        "your saved boards and hardware are full (64 KiB): remove some first"
    );
}

#[test]
fn the_item_dialog_has_each_measurement_with_woodworks_default() {
    let entry: Value =
        serde_json::from_str(include_str!("../../manifest/entries/hardware-item.json")).unwrap();
    let props = &entry["input_schema"]["properties"];
    for (key, title, types, low, high) in measures() {
        let field = &props[*key];
        assert_eq!(
            (
                field["title"].as_str(),
                field["minimum"].as_f64(),
                field["maximum"].as_f64()
            ),
            (Some(*title), Some(*low), Some(*high)),
            "{key}"
        );
        for kind in *types {
            let rule = (field["x-solidcraft-defaults"]
                .as_array()
                .into_iter()
                .flatten())
            .find(|r| r["when"]["eq"] == *kind);
            let default = rule.map_or(&field["default"], |r| &r["value"]);
            let ours = builtins()
                .into_iter()
                .find(|b| b["type"] == *kind && b.get(*key).is_some());
            assert_eq!(
                default.as_f64(),
                ours.and_then(|b| b[*key].as_f64()),
                "{key} of {kind}"
            );
        }
    }
}

#[test]
fn a_field_lists_its_types_items_by_name_and_a_removed_current_one() {
    let mine = json!({"type": "Hinge", "name": "Soft hinge"});
    let knob = json!({"type": "Knob", "name": "Brass knob"});
    let user = [mine, knob];
    let ids = |c: Vec<Value>| -> Vec<String> {
        c.iter()
            .map(|c| c["const"].as_str().unwrap_or("").to_string())
            .collect()
    };
    assert_eq!(
        ids(field_choices("hinge", &user, &["Gone hinge"], false)),
        ["Hinge, 35 mm cup", "Soft hinge", "Gone hinge"]
    );
    assert_eq!(
        ids(field_choices("hinge", &user, &["keep"], true)),
        ["keep", "Hinge, 35 mm cup", "Soft hinge"]
    );
    let pins = ids(field_choices("shelf_pin", &[], &[], false));
    assert_eq!(pins, ["Shelf pilaster strip", "Shelf pin, 5 mm"]);
    // Slide type: slides and the runners, and an old kind a script sends, as its slide
    // a hook choice is a const and a title only: the app drops a reply with more
    for c in slide_type_choices("over") {
        assert_eq!(c.as_object().map(|o| o.len()), Some(2), "{c}");
    }
    let kinds = ids(slide_type_choices("over"));
    assert_eq!(
        kinds,
        ["keep", "slides", "wood", "strips", "friction", "over"]
    );
    assert_eq!(ids(slide_type_choices("wood")).len(), 5);
    // an old kind is that slide; a slide given wins
    let mut p = json!({"slide_type": "under_partial"});
    normal_slide(&mut p, false);
    assert_eq!(
        p,
        json!({"slide_type": "slides", "slide": "Drawer slide, undermount partial extension"})
    );
    let mut p = json!({"slide_type": "over", "slide": "Mine"});
    normal_slide(&mut p, true);
    assert_eq!(p, json!({"slide_type": "slides", "slide": "Mine"}));
}

#[test]
fn a_slide_changed_by_name_is_not_the_one_it_was_built_with() {
    // built on full extension, then Apply settings names the undermount one: that one
    let mut p = json!({"slide": "Drawer slide, full extension"});
    resolve(&mut p, &[]).unwrap();
    p["slide"] = json!("Drawer slide, undermount full extension");
    assert_eq!(slide_kind(&slide_of(&p)), "under_full");
    // a removed slide of the user's: the one it was built with
    let mut p = json!({"slide": "Mine",
        "_items": {"slide": {"type": "Drawer slide", "name": "Mine", "fitting": "under"}}});
    assert_eq!(slide_of(&p)["name"], "Mine");
    p["slide"] = json!("Gone");
    assert_eq!(slide_of(&p)["name"], "Mine");
}

/// #477: an undermount slide's own numbers are checked and kept; standard side holes are none.
#[test]
fn an_undermount_slide_takes_its_own_box_sizes_and_side_holes() {
    let mine = checked(
        SLIDE,
        &json!({"fitting": "under", "narrower": 49, "shorter": 10, "holes": "37, 261"}),
    )
    .unwrap();
    assert_eq!(mine["narrower"], 49.0);
    assert_eq!(mine["shorter"], 10.0);
    assert_eq!(mine["holes"], json!([37.0, 261.0]));
    let standard = checked(SLIDE, &json!({"fitting": "under", "holes": "standard"})).unwrap();
    assert_eq!(standard["holes"], json!([]));
    assert_eq!(standard["narrower"], 42.0);
    for wrong in ["a", "261, 37", "1,2,3,4,5,6,7,8,9"] {
        assert!(holes(wrong).unwrap_err().contains("Side holes"), "{wrong}");
    }
}
