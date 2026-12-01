"""Build and validate a Portuguese static manifest without changing the stable ZIP."""
import argparse
import copy
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
def source_texts(manifest):
    texts = {"plugin.name": manifest["name"], "plugin.description": manifest["description"]}
    for entry in manifest["runtime"]["entries"]:
        for slot in entry.get("slots", []):
            if slot.get("kind") in ("menu", "ribbon"):
                texts[f"entry.{entry['name']}.{slot['kind']}"] = slot.get("label", slot["name"])
        for field, schema in entry.get("input_schema", {}).get("properties", {}).items():
            if isinstance(schema.get("title"), str):
                texts[f"entry.{entry['name']}.field.{field}.title"] = schema["title"]
            if isinstance(schema.get("x-solidcraft-section"), str):
                texts[f"entry.{entry['name']}.field.{field}.section"] = schema["x-solidcraft-section"]
            for option in schema.get("oneOf", []):
                value = option.get("const")
                if isinstance(value, str):
                    texts[f"entry.{entry['name']}.field.{field}.option.{value}"] = option.get("title", value)
    for index, group in enumerate(manifest.get("runtime", {}).get("ribbon_groups", [])):
        texts[f"ribbon.{index}.label"] = group["label"]
    return texts


def validate(manifest, catalog):
    expected = source_texts(manifest)
    missing, stale = expected.keys() - catalog.keys(), catalog.keys() - expected.keys()
    if missing or stale:
        raise ValueError(f"Missing translations: {sorted(missing)}; stale keys: {sorted(stale)}")
    if any(not isinstance(value, str) or not value.strip() for value in catalog.values()):
        raise ValueError("Translation catalog has an empty or invalid value")


def preview(manifest, catalog):
    validate(manifest, catalog)
    result = copy.deepcopy(manifest)

    def translate(value):
        if isinstance(value, dict):
            entry_name = value.get("name")
            if entry_name:
                for slot in value.get("slots", []):
                    kind = slot.get("kind")
                    if kind in ("menu", "ribbon"):
                        slot["name"] = catalog[f"entry.{entry_name}.{kind}"]
                for field, schema in value.get("input_schema", {}).get("properties", {}).items():
                    if "title" in schema:
                        schema["title"] = catalog[f"entry.{entry_name}.field.{field}.title"]
                    if "x-solidcraft-section" in schema:
                        schema["x-solidcraft-section"] = catalog[f"entry.{entry_name}.field.{field}.section"]
                    for option in schema.get("oneOf", []):
                        submitted = option.get("const")
                        if isinstance(submitted, str):
                            option["title"] = catalog[f"entry.{entry_name}.field.{field}.option.{submitted}"]
            for child in value.values():
                translate(child)
        elif isinstance(value, list):
            for child in value:
                translate(child)

    result["name"] = catalog["plugin.name"]
    result["description"] = catalog["plugin.description"]
    for group in result.get("runtime", {}).get("ribbon_groups", []):
        index = result["runtime"]["ribbon_groups"].index(group)
        group["label"] = catalog[f"ribbon.{index}.label"]
    translate(result["runtime"]["entries"])
    return result


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"Duplicate JSON key: {key}")
        result[key] = value
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    manifest = json.loads((ROOT / "plugin.json").read_text(encoding="utf-8"))
    catalog = json.loads((ROOT / "locales/release-pt-BR.json").read_text(encoding="utf-8"), object_pairs_hook=unique_object)
    translated = preview(manifest, catalog)
    packed = json.dumps(translated, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    if len(packed) >= 64 * 1024:
        raise ValueError(f"Translated manifest exceeds the host's 64 KiB limit: {len(packed)} bytes")
    if args.output:
        args.output.write_text(json.dumps(translated, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")
    print(f"pt-BR: {len(catalog)} contextual labels; manifest {len(packed)} bytes")


if __name__ == "__main__":
    main()
