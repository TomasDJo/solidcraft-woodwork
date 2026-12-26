use super::*;

fn soft() -> Value {
    json!({"type": "Hinge", "name": "Soft hinge", "price": 4.5})
}

#[test]
fn a_line_is_its_cabinets_item_and_woodworks_keeps_its_words() {
    let lines = json!([{"item": "Hinge, cup", "qty": 4}, {"item": "Hinge, cup, half overlay", "qty": 2},
        {"item": "Drawer slide, full extension, 450 mm, pair", "qty": 2},
        {"item": "Shelf pilaster strip, 652 mm", "qty": 2}, {"item": "Dowel, 8 x 35 mm", "qty": 8}]);
    let items = json!({"hinge": soft(),
        "slide": {"type": "Drawer slide", "name": "Quiet slide", "fitting": "side"}});
    let out = by_item(&lines, &items);
    let pair = |i: usize| (out[i]["item"].as_str(), out[i]["of"].as_str());
    assert_eq!(pair(0), (Some("Soft hinge"), Some("Soft hinge")));
    assert_eq!(
        pair(1),
        (Some("Soft hinge, half overlay"), Some("Soft hinge"))
    );
    assert_eq!(
        pair(2),
        (Some("Quiet slide, 450 mm, pair"), Some("Quiet slide"))
    );
    // a strip of a cabinet whose Shelf pin is a pin: Woodwork's strip, its words kept
    assert_eq!(
        pair(3),
        (
            Some("Shelf pilaster strip, 652 mm"),
            Some("Shelf pilaster strip")
        )
    );
    // no item field: as before, by type
    assert_eq!(out[4], json!({"item": "Dowel, 8 x 35 mm", "qty": 8}));
    // a cabinet made before the items: Woodwork's, the same words
    let old = by_item(&lines, &Value::Null);
    assert_eq!(
        old[0],
        json!({"item": "Hinge, cup", "qty": 4, "of": "Hinge, 35 mm cup"})
    );
    assert_eq!(old[2]["of"], "Drawer slide, full extension");
}

#[test]
fn two_cabinets_on_two_hinges_give_two_lines() {
    let measure = json!({"bodies": [{"name": "A Side L"}, {"name": "A 2 Side L"},
        {"name": "B Side L"}, {"name": "B Knob"}]});
    let design = json!({"params": [], "timeline": [
        {"name": "A Door hinge cup 1"}, {"name": "A Door hinge cup 2"},
        {"name": "A 2 Door hinge cup 1"}, {"name": "A 2 Door hinge cup 2"},
        {"name": "B Door hinge cup 1"}, {"name": "B Door hinge cup 2"}]});
    let mut items = BTreeMap::new();
    items.insert("A".to_string(), json!({"hinge": soft()}));
    let list = by_cabinet(&measure, &BTreeMap::new(), &design, &items);
    let lines: Vec<(&str, u64)> = (list.as_array().into_iter().flatten())
        .map(|l| {
            (
                l["item"].as_str().unwrap_or(""),
                l["qty"].as_u64().unwrap_or(0),
            )
        })
        .collect();
    // A on Soft hinge; A 2 (not A's, the longer name owns it) and B on Woodwork's, one line
    assert_eq!(lines, [("Hinge, cup", 4), ("Soft hinge", 2)], "{list}");
    // and the whole design's count is what one list gave before
    let all = hardware(&measure, &BTreeMap::new(), &design);
    assert_eq!(all, json!([{"item": "Hinge, cup", "qty": 6}]));
}

#[test]
fn a_pull_line_names_its_spacing() {
    // #500: Woodwork's pull edited to 160 mm, and one of yours named as you named it
    let lines = json!([{"item": "Pull, 128 mm", "qty": 2}]);
    let edited = json!({"pull": {"type": "Pull", "name": "Pull, 128 mm", "spacing": 160.0}});
    assert_eq!(by_item(&lines, &edited)[0]["item"], "Pull, 160 mm");
    let bar = json!({"pull": {"type": "Pull", "name": "Bar pull", "spacing": 192.0}});
    assert_eq!(by_item(&lines, &bar)[0]["item"], "Bar pull");
    assert_eq!(by_item(&lines, &Value::Null)[0]["item"], "Pull, 128 mm");
}

#[test]
fn your_clip_names_and_prices_the_clip_line() {
    // #499: the clip has no field; `_items.clip` is the one you saved
    let lines = json!([{"item": "Shelf clip", "qty": 8}]);
    let items = json!({"clip": {"type": "Shelf clip", "name": "Small clip"}});
    let out = by_item(&lines, &items);
    assert_eq!(
        out[0],
        json!({"item": "Small clip", "qty": 8, "of": "Small clip"})
    );
    let user = [json!({"type": "Shelf clip", "name": "Small clip", "price": 0.25})];
    let cost = crate::cost::estimate(&json!({"hardware": out}), "", &[], &user).unwrap();
    assert_eq!(cost["lines"][0]["price"], 0.25, "{cost}");
    // none of yours: Woodwork's words
    assert_eq!(by_item(&lines, &Value::Null)[0]["item"], "Shelf clip");
}

#[test]
fn your_joinery_fasteners_name_and_price_their_lines() {
    // the follow-up of #502: the confirmat, screw, pocket screw and bolt you saved
    let lines = json!([
        {"item": "Confirmat screw, 7 x 50 mm", "qty": 12}, {"item": "Screw, 4 x 50 mm", "qty": 4},
        {"item": "Pocket screw, 32 mm", "qty": 2}, {"item": "Connector bolt, M6", "qty": 4},
        {"item": "Washer, M6", "qty": 8}
    ]);
    let items = json!({
        "confirmat": {"type": "Confirmat screw", "name": "Short confirmat"},
        "screw": {"type": "Screw", "name": "Thin screw"},
        "pocket_screw": {"type": "Pocket screw", "name": "Long pocket"},
        "bolt": {"type": "Connector bolt", "name": "M5 bolt"}
    });
    let out = by_item(&lines, &items);
    let names: Vec<&str> = out.iter().map(|l| l["item"].as_str().unwrap()).collect();
    assert_eq!(
        names,
        [
            "Short confirmat",
            "Thin screw",
            "Long pocket",
            "M5 bolt",
            "Washer, M6"
        ]
    );
    assert_eq!(out[0]["of"], "Short confirmat");
    let user = [json!({"type": "Connector bolt", "name": "M5 bolt", "price": 1.5})];
    let cost =
        crate::cost::estimate(&json!({"hardware": [out[3].clone()]}), "", &[], &user).unwrap();
    assert_eq!(cost["lines"][0]["price"], 1.5, "{cost}");
    // none of yours: Woodwork's words, priced as Woodwork's
    let woodworks = by_item(&lines, &Value::Null);
    assert_eq!(woodworks[0]["item"], "Confirmat screw, 7 x 50 mm");
    assert_eq!(woodworks[3]["of"], "Connector bolt, M6");
}

/// #477: rollouts on undermount slides in a cabinet on side-mount drawer slides are not named
/// after the drawers' slide.
#[test]
fn a_side_mount_slide_item_does_not_name_undermount_lines() {
    let mine = json!({"slide": {"type": "Drawer slide", "name": "Mine", "fitting": "side"}});
    let lines = json!([
        {"item": "Drawer slide, undermount full extension, 500 mm, pair", "qty": 1},
        {"item": "Drawer slide, full extension, 500 mm, pair", "qty": 1}
    ]);
    let out = by_item(&lines, &mine);
    assert_eq!(
        out[0]["item"],
        "Drawer slide, undermount full extension, 500 mm, pair"
    );
    assert_eq!(out[1]["item"], "Mine, 500 mm, pair");
}
