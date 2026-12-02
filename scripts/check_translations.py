"""Validate Woodwork's package-local static interface catalogs."""
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError(f"Duplicate JSON key: {key}")
        result[key] = value
    return result


def expected_keys(manifest, reference=()):
    """Return stable keys, including implicit texts omitted from the source manifest."""
    keys = {"plugin.name", "plugin.description"}
    for material in ("Birch plywood", "MDF", "White melamine", "Oak"):
        keys.add(f"field.material.option.{material}")
    for material in ("Glass", "Softwood timber"):
        keys.add(f"material.name.{material}")
    for entry in manifest["runtime"]["entries"]:
        for slot in entry.get("slots", []):
            if slot.get("kind") in ("menu", "ribbon"):
                keys.add(f"entry.{entry['name']}.{slot['kind']}")
        for field, schema in entry.get("input_schema", {}).get("properties", {}).items():
            for part in ("title", "description"):
                keys.add(f"entry.{entry['name']}.field.{field}.{part}")
                keys.add(f"field.{field}.{part}")
            section_key = f"entry.{entry['name']}.field.{field}.section"
            if isinstance(schema.get("x-solidcraft-section"), str) or section_key in reference:
                keys.add(f"entry.{entry['name']}.field.{field}.section")
                keys.add(f"field.{field}.section")
            for option in schema.get("oneOf", []):
                value = option.get("const")
                if isinstance(value, str):
                    keys.add(f"entry.{entry['name']}.field.{field}.option.{value}")
                    keys.add(f"field.{field}.option.{value}")
    for index, _group in enumerate(manifest.get("runtime", {}).get("ribbon_groups", [])):
        keys.add(f"ribbon.{index}.label")
    for path in sorted((ROOT / "src").rglob("*.rs")):
        source = path.read_text(encoding="utf-8")
        keys.update(re.findall(r'"((?:(?:pdf|csv|hint|message|error|unit|runtime)\.[^"]+|material\.name\.[^"]+))"', source))
    keys.discard("runtime.untranslated")
    return keys


def catalogs():
    manifest = json.loads((ROOT / "plugin.json").read_text(encoding="utf-8"))
    catalogs = {}
    for language, relative in manifest.get("localizations", {}).items():
        path = ROOT / relative
        catalogs[language] = json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=unique_object)
    return manifest, catalogs


def validate(manifest, catalogs):
    expected = expected_keys(manifest, catalogs.get("en", {}))
    if len(catalogs) > 64:
        raise ValueError("At most 64 language catalogs are supported")
    for language, catalog in catalogs.items():
        required = {key for key in expected if not key.startswith("field.") or key.startswith("entry.")}
        missing = required - catalog.keys()
        if missing:
            raise ValueError(f"{language}: missing contextual translations {sorted(missing)}")
        stale = catalog.keys() - expected
        if stale:
            raise ValueError(f"{language}: stale keys {sorted(stale)}")
        for key, value in catalog.items():
            if not isinstance(value, str) or not value.strip():
                raise ValueError(f"{language}: empty or invalid translation for {key}")
        encoded = json.dumps(catalog, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
        if len(encoded) > 256 * 1024 or len(catalog) > 2048:
            raise ValueError(f"{language}: catalog exceeds host limits")


def main():
    manifest, translations = catalogs()
    validate(manifest, translations)
    for language, catalog in translations.items():
        print(f"{language}: {len(catalog)} stable messages validated")


if __name__ == "__main__":
    main()
