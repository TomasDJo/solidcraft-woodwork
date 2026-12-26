use super::*;

fn list() -> Value {
    json!({
        "sheets": [
            {"material": "White melamine", "thickness_mm": 18.0, "sheets": 3},
            {"material": "White melamine", "thickness_mm": 6.0, "sheets": 1},
        ],
        "banding": [{"metres": 12.5}, {"metres": 2.0}],
        "hardware": [
            {"item": "Hinge, 110 degrees", "qty": 4},
            {"item": "Drawer slide, full extension, 450 mm, pair", "qty": 3},
            {"item": "Shelf pin", "qty": 16},
        ],
    })
}

#[test]
fn prices_are_name_equals_price_entries() {
    let p = prices("White melamine 18.0 = 42.50;  hinge=3,2\n\n Banding = 0.6 ").unwrap();
    assert_eq!(
        p,
        [
            ("white melamine 18".to_string(), 42.5),
            ("hinge".to_string(), 3.2),
            ("banding".to_string(), 0.6)
        ]
    );
    assert!(prices("Hinge 3.20").unwrap_err().contains("name = price"));
    assert!(prices("Hinge = cheap").unwrap_err().contains("not a price"));
    assert!(prices("Hinge = -1").is_err());
    assert_eq!(prices(" ; ").unwrap(), []);
}

#[test]
fn each_sheet_size_banding_and_hardware_line_is_priced() {
    let text = "White melamine 18 = 42.50; Banding = 0.60; Hinge = 3.20; Drawer slide = 9; \
                Drawer slide, full extension = 12";
    let cost = estimate(&list(), text, &[], &[]).unwrap();
    let total = |i: usize| cost["lines"][i]["total"].clone();
    assert_eq!(total(0), json!(127.5)); // 3 sheets of 18 mm
    assert!(cost["lines"][1].get("price").is_none()); // the 6 mm sheet is another sheet
    assert_eq!(total(2), json!(8.7)); // 14.5 m of banding
    assert_eq!(total(3), json!(12.8)); // 4 hinges
    assert_eq!(total(4), json!(36.0)); // the longest matching name: full extension slides
    assert_eq!(cost["total"], json!(127.5 + 8.7 + 12.8 + 36.0));
    // what is left to price, ready to copy into Prices
    assert_eq!(
        cost["missing"],
        json!(["White melamine 6 = ?", "Shelf pin = ?"])
    );
    // no prices: every line asked for
    let none = estimate(&list(), "", &[], &[]).unwrap();
    assert_eq!(none["total"], json!(0.0));
    assert_eq!(none["missing"].as_array().unwrap().len(), 6);
}

#[test]
fn timber_is_priced_per_running_metre_of_its_section() {
    let list = json!({"timber_metres": [
        {"thickness_mm": 48.0, "width_mm": 98.0, "metres": 4.6},
        {"thickness_mm": 38.0, "width_mm": 89.0, "metres": 2.0},
    ]});
    let cost = estimate(&list, "Timber 48x98 = 3.5; Timber 38 x 89 = 2", &[], &[]).unwrap();
    let line = |i: usize| {
        (
            cost["lines"][i]["item"].clone(),
            cost["lines"][i]["unit"].clone(),
            cost["lines"][i]["total"].clone(),
        )
    };
    assert_eq!(line(0), (json!("Timber 48x98"), json!("m"), json!(16.1)));
    assert_eq!(line(1), (json!("Timber 38x89"), json!("m"), json!(4.0)));
    // without a price it is asked for like the rest
    let none = estimate(&list, "Hinge = 3", &[], &[]).unwrap();
    assert_eq!(
        none["missing"],
        json!(["Timber 48x98 = ?", "Timber 38x89 = ?"])
    );
}

#[test]
fn the_csv_section_lists_each_line_the_total_and_what_has_no_price() {
    let cost = estimate(&list(), "White melamine 18 = 42.50; Hinge = 3.20", &[], &[]).unwrap();
    let csv = csv(&cost);
    assert!(
        csv.starts_with("\nCost,Qty,Unit,Price,Total,Maker,Article,Store,Link\n"),
        "{csv}"
    );
    assert!(
        csv.contains("\"White melamine 18\",3,sheets,42.5,127.5,\"\",\"\",\"\",\"\"\n"),
        "{csv}"
    );
    assert!(
        csv.contains("\"Shelf pin\",16,pcs,,,\"\",\"\",\"\",\"\"\n"),
        "{csv}"
    );
    assert!(
        csv.contains("Total,,,,140.3\n") && csv.contains("\"No price: Banding = ?\"\n"),
        "{csv}"
    );
}

#[test]
fn totals_add_up_banding_keeps_its_length_and_csv_quotes() {
    // two lines of 0.125, each shown as 0.13: the total is 0.26 with the banding's
    let list = json!({"sheets": [], "banding": [{"metres": 14.504}],
        "hardware": [{"item": "Knob", "qty": 1}, {"item": "Knob B", "qty": 1}]});
    let cost = estimate(&list, "Knob = 0.125; Banding = 20", &[], &[]).unwrap();
    assert_eq!(cost["lines"][0]["total"], json!(290.08)); // 14.504 m, not rounded first
    assert_eq!(cost["total"], json!(290.34));
    assert_eq!(cost["given"], json!(true));
    assert_eq!(
        estimate(&list, " ", &[], &[]).unwrap()["given"],
        json!(false)
    );
    let odd = json!({"sheets": [{"material": "Oak\",offcut", "thickness_mm": 18.0, "sheets": 1}]});
    let csv = csv(&estimate(&odd, "Knob = 1", &[], &[]).unwrap());
    assert!(
        csv.contains("\"No price: Oak\"\",offcut 18 = ?\"\n"),
        "{csv}"
    );
}

#[test]
fn one_sheet_is_a_sheet() {
    // the PDF reads "1 sheet", "3 sheets"
    let cost = estimate(&list(), "", &[], &[]).unwrap();
    assert_eq!(cost["lines"][0]["unit"], "sheets"); // 3 of 18 mm
    assert_eq!(cost["lines"][1]["unit"], "sheet"); // 1 of 6 mm
}

fn walnut() -> Value {
    json!({"name": "Walnut", "thickness": 19.0, "sheet": [2500.0, 1250.0], "price": 180.0,
        "grain": true, "store": "Timber Co", "link": "https://example.com/walnut"})
}

#[test]
fn own_boards_and_hardware_price_what_prices_does_not() {
    let list = json!({
        "sheets": [{"material": "Walnut", "thickness_mm": 19.0, "sheets": 2},
                   {"material": "MDF", "thickness_mm": 19.0, "sheets": 1}],
        "hardware": [
            {"item": "Hinge, cup", "qty": 4},
            {"item": "Drawer slide, full extension, 500 mm, pair", "qty": 2},
            {"item": "Drawer slide, full extension, 450 mm, pair", "qty": 1},
            {"item": "Shelf pin, 5 mm", "qty": 8},
            {"item": "Dowel, 8 x 35 mm", "qty": 10},
        ],
    });
    let hardware = [
        json!({"type": "Hinge", "size": "", "maker": "Blum", "article": "71B3550", "price": 3.2}),
        json!({"type": "Drawer slide", "size": "", "price": 9.0}),
        json!({"type": "Drawer slide", "size": "500 mm", "price": 14.0}),
        // `5 mm` names the shelf pins, not the 35 mm dowels
        json!({"type": "Shelf pin", "size": "5 mm", "price": 0.1}),
        json!({"type": "Dowel", "size": "5 mm", "price": 0.05}),
    ];
    let cost = estimate(&list, "", &[walnut()], &hardware).unwrap();
    let line = |i: usize| cost["lines"][i].clone();
    assert_eq!(line(0)["total"], json!(360.0));
    assert_eq!(line(0)["store"], "Timber Co");
    assert_eq!(line(0)["link"], "https://example.com/walnut");
    assert!(line(1).get("price").is_none()); // MDF 19: nothing saved
    assert_eq!(line(2)["price"], json!(3.2));
    assert_eq!(
        (line(2)["maker"].clone(), line(2)["article"].clone()),
        (json!("Blum"), json!("71B3550"))
    );
    assert_eq!(line(3)["price"], json!(14.0)); // with its size before without
    assert_eq!(line(4)["price"], json!(9.0));
    assert_eq!(line(5)["price"], json!(0.1));
    assert!(line(6).get("price").is_none());
    assert_eq!(cost["given"], json!(true));
    assert_eq!(cost["used"]["materials"], json!([walnut()]));
    assert_eq!(cost["used"]["hardware"].as_array().unwrap().len(), 4);
    // the design's Prices still win
    let mine = estimate(&list, "Walnut 19 = 175; Hinge = 3", &[walnut()], &hardware).unwrap();
    assert_eq!(mine["lines"][0]["price"], json!(175.0));
    assert!(mine["lines"][0].get("store").is_none());
    assert_eq!(mine["lines"][2]["price"], json!(3.0));
    // the board is still kept for its sheet and grain; the hinge item, priced by Prices, is not
    assert_eq!(mine["used"]["materials"], json!([walnut()]));
    assert_eq!(mine["used"]["hardware"].as_array().unwrap().len(), 3);
    let csv = csv(&cost);
    assert!(
        csv.contains("\"Hinge, cup\",4,pcs,3.2,12.8,\"Blum\",\"71B3550\",\"\",\"\"\n"),
        "{csv}"
    );
}

#[test]
fn the_snapshot_prices_last_and_is_not_kept_as_given() {
    let list = json!({"sheets": [{"material": "Walnut", "thickness_mm": 19.0, "sheets": 1}],
        "hardware": [{"item": "Hinge, cup", "qty": 2}]});
    let mut old = walnut();
    old["snapshot"] = json!(true);
    let old_hinge = json!({"type": "Hinge", "size": "", "price": 2.0, "snapshot": true});
    let cost = estimate(&list, "", &[old], std::slice::from_ref(&old_hinge)).unwrap();
    assert_eq!(cost["lines"][0]["price"], json!(180.0));
    assert_eq!(cost["used"]["materials"], json!([walnut()])); // without its mark
                                                              // only a snapshot, which priced a line: the table shows (a design opened elsewhere)
    assert_eq!(cost["given"], json!(true));
    // a snapshot that prices nothing here: none
    let other = json!({"sheets": [{"material": "MDF", "thickness_mm": 18.0, "sheets": 1}]});
    let mut old = walnut();
    old["snapshot"] = json!(true);
    assert_eq!(
        estimate(&other, "", &[old], &[]).unwrap()["given"],
        json!(false)
    );
    // the user's own item beats the snapshot's
    let mine = json!({"type": "Hinge", "size": "", "price": 3.0});
    let cost = estimate(&list, "", &[], &[old_hinge, mine]).unwrap();
    assert_eq!(cost["lines"][1]["price"], json!(3.0));
}

#[test]
fn nothing_saved_prices_as_before() {
    let text = "White melamine 18 = 42.50; Hinge = 3.20";
    let cost = estimate(&list(), text, &[], &[]).unwrap();
    assert_eq!(cost["used"], json!({"materials": [], "hardware": []}));
    assert!(cost["lines"]
        .as_array()
        .unwrap()
        .iter()
        .all(|l| l.get("store").is_none()));
}

#[test]
fn a_board_priced_by_prices_is_still_kept_for_its_sheet_and_grain() {
    // the layout used Walnut 19's own sheet; Prices priced it: the snapshot keeps the board
    let list = json!({"sheets": [{"material": "Walnut", "thickness_mm": 19.0, "sheets": 1}]});
    let cost = estimate(&list, "Walnut 19 = 175", &[walnut()], &[]).unwrap();
    assert_eq!(cost["lines"][0]["price"], json!(175.0));
    assert_eq!(cost["used"]["materials"], json!([walnut()]));
    // also when only the snapshot has it
    let mut old = walnut();
    old["snapshot"] = json!(true);
    let cost = estimate(&list, "Walnut 19 = 175", &[old], &[]).unwrap();
    assert_eq!(cost["used"]["materials"], json!([walnut()]));
}

#[test]
fn a_purchase_cell_that_looks_like_a_formula_is_written_as_text() {
    let list = json!({"hardware": [{"item": "Hinge, cup", "qty": 1}]});
    let hinge = json!({"type": "Hinge", "size": "", "article": "=1+1", "maker": "@me",
        "price": 1.0, "snapshot": true});
    let csv = csv(&estimate(&list, "", &[], &[hinge]).unwrap());
    assert!(csv.contains(",\"'@me\",\"'=1+1\","), "{csv}");
}

/// #496: a line says which item the cabinet picked (`of`): that item prices it, before an item
/// of its type (#481), which still prices a line whose item has no entry.
#[test]
fn a_line_is_priced_by_the_item_its_cabinet_picked() {
    let list = json!({"sheets": [], "banding": [], "hardware": [
        {"item": "Soft hinge", "qty": 2, "of": "Soft hinge"},
        {"item": "Hinge, cup", "qty": 4, "of": "Hinge, 35 mm cup"},
        {"item": "Dowel, 8 x 35 mm", "qty": 8}]});
    let items = [
        json!({"type": "Hinge", "name": "Soft hinge", "price": 4.5}),
        json!({"type": "Hinge", "name": "Hinge", "price": 3.0}),
        json!({"type": "Dowel", "name": "Dowel", "price": 0.1}),
    ];
    let cost = estimate(&list, "", &[], &items).unwrap();
    let price = |i: usize| cost["lines"][i]["price"].as_f64();
    assert_eq!(
        (price(0), price(1), price(2)),
        (Some(4.5), Some(3.0), Some(0.1)),
        "{cost}"
    );
    // Woodwork's hinge edited: that one, not the type's
    let edited = json!({"type": "Hinge", "name": "Hinge, 35 mm cup", "price": 3.2});
    let cost = estimate(&list, "", &[], &[items[1].clone(), edited]).unwrap();
    assert_eq!(cost["lines"][1]["price"], 3.2);
}
