//! Remove: what a picked board takes away, and what the objects that referred to it keep. Pure
//! names and lists; `lib.rs` runs it.

use serde_json::Value;

/// A part of a cabinet that goes on its own, leaving the cabinet: one drawer (the drawer
/// builder's Remove), its doors, one shelf, one divider, or an end panel or filler (its part
/// name, `End panel L` or `Filler R`).
#[derive(Debug, PartialEq)]
pub enum Part {
    Drawer,
    Doors,
    Shelf,
    Divider,
    Panel(String),
}

/// The part of `cabinet` that the board `body` is, when it goes on its own; None for any other
/// board (a side, the top, bottom, back, a rail, the plinth): then the whole cabinet goes.
pub fn part(body: &str, cabinet: &str) -> Option<Part> {
    let rest = body.strip_prefix(cabinet)?.strip_prefix(' ')?;
    let words: Vec<&str> = rest.split(' ').collect();
    match words.as_slice() {
        ["End", "panel", side, ..] => Some(Part::Panel(format!("End panel {side}"))),
        ["Filler", side, ..] => Some(Part::Panel(format!("Filler {side}"))),
        ["Drawer", ..] => Some(Part::Drawer),
        ["Door", ..] => Some(Part::Doors),
        ["Shelf", ..] => Some(Part::Shelf),
        ["Divider", ..] => Some(Part::Divider),
        _ => None,
    }
}

/// Whether a base's board is one of its kick boards (`<Base> Kick front`, `Kick left`, ...).
pub fn kick(body: &str, base: &str) -> bool {
    (body.strip_prefix(base)).is_some_and(|r| r.starts_with(" Kick "))
}

/// The cabinet of `cabinets` a board belongs to, the longest name first (`A 2 Side L` is
/// `A 2`'s, not `A`'s), as `select::owner`.
fn owner<'a>(board: &str, cabinets: &[&'a str]) -> Option<&'a str> {
    (cabinets.iter().copied())
        .filter(|c| board.starts_with(&format!("{c} ")))
        .max_by_key(|c| c.len())
}

/// The connector bolt features among `features` (one cabinet's) that go to a board of `gone`:
/// `<side> connector bolt|hole|counterbore <n> to <other side>`, the other side `gone`'s of
/// `cabinets` (every cabinet's name, `gone`'s too).
pub fn bolts_to(features: &[&str], gone: &str, cabinets: &[&str]) -> Vec<String> {
    (features.iter())
        .filter(|f| {
            let other = f
                .split_once(" connector ")
                .and_then(|(_, rest)| rest.split_once(" to "))
                .map(|(_, other)| other);
            other.and_then(|o| owner(o, cabinets)) == Some(gone)
        })
        .map(|f| f.to_string())
        .collect()
}

/// The features among `features` (a cabinet's) that are the panel `part` of `cabinet`: its
/// board and, for a filler, its return.
pub fn panel_features(features: &[&str], cabinet: &str, part: &str) -> Vec<String> {
    let board = format!("{cabinet} {part}");
    let back = format!("{board} return");
    (features.iter())
        .filter(|f| **f == board || **f == back)
        .map(|f| f.to_string())
        .collect()
}

/// The parameters of the removed component `name` that nothing uses any more, from
/// `parameters.list`'s reply, in an order they can be deleted (a parameter before the ones it
/// uses): its own (`<prefix>_...`) and its matched run's (`Run_<prefix>_...`, #137), but not
/// those of a component still there with a longer prefix (`A_2_width` is `A 2`'s). `others` are
/// the components still in the design.
pub fn unused(list: &Value, name: &str, others: &[&str]) -> Vec<String> {
    let prefix = crate::kit::prefix(name);
    let (own, run) = (format!("{prefix}_"), format!("Run_{prefix}_"));
    let longer: Vec<String> = (others.iter())
        .map(|c| format!("{}_", crate::kit::prefix(c)))
        .filter(|p| p.len() > own.len() && p.starts_with(&own))
        .collect();
    let all = list["parameters"].as_array().cloned().unwrap_or_default();
    let mine: Vec<&Value> = (all.iter())
        .filter(|p| p["source"] == "user")
        .filter(|p| {
            let n = p["name"].as_str().unwrap_or_default();
            (n.starts_with(&own) && !longer.iter().any(|l| n.starts_with(l))) || n.starts_with(&run)
        })
        .collect();
    let users = |p: &Value| -> Vec<String> {
        (p["used_by"].as_array().into_iter().flatten())
            .filter_map(|u| u.as_str().map(String::from))
            .collect()
    };
    // one used only by others of its own that go too goes after them
    let mut gone: Vec<String> = Vec::new();
    loop {
        let before = gone.len();
        for p in &mine {
            let n = p["name"].as_str().unwrap_or_default().to_string();
            if !gone.contains(&n) && users(p).iter().all(|u| gone.contains(u)) {
                gone.push(n);
            }
        }
        if gone.len() == before {
            return gone;
        }
    }
}

/// The objects a removed cabinet leaves without any cabinet, of `holders` (each a worktop's or
/// base's name and the cabinets it remembers): those whose cabinets still in the design (`live`)
/// are only `gone`. Refused then: such a worktop or base cannot be built again.
pub fn left_empty<'a>(
    holders: &'a [(String, Vec<String>)],
    gone: &str,
    live: &[&str],
) -> Option<&'a str> {
    (holders.iter())
        .find(|(_, cabinets)| {
            cabinets.iter().any(|c| c == gone)
                && !cabinets
                    .iter()
                    .any(|c| c != gone && live.contains(&c.as_str()))
        })
        .map(|(name, _)| name.as_str())
}

/// Whether the worktop over `top` (the cabinets it remembers) was made again by a base built
/// again without `gone`, of `bases`: Base makes a worktop again when it stands on one of the
/// base's cabinets still in the design (`live`), not on one deleted that both remember.
pub fn with_a_base(
    top: &[String],
    bases: &[(String, Vec<String>)],
    gone: &str,
    live: &[&str],
) -> bool {
    (bases.iter())
        .filter(|(_, cabinets)| cabinets.iter().any(|c| c == gone))
        .flat_map(|(_, cabinets)| cabinets)
        .any(|c| c != gone && live.contains(&c.as_str()) && top.contains(c))
}

#[cfg(test)]
mod tests;
