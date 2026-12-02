"""Package-local interface translation contract checks."""
import copy
import json

from scripts.check_translations import ROOT, catalogs, expected_keys, validate


def test_catalog_coverage_limits_and_stable_keys(approval=None):
    manifest, translations = catalogs()
    validate(manifest, translations)
    catalog = translations["pt-BR"]
    assert set(catalog) <= expected_keys(manifest, translations["en"])
    assert catalog["plugin.name"] == "Woodwork"  # Translate captions without changing the brand.
    assert catalog["plugin.description"].startswith("Armários")
    assert catalog["entry.cabinet.menu"] == "Armário"
    assert catalog["field.material.option.Oak"] == "Carvalho"
    assert "entry.cabinet.field.material.title" in catalog
    assert "entry.settings-general.field.material.title" in catalog
    assert set(catalog) <= expected_keys(manifest, translations["en"])
    required = {key for key in expected_keys(manifest, translations["en"])
                if not key.startswith("field.") or key.startswith("entry.")}
    assert required <= set(translations["en"])
    assert translations["en"]["entry.cabinet.field.material.option.Birch plywood"] == "Birch plywood"
    assert translations["en"]["field.material.option.Birch plywood"] == "Birch plywood"


def test_presentation_text_comes_from_catalog_and_schema_values_stay_canonical(approval=None):
    manifest, translations = catalogs()
    assert "name" not in manifest and "description" not in manifest
    assert translations["en"]["plugin.name"] == "Woodwork"
    assert translations["en"]["plugin.description"].startswith("Cabinets and furniture")
    assert translations["pt-BR"]["plugin.name"] == "Woodwork"
    assert translations["pt-BR"]["plugin.description"].startswith("Armários")
    for entry in manifest["runtime"]["entries"]:
        assert "title" not in entry.get("input_schema", {})
        assert "description" not in entry.get("input_schema", {})
        for field, schema in entry["input_schema"]["properties"].items():
            assert "title" not in schema and "description" not in schema
            assert "x-solidcraft-section" not in schema
            for option in schema.get("oneOf", []):
                assert "title" not in option
                assert isinstance(option.get("const"), (str, int, float, bool))
    assert translations["pt-BR"]["entry.settings-general.field.about.section"] == "Sobre"


def test_catalog_rejects_missing_stale_empty_and_duplicate_keys(approval=None):
    manifest, translations = catalogs()
    catalog = translations["pt-BR"]
    invalid = [
        {key: value for key, value in catalog.items() if key != "entry.cabinet.field.width.title"},
        {**catalog, "unused.message": "Texto"},
        {**catalog, "plugin.description": "  "},
    ]
    for candidate in invalid:
        try:
            validate(manifest, {"pt-BR": candidate})
        except ValueError:
            pass
        else:
            raise AssertionError("Invalid catalog was accepted")
    from scripts.check_translations import unique_object
    try:
        json.loads('{"hello":"Oi","hello":"Olá"}', object_pairs_hook=unique_object)
    except ValueError:
        pass
    else:
        raise AssertionError("Duplicate catalog key was accepted")


def test_sdk_capability_matches_host_localization_interface(approval=None):
    manifest, _ = catalogs()
    wit = (ROOT / "wit/plugin.wit").read_text(encoding="utf-8")
    assert "localization@0.1" in manifest["capabilities"]
    assert "translate: func(key: string, default: option<string>) -> result<string, plugin-error>;" in wit
    assert "world woodwork {\n    import localization;" in wit


def test_package_ships_catalog_and_keeps_manifest_contract(approval=None):
    import zipfile

    manifest, translations = catalogs()
    archive = ROOT / "dist" / f"woodwork-{manifest['version']}.zip"
    with zipfile.ZipFile(archive) as package:
        assert "woodwork/locales/pt-BR.json" in package.namelist()
        assert json.loads(package.read("woodwork/locales/pt-BR.json")) == translations["pt-BR"]
        assert "woodwork/locales/en.json" in package.namelist()
        assert json.loads(package.read("woodwork/locales/en.json")) == translations["en"]
        packed = json.loads(package.read("woodwork/plugin.json"))
        assert packed["id"] == manifest["id"] and packed["version"] == manifest["version"]
        assert packed["localizations"] == manifest["localizations"]
        assert "localization@0.1" in packed["capabilities"]

    # Localization metadata must not alter command IDs, form keys, enum values or defaults.
    original = copy.deepcopy(manifest)
    validate(manifest, translations)
    assert manifest == original
    for entry in manifest["runtime"]["entries"]:
        assert entry["name"]
        assert entry["input_schema"].get("properties") is not None
