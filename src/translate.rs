//! Runtime localization calls and small placeholder expansion for presentational text.

pub type Translate = dyn FnMut(&str, &str) -> String;

pub fn text(translate: &mut Translate, key: &str, source: &str) -> String {
    translate(key, source)
}

/// Translate built-in material labels in reports. Unknown, user-defined project materials stay verbatim.
pub fn material(translate: &mut Translate, source: &str) -> String {
    let key = match source {
        "Birch plywood" => "field.material.option.Birch plywood",
        "MDF" => "field.material.option.MDF",
        "White melamine" => "field.material.option.White melamine",
        "Oak" => "field.material.option.Oak",
        "Glass" => "material.name.Glass",
        "Softwood timber" => "material.name.Softwood timber",
        _ => return source.to_owned(),
    };
    text(translate, key, source)
}

/// A cost-table label may append the stock thickness or timber section to a material name.
pub fn material_item(translate: &mut Translate, source: &str) -> String {
    for name in [
        "Birch plywood",
        "White melamine",
        "Softwood timber",
        "MDF",
        "Oak",
        "Glass",
    ] {
        if let Some(suffix) = source
            .strip_prefix(name)
            .filter(|tail| tail.starts_with(' '))
        {
            return format!("{}{}", material(translate, name), suffix);
        }
    }
    if let Some(suffix) = source.strip_prefix("Timber ") {
        return format!("{} {suffix}", material(translate, "Softwood timber"));
    }
    if source == "Banding" {
        return text(translate, "pdf.cost.banding", source);
    }
    source.to_owned()
}

pub fn format(
    translate: &mut Translate,
    key: &str,
    source: &str,
    values: &[(&str, String)],
) -> String {
    let mut result = text(translate, key, source);
    for (name, value) in values {
        result = result.replace(&format!("{{{name}}}"), value);
    }
    result
}

/// Translate user-facing plugin status, form-hint or refusal text without touching model names.
#[cfg(any(target_arch = "wasm32", test))]
pub fn runtime(translate: &mut Translate, source: &str) -> String {
    match source {
        "From Woodwork settings" => return text(translate, "hint.settings.default", source),
        "All sheets were up to date" => {
            return text(translate, "message.drawing.up_to_date", source)
        }
        "scope must be selected or all" => return text(translate, "error.drawing.scope", source),
        "the design has no cabinets" => return text(translate, "error.design.no_cabinets", source),
        "select a part of a cabinet first" => {
            return text(translate, "error.selection.part_required", source)
        }
        "select a cabinet or some of its parts first" => {
            return text(translate, "error.selection.cabinet_or_parts", source)
        }
        "pick a board of each cabinet to bolt together: two or more, side by side" => {
            return text(translate, "error.bolts.selection", source)
        }
        "the design has no boards to list" => {
            return text(translate, "error.cutlist.no_boards", source)
        }
        _ => {}
    }
    if let Some(body) = source
        .strip_prefix('`')
        .and_then(|rest| rest.strip_suffix("` is not part of a cabinet"))
    {
        return format(
            translate,
            "error.selection.invalid_part",
            "`{body}` is not part of a cabinet",
            &[("body", body.into())],
        );
    }
    if let Some(cabinet) = source.strip_prefix("Match selected takes it from ") {
        return format(
            translate,
            "hint.match.selected",
            "Match selected takes it from {cabinet}",
            &[("cabinet", cabinet.into())],
        );
    }
    if let Some(units) = source
        .strip_prefix("In ")
        .and_then(|s| s.strip_suffix(", as set in General"))
    {
        let units = match units {
            "mm" => text(translate, "unit.mm", "mm"),
            "in" => text(translate, "unit.in", "in"),
            other => other.to_owned(),
        };
        return format(
            translate,
            "hint.units.from_general",
            "In {units}, as set in General",
            &[("units", units)],
        );
    }
    if let Some(cabinet) = source.strip_prefix("Auto: a new cabinet next to ") {
        return format(
            translate,
            "hint.mode.beside",
            "Auto: a new cabinet next to {cabinet}",
            &[("cabinet", cabinet.into())],
        );
    }
    if source == "Auto: a new cabinet" {
        return text(translate, "hint.mode.new", source);
    }
    if let Some((cabinet, picked)) = source
        .strip_prefix("Auto: editing ")
        .and_then(|s| s.split_once(" ("))
    {
        if let Some(what) = picked.strip_suffix(" is picked)") {
            let item = match what {
                "a door" => text(translate, "hint.mode.item.door", "door"),
                "a drawer front" => text(translate, "hint.mode.item.drawer_front", "drawer front"),
                "a drawer" => text(translate, "hint.mode.item.drawer", "drawer"),
                "a shelf" => text(translate, "hint.mode.item.shelf", "shelf"),
                "a divider" => text(translate, "hint.mode.item.divider", "divider"),
                _ => text(translate, "hint.mode.item.part", "part"),
            };
            return format(
                translate,
                "hint.mode.edit",
                "Auto: editing {cabinet} ({item} is picked)",
                &[("cabinet", cabinet.into()), ("item", item)],
            );
        }
    }
    if source == "Applies to all cabinets" {
        return text(translate, "hint.apply.all", source);
    }
    if let Some(rest) = source.strip_prefix("Applies to ") {
        if let Some((count, names)) = rest.split_once(" cabinets: ") {
            return format(
                translate,
                "hint.apply.many",
                "Applies to {count} cabinets: {names}",
                &[("count", count.into()), ("names", names.into())],
            );
        }
    }
    if let Some(names) = source.strip_prefix("Applies to 1 cabinet: ") {
        return format(
            translate,
            "hint.apply.one",
            "Applies to 1 cabinet: {names}",
            &[("names", names.into())],
        );
    }
    if let Some(rest) = source.strip_prefix("Drew ") {
        let mut words = rest.split_whitespace();
        if let Some(count) = words.next().filter(|s| s.parse::<u64>().is_ok()) {
            if let Some("sheet") = words.next() {
                return format(
                    translate,
                    "message.drawing.one",
                    "Drew {count} sheet",
                    &[("count", count.into())],
                );
            }
            if let Some("sheets;") = rest.split_whitespace().nth(1) {
                return format(
                    translate,
                    "message.drawing.many",
                    "Drew {count} sheets; the rest were up to date",
                    &[("count", count.into())],
                );
            }
        }
        if let Some((done, total)) = rest.split_once(" of ").and_then(|(done, rest)| {
            rest.split_once(" sheets; run Drawing again for the rest")
                .map(|(total, _)| (done, total))
        }) {
            return format(
                translate,
                "message.drawing.partial",
                "Drew {done} of {total} sheets; run Drawing again for the rest",
                &[("done", done.into()), ("total", total.into())],
            );
        }
    }
    for (suffix, key, template) in [
        (
            ": nothing is made or previewed until this is changed",
            "hint.problem.cabinet",
            "{reason}: nothing is made or previewed until this is changed",
        ),
        (
            ": nothing is changed or previewed until this is",
            "hint.problem.edit",
            "{reason}: nothing is changed or previewed until this is",
        ),
        (
            ": new cabinets would be refused",
            "hint.problem.settings",
            "{reason}: new cabinets would be refused",
        ),
    ] {
        if let Some(reason) = source.strip_suffix(suffix) {
            let reason = runtime(translate, reason);
            return format(translate, key, template, &[("reason", reason)]);
        }
    }
    text(translate, "runtime.untranslated", source)
}

/// Rewrites only explicitly present prose fields. Names, option values, IDs and model data stay as-is.
#[cfg(any(target_arch = "wasm32", test))]
pub fn runtime_fields(value: &mut serde_json::Value, translate: &mut Translate) {
    match value {
        serde_json::Value::Object(object) => {
            for (key, child) in object.iter_mut() {
                if matches!(key.as_str(), "message" | "hint" | "why") {
                    if let Some(source) = child.as_str() {
                        *child = serde_json::Value::String(runtime(translate, source));
                        continue;
                    }
                }
                runtime_fields(child, translate);
            }
        }
        serde_json::Value::Array(items) => items
            .iter_mut()
            .for_each(|item| runtime_fields(item, translate)),
        _ => {}
    }
}

/// Localize the generated name suggestion for a new cabinet. The host applies a hook's default
/// only while the field is untouched, so explicit names remain the user's project data.
#[cfg(any(target_arch = "wasm32", test))]
pub fn cabinet_name_default(
    entry: &str,
    values: &serde_json::Value,
    reply: &mut serde_json::Value,
    translate: &mut Translate,
) {
    if entry != "cabinet"
        || !matches!(values["mode"].as_str(), Some("new" | "auto"))
        || reply["name"]["visible"] == false
    {
        return;
    }
    reply["name"] = serde_json::json!({
        "default": text(translate, "runtime.name.new_cabinet", "Cabinet")
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn only_translates_prose_fields_and_keeps_project_data() {
        let mut value = json!({"message":"All sheets were up to date", "hint":"From Woodwork settings", "name":"Cabinet Side L", "option":"Birch plywood", "id":"body-17"});
        let original = value.clone();
        let mut translate = |key: &str, default: &str| match key {
            "message.drawing.up_to_date" => "Todas as chapas já estavam atualizadas".to_string(),
            "hint.settings.default" => "Das configurações do Woodwork".to_string(),
            _ => default.to_owned(),
        };
        runtime_fields(&mut value, &mut translate);
        assert_eq!(value["message"], "Todas as chapas já estavam atualizadas");
        assert_eq!(value["hint"], "Das configurações do Woodwork");
        for key in ["name", "option", "id"] {
            assert_eq!(value[key], original[key]);
        }
        let mut english = |_: &str, default: &str| default.to_owned();
        assert_eq!(
            runtime(&mut english, "All sheets were up to date"),
            "All sheets were up to date"
        );
    }

    #[test]
    fn preview_selection_errors_are_localized_and_keep_the_english_fallback() {
        let catalog: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(include_str!("../locales/pt-BR.json")).unwrap();
        let mut portuguese = move |key: &str, default: &str| {
            catalog
                .get(key)
                .and_then(serde_json::Value::as_str)
                .unwrap_or(default)
                .to_owned()
        };
        assert_eq!(
            runtime(&mut portuguese, "select a part of a cabinet first"),
            "Selecione primeiro uma peça de um armário"
        );
        assert_eq!(
            runtime(
                &mut portuguese,
                "select a cabinet or some of its parts first"
            ),
            "Selecione um armário ou algumas de suas peças"
        );
        assert_eq!(
            runtime(&mut portuguese, "`Painel` is not part of a cabinet"),
            "A peça `Painel` não faz parte de um armário"
        );
        assert_eq!(
            runtime(
                &mut portuguese,
                "pick a board of each cabinet to bolt together: two or more, side by side"
            ),
            "Selecione uma peça de cada armário para uni-los com parafusos: dois ou mais, lado a lado"
        );

        let mut english = |_: &str, default: &str| default.to_owned();
        assert_eq!(
            runtime(&mut english, "select a part of a cabinet first"),
            "select a part of a cabinet first"
        );
        assert_eq!(
            runtime(&mut english, "`Panel` is not part of a cabinet"),
            "`Panel` is not part of a cabinet"
        );
        assert_eq!(
            runtime(
                &mut english,
                "pick a board of each cabinet to bolt together: two or more, side by side"
            ),
            "pick a board of each cabinet to bolt together: two or more, side by side"
        );
    }

    #[test]
    fn new_cabinet_name_default_is_localized_without_touching_explicit_or_existing_names() {
        let catalog: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(include_str!("../locales/pt-BR.json")).unwrap();
        let mut portuguese = move |key: &str, default: &str| {
            catalog
                .get(key)
                .and_then(serde_json::Value::as_str)
                .unwrap_or(default)
                .to_owned()
        };
        let values = serde_json::json!({"mode":"new", "name":"Cabinet"});
        let mut reply = serde_json::json!({});
        cabinet_name_default("cabinet", &values, &mut reply, &mut portuguese);
        assert_eq!(reply["name"]["default"], "Armário");
        // The hook patches a default; it never rewrites the submitted field value. SolidCraft
        // applies defaults only until the user edits the field.
        assert_eq!(values["name"], "Cabinet");

        let mut english = |_: &str, default: &str| default.to_owned();
        reply = serde_json::json!({});
        cabinet_name_default("cabinet", &values, &mut reply, &mut english);
        assert_eq!(reply["name"]["default"], "Cabinet");

        for values in [
            serde_json::json!({"mode":"edit", "name":"Armário salvo"}),
            serde_json::json!({"mode":"auto", "name":"Armário salvo"}),
        ] {
            let mut hidden = serde_json::json!({"name":{"visible":false}});
            cabinet_name_default("cabinet", &values, &mut hidden, &mut english);
            assert_eq!(hidden["name"]["visible"], false);
        }
        let mut unrelated = serde_json::json!({});
        cabinet_name_default("base", &values, &mut unrelated, &mut english);
        assert!(unrelated.get("name").is_none());
    }

    #[test]
    fn material_report_labels_translate_only_known_names() {
        let catalog: serde_json::Map<String, serde_json::Value> =
            serde_json::from_str(include_str!("../locales/pt-BR.json")).unwrap();
        let mut translate = move |key: &str, default: &str| {
            catalog
                .get(key)
                .and_then(serde_json::Value::as_str)
                .unwrap_or(default)
                .to_owned()
        };
        assert_eq!(
            material(&mut translate, "Birch plywood"),
            "Compensado de bétula"
        );
        assert_eq!(material(&mut translate, "MDF"), "MDF");
        assert_eq!(
            material(&mut translate, "White melamine"),
            "Melamínico branco"
        );
        assert_eq!(material(&mut translate, "Oak"), "Carvalho");
        assert_eq!(material(&mut translate, "Glass"), "Vidro");
        assert_eq!(
            material(&mut translate, "Softwood timber"),
            "Madeira maciça de coníferas"
        );
        assert_eq!(
            material(&mut translate, "Imported custom board"),
            "Imported custom board"
        );
        assert_eq!(
            material_item(&mut translate, "Birch plywood 18"),
            "Compensado de bétula 18"
        );
        assert_eq!(
            material_item(&mut translate, "Timber 48x98"),
            "Madeira maciça de coníferas 48x98"
        );
        assert_eq!(material_item(&mut translate, "Banding"), "Fita de borda");
        assert_eq!(
            material_item(&mut translate, "Imported custom board 22"),
            "Imported custom board 22"
        );
    }
}
