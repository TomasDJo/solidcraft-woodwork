"""The stable-host package translates display labels without changing plugin data."""
import copy
import json

from scripts.check_static_translations import ROOT, preview, unique_object, validate


def sources():
    manifest = json.loads((ROOT / "plugin.json").read_text(encoding="utf-8"))
    catalog = json.loads((ROOT / "locales/release-pt-BR.json").read_text(encoding="utf-8"), object_pairs_hook=unique_object)
    return manifest, catalog


def test_static_catalog_covers_the_translated_labels(approval=None):
    manifest, catalog = sources()
    validate(manifest, catalog)
    translated = preview(manifest, catalog)
    general = next(e for e in translated["runtime"]["entries"] if e["name"] == "settings-general")
    general["input_schema"]["properties"]["about"]["oneOf"][0]["title"] = f"Woodwork {manifest['version']}"
    packed = json.dumps(translated, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    assert len(packed) < 64 * 1024
    assert translated["description"].startswith("Armários")


def test_static_translation_preserves_ids_values_and_material_names(approval=None):
    manifest, catalog = sources()
    original = copy.deepcopy(manifest)
    translated = preview(manifest, catalog)

    def data(value):
        if isinstance(value, dict):
            captions = {"name"} if value.get("kind") in ("menu", "ribbon") else set()
            return {key: data(child) for key, child in value.items()
                    if key not in {"title", "label", "description", "x-solidcraft-section"} | captions}
        if isinstance(value, list):
            return [data(child) for child in value]
        return value

    assert manifest == original
    assert data(translated) == data(manifest)
    cabinet = translated["runtime"]["entries"][0]
    assert cabinet["name"] == "cabinet"
    assert cabinet["slots"][0] == {"kind": "menu", "name": "Armário"}
    materials = cabinet["input_schema"]["properties"]["material"]["oneOf"]
    assert any(option["const"] == "Oak" and option["title"] == "Carvalho" for option in materials)
    assert "entry.cabinet.field.material.title" in catalog
    assert "entry.settings-general.field.material.title" in catalog
    general = next(e for e in translated["runtime"]["entries"] if e["name"] == "settings-general")
    assert general["input_schema"]["properties"]["about"]["x-solidcraft-section"] == "Sobre"
    assert "localizations" not in translated
    assert "localization@0.1" not in translated["capabilities"]


def test_pocket_face_labels_match_the_selected_face(approval=None):
    manifest, catalog = sources()
    translated = preview(manifest, catalog)
    joinery = next(entry for entry in translated["runtime"]["entries"] if entry["name"] == "settings-joinery")
    choices = joinery["input_schema"]["properties"]["pocket_face"]["oneOf"]
    labels = {option["const"]: option["title"] for option in choices}
    assert labels == {"keep": "Manter", "outside": "Externa", "inside": "Interna"}


def test_release_zips_share_the_component_and_static_package_has_no_catalogs(approval=None):
    import zipfile

    manifest, _catalog = sources()
    normal = ROOT / "dist" / f"woodwork-{manifest['version']}.zip"
    localized = ROOT / "dist" / f"woodwork-{manifest['version']}-pt-BR.zip"
    with zipfile.ZipFile(normal) as regular, zipfile.ZipFile(localized) as pt_br:
        assert set(regular.namelist()) == set(pt_br.namelist())
        assert "woodwork/locales/release-pt-BR.json" not in pt_br.namelist()
        for name in regular.namelist():
            if name != "woodwork/plugin.json":
                assert regular.read(name) == pt_br.read(name), name
        packed = json.loads(pt_br.read("woodwork/plugin.json"))
        assert packed["runtime"]["entries"][0]["slots"][0]["name"] == "Armário"
        assert "localizations" not in packed
        assert "localization@0.1" not in packed["capabilities"]
