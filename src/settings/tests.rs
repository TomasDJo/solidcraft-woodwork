use super::*;

#[test]
fn patch_keeps_only_what_was_set_in_mm() {
    let params = json!({"material": "MDF", "thickness": 19.05, "reveal": 3,
        "handles": "keep", "plinth_type": "keep"});
    assert_eq!(
        patch(&params, &Value::Null).unwrap(),
        json!({"settings": {"material": "MDF", "thickness": 19.05, "reveal": 3.0}})
    );
    let params = json!({"plinth": 150, "plinth_type": "legs"});
    assert_eq!(
        patch(&params, &Value::Null).unwrap(),
        json!({"settings": {"plinth": 150.0, "plinth_type": "legs"}})
    );
    assert!(patch(&json!({"thickness": "thick"}), &Value::Null).is_err());
}

#[test]
fn lengths_out_of_bounds_are_refused_and_skipped() {
    let refused = |params: Value, field: &str| {
        let error = patch(&params, &Value::Null).unwrap_err();
        assert!(error.contains(field), "{error}");
    };
    refused(json!({"thickness": 2.9}), "thickness");
    refused(json!({"thickness": 50.8}), "thickness"); // 2 in
    refused(json!({"plinth": -1}), "plinth");
    refused(json!({"plinth": 508}), "plinth"); // 20 in
    let edges = json!({"thickness": 3, "plinth": 500});
    assert!(patch(&edges, &Value::Null).is_ok());
    assert!(patch(&json!({"thickness": 50, "plinth": 0}), &Value::Null).is_ok());
    let stored = json!({"document": {"settings": {"thickness": 2, "plinth": 600,
        "material": "MDF"}}});
    let reply = fields("cabinet", &stored, true);
    assert_eq!(reply.as_object().unwrap().len(), 1, "{reply}");
    let stored = json!({"document": {"settings": {"thickness": 51, "plinth": -1}}});
    assert_eq!(fields("cabinet", &stored, false), json!({}));
}

#[test]
fn stored_settings_are_the_cabinet_dialogs_defaults() {
    let stored = json!({"document": {"settings": {"material": "MDF", "thickness": 19.05,
        "reveal": 3, "plinth": 100, "fronts": "inset", "other": 1}}});
    let hint = "From Woodwork settings";
    let mm = fields("cabinet", &stored, false);
    assert_eq!(mm["thickness"], json!({"default": 19.05, "hint": hint}));
    assert_eq!(mm["material"]["default"], "MDF");
    assert_eq!(mm["fronts"], json!({"default": "inset", "hint": hint}));
    assert!(mm.get("other").is_none());
    // in mm in an inch design too: the app draws them in its units
    let inch = fields("corner", &stored, true);
    assert_eq!(inch["thickness"]["default"], 19.05);
    // the plinth height is Settings' own now: Cabinet has Yes or No
    assert!(inch.get("plinth").is_none());
    assert_eq!(inch["reveal"]["default"], 3.0);
    assert_eq!(fields("edit", &stored, false), json!({}));
    let nothing = json!({"document": null});
    assert_eq!(fields("cabinet", &nothing, false), json!({}));
}

#[test]
fn settings_dialog_starts_at_stored_values_or_cabinet_defaults() {
    let stored = json!({"document": {"settings": {"material": "MDF", "reveal": 3,
        "joints": "cam", "dowel_d": 10, "hinge_angle": "165"}}});
    let mm = fields("settings", &stored, false);
    assert_eq!(mm["thickness"], json!({"default": 18.0}));
    assert_eq!(mm["reveal"], json!({"default": 3.0}));
    assert_eq!(mm["joints"], json!({"default": "cam"}));
    assert_eq!(mm["joints_inner"], json!({"default": "dowels"}));
    assert_eq!(mm["dowel_d"], json!({"default": 10.0}));
    assert_eq!(mm["joint_spacing"], json!({"default": 250.0}));
    assert_eq!(mm["hinge_angle"], json!({"default": "165"}));
    assert_eq!(mm["slide_type"], json!({"default": "slides"}));
    assert_eq!(
        mm["slide"],
        json!({"default": "Drawer slide, full extension"})
    );
    // stored before #496: Slides and that slide
    let old = json!({"document": {"settings": {"slide_type": "under_partial"}}});
    let old = fields("settings-drawers", &old, false);
    assert_eq!(old["slide_type"], json!({"default": "slides"}));
    assert_eq!(
        old["slide"],
        json!({"default": "Drawer slide, undermount partial extension"})
    );
    // the stored material, the Cabinet dialog's handles and the camera's Fit: never Keep
    assert_eq!(mm["material"], json!({"default": "MDF"}));
    assert_eq!(mm["handles"], json!({"default": "none"}));
    assert_eq!(mm["camera"], json!({"default": "fit"}));
    let empty = fields("settings", &json!({"document": null}), false);
    assert_eq!(empty["material"], json!({"default": "Birch plywood"}));
    assert_eq!(mm.as_object().unwrap().len(), table().len(), "{mm}");
    assert_eq!(mm["plinth"], json!({"default": 100.0}));
    assert_eq!(mm["kerf"], json!({"default": 4.0}));
    assert_eq!(mm["worktop_material"], json!({"default": "Oak"}));
    assert_eq!(mm["see_through"], json!({"default": "off"}));
}

#[test]
fn a_design_started_in_inches_has_round_inch_defaults() {
    let mut new = |_: &str, _: Value| Ok(json!(false));
    let mut stored = json!({"document": null, "blobs": []});
    assert_eq!(start(&mut stored, false, &mut new), None, "a design in mm");
    assert_eq!(
        start(&mut stored, true, &mut new),
        Some(json!({"defaults": "in"}))
    );
    let dialog = fields("settings", &stored, true);
    assert_eq!(dialog["thickness"]["default"], 19.05);
    assert_eq!(dialog["joint_spacing"]["default"], 254.0);
    assert_eq!(dialog["cam_d"]["default"], 15.0, "hardware in mm");
    assert_eq!(dialog["hole_length"]["default"], 101.6);
    assert_eq!(dialog["hole_height"]["default"], 31.75);
    let cabinet = fields("cabinet", &stored, true);
    assert_eq!(cabinet["reveal"]["default"], 2.38125); // 3/32 in
    let mut p = json!({"plinth": "yes"});
    design("cabinet", &mut p, &stored);
    assert_eq!(
        (&p["plinth"], &p["back_thickness"]),
        (&json!(101.6), &json!(6.35))
    );
    // noted once, and the settings stored later leave it
    assert_eq!(start(&mut stored, true, &mut new), None);
    stored["document"]["settings"] = json!({"plinth": 90});
    assert_eq!(mm(&stored, "plinth"), 90.0);
    assert_eq!(mm(&stored, "plinth_setback"), 50.8);
    // what 0.8.0 stored or made in inches keeps the metric defaults it was made with
    for old in [
        json!({"document": {"settings": {"units": "in", "thickness": 19.05}}, "blobs": []}),
        json!({"document": null, "blobs": [{"name": "edit/A.json"}]}),
    ] {
        let mut stored = old.clone();
        assert_eq!(start(&mut stored, true, &mut new), None);
        assert_eq!(stored, old);
        assert_eq!(mm(&stored, "plinth"), 100.0);
    }
    // every one of them fits its field
    for (key, inches) in INCHES {
        let (low, high) = bounds(key).unwrap();
        assert!((low..=high).contains(&(inches * 25.4)), "{key}");
    }
}

#[test]
fn cabinets_without_a_file_are_seen_by_their_bodies() {
    // what Apply settings finds a cabinet from before 0.5.0 by
    assert!(made(r#"{"bodies":["Old Side L","Old Top"],"params":[]}"#));
    assert!(made(r#"{"bodies":["Left","HW hinge (Old:1/HW hinge:2)"]}"#));
    assert!(!made(
        r#"{"bodies":["Wall","Side L"],"params":[{"name":"HW_pitch"}]}"#
    ));
}

#[test]
fn settings_of_0_8_0_read_as_the_same_sizes() {
    // its sizes were in mm already, whatever the Units its dialogs showed them in
    for units in ["in", "mm"] {
        let stored = json!({"document": {"settings": {"units": units, "thickness": 19.05,
            "reveal": 3.0, "plinth": 101.6, "grip_gap": 25.4}}});
        let shown = fields("settings", &stored, units == "in");
        assert!(shown.get("units").is_none());
        for (key, mm) in [
            ("thickness", 19.05),
            ("reveal", 3.0),
            ("plinth", 101.6),
            ("grip_gap", 25.4),
            ("back_thickness", 6.0),
        ] {
            assert_eq!(shown[key]["default"], json!(mm), "{units} {key}");
        }
        // General run as shown changes nothing
        assert_eq!(
            patch(&json!({"thickness": 19.05}), &stored).unwrap(),
            json!({"settings": {}})
        );
    }
}

#[test]
fn edge_banding_and_sheets_are_listed_in_the_designs_units() {
    let listed = |inches: bool, key: &str| {
        fields("settings-cutlist", &json!({}), inches)[key]["choices"].clone()
    };
    assert_eq!(
        listed(false, "banding")[3],
        json!({"const": "1", "title": "1 mm"})
    );
    assert_eq!(
        listed(true, "banding")[3],
        json!({"const": "1", "title": "0.039 in"})
    );
    assert_eq!(
        listed(false, "sheet")[1],
        json!({"const": "2440x1220", "title": "2440 x 1220 mm"})
    );
    assert_eq!(
        listed(true, "sheet")[3],
        json!({"const": "2440x1220", "title": "96 x 48 in"})
    );
    // the values the settings and the cut list take
    for (key, choices) in LISTED {
        assert!(
            choices
                .iter()
                .any(|c| c.0 == default(key, &json!({})).unwrap()),
            "{key}"
        );
    }
    let sheets: Vec<&str> = LISTED[1]
        .1
        .iter()
        .map(|c| c.0)
        .filter(|c| *c != "keep")
        .collect();
    assert_eq!(sheets, crate::cutlist::SHEETS.map(|s| s.0));
}

#[test]
fn design_fills_new_cabinets_from_the_settings() {
    let stored = json!({"document": {"settings": {"joints": "dado", "joints_inner": "none",
        "dowel_d": 10, "joint_spacing": 254, "hardware_models": "off", "slide_type": "over"}}});
    let mut p = json!({});
    design("cabinet", &mut p, &stored);
    assert_eq!(p["joints"], "dado");
    assert_eq!(p["joints_inner"], "none");
    assert_eq!(p["joint_spacing"], 254.0);
    assert_eq!(p["dowel_d"], 10.0);
    assert_eq!(p["hardware_models"], "off");
    // an old Slide type is read as Slides and that slide (#496)
    assert_eq!(p["slide_type"], "slides");
    assert_eq!(p["slide"], "Drawer slide, over-travel");
    assert_eq!(p["hinge"], "Hinge, 35 mm cup");
    assert_eq!(p["hinge_angle"], "110");
    assert_eq!(p["biscuit"], "20");
    assert_eq!(p["fastener_models"], "off");
    assert!(p.get("see_through").is_none(), "no cabinet's");
    // a corner: no dado, nothing inside, no drawers
    let mut p = json!({});
    design("corner", &mut p, &stored);
    assert_eq!(p["joints"], "dowels");
    assert!(
        p.get("joints_inner").is_none() && p.get("slide_type").is_none(),
        "{p}"
    );
    assert_eq!(p["dowel_d"], 10.0);
    // nothing stored: today's defaults; a given key is kept
    let mut p = json!({"joints": "none"});
    design("cabinet", &mut p, &json!({}));
    assert_eq!(p["joints"], "none");
    assert_eq!(p["joints_inner"], "dowels");
    assert_eq!(p["cam_bolt"], 35.0);
    // the strip runners' sizes (#146): stored, or 12 x 18 mm; box cabinets only
    assert_eq!(
        (p["strip_thickness"].as_f64(), p["strip_height"].as_f64()),
        (Some(12.0), Some(18.0))
    );
    let strips = json!({"document": {"settings": {"slide_type": "strips", "strip_thickness": 15, "strip_height": 22}}});
    let mut p = json!({});
    design("cabinet", &mut p, &strips);
    assert_eq!(
        (p["strip_thickness"].as_f64(), p["strip_height"].as_f64()),
        (Some(15.0), Some(22.0))
    );
    let mut p = json!({});
    design("corner", &mut p, &strips);
    assert!(p.get("strip_thickness").is_none(), "{p}");
}

#[test]
fn the_slide_position_is_design_wide_and_applied_to_the_cabinets() {
    // #279: where the slide sits on the drawer box's side (bottom, middle, top): a design-wide
    // setting, so a new cabinet takes it and remembers it, and Apply settings gives it to the
    // cabinets made before.
    let stored = json!({"document": {"settings": {"slide_position": "bottom"}}});
    let mut p = json!({});
    design("cabinet", &mut p, &stored);
    assert_eq!(p["slide_position"], "bottom");
    // nothing stored: the middle of the side, as before
    let mut p = json!({});
    design("cabinet", &mut p, &json!({}));
    assert_eq!(p["slide_position"], "middle");
    // a corner cabinet has no drawers
    let mut p = json!({});
    design("corner", &mut p, &stored);
    assert!(p.get("slide_position").is_none(), "{p}");
    // Apply settings gives a cabinet made with another one the setting
    let mut built = json!({});
    design("cabinet", &mut built, &json!({}));
    let (p, changed) = apply("cabinet", &built, &stored, false).unwrap();
    assert_eq!(p["slide_position"], "bottom");
    assert_eq!(changed, ["slide_position"]);
}

#[test]
fn patch_leaves_out_numbers_as_stored_or_default() {
    let stored = json!({"document": {"settings": {"plinth": 100}}});
    let params = json!({"plinth": 100.0000032, "reveal": 2, "thickness": 19.05});
    assert_eq!(
        patch(&params, &stored).unwrap(),
        json!({"settings": {"thickness": 19.05}})
    );
}

#[test]
fn camera_is_stored_and_only_leave_skips_the_fit() {
    let leave = patch(&json!({"camera": "leave"}), &Value::Null).unwrap();
    assert_eq!(leave, json!({"settings": {"camera": "leave"}}));
    assert_eq!(
        patch(&json!({"camera": "keep"}), &Value::Null).unwrap(),
        json!({"settings": {}})
    );
    assert!(!fits(&json!({"document": leave})));
    assert!(fits(&json!({"document": {"settings": {"camera": "fit"}}})));
    assert!(fits(&json!({})));
    // Not a Cabinet field, so the Cabinet dialog gets no default for it.
    let stored = json!({"document": {"settings": {"camera": "leave"}}});
    assert_eq!(fields("cabinet", &stored, false), json!({}));
}

#[test]
fn joinery_is_design_wide_not_a_cabinet_default() {
    let stored = json!({"document": {"settings": {"joints": "confirmat", "material": "MDF"}}});
    let reply = fields("cabinet", &stored, false);
    assert_eq!(reply.as_object().unwrap().len(), 1, "{reply}");
    let patched = patch(&json!({"joints": "none"}), &Value::Null).unwrap();
    assert_eq!(patched, json!({"settings": {"joints": "none"}}));
    // the default, or what is stored, is left out
    let same = json!({"joints": "dowels", "dowel_d": 8, "hinge_angle": "keep"});
    assert_eq!(patch(&same, &Value::Null).unwrap(), json!({"settings": {}}));
    assert_eq!(
        patch(&json!({"joints": "confirmat"}), &stored).unwrap(),
        json!({"settings": {}})
    );
    assert!(patch(&json!({"dowel_d": 25}), &Value::Null).is_err());
}

#[test]
fn plinth_yes_takes_settings_no_takes_none_and_the_rest_is_filled() {
    let stored = json!({"document": {"settings": {"plinth": 150, "plinth_type": "legs",
        "fronts": "inset", "labels": "yes", "back_thickness": 8, "kerf": 3,
        "worktop_thickness": 40, "cut_sizes": "cut"}}});
    let mut p = json!({"plinth": "yes"});
    design("cabinet", &mut p, &stored);
    assert_eq!(p["plinth"], 150.0);
    assert_eq!(
        (&p["plinth_type"], &p["fronts"]),
        (&json!("legs"), &json!("inset"))
    );
    assert_eq!(p["labels"], true);
    assert_eq!(p["double_dividers"], false);
    assert_eq!(p["back_thickness"], 8.0);
    assert_eq!(p["plinth_setback"], 50.0);
    let mut p = json!({"plinth": "no"});
    design("corner", &mut p, &stored);
    assert_eq!(p["plinth"], 0.0);
    assert!(p.get("back").is_none(), "a corner has no back choice");
    // the cut list and a worktop
    let mut p = json!({});
    design("cutlist", &mut p, &stored);
    assert_eq!(
        (&p["kerf"], &p["size"], &p["sheet"]),
        (&json!(3.0), &json!("cut"), &json!("2440x1220"))
    );
    assert!(p.get("joints").is_none());
    let mut p = json!({"material": "MDF"});
    design("worktop", &mut p, &stored);
    assert_eq!(
        (&p["thickness"], &p["material"]),
        (&json!(40.0), &json!("MDF"))
    );
}

#[test]
fn edit_plinth_yes_keeps_a_plinth_and_gives_one_from_the_settings() {
    let remembered = json!({"params": {"name": "A"}});
    let stored = json!({"document": {"settings": {"plinth": 120, "plinth_type": "notch"}}});
    let design = |mm: f64| json!({"params": [{"name": "A_plinth", "value": mm}]});
    let yes = json!({"plinth": "yes", "plinth_type": "keep", "shelves": 2});
    let got = edit_plinth(&yes, &remembered, &design(0.0), &stored);
    assert_eq!(
        (&got["plinth"], &got["plinth_type"]),
        (&json!(120.0), &json!("notch"))
    );
    let got = edit_plinth(&yes, &remembered, &design(80.0), &stored);
    assert!(
        got.get("plinth").is_none() && got["plinth_type"] == "keep",
        "{got}"
    );
    let no = edit_plinth(
        &json!({"plinth": "no"}),
        &remembered,
        &design(80.0),
        &stored,
    );
    assert_eq!(no["plinth"], 0);
    let keep = edit_plinth(
        &json!({"plinth": "keep"}),
        &remembered,
        &design(80.0),
        &stored,
    );
    assert!(keep.get("plinth").is_none());
}

#[test]
fn apply_brings_a_cabinet_to_the_settings_and_skips_one_that_has_them() {
    let stored = json!({"document": {"settings": {"thickness": 19, "joints": "confirmat",
        "plinth": 120, "plinth_type": "legs"}}});
    let mut built = json!({"thickness": 18.0, "plinth": 0.0});
    design("cabinet", &mut built, &json!({}));
    let (p, changed) = apply("cabinet", &built, &stored, false).unwrap();
    // (a cabinet without a plinth keeps its plinth type)
    assert_eq!(changed, ["joints", "thickness"]);
    assert_eq!(
        (&p["thickness"], &p["joints"]),
        (&json!(19.0), &json!("confirmat"))
    );
    // no plinth: it keeps none
    assert_eq!(p["plinth"], 0.0);
    assert_eq!(apply("cabinet", &p, &stored, false), None);
    // with one: the settings' height and type (it had the default type)
    let mut on = built.clone();
    on["plinth"] = json!(100.0);
    let (p, _) = apply("cabinet", &on, &stored, false).unwrap();
    assert_eq!(
        (&p["plinth"], &p["plinth_type"]),
        (&json!(120.0), &json!("legs"))
    );
    // a corner takes no drawers' or inside settings
    let mut corner = json!({"plinth": 0.0});
    design("corner", &mut corner, &json!({}));
    let (p, _) = apply("corner", &corner, &stored, false).unwrap();
    assert!(
        p.get("slide_type").is_none() && p.get("joints_inner").is_none(),
        "{p}"
    );
}

#[test]
fn apply_follows_changed_defaults_and_keeps_what_was_chosen() {
    // made with the built-in defaults, pull handles and no plinth chosen for it
    let mut built = json!({"plinth": 0.0, "handles": "pull", "wall_mount": "cleat"});
    design("cabinet", &mut built, &json!({}));
    built["_defaults"] = defaults("cabinet", &json!({}));
    let stored = json!({"document": {"settings": {"handles": "knob", "fronts": "inset",
        "back": "none", "handle_position": "top", "labels": "yes", "plinth_type": "legs",
        "joints": "confirmat"}}});
    let (p, mut changed) = apply("cabinet", &built, &stored, false).unwrap();
    changed.sort();
    // what still had the old default follows the settings
    assert_eq!(
        changed,
        ["back", "fronts", "handle_position", "joints", "labels"]
    );
    assert_eq!(
        (&p["fronts"], &p["labels"]),
        (&json!("inset"), &json!(true))
    );
    // its own values stay: pull handles, no plinth (so its plinth type too), the cleat
    for key in ["handles", "plinth", "plinth_type", "wall_mount"] {
        assert_eq!(p[key], built[key], "{key}");
    }
    assert_eq!(p["_defaults"], defaults("cabinet", &stored));
    // one with the default plinth takes the new plinth type
    let mut base = built.clone();
    base["plinth"] = json!(100.0);
    let (p, _) = apply("cabinet", &base, &stored, false).unwrap();
    assert_eq!(
        (&p["plinth"], &p["plinth_type"]),
        (&json!(100.0), &json!("legs"))
    );
    // one made before 0.5.0 (no `_defaults`) is taken as made with the built-in defaults
    let mut old = base.clone();
    old.as_object_mut().unwrap().remove("_defaults");
    assert_eq!(
        apply("cabinet", &old, &stored, false).unwrap().0["plinth_type"],
        "legs"
    );
}

#[test]
fn apply_reports_no_change_for_a_cabinet_with_finger_joints() {
    // A cabinet with finger joints: the width is a mode, 0 as wide as the boards are thick
    // (#333). Nothing changed: nothing is reported.
    let stored = json!({"document": {"settings": {"joints": "finger"}}});
    let mut built = json!({"thickness": 18.0, "plinth": 0.0});
    design("cabinet", &mut built, &stored);
    // what `edit::merge` reads from the design: the auto, so the mode is 0
    assert_eq!(built["finger_width"], 0.0);
    assert!(
        apply("cabinet", &built, &stored, false).is_none(),
        "nothing changed"
    );
    // a width that changed is applied and reported
    let wider = json!({"document": {"settings": {"joints": "finger", "finger_width": 30}}});
    let (p, changed) = apply("cabinet", &built, &wider, false).unwrap();
    assert_eq!(changed, ["finger_width"]);
    assert_eq!(p["finger_width"], 30.0);
}

#[test]
fn apply_reports_a_finger_width_that_goes_to_auto_and_back() {
    // The auto and a fixed width are different choices, though the same width today: a
    // cabinet fixed at the boards' thickness goes back to the auto, and an auto one to a
    // fixed width of the same 18 mm (#333). Both are reported and applied.
    let stored = json!({"document": {"settings": {"joints": "finger"}}});
    let mut built = json!({"thickness": 18.0, "plinth": 0.0});
    design("cabinet", &mut built, &stored);
    // the width fixed at the boards' thickness
    built["finger_width"] = json!(18.0);
    let auto = json!({"document": {"settings": {"joints": "finger", "finger_width": 0}}});
    let (p, changed) = apply("cabinet", &built, &auto, false).unwrap();
    assert_eq!(changed, ["finger_width"]);
    assert_eq!(p["finger_width"], 0.0);
    // and the other way round: the auto to a fixed width of the same 18 mm
    let mut auto = json!({"thickness": 18.0, "plinth": 0.0});
    design("cabinet", &mut auto, &stored);
    let fixed = json!({"document": {"settings": {"joints": "finger", "finger_width": 18}}});
    let (p, changed) = apply("cabinet", &auto, &fixed, false).unwrap();
    assert_eq!(changed, ["finger_width"]);
    assert_eq!(p["finger_width"], 18.0);
}

#[test]
fn apply_takes_the_hardware_models_both_ways() {
    let mut built = json!({"plinth": 0.0});
    design("cabinet", &mut built, &json!({}));
    assert_eq!(built["hardware_models"], "on");
    let off = json!({"document": {"settings": {"hardware_models": "off"}}});
    let (p, changed) = apply("cabinet", &built, &off, false).unwrap();
    assert_eq!(p["hardware_models"], "off");
    assert_eq!(changed, ["hardware_models"]);
    let (back, _) = apply("cabinet", &p, &json!({}), false).unwrap();
    assert_eq!(back["hardware_models"], "on");
    // a cabinet made before the key existed (absent) gets it
    let mut old = built.clone();
    old.as_object_mut().unwrap().remove("hardware_models");
    assert!(apply("cabinet", &old, &off, false).is_some());
}

#[test]
fn match_selected_is_yes_with_a_cabinet_picked_and_hidden_otherwise() {
    let design = json!({"bodies": ["A Side L", "A Top", "Loose"],
        "selection": []});
    let pick = |name: &str| json!({"selection": [{"type": "face", "body": name, "index": 2}]});
    let yes = json!({"default": "selected", "visible": true});
    assert_eq!(matching(&pick("A Top"), &design), yes);
    assert_eq!(
        matching(&json!({"selection": []}), &design),
        json!({"visible": false})
    );
    assert_eq!(matching(&pick("Loose"), &design), json!({"visible": false}));
    // the design's selection when the field is empty, as for a script
    let selected =
        json!({"bodies": ["A Side L"], "selection": [{"type": "body", "name": "A Side L"}]});
    assert_eq!(matching(&json!({}), &selected), yes);
}

#[test]
fn match_selected_shows_the_picked_cabinets_sizes() {
    let design = json!({"bodies": ["Cabinet 2 Side L", "Cabinet 2 Top"], "selection": [],
        "params": [{"name": "Cabinet_2_height", "value": 720.0},
            {"name": "Cabinet_2_depth", "value": 560.0},
            {"name": "Cabinet_2_thickness", "value": 19.05},
            {"name": "Cabinet_2_plinth", "value": 100.0}]});
    let pick = json!({"selection": [{"type": "body", "name": "Cabinet 2 Top"}]});
    let sizes = matched_sizes(&pick, &design);
    let hint = "Match selected takes it from Cabinet 2";
    assert_eq!(sizes["thickness"], json!({"default": 19.05, "hint": hint}));
    assert_eq!(sizes["plinth"], json!({"default": "yes", "hint": hint}));
    assert_eq!(sizes["height"]["default"], 720.0);
    assert!(matched_sizes(&json!({"selection": []}), &design).is_empty());
}

#[test]
fn a_section_dialog_gets_only_its_fields() {
    let joinery = fields("settings-joinery", &json!({}), false);
    let mut keys: Vec<&str> = joinery
        .as_object()
        .unwrap()
        .keys()
        .map(|k| k.as_str())
        .collect();
    keys.sort();
    let mut wanted = SECTIONS
        .iter()
        .find(|s| s.0 == "joinery")
        .unwrap()
        .1
        .to_vec();
    wanted.sort();
    assert_eq!(keys, wanted);
    assert_eq!(joinery["joints"]["default"], "dowels");
    // Finger-joint the bottom too goes by the stored plinth type, set in another dialog
    assert!(joinery["finger_bottom"].get("visible").is_none());
    for (plinth, shown) in [
        ("board", true),
        ("notch", true),
        ("legs", false),
        ("casters", false),
    ] {
        let stored = json!({"document": {"settings": {"plinth_type": plinth}}});
        let reply = fields("settings-joinery", &stored, false);
        assert_eq!(
            reply["finger_bottom"].get("visible").is_none(),
            shown,
            "{plinth}"
        );
    }
    // Doors (#211) has the doors-only settings, Fronts what doors and drawer fronts share
    let doors = fields("settings-doors", &json!({}), false);
    let fronts = fields("settings-fronts", &json!({}), false);
    for key in ["hinge_angle", "double_dividers"] {
        assert!(
            doors.get(key).is_some() && fronts.get(key).is_none(),
            "{key}"
        );
    }
    assert!(fronts.get("reveal").is_some() && doors.get("reveal").is_none());
    // every setting is in one section, but those the dialogs took over (#397), which an older
    // design may have stored
    let mut keys: Vec<&str> = SECTIONS.iter().flat_map(|s| s.1.iter().copied()).collect();
    let moved = [
        "material",
        "worktop_material",
        "worktop_thickness",
        "worktop_stock_depth",
        "worktop_stock_length",
    ];
    let mut wanted: Vec<&str> = kept().into_iter().filter(|k| !moved.contains(k)).collect();
    keys.sort();
    wanted.sort();
    assert_eq!(keys, wanted);
    // the scripts' entry keeps every setting
    let all = fields("settings", &json!({}), false);
    assert!(all.get("joints").is_some() && all.get("plinth").is_some());
    // nothing is stored but what a run gives
    let patched = patch(&json!({"joints": "none"}), &Value::Null).unwrap();
    assert_eq!(patched, json!({"settings": {"joints": "none"}}));
    // General's About (the version, #336) is shown only, never stored
    let about = patch(&json!({"about": "woodwork"}), &Value::Null).unwrap();
    assert_eq!(about, json!({"settings": {}}));
}

#[test]
fn a_refusal_names_the_field_it_is_about() {
    let field = |why: &str, corner: bool| problem(why, corner).0;
    // the sled's (#393)
    assert_eq!(
        field("the sled bottom must be 6 to 40 mm", false),
        "sled_bottom"
    );
    assert_eq!(on_cabinet("sled_bottom"), "shape");
    assert_eq!(
        field(
            "doors must be 0, 1, 2 or one per compartment (dividers + 1 = 1 here)",
            false
        ),
        "doors"
    );
    assert_eq!(
        field("doors must be none, hinged left or hinged right", true),
        "corner_doors"
    );
    assert_eq!(field("too low for that many drawers", false), "height");
    // a pull longer than its fronts (#500)
    assert_eq!(
        field(
            "a 320 mm pull (Bar pull) doesn't fit the 300 mm drawer fronts: pick a shorter pull or knobs",
            false
        ),
        "pull"
    );
    assert_eq!(
        field(
            "a 448 mm pull doesn't fit the 400 mm doors: pick a shorter pull or knobs, or Handle position Middle",
            false
        ),
        "pull"
    );
    // a box too shallow for any slide length (#498)
    assert_eq!(
        field(
            "the drawer boxes are 280 mm deep: no length of `My range` fits (the shortest is 300 mm, with 3 mm behind it)",
            false
        ),
        "depth"
    );
    assert_eq!(
        field(
            "the drawer boxes are 180 mm deep: no standard slide fits (the shortest is `200 mm`, with 3 mm behind it)",
            false
        ),
        "depth"
    );
    assert_eq!(
        field(
            "a 13 mm deep hinge cup (`Hinge, 35 mm cup`) needs doors 15 mm or thicker: make Panel thickness 15 mm or more, or pick a hinge with a shallower cup",
            false
        ),
        "thickness"
    );
    assert_eq!(field("dividers must be 0 to 10", false), "dividers");
    assert_eq!(
        field("height is too small for the plinth and shelves", false),
        "height"
    );
    assert_eq!(
        field("width is too small for the panels and dividers", false),
        "width"
    );
    assert_eq!(field("something new", false), "shape");
    // a setting's field is said on the Cabinet field it belongs to
    assert_eq!(
        on_cabinet(field("cleat thickness must be 6 to 50 mm", false)),
        "wall_mount"
    );
    assert_eq!(problem("depth is too small", false).1, "Depth is too small");
    // a hand hole's: its sizes are settings, its place and the front's size dialog fields
    for size in ["length", "height", "radius"] {
        let why = format!("the hand hole {size} must be 1 to 2 mm");
        assert_eq!(field(&why, false), format!("hole_{size}"));
        assert_eq!(on_cabinet(field(&why, false)), "shape");
    }
    let low = "Hand hole: the front is too low for the slot; pick Top edge or Bottom edge";
    assert_eq!(field(low, false), "handle_position");
    let framed = "Hand hole: a Shaker front takes it at Top edge or Bottom edge only";
    assert_eq!(field(framed, true), "handle_position");
    let narrow = "Hand hole: the front is too narrow for the slot";
    assert_eq!(field(narrow, false), "width");
    // a size out of bounds is said on its own field
    let (f, _) = trouble(&json!({"thickness": 60}), &json!({})).unwrap();
    assert_eq!(f, "thickness");
    assert!(trouble(&json!({"thickness": 19}), &json!({})).is_none());
}

#[test]
fn apply_gives_no_plinth_to_a_cabinet_on_a_base() {
    // made when the settings' plinth height was 0, so no plinth was the default then
    let made = json!({"document": {"settings": {"plinth": 0}}});
    let mut built = json!({"plinth": 0.0});
    design("cabinet", &mut built, &made);
    built["_defaults"] = defaults("cabinet", &made);
    let raised = json!({"document": {"settings": {"plinth": 120}}});
    let (p, _) = apply("cabinet", &built, &raised, false).unwrap();
    assert_eq!(p["plinth"], 120.0, "off a base it follows the settings");
    let p = apply("cabinet", &built, &raised, true).map_or(built.clone(), |(p, _)| p);
    assert_eq!(p["plinth"], 0.0, "on a base it keeps none");
    // one that still remembers a plinth (made before the base dropped them) loses it
    let mut old = built.clone();
    old["plinth"] = json!(100.0);
    let (p, changed) = apply("cabinet", &old, &made, true).unwrap();
    assert_eq!(p["plinth"], 0, "{changed:?}");
}

#[test]
fn the_settings_dialogs_bounds_are_the_settings() {
    // One number in two places: the app clamps what is typed to the field's bounds, and a
    // default outside them makes it drop the hook's whole reply.
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/manifest/entries");
    let entries: Vec<Value> = std::fs::read_dir(dir)
        .unwrap()
        .map(|f| {
            serde_json::from_str(&std::fs::read_to_string(f.unwrap().path()).unwrap()).unwrap()
        })
        .collect();
    for (key, _, def, _) in table() {
        let field = (entries.iter())
            .filter(|e| e["name"].as_str().unwrap_or("").starts_with("settings-"))
            .find_map(|e| e["input_schema"]["properties"].get(key));
        let (Def::Length(mm, low, high), Some(field)) = (def, field) else {
            continue;
        };
        let has = ["default", "minimum", "maximum"].map(|k| field[k].as_f64());
        assert_eq!(has, [mm, low, high].map(Some), "{key}");
    }
}

#[test]
fn a_runner_pitch_under_32_mm_is_refused() {
    // #259: 0 is off; 1 to 31 mm has no room for a groove and a box at once.
    assert!(patch(&json!({"runner_pitch": 0}), &Value::Null).is_ok());
    assert!(patch(&json!({"runner_pitch": 32}), &Value::Null).is_ok());
    assert_eq!(
        patch(&json!({"runner_pitch": 20}), &Value::Null).unwrap_err(),
        "`runner_pitch` must be 0 (off) or 32 mm or more"
    );
    // the hint lands on the field: `trouble` takes it from the message's first name
    let (field, _) = trouble(
        &json!({"slide_type": "wood", "runner_pitch": 20}),
        &Value::Null,
    )
    .unwrap_or_default();
    assert_eq!(field, "runner_pitch");
    assert!(patch(&json!({"runner_pitch": 301}), &Value::Null).is_err());
    // the setting reaches a new cabinet, as Slide type does
    let stored = json!({"document": {"settings": {"runner_pitch": 64}}});
    let mut p = json!({});
    design("cabinet", &mut p, &stored);
    assert_eq!(p["runner_pitch"], json!(64.0));
    // a cabinet made before takes it from Apply settings with the settings: drawers alone, on
    // dado runners after the settings, which is the only cabinet the grid is for (`apply`)
    let stored = json!({"document": {"settings": {"runner_pitch": 64, "slide_type": "wood"}}});
    let made = json!({"name": "A", "drawers": 3, "slide_type": "wood",
        "runner_pitch": 0});
    let (now, changed) = apply("cabinet", &made, &stored, false).unwrap();
    assert!(changed.contains(&"runner_pitch".to_string()), "{changed:?}");
    assert_eq!(now["runner_pitch"], json!(64.0));
    // and one that has it is left as it is
    assert!(apply("cabinet", &now, &stored, false).is_none());
}

#[test]
fn apply_skips_an_old_box_cabinet_with_no_runner_pitch() {
    // A box cabinet made before the runners' grid (#259) has no `runner_pitch` parameter, and
    // none is off: the builders read it as 0 (`cabinet::input`). A stored pitch of 0 changes
    // nothing, so the cabinet is skipped as it was before the field existed, and is not listed
    // as changed; a stored pitch of 64 does turn its grid on.
    let stored = json!({"document": {"settings": {"thickness": 18, "slide_type": "wood"}}});
    let mut built = json!({"thickness": 18.0, "plinth": 0.0, "drawers": 2});
    design("cabinet", &mut built, &stored);
    assert_eq!(built["runner_pitch"], 0.0);
    built.as_object_mut().unwrap().remove("runner_pitch");
    built["_defaults"] = defaults("cabinet", &stored);
    let none = apply("cabinet", &built, &stored, false);
    assert!(
        none.is_none(),
        "a cabinet made before the pitch has none: nothing to apply, {none:?}"
    );
    // the same value, kept: a cabinet that has the pitch at 0 is skipped too
    let mut made = built.clone();
    made["runner_pitch"] = json!(0.0);
    assert!(apply("cabinet", &made, &stored, false).is_none());
    // the settings' pitch is a change on an old cabinet: reported, and taken
    let pitched = json!({"document": {"settings": {"thickness": 18, "slide_type": "wood",
        "runner_pitch": 64}}});
    let (p, changed) = apply("cabinet", &built, &pitched, false).unwrap();
    assert_eq!(changed, ["runner_pitch"]);
    assert_eq!(p["runner_pitch"], 64.0);
    // the other way: a pitched cabinet whose settings' pitch is 0 is reported too
    let mut on = made.clone();
    on["runner_pitch"] = json!(64.0);
    let (off, changed) = apply("cabinet", &on, &stored, false).unwrap();
    assert_eq!(changed, ["runner_pitch"]);
    assert_eq!(off["runner_pitch"], 0.0);
}

#[test]
fn apply_gives_the_runner_pitch_only_to_a_cabinet_that_can_use_it() {
    // #259: the grid is for a cabinet with drawers alone on dado runners (`cabinet::input`).
    // Apply settings does not write the pitch to another one: a cabinet rebuilt without drawers
    // keeps its own 0, and writing the setting would list it as changed and build it again on
    // every run, though the replacement cannot use it either.
    let wood = json!({"document": {"settings": {"slide_type": "wood", "runner_pitch": 64}}});
    let made = |p: Value, stored: &Value| {
        let mut p = p;
        design("cabinet", &mut p, stored);
        p
    };
    // made when the pitch was off: the setting's 64 is not written to a cabinet with doors
    let mut doors = made(json!({"doors": 2, "drawers": 0, "plinth": 0.0}), &wood);
    doors["runner_pitch"] = json!(0.0);
    let none = apply("cabinet", &doors, &wood, false);
    assert!(
        none.is_none(),
        "a cabinet with doors cannot use the pitch, {none:?}"
    );
    // nor to one whose remembered pitch is the setting's: nothing to apply, nothing to rebuild
    let mut remembered = doors.clone();
    remembered["runner_pitch"] = json!(64.0);
    assert!(apply("cabinet", &remembered, &wood, false).is_none());
    // nor to a drawer cabinet the settings leave on slides
    let slides = json!({"document": {"settings": {"slide_type": "full", "runner_pitch": 64}}});
    let mut on_slides = made(
        json!({"doors": 0, "drawers": 3, "height": 720.0, "plinth": 0.0}),
        &slides,
    );
    on_slides["runner_pitch"] = json!(0.0);
    let none = apply("cabinet", &on_slides, &slides, false);
    assert!(
        none.is_none(),
        "a cabinet on slides cannot use the grid, {none:?}"
    );
    // drawers alone on dado runners: the setting's pitch reaches it
    let mut drawers = made(
        json!({"doors": 0, "drawers": 3, "height": 706.0, "plinth": 0.0}),
        &wood,
    );
    drawers["runner_pitch"] = json!(0.0);
    let (p, changed) = apply("cabinet", &drawers, &wood, false).unwrap();
    assert_eq!(changed, ["runner_pitch"]);
    assert_eq!(p["runner_pitch"], 64.0);
}

#[test]
fn only_a_box_cabinet_takes_screws_on_hidden_sides() {
    // A corner cabinet has no side a neighbour hides (#305).
    let stored = json!({"document": {"settings": {"joints": "pocket", "screw_hidden": true}}});
    let mut p = json!({});
    design("corner", &mut p, &stored);
    assert!(p.get("screw_hidden").is_none(), "{p}");
    let mut p = json!({});
    design("cabinet", &mut p, &stored);
    assert_eq!(p["screw_hidden"], true);
    // off by default
    let mut p = json!({});
    design("cabinet", &mut p, &json!({}));
    assert_eq!(p["screw_hidden"], false);
    // a cabinet made without the key is not built again by Apply settings for it
    let old = json!({"name": "A", "joints": "pocket"});
    let changed = apply("cabinet", &old, &json!({}), false).map_or(vec![], |a| a.1);
    assert!(
        !changed.contains(&"screw_hidden".to_string()),
        "{changed:?}"
    );
}

#[test]
fn the_worktop_dialog_starts_at_what_the_settings_stored() {
    // nothing stored: the defaults
    let none = worktop_fields(&json!({}), &json!({}));
    assert_eq!(none["material"]["default"], "Oak");
    assert_eq!(none["thickness"]["default"], 38.0);
    assert_eq!(none["stock_length"]["default"], 3000.0);
    // stored by the old Cut list and worktop settings (#397): carried over
    let stored = json!({"document": {"settings": {"worktop_material": "MDF",
        "worktop_thickness": 30.0, "worktop_stock_depth": 650.0, "worktop_stock_length": 3600.0}}});
    let mm = worktop_fields(&json!({}), &stored);
    assert_eq!(mm["material"]["default"], "MDF");
    assert_eq!(mm["thickness"]["default"], 30.0);
    assert_eq!(mm["stock_depth"]["default"], 650.0);
    // no settings section shows them any more, nor the cabinets' material
    for key in ["material", "worktop_material", "worktop_thickness"] {
        assert!(SECTIONS.iter().all(|s| !s.1.contains(&key)), "{key}");
    }
}

#[test]
fn a_torsion_box_starts_at_birch_plywood() {
    // the dialog's own default for a torsion box, as the manifest's for Construction (#380)
    let torsion = worktop_fields(&json!({"construction": "torsion"}), &json!({}));
    assert_eq!(torsion["material"]["default"], "Birch plywood");
    // a sheet stored before stays
    let stored = json!({"document": {"settings": {"worktop_material": "MDF"}}});
    let mdf = worktop_fields(&json!({"construction": "torsion"}), &stored);
    assert_eq!(mdf["material"]["default"], "MDF");
    // and one of the user's own boards (#416)
    let stored = json!({"document": {"settings": {"worktop_material": "Walnut"}}});
    let walnut = worktop_fields(&json!({"construction": "torsion"}), &stored);
    assert_eq!(walnut["material"]["default"], "Walnut");
    // solid: oak
    assert_eq!(
        worktop_fields(&json!({"construction": "solid"}), &json!({}))["material"]["default"],
        "Oak"
    );
}

#[test]
fn a_torsion_box_takes_the_stored_panel_thickness() {
    let stored = json!({"document": {"settings": {"thickness": 25.0}}});
    assert_eq!(mm(&stored, "thickness"), 25.0);
    assert_eq!(mm(&json!({}), "thickness"), 18.0);
    // out of its bounds: the default
    let odd = json!({"document": {"settings": {"thickness": 90.0}}});
    assert_eq!(mm(&odd, "thickness"), 18.0);
}

#[test]
fn an_inch_design_lists_the_inch_sheets_first_and_starts_at_4_x_8_ft() {
    let sheet = |settings: Value, inches: bool| {
        let stored = json!({"document": {"defaults": if inches { "in" } else { "mm" }, "settings": settings}});
        let reply = fields("settings-cutlist", &stored, inches)["sheet"].clone();
        let mut cut = json!({});
        design("cutlist", &mut cut, &stored);
        (reply, cut["sheet"].clone())
    };
    let (inch, cut) = sheet(json!({}), true);
    let consts: Vec<&str> = (inch["choices"].as_array().unwrap().iter())
        .map(|c| c["const"].as_str().unwrap())
        .collect();
    assert_eq!(consts[..3], ["keep", "48x96in", "49x97in"]);
    assert_eq!(consts.len(), 7);
    assert_eq!(inch["choices"][1]["title"], "4 x 8 ft");
    // the dialog and the cut list agree
    assert_eq!(
        (&inch["default"], &cut),
        (&json!("48x96in"), &json!("48x96in"))
    );
    // a stored sheet stays; a metric design is as before
    let (kept, cut) = sheet(json!({"sheet": "2500x1250"}), true);
    assert_eq!(
        (&kept["default"], &cut),
        (&json!("2500x1250"), &json!("2500x1250"))
    );
    let (metric, cut) = sheet(json!({}), false);
    assert_eq!(
        (&metric["default"], &cut),
        (&json!("2440x1220"), &json!("2440x1220"))
    );
    assert_eq!(metric["choices"][1]["const"], "2440x1220");
}

#[test]
fn apply_settings_leaves_a_cabinet_without_a_hand_hole_alone() {
    let sizes = ["hole_length", "hole_height", "hole_radius"];
    for entry in ["cabinet", "corner"] {
        // made before hand holes: as built now, without their sizes
        let mut made = json!({"units": "mm", "plinth": "yes"});
        design(entry, &mut made, &json!({}));
        made["_defaults"] = defaults(entry, &json!({}));
        for key in sizes {
            made.as_object_mut().unwrap().remove(key);
        }
        let settled = apply(entry, &made, &json!({}), false).map_or(made.clone(), |a| a.0);
        assert!(
            sizes.iter().all(|k| settled.get(k).is_none()),
            "{entry}: {settled}"
        );
        // another length in the settings is nothing to it either
        let longer = json!({"document": {"settings": {"hole_length": 127}}});
        assert_eq!(apply(entry, &settled, &longer, false), None, "{entry}");
        // until it gets the hand hole, with the settings' sizes
        let hand = json!({"document": {"settings": {"door_handles": "hand", "hole_length": 127}}});
        let (params, changed) = apply(entry, &settled, &hand, false).unwrap();
        assert!(
            changed.iter().any(|k| k == "hole_length"),
            "{entry}: {changed:?}"
        );
        assert_eq!(params["hole_length"], json!(127.0));
    }
}

#[test]
fn apply_leaves_pocket_doors_alone() {
    let mut built = json!({"doors": 2, "fronts": "pocket"});
    design("cabinet", &mut built, &json!({}));
    built["_defaults"] = defaults("cabinet", &json!({}));
    let stored = json!({"document": {"settings": {"fronts": "inset", "reveal": 4}}});
    let (p, changed) = apply("cabinet", &built, &stored, false).unwrap();
    assert_eq!(p["fronts"], "pocket");
    assert!(!changed.contains(&"fronts".to_string()) && changed.contains(&"reveal".to_string()));
    for (why, field) in [
        (
            "pocket doors take no drawers yet: set Drawers to 0",
            "drawers",
        ),
        (
            "pocket doors take no dividers yet: set Dividers to 0",
            "dividers",
        ),
        ("pocket doors need Doors 1 or 2", "doors"),
        ("pocket doors need boards of 18 to 19.1 mm", "thickness"),
        ("pocket doors need a Reveal of 2 mm or more", "reveal"),
        ("pocket doors need a cabinet at least 333 mm deep", "depth"),
        ("pocket doors are for box cabinets", "fronts"),
        ("a pocket door must be higher than it is wide", "width"),
        ("a pocket door is at most 660 mm wide", "width"),
        ("a pocket door's height must be 641 to 1829 mm", "height"),
        (
            "a pocket door's hinge cups would cut into its glass",
            "frame_width",
        ),
        (
            "the grip gap must be 37 mm or less with pocket doors",
            "grip_gap",
        ),
    ] {
        assert_eq!(problem(why, false).0, field, "{why}");
    }
}

/// #496: a cabinet made before the hardware items names none and has no default for them: it
/// counts as Woodwork's, so Apply settings leaves it as it is, and takes the settings' item
/// when one is stored, also once an Edit gave it Woodwork's item by name.
#[test]
fn a_cabinet_made_before_the_items_follows_the_settings_item() {
    let mut old = json!({"doors": 2});
    design("cabinet", &mut old, &json!({}));
    old["_defaults"] = defaults("cabinet", &json!({}));
    // (its slide is the one `edit::migrate_3` gave it, before Apply settings reads it)
    for (key, ..) in crate::own::items::FIELDS.iter().filter(|f| f.0 != "slide") {
        old.as_object_mut().unwrap().remove(*key);
        if let Some(d) = old["_defaults"].as_object_mut() {
            d.remove(*key);
        }
    }
    assert_eq!(apply("cabinet", &old, &json!({}), false), None);
    let stored = json!({"document": {"settings": {"hinge": "Soft hinge"}}});
    let (p, changed) = apply("cabinet", &old, &stored, false).unwrap();
    assert_eq!(
        (p["hinge"].as_str(), changed),
        (Some("Soft hinge"), vec!["hinge".to_string()])
    );
    let mut edited = old.clone();
    edited["hinge"] = json!("Hinge, 35 mm cup");
    let (p, _) = apply("cabinet", &edited, &stored, false).unwrap();
    assert_eq!(p["hinge"], "Soft hinge");
    // one that chose its own keeps it
    edited["hinge"] = json!("Mine");
    let kept = apply("cabinet", &edited, &stored, false);
    assert!(kept.is_none_or(|(p, _)| p["hinge"] == "Mine"));
}
