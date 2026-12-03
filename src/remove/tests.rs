use super::*;
use serde_json::json;

#[test]
fn a_part_goes_alone_and_any_other_board_takes_the_cabinet() {
    assert_eq!(part("A Drawer 2 Front", "A"), Some(Part::Drawer));
    assert_eq!(part("A Drawer 1 Bottom", "A"), Some(Part::Drawer));
    assert_eq!(part("A Door L", "A"), Some(Part::Doors));
    assert_eq!(part("A Door stile L", "A"), Some(Part::Doors));
    assert_eq!(part("A Shelf 3", "A"), Some(Part::Shelf));
    assert_eq!(part("A Divider 1", "A"), Some(Part::Divider));
    assert_eq!(
        part("A End panel L", "A"),
        Some(Part::Panel("End panel L".into()))
    );
    assert_eq!(
        part("A Filler R return", "A"),
        Some(Part::Panel("Filler R".into()))
    );
    for board in ["A Side L", "A Top", "A Bottom", "A Back", "A Plinth"] {
        assert_eq!(part(board, "A"), None, "{board}");
    }
    // the part's name after the cabinet's whole name
    assert_eq!(part("A 2 Shelf 1", "A 2"), Some(Part::Shelf));
}

#[test]
fn a_kick_board_is_told_from_the_frame() {
    assert!(kick("Bench Kick front", "Bench"));
    assert!(kick("Bench Kick left", "Bench"));
    assert!(!kick("Bench Frame front", "Bench"));
    assert!(!kick("Bench 2 Kick front", "Bench"));
}

#[test]
fn only_the_bolts_into_the_removed_cabinet_go() {
    let features = [
        "B Side L",
        "B Side L connector hole 1 to A Side R",
        "B Side L connector counterbore 1 to A Side R",
        "B Side R connector bolt 1 to C Side L",
        "B Side R connector bolt 2 to A 2 Side L",
    ];
    let cabinets = ["A", "A 2", "B", "C"];
    assert_eq!(
        bolts_to(&features, "A", &cabinets),
        [
            "B Side L connector hole 1 to A Side R",
            "B Side L connector counterbore 1 to A Side R"
        ]
    );
    assert_eq!(
        bolts_to(&features, "A 2", &cabinets),
        ["B Side R connector bolt 2 to A 2 Side L"]
    );
}

#[test]
fn a_panel_goes_with_its_return() {
    let features = [
        "A Side L",
        "A Filler L",
        "A Filler L return",
        "A End panel R",
    ];
    assert_eq!(
        panel_features(&features, "A", "Filler L"),
        ["A Filler L", "A Filler L return"]
    );
    assert_eq!(
        panel_features(&features, "A", "End panel R"),
        ["A End panel R"]
    );
}

#[test]
fn the_removed_ones_parameters_go_when_nothing_uses_them() {
    let list = json!({"parameters": [
        {"name": "A_width", "source": "user", "used_by": ["A_inner"]},
        {"name": "A_inner", "source": "user", "used_by": []},
        {"name": "A_height", "source": "user", "used_by": ["B_height"]},
        {"name": "A_2_width", "source": "user", "used_by": []},
        {"name": "Run_A_depth", "source": "user", "used_by": []},
        {"name": "Run_A_height", "source": "user", "used_by": ["C_height"]},
        {"name": "AB_width", "source": "user", "used_by": []},
        {"name": "A_d1", "source": "feature", "used_by": []},
    ]});
    // A_inner before A_width, which it uses; A_height and Run_A_height still used; A_2_width
    // is the cabinet A 2's
    assert_eq!(
        unused(&list, "A", &["A 2", "B", "C"]),
        ["A_inner", "Run_A_depth", "A_width"]
    );
    // with A 2 gone too, its parameter is A's prefix's like any other
    assert!(unused(&list, "A", &["B", "C"]).contains(&"A_2_width".to_string()));
}

#[test]
fn a_worktop_or_base_on_only_the_removed_cabinet_is_refused() {
    let holders = vec![
        ("Top".to_string(), vec!["A".to_string(), "B".to_string()]),
        (
            "Bench".to_string(),
            vec!["A".to_string(), "Gone".to_string()],
        ),
    ];
    assert_eq!(left_empty(&holders, "A", &["A", "B"]), Some("Bench"));
    assert_eq!(left_empty(&holders, "B", &["A", "B"]), None);
    assert_eq!(left_empty(&holders, "C", &["A", "B", "C"]), None);
}

#[test]
fn a_worktop_is_made_again_by_its_base_only_over_a_cabinet_still_there() {
    let v = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    let bases = vec![("Bench".to_string(), v(&["A", "B", "G"]))];
    let live = ["A", "B", "C"];
    // G was deleted before: the base built again over B does not make this worktop again
    assert!(!with_a_base(&v(&["A", "C", "G"]), &bases, "A", &live));
    assert!(with_a_base(&v(&["A", "B"]), &bases, "A", &live));
    // a base that did not hold A was not built again
    assert!(!with_a_base(&v(&["B"]), &bases, "C", &live));
}
