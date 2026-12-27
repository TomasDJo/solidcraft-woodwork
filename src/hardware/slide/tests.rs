use super::*;
use crate::cabinet::build;
use serde_json::{json, Value};

/// #498's worked example's item: Side clearance 13, Lengths 300, 400, 500.
fn range() -> Value {
    json!({"type": "Drawer slide", "name": "My range", "fitting": "side", "extension": "full",
        "lengths": [300.0, 400.0, 500.0], "side_clear": 13.0, "behind": 3.0, "first_hole": 37.0,
        "hole_pitch": 32.0})
}

/// A cabinet on `item`, with `extra` fields.
fn on(item: Value, extra: Value) -> Value {
    let mut p = json!({"name": "Cab", "drawers": 1, "slide_type": "slides", "slide": item["name"],
        "_items": {"slide": item}});
    for (k, v) in extra.as_object().into_iter().flatten() {
        p[k] = v.clone();
    }
    p
}

#[test]
fn the_item_s_lengths_and_clearance_size_the_boxes() {
    let slide = Slide::of(&range());
    // boxes 470 deep: 500 > 470 - 3, so Auto takes 400
    assert_eq!(
        slide.length("auto", "mm", 470.0),
        Ok((400.0, "400 mm".into()))
    );
    // a 600 wide cabinet of 18 mm sides: the box 564 - 2 x 13 wide
    let (commands, _) = build(&on(range(), json!({"width": 600}))).unwrap();
    let all = serde_json::to_string(&commands).unwrap_or_default();
    assert!(
        all.contains("- 2*13 mm)"),
        "the box is not 2 x 13 mm narrower"
    );
    assert!(!all.contains("HW_slide_t"));
    assert!(all.contains("HW slide cabinet 500 mm t13"));
    // Woodwork's slide keeps the shared parameter
    let (commands, _) = build(&json!({"drawers": 1})).unwrap();
    let all = serde_json::to_string(&commands).unwrap_or_default();
    assert!(all.contains("2*HW_slide_t") && all.contains("HW slide cabinet 500 mm\""));
}

#[test]
fn a_length_not_in_the_item_or_none_that_fits_is_refused() {
    let slide = Slide::of(&range());
    assert_eq!(
        slide.length("450 mm", "mm", 600.0).unwrap_err(),
        "a `450 mm` slide is not in `My range`'s lengths (300, 400, 500): pick one of them, or Auto"
    );
    assert_eq!(
        slide.length("auto", "mm", 280.0).unwrap_err(),
        "the drawer boxes are 280 mm deep: no length of `My range` fits (the shortest is 300 mm, with 3 mm behind it)"
    );
    assert_eq!(
        slide.length("300 mm", "mm", 400.0),
        Ok((300.0, "300 mm".into()))
    );
    // through the build: a box shorter than the shortest length and the room behind it
    let refused = build(&on(range(), json!({"depth": 300}))).unwrap_err();
    assert!(refused.starts_with("the drawer boxes are "), "{refused}");
    assert!(
        refused.ends_with(
            "mm deep: no length of `My range` fits (the shortest is 300 mm, with 3 mm behind it)"
        ),
        "{refused}"
    );
}

#[test]
fn the_holes_follow_the_item_s_pattern() {
    let item = json!({"type": "Drawer slide", "name": "Wide", "fitting": "side",
        "extension": "full", "first_hole": 40.0, "hole_pitch": 25.0});
    let (commands, _) = build(&on(item, json!({}))).unwrap();
    let hole = commands
        .iter()
        .find(|c| c.1["name"] == "Cab Side L Drawer 1 slide 2")
        .map(|c| c.1["base"][1].to_string())
        .unwrap_or_default();
    assert!(
        hole.contains("+ 40 mm") && hole.contains("/ 25 mm"),
        "{hole}"
    );
}

#[test]
fn the_extension_sets_the_travel() {
    let limit = |extension: &str| {
        let item = json!({"type": "Drawer slide", "name": "X", "fitting": "side",
            "extension": extension, "lengths": [450.0]});
        let (commands, _) = build(&on(item, json!({}))).unwrap();
        let limits = commands.iter().find(|c| c.0 == "joint.limits").unwrap();
        limits.1["max"].as_f64().unwrap_or_default()
    };
    assert_eq!(
        [limit("partial"), limit("full"), limit("over")],
        [338.0, 450.0, 475.0]
    );
}

#[test]
fn a_member_is_as_thick_as_the_clearance_takes() {
    let parts = super::super::shape("HW slide cabinet 400 mm t13");
    let bar = &parts[0].1;
    assert_eq!(
        (&bar["width"], &bar["height"]),
        (&json!("400 mm"), &json!("45 mm"))
    );
    assert!(
        bar["length"]
            .as_str()
            .unwrap_or_default()
            .starts_with("6.14"),
        "{}",
        bar["length"]
    );
    let middle = &super::super::shape("HW slide middle 400 mm t13")[0].1;
    assert!(middle["length"]
        .as_str()
        .unwrap_or_default()
        .starts_with("3.07"));
    // Woodwork's are as before
    assert_eq!(
        super::super::shape("HW slide cabinet 400 mm")[0].1["length"],
        "6 mm"
    );
    // an undermount runner as high as the recess and 1 mm
    let runner = &super::super::shape("HW slide under 450 mm r15")[0].1;
    assert_eq!(
        (&runner["height"], &runner["width"]),
        (&json!("16 mm"), &json!("450 mm"))
    );
    assert_eq!(
        super::super::shape("HW slide under 450 mm")[0].1["height"],
        "14 mm"
    );
}

#[test]
fn a_three_member_slide_s_middle_follows_the_drawer_at_half() {
    let p = json!({"name": "Cab", "drawers": 1, "slide_type": "over", "slide_length": "450 mm"});
    let (commands, summary) = build(&p).unwrap();
    let named = |n: &str| commands.iter().find(|c| c.1["name"] == n).map(|c| &c.1);
    let limit = |j: &str| {
        let l = commands
            .iter()
            .find(|c| c.0 == "joint.limits" && c.1["joint"] == j);
        l.map(|l| l.1["max"].clone())
    };
    // the drawer's joint as before, its full travel
    let drawer = named("Cab Drawer 1 slide").unwrap();
    assert_eq!(
        (&drawer["a"], &drawer["b"]),
        (&json!("Cab:1"), &json!("Cab Drawer 1:1"))
    );
    assert_eq!(limit("Cab Drawer 1 slide"), Some(json!(475.0)));
    // the middle members on their own slider, half as far, linked from it
    assert!(named("Cab Drawer 1 Slide").is_some());
    let middle = named("Cab Drawer 1 Slide slide").unwrap();
    assert_eq!(
        (&middle["a"], &middle["b"]),
        (&json!("Cab:1"), &json!("Cab Drawer 1 Slide:1"))
    );
    assert_eq!(limit("Cab Drawer 1 Slide slide"), Some(json!(237.5)));
    let link = commands
        .iter()
        .find(|c| c.0 == "joint.motion_link")
        .unwrap();
    assert_eq!(
        link.1,
        json!({"a": "Cab Drawer 1 slide", "b": "Cab Drawer 1 Slide slide", "ratio": 0.5})
    );
    let middles = commands
        .iter()
        .filter(|c| c.0 == "occurrence.copy" && c.1["component"] == "HW slide middle 450 mm");
    assert!(
        middles.clone().count() == 2
            && middles
                .into_iter()
                .all(|c| c.1["parent"] == "Cab Drawer 1 Slide")
    );
    // only the drawer's joint is one to drive
    assert_eq!(summary["joints"], json!(["Cab Drawer 1 slide"]));
    // partial: two members, one joint; models off: no middle member to move
    for (extra, max) in [
        (json!({"slide_type": "partial"}), 338.0),
        (json!({"hardware_models": "off"}), 475.0),
    ] {
        let mut p = p.clone();
        for (k, v) in extra.as_object().into_iter().flatten() {
            p[k] = v.clone();
        }
        let (commands, _) = build(&p).unwrap();
        let limits: Vec<f64> = (commands.iter())
            .filter(|c| c.0 == "joint.limits")
            .filter_map(|c| c.1["max"].as_f64())
            .collect();
        assert_eq!(limits, [max]);
        assert!(!commands.iter().any(|c| c.0 == "joint.motion_link"));
    }
}

#[test]
fn eight_full_extension_drawers_stay_within_one_run() {
    // 8 drawers already drop the models (and so the middle members' sliders); 4 keep them
    let p = json!({"width": 720, "height": 900, "depth": 600, "drawers": 8, "slide_type": "full"});
    let (commands, _) = build(&p).unwrap();
    assert!(crate::hardware::cost(&commands) <= 230);
    let p = json!({"width": 720, "height": 720, "depth": 600, "drawers": 4, "slide_type": "full"});
    let (commands, summary) = build(&p).unwrap();
    let links = commands.iter().filter(|c| c.0 == "joint.motion_link");
    assert_eq!(links.count(), 4);
    assert!(
        crate::hardware::cost(&commands) <= 230,
        "{}",
        crate::hardware::cost(&commands)
    );
    assert_eq!(summary["hardware_models"], Value::Null);
}

#[test]
fn auto_still_takes_the_side_mount_24_in_slide() {
    // #477: 24 in is a pick only as an undermount length
    let side = Slide::of(&serde_json::json!({}));
    assert_eq!(
        side.length("auto", "in", 630.0),
        Ok((609.6, "24 in".to_string()))
    );
}
