//! Cost estimate (#56): the cut list's sheets, edge banding and hardware priced from Woodwork
//! settings' Prices, a text of `name = price` entries (`White melamine 18 = 42.50; Hinge = 3.20;
//! Banding = 0.60`). A sheet's price is per sheet of that material and thickness in mm, the
//! banding's per metre, a hardware item's per piece: the entry whose name the item starts with
//! (the longest), so `Hinge` prices every hinge line. No currency: the numbers as given.
//!
//! The user's own boards and hardware (#416, `own`) price what Prices does not: a sheet by its
//! board's name and thickness, a hardware line by the item whose type it starts with and whose
//! size it names (with a size before without). The design's snapshot of them comes last.

use serde_json::{json, Value};

/// A name as it is matched: lower case, single spaces, a number as a number (`18.0` is `18`).
fn key(name: &str) -> String {
    let words = name.split_whitespace().map(|w| match w.parse::<f64>() {
        Ok(n) => format!("{n}"),
        Err(_) => w.to_lowercase(),
    });
    words.collect::<Vec<_>>().join(" ")
}

/// The Prices text as (name, price) pairs, names as `key` makes them. Entries are separated by
/// `;` or new lines; an empty one is skipped.
pub fn prices(text: &str) -> Result<Vec<(String, f64)>, String> {
    let entries = text
        .split([';', '\n'])
        .map(str::trim)
        .filter(|e| !e.is_empty());
    entries
        .map(|entry| {
            let (name, price) = entry
                .rsplit_once('=')
                .ok_or(format!("price `{entry}`: write it as name = price"))?;
            let price = price.trim().replace(',', ".");
            let price: f64 = (price.parse().ok().filter(|p: &f64| *p >= 0.0))
                .ok_or(format!("price `{entry}`: {price} is not a price"))?;
            Ok((key(name), price))
        })
        .collect()
}

fn money(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Whether `line` (a hardware line, as `key` makes it) names `size` (as `key` makes it) as words of
/// its own: `5 mm` is in `shelf pin, 5 mm`, not in `dowel, 8 x 35 mm`.
fn names_size(line: &str, size: &str) -> bool {
    let starts = line.match_indices(size).map(|(at, _)| at);
    starts.into_iter().any(|at| {
        let before = line[..at].chars().last();
        let after = line[at + size.len()..].chars().next();
        before.is_none_or(|c| c == ' ' || c == ',') && after.is_none_or(|c| c == ' ' || c == ',')
    })
}

/// The hardware item that prices `line` (a cut list hardware line): its type starts the line,
/// and its size, when it has one, is in it; with a size before without, the user's before the
/// snapshot's.
fn hardware_item<'a>(items: &'a [Value], line: &str) -> Option<&'a Value> {
    let line = key(line);
    let fits = |i: &&Value| {
        let size = key(i["size"].as_str().unwrap_or(""));
        line.starts_with(&key(i["type"].as_str().unwrap_or("?")))
            && (size.is_empty() || names_size(&line, &size))
    };
    let rank = |i: &&Value| {
        let sized = !i["size"].as_str().unwrap_or("").is_empty();
        (
            i["snapshot"] != true,
            sized,
            i["type"].as_str().unwrap_or("").len(),
        )
    };
    items.iter().filter(fits).max_by_key(rank)
}

/// What an item adds to its cost line: who makes it, its number, where to buy it.
fn source(row: &mut Value, item: &Value) {
    for k in ["maker", "article", "store", "link"] {
        if let Some(v) = item[k].as_str().filter(|v| !v.is_empty()) {
            row[k] = json!(v);
        }
    }
}

/// The estimate for a cut list (`cutlist::cutlist`'s reply with its `hardware`): a line for
/// each sheet size, the banding and each hardware item, priced where Prices has it, else by the
/// user's own boards and hardware (`materials`, `hardware`: `own::merged`), the total of those
/// priced, `missing`: an entry to add for each line without a price, ready to copy, and `used`:
/// the items that priced a line, for the design's snapshot.
pub fn estimate(
    list: &Value,
    text: &str,
    materials: &[Value],
    hardware: &[Value],
) -> Result<Value, String> {
    let prices = prices(text)?;
    let exact = |name: &str| prices.iter().find(|p| p.0 == key(name)).map(|p| p.1);
    let starting = |item: &str| {
        let item = key(item);
        (prices.iter())
            .filter(|p| item.starts_with(&p.0))
            .max_by_key(|p| p.0.len())
            .map(|p| p.1)
    };
    let (mut lines, mut missing, mut total) = (Vec::new(), Vec::new(), 0.0);
    let (mut used_boards, mut used_hardware) = (Vec::new(), Vec::new());
    // an item the design needs again, for its snapshot (without the snapshot's mark)
    let keep = |item: &Value, used: &mut Vec<Value>| {
        let mut kept = item.clone();
        if let Some(all) = kept.as_object_mut() {
            all.remove("snapshot");
        }
        if !used.contains(&kept) {
            used.push(kept);
        }
    };
    // the item a line's price came from, when Prices had none
    let from = |item: Option<&Value>, used: &mut Vec<Value>, row: &mut Value| {
        let item = item?;
        source(row, item);
        keep(item, used);
        item["price"].as_f64()
    };
    let mut line = |mut row: Value, price: Option<f64>, ask: String| {
        let qty = row["qty"].as_f64().unwrap_or(0.0);
        match price {
            Some(p) => {
                row["price"] = json!(p);
                // the total adds the line totals as shown, so the PDF and CSV add up
                row["total"] = json!(money(p * qty));
                total += money(p * qty);
            }
            None if !missing.contains(&ask) => missing.push(ask),
            None => {}
        }
        lines.push(row);
    };
    let row = |item: &str, qty: f64, unit: &str| json!({"item": item, "qty": qty, "unit": unit});
    for s in list["sheets"].as_array().into_iter().flatten() {
        let (material, t) = (s["material"].as_str().unwrap_or("?"), &s["thickness_mm"]);
        let name = format!("{material} {}", t.as_f64().unwrap_or(0.0));
        let qty = s["sheets"].as_f64().unwrap_or(0.0);
        let mut r = row(&name, qty, if qty == 1.0 { "sheet" } else { "sheets" });
        let board = crate::own::board(materials, material, t.as_f64().unwrap_or(0.0));
        let price = match (exact(&name), board) {
            // Prices wins, but the board still gives the layout its sheet and grain: kept too
            (Some(p), Some(b)) => {
                keep(b, &mut used_boards);
                Some(p)
            }
            (Some(p), None) => Some(p),
            (None, _) => from(board, &mut used_boards, &mut r),
        };
        line(r, price, format!("{name} = ?"));
    }
    // timber per running metre of its section: `Timber 48x98` (or `Timber 48 x 98`)
    for s in list["timber_metres"].as_array().into_iter().flatten() {
        let mm = |k: &str| s[k].as_f64().unwrap_or(0.0);
        let name = format!("Timber {}x{}", mm("thickness_mm"), mm("width_mm"));
        let spaced = format!("Timber {} x {}", mm("thickness_mm"), mm("width_mm"));
        let price = exact(&name).or(exact(&spaced));
        let qty = s["metres"].as_f64().unwrap_or(0.0);
        line(row(&name, qty, "m"), price, format!("{name} = ?"));
    }
    let metres: f64 = (list["banding"].as_array().into_iter().flatten())
        .filter_map(|b| b["metres"].as_f64())
        .sum();
    if metres > 0.0 {
        let r = row("Banding", metres, "m");
        line(r, exact("Banding"), "Banding = ?".into());
    }
    for h in list["hardware"].as_array().into_iter().flatten() {
        let item = h["item"].as_str().unwrap_or("?").to_string();
        let qty = h["qty"].as_f64().unwrap_or(0.0);
        // what to ask for: the item up to its first comma (`Hinge`, `Drawer slide`)
        let ask = format!("{} = ?", item.split(',').next().unwrap_or(&item));
        let mut r = row(&item, qty, "pcs");
        // the item the cabinet picked (#496: `of`), else the item of its type (#481)
        let picked = h["of"].as_str().and_then(|of| {
            let all = hardware.iter().filter(|i| crate::own::hardware_id(i) == of);
            all.max_by_key(|i| i["snapshot"] != true)
        });
        let price = match starting(&item) {
            Some(p) => Some(p),
            None => from(
                picked.or_else(|| hardware_item(hardware, &item)),
                &mut used_hardware,
                &mut r,
            ),
        };
        line(r, price, ask);
    }
    // `given`: Prices or the user's lists have entries, so the PDF shows the table even when
    // none matches; or the design's snapshot priced a line (a design opened elsewhere)
    let own = (materials.iter().chain(hardware)).any(|i| i["snapshot"] != true);
    let snapshot = !(used_boards.is_empty() && used_hardware.is_empty());
    let given = !prices.is_empty() || own || snapshot;
    let used = json!({"materials": used_boards, "hardware": used_hardware});
    Ok(
        json!({"lines": lines, "total": money(total), "missing": missing, "given": given, "used": used}),
    )
}

/// `text` as a quoted CSV cell a spreadsheet shows as it is: one starting like a formula (`=`, `+`,
/// `-`, `@`, a tab or a return) gets a `'` first, as an article from a shared design's snapshot
/// could be `=HYPERLINK(...)`.
fn literal(text: &str) -> String {
    let formula = text.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let text = if formula {
        format!("'{text}")
    } else {
        text.to_string()
    };
    format!("\"{}\"", text.replace('"', "\"\""))
}

/// The estimate as a CSV section, after the cut list's.
pub fn csv(cost: &Value) -> String {
    let mut out = String::from("\nCost,Qty,Unit,Price,Total,Maker,Article,Store,Link\n");
    for l in cost["lines"].as_array().into_iter().flatten() {
        let quoted = |k: &str| literal(l[k].as_str().unwrap_or(""));
        let number = |v: &Value| v.as_f64().map(|n| n.to_string()).unwrap_or_default();
        let (qty, unit) = (number(&l["qty"]), l["unit"].as_str().unwrap_or(""));
        let source = ["maker", "article", "store", "link"].map(quoted).join(",");
        out += &format!(
            "{},{qty},{unit},{},{},{source}\n",
            quoted("item"),
            number(&l["price"]),
            number(&l["total"])
        );
    }
    out += &format!("Total,,,,{}\n", cost["total"]);
    for m in cost["missing"].as_array().into_iter().flatten() {
        let ask = m.as_str().unwrap_or("").replace('"', "\"\"");
        out += &format!("\"No price: {ask}\"\n");
    }
    out
}

#[cfg(test)]
mod tests;
