"""The dialogs in manifest/ (assembled by scripts/manifest.py): only what SolidCraft can draw, and every choice with a title."""
import json
import re
import zipfile

from helpers import *

DRAWN = {"type", "unit", "title", "description", "default", "minimum", "maximum", "minLength", "maxLength", "oneOf", "maxItems", "x-solidcraft-visible-when",
         "x-solidcraft-enabled-when",
         "x-solidcraft-defaults", "x-solidcraft-choices", "x-solidcraft-selection", "x-solidcraft-help", "x-solidcraft-section", "x-solidcraft-section-open"}
WHEN = "x-solidcraft-visible-when"
PICKS = "x-solidcraft-selection"  # a pick field of another name (Cabinet's Line): exactly version 1 and accept
ICON = "x-solidcraft-icon"
# The choices that are a shape (#451): a picture beside each option.
PICTURED = {
    "cabinet": ("shape", "back", "top", "bottom", "fronts", "front_style", "handles", "door_handles", "plinth_type", "wall_mount"),
    "base": ("under",),
    "worktop": ("joint", "construction", "dog_holes"),
    "settings-general": ("back",),
    "settings-fronts": ("fronts", "front_style"),
    "settings-doors": ("door_handles",),
    "settings-drawers": ("handles", "drawer_front"),
    "settings-plinth": ("plinth_type",),
    "settings-joinery": ("joints", "joints_inner"),
    "hardware-item": ("extension",),
}
# The Cabinet's selection may be left empty (#335): a new cabinet needs none, so an agent may
# call the tool without it. Every other entry's selection may be left out too, except Apply
# settings': an empty one there means every cabinet. Every other field is required, as the
# dialog's order needs.
MAY_BE_EMPTY = {("cabinet", "selection"), ("material", "selection"), ("panel", "selection"),
                ("base", "selection"), ("bolts", "selection"), ("worktop", "selection"),
                ("drawing", "selection"), ("drawers", "selection")}


def conditions(condition):
    """The `{field, eq}` and `{field, in}` leaves of a condition, each with whether a `not` is over it."""
    if "field" in condition:
        assert set(condition) in ({"field", "eq"}, {"field", "in"}), condition
        return [(condition, False)]
    (key, inner), = condition.items()
    if key == "not":
        return [(leaf, not negated) for leaf, negated in conditions(inner)]
    assert key in ("all", "any") and isinstance(inner, list), condition
    return [leaf for c in inner for leaf in conditions(c)]


def fits(field, value):
    """Whether a value is one the field can have, so a condition on it can come true."""
    if "oneOf" in field:
        return value in [o["const"] for o in field["oneOf"]]
    kind = {"string": str, "boolean": bool, "integer": int, "number": (int, float)}[field["type"]]
    if not isinstance(value, kind) or (field["type"] != "boolean" and isinstance(value, bool)):
        return False
    if field["type"] == "string":
        return field.get("minLength", 0) <= len(value) <= field.get("maxLength", len(value))
    return field["type"] == "boolean" or field.get("minimum", value) <= value <= field.get("maximum", value)


def test_choices_have_titles(approval):
    manifest = parts.load()
    choices = 0
    for entry in manifest["runtime"]["entries"]:
        # The dialog shows the fields in the order `required` names them, and the rest by name:
        # so every field is listed, in the order it is written here. A required field cannot be
        # left empty, so a field that may be empty (it has no default, or an empty one) is not.
        # A selection a call may leave out is not listed: the Cabinet's and six other entries'
        # (#335). The other selections are listed: with nothing in them, they send an empty list.
        schema = entry["input_schema"]
        filled = [name for name, field in schema["properties"].items()
                  if (field.get("default", "") != "" or field["type"] == "array")
                  and (entry["name"], name) not in MAY_BE_EMPTY]
        assert schema.get("required", []) == filled, entry["name"]
        for name, field in schema["properties"].items():
            at = (entry["name"], name)
            # A keyword the dialog cannot draw leaves the entry with Run turned off.
            assert set(field) <= DRAWN, (at, set(field) - DRAWN)
            # A selection field with any other keyword, `default` too, has no dialog (0.49:
            # "This entry needs to be run from the agent or CLI").
            if field["type"] == "array":
                assert set(field) <= {"type", "title", "description", "maxItems", WHEN, PICKS, "x-solidcraft-section"}, at
            # A field shown only when it applies (0.46). Hidden, it is left out of Run and not
            # required; it still has a default for when it shows, as `required` orders it.
            # Its controllers are sibling scalar fields, and each value one they can have. A
            # hidden controller matches neither `eq` nor `in`, so `not` over a controller that
            # can hide comes true when it hides: write such a test as an `in` list instead.
            if WHEN in field:
                assert name not in schema["required"] or "default" in field or field["type"] == "array", at
                for leaf, negated in conditions(field[WHEN]):
                    controller = schema["properties"][leaf["field"]]
                    assert leaf["field"] != name and controller["type"] in ("string", "boolean", "number", "integer"), at
                    values = [leaf["eq"]] if "eq" in leaf else leaf["in"]
                    assert values and all(fits(controller, v) for v in values), (at, leaf)
                    assert not (negated and WHEN in controller), (at, leaf)
            # Greyed while a condition is false (0.49, `x-solidcraft-enabled-when`): still sent,
            # over sibling scalar fields with values they can have.
            for leaf, _ in conditions(field.get("x-solidcraft-enabled-when", {"all": []})):
                controller = schema["properties"][leaf["field"]]
                values = [leaf["eq"]] if "eq" in leaf else leaf["in"]
                assert leaf["field"] != name and all(fits(controller, v) for v in values), (at, leaf)
            # A conditional default (0.46): a corner cabinet's width when Shape is a corner, a blind corner's by Blind side, a drawer cabinet's Shelves by Doors and Drawers (#460), or a base's Keep overall height by Under the
            # frame, until the field is changed. Each rule a sound condition over sibling fields,
            # and a value the field can have.
            for rule in field.get("x-solidcraft-defaults", []):
                for leaf, _ in conditions(rule["when"]):
                    assert leaf["field"] in ("shape", "blind", "under", "construction", "doors", "drawers", "type", "fitting", "shelf_support") and leaf["field"] in schema["properties"], (at, rule)
                assert fits(field, rule["value"]), (at, rule)
            # A length is a number in mm that the app draws in the design's units (0.60, #408): so
            # no unit in its title, and every `number` is one (a count is an `integer`), but an
            # own item's price (#416), which has no unit.
            assert (field["type"] == "number" and name != "price") == (field.get("unit") == "mm"), at
            assert "mm" not in field["title"] and name != "units", at
            # A size a text does name is there in both, as the text stays the same in an inch
            # design: the app takes no other from the hook.
            texts = [field["description"], *(o.get("description", "") for o in field.get("oneOf", []))]
            for text in texts:
                assert len(re.findall(r"\d mm", text.replace("32 mm system", ""))) <= len(re.findall(r"\d in\b", text)), (at, text)
            # Choices the hook lists (0.61), their sizes in the design's units.
            if "x-solidcraft-choices" in field:
                assert field["x-solidcraft-choices"] == "hook" and entry.get("dialog_hook") and field["type"] == "string", at
            # Its description is the field's hover tooltip: every field explains itself.
            assert field.get("description", "").strip(), at
            # The lists the dialog draws: `selection`, picked in the viewport (0.44). The app
            # reserves that name for bodies, faces and edges, which costs the manifest nothing;
            # faces matter, as a click on a board selects one. Another array needs
            # `x-solidcraft-selection` (Cabinet's Line, which takes sketch lines too); any other
            # keyword leaves Run turned off.
            assert (field["type"] == "array") == (name == "selection" or PICKS in field), at
            if PICKS in field:
                assert field[PICKS]["version"] == 1 and set(field[PICKS]) == {"version", "accept"}, at
                assert set(field[PICKS]["accept"]) <= {"edge", "face", "sketch_curve", "sketch_point", "body", "profile"}, at
            # The dialog keeps a number within its bounds; a value the plugin refuses past them
            # only stops the preview, with no message. The reveal is 0.5 to 6 mm in every unit.
            if name == "reveal":
                assert (field["minimum"], field["maximum"]) == (0.5, 6), at
            if "oneOf" not in field:
                continue
            choices += 1
            options = field["oneOf"]
            values = [o["const"] for o in options]
            assert field["type"] == "string" and options and len(set(values)) == len(values), at
            assert field["default"] in values, at
            for o in options:
                assert set(o) <= {"const", "title", "description", ICON} and isinstance(o["const"], str) and o.get("title", o["const"]), at
    assert choices == 83, choices
    # SolidCraft 0.59 refuses a manifest over 128 KiB (0.45 to 0.58: 64 KiB); the package carries it without white space.
    packed = (PKG / "plugin.json").read_bytes()
    # The one difference: General's About shows the version, filled by build.py (#336).
    general = next(e for e in manifest["runtime"]["entries"] if e["name"] == "settings-general")
    about = general["input_schema"]["properties"]["about"]
    assert about["x-solidcraft-help"] == "https://github.com/TomasDJo/solidcraft-woodwork/blob/main/README.md#solidcraft-woodwork"
    # A nightly build's version has a suffix (WOODWORK_VERSION_SUFFIX in build.py).
    manifest["version"] += os.environ.get("WOODWORK_VERSION_SUFFIX", "")
    about["oneOf"][0]["title"] = f"Woodwork {manifest['version']}"
    assert json.loads(packed) == manifest and len(packed) < 128 * 1024, len(packed)
    # The settings dropdown (`runtime.ribbon_groups`, SolidCraft 0.50): one Model-tab button
    # listing exactly the settings' section entries, each with a menu slot of its own.
    sections = [e["name"] for e in manifest["runtime"]["entries"] if e["name"].startswith("settings-")]
    assert sections == [f"settings-{s}" for s in ("general", "fronts", "doors", "drawers", "plinth", "joinery", "cutlist", "display")]
    # with a separator (0.64, "-") between General | the four function groups | Cut list | Display (#452);
    # the user's own lists, Own materials and Hardware (#416), beside Cut list, which they price
    own = ["materials", "hardware"]
    menu = ["settings-general", "-", *sections[1:6], "-", "settings-cutlist", *own, "-", "settings-display"]
    assert manifest["runtime"]["ribbon_groups"] == [
        {"label": "Woodwork settings", "icon": "icons/settings.svg", "entries": menu}], manifest["runtime"]["ribbon_groups"]
    assert [e for e in menu if e != "-" and e not in own] == sections
    # their items' dialogs open from them (forms@0.1), so no menu or ribbon item of their own
    hidden = {e["name"] for e in manifest["runtime"]["entries"] if e.get("host_ui") is False}
    assert hidden == {"material-item", "hardware-item"}, hidden
    # New is added, not edited: Action shows only for a saved item; hidden, Run takes Edit
    for entry in (e for e in manifest["runtime"]["entries"] if e["name"] in own):
        action = entry["input_schema"]["properties"]["action"]
        assert action[WHEN] == {"not": {"field": "item", "eq": "new"}} and action["default"] == "edit", entry["name"]
    titles = ["General", "Fronts", "Doors", "Drawer", "Plinth and wall mount", "Joinery", "Cut list", "Display"]
    slots = {e["name"]: e.get("slots") for e in manifest["runtime"]["entries"] if e["name"].startswith("settings")}
    assert slots == {s: [{"kind": "menu", "name": f"{t} settings"}] for s, t in zip(sections, titles)}, slots
    # Settings only store values, so their dialogs have no Preview box: a job has none. Display
    # keeps it, as its preview shows See-through boards.
    jobs = {e["name"] for e in manifest["runtime"]["entries"] if e["name"].startswith("settings-") and e.get("job")}
    assert jobs == set(sections) - {"settings-display"}, jobs
    # Each function names its icon, and the package has it (the settings' dialogs share one, with
    # the user's own lists and their items under the same button, #416).
    lists = {"materials", "hardware", "material-item", "hardware-item"}
    for entry in manifest["runtime"]["entries"]:
        icon = entry["input_schema"]["x-solidcraft-icon"]
        own = "settings" if entry["name"].startswith("settings") or entry["name"] in lists else entry["name"]
        assert icon == f"icons/{own}.svg" and (PKG / icon).is_file(), icon
    # The plugin still gets the value, not the title.
    results = cli([plugin(approval, "corner", {"shape": "diagonal", "doors": "hinged right"}), MEASURE])
    assert "Cabinet Door" in boxes(results[1]), boxes(results[1])


def test_shape_choices_have_pictures(approval):
    """#451: SolidCraft shows a choice's pictures only when every option names a valid one, and
    reads at most 64 a package. An option means the same, so has the same picture, in a dialog
    and in Woodwork settings."""
    manifest = json.loads((PKG / "plugin.json").read_text(encoding="utf-8"))
    images = {group["icon"] for group in manifest["runtime"]["ribbon_groups"]}
    pictured, same = {}, {}
    for entry in manifest["runtime"]["entries"]:
        schema = entry["input_schema"]
        images.add(schema[ICON])
        for name, field in schema["properties"].items():
            icons = {o["const"]: o.get(ICON) for o in field.get("oneOf", [])}
            if not any(icons.values()):
                continue
            pictured.setdefault(entry["name"], []).append(name)
            for value, icon in icons.items():
                at = (entry["name"], name, value)
                assert icon and icon.startswith("icons/options/") and (PKG / icon).is_file(), (at, icon)
                assert same.setdefault((name, value), icon) == icon, (at, icon)
                # The app paints them in one colour: a second one would only look right in a browser.
                paints = set(re.findall(r'(?:fill|stroke)="([^"]*)"', (PKG / icon).read_text(encoding="utf-8")))
                assert paints <= {"none", "currentColor"}, (icon, paints)
                if value in ("keep", "auto", "none"):
                    assert icon == f"icons/options/{'none' if value == 'none' else 'keep'}.svg", (at, icon)
            # Keep and Auto share one; no other two options of a field look the same.
            assert len(set(icons.values())) == len(icons), (entry["name"], name)
            images.update(icons.values())
    assert {entry: set(names) for entry, names in pictured.items()} == {e: set(n) for e, n in PICTURED.items()}, pictured
    assert len(images) <= 64, len(images)
    # None is drawn for nothing, and the zip has each one.
    assert images == {p.relative_to(PKG).as_posix() for p in (PKG / "icons").rglob("*.svg")}
    with zipfile.ZipFile(ROOT / "dist" / f"woodwork-{manifest['version']}.zip") as package:
        assert {f"woodwork/{image}" for image in images} <= set(package.namelist())
    # The app's own check of each image: element, path and colour rules.
    check = cli([{"command": "plugin.check", "params": {"path": str(PKG)}}])[0]
    assert check["ok"] and check["problems"] == [], check["problems"]


# #452: each long dialog's sections, in order: (heading, starts folded, the heading's field, the
# fields up to the next heading). `None` is the start of the dialog, without a heading; "" is a divider.
SECTIONS = {
    "cabinet": [
        (None, False, "mode", "mode shape corner boards width return depth height thickness material doors door_hinge hinge blind blind_width blind_hinge corner_doors drawers "
         "drawer_height drawers_at slide sizing drawer_width drawer_depth dividers shelves shelf_pins shelf_support shelf_pin rollouts rollout_height rollout_positions rollout_spacer slide_length"),
        ("Fronts and handles", True, "fronts", "fronts front_style reveal handles door_handles knob pull handle_position"),
        ("Plinth, top and back", True, "plinth", "plinth plinth_type leg caster top bottom back wall_mount labels"),
        ("Place", False, "selection", "selection place line start_at offset faces width_from_line height_line depth_line match"),
        ("", False, "name", "name rebuild_anyway"),
    ],
    "worktop": [
        (None, False, "selection", "selection layout joint construction box_height compartments compartments_y openings opening_margin "
         "material thickness stock_depth stock_length name keep_height"),
        ("Overhangs", False, "front_overhang", "front_overhang back_overhang left_overhang right_overhang"),
        ("Dog holes", True, "dog_holes", "dog_holes dog_d dog_spacing zone_x zone_y zone_length zone_width"),
        ("Cut-out", True, "cutout", "cutout cutout_sketch cutout_length cutout_width cutout_x cutout_y rebate_width rebate_depth"),
        ("Benchtop tool", True, "tool", "tool tool_width tool_depth tool_height tool_x tool_y tool_clearance bolt_x bolt_y"),
        ("Side wing", True, "wing", "wing wing_length wing_support"),
    ],
    "base": [
        (None, False, "selection", "selection under caster_height keep_height frame_material timber_thickness timber_width frame_height "
         "thickness material name"),
        ("Set-backs and kick board", True, "setback", "setback setback_left setback_right kick kick_thickness"),
        ("Stiffeners", True, "stiffener_spacing", "stiffener_spacing"),
    ],
    "settings-drawers": [
        (None, False, "handles", "handles tab_width drawer_front drawer_joints slide_type slide slide_position strip_thickness strip_height "
         "runner_pitch false_back sled_bottom"),
        ("Box sizes", True, "drawer_thickness", "drawer_thickness drawer_bottom drawer_side_height drawer_back_height"),
    ],
}
# A heading hides with its field. Every section's first field shows always, or hides only with
# the whole section, but two: Cabinet's Fronts and handles and its closing divider, whose fields
# each depend on Mode (Fronts is not there for a New cabinet, Name not for Edit picked): the
# heading is then missing and the fields that still show join the section above.
MAY_LOSE_HEADING = {("cabinet", "fronts"), ("cabinet", "name")}


def test_long_dialogs_fold_their_seldom_used_fields(approval):
    """#452: Cabinet, Worktop, Base and Drawer settings fold what is seldom changed under headings
    (SolidCraft 0.65), fields in declared order; nothing but the order and the headings changed."""
    manifest = parts.load()
    entries = {e["name"]: e["input_schema"] for e in manifest["runtime"]["entries"]}
    assert {n for n, s in entries.items() if "x-solidcraft-sections" in s} == set(SECTIONS)
    for name, plan in SECTIONS.items():
        schema = entries[name]
        assert schema["x-solidcraft-sections"] == "collapsible" and schema["x-solidcraft-field-order"] == "declared", name
        fields = schema["properties"]
        # The listed fields are the dialog's, in this order, so `required` follows it
        assert list(fields) == [f for *_, names in plan for f in names.split()], name
        assert schema["required"] == [f for f in fields if f in schema["required"]], name
        headed = {f: (h, o) for h, o, f, _ in plan}
        for field, spec in fields.items():
            heading = spec.get("x-solidcraft-section")
            if field not in headed:
                assert heading is None and "x-solidcraft-section-open" not in spec, (name, field)
                continue
            head, folded = next((h, o) for h, o, f, _ in plan if f == field)
            if head is None:
                assert heading is None, (name, field)
                continue
            assert heading == head, (name, field, heading)
            assert spec.get("x-solidcraft-section-open", True) == (not folded), (name, field)
            # the heading's field shows always, else the heading goes with the others of its section
            members = next(n.split() for h, _, f, n in plan if f == field)
            if (name, field) not in MAY_LOSE_HEADING:
                assert WHEN not in spec or all(WHEN in fields[m] for m in members), (name, field)
    # A new section's heading is in the plan: no other field has one
    assert sum("x-solidcraft-section" in f for s in entries.values() for f in s["properties"].values()) == \
        sum(1 for plan in SECTIONS.values() for h, *_ in plan if h is not None) + 1  # + General's About


def test_the_cabinet_needs_no_selection(approval):
    """#335: an AI tool may call the Cabinet entry without a selection: a new cabinet needs
    none. The app checks the fields after the dialog hook has filled in what is missing, and a
    selection field has no default to fill it with (the app refuses one on a pick field), so the
    Cabinet's selection is not required. The dialog then draws the fields in the order they are
    declared, so the pick control stays where it is."""
    manifest = parts.load()
    schema = next(e["input_schema"] for e in manifest["runtime"]["entries"] if e["name"] == "cabinet")
    assert "selection" not in schema["required"], schema["required"]
    assert schema.get("x-solidcraft-field-order") == "declared", schema.keys()
    # the pick control stays first in the Place section, as the dialog draws it (#452)
    fields = list(schema["properties"])
    assert fields.index("place") == fields.index("selection") + 1, fields
    assert schema["properties"]["selection"]["x-solidcraft-section"] == "Place"
    # only Apply settings' selection is still required: an empty one there means every cabinet
    for entry in manifest["runtime"]["entries"]:
        if "selection" in entry["input_schema"]["properties"]:
            required = entry["input_schema"].get("required", [])
            assert ("selection" in required) == (entry["name"] == "rebuild"), entry["name"]


def test_the_other_entries_need_no_selection(approval):
    """#335: an AI tool may call the other entries without a selection too: each says what is
    missing instead of the host refusing the call with "Woodwork: is required" (a message with
    no field name, as the app writes it). Their selection is the first field they declare, so
    their schemas ask for the order the fields are declared in: the pick control stays first in
    the dialog."""
    manifest = parts.load()
    entries = {e["name"]: e["input_schema"] for e in manifest["runtime"]["entries"]}
    for name in ("material", "panel", "base", "bolts", "worktop", "drawing", "drawers"):
        schema = entries[name]
        assert "selection" not in schema.get("required", []), name
        assert list(schema["properties"])[0] == "selection", name
        assert schema.get("x-solidcraft-field-order") == "declared", schema.keys()


def anchors(markdown):
    """The heading anchors GitHub makes for a Markdown file: lowercase, punctuation removed,
    spaces to hyphens, and -1, -2... after a repeated one."""
    seen, found, fenced = {}, set(), False
    for line in markdown.splitlines():
        if line.lstrip().startswith(("```", "~~~")):
            fenced = not fenced
        match = not fenced and re.match(r"#{1,6}\s+(.*?)\s*#*\s*$", line)
        if not match:
            continue
        slug = re.sub(r"[^\w\- ]", "", match.group(1).lower()).replace(" ", "-")
        n = seen.get(slug, 0)
        seen[slug] = n + 1
        found.add(slug if n == 0 else f"{slug}-{n}")
    return found


def test_help_links_point_to_existing_headings(approval):
    # `x-solidcraft-help` (SolidCraft 0.50) opens a page: one into this repo's docs must name a
    # file that exists and a heading in it, so a renamed heading cannot leave a dead link.
    manifest = parts.load()
    ours = re.compile(r"https://github\.com/TomasDJo/solidcraft-woodwork/blob/main/([^#?]+)(?:#(.+))?$")
    for entry in manifest["runtime"]["entries"]:
        for name, field in entry["input_schema"]["properties"].items():
            link = field.get("x-solidcraft-help")
            match = link and ours.match(link)
            if not match:
                continue
            path, anchor = ROOT / match.group(1), match.group(2)
            at = f"{entry['name']}.{name}: {link}"
            assert path.is_file(), at
            assert anchor is None or anchor in anchors(path.read_text(encoding="utf-8")), at
    # GitHub's anchors, as the links will use them
    assert anchors("## Plinth / toe kick\n### Size by, drawer inside\n## Size by, drawer inside") == {
        "plinth--toe-kick", "size-by-drawer-inside", "size-by-drawer-inside-1"}
    assert anchors("```\n## Removed\n```\n## Kept") == {"kept"}


def test_workshop_listing_matches_the_plugin(approval):
    # solidcraft-workshop.json lists the release in the SolidCraft Workshop: its version and
    # package must be this release's, and its command groups the ones plugin.json may call.
    workshop = json.loads((ROOT / "solidcraft-workshop.json").read_text(encoding="utf-8"))
    manifest = parts.load()
    version = manifest["version"]
    assert workshop["version"] == version and workshop["id"] == manifest["id"], workshop["version"]
    assert {"asset": f"woodwork-{version}.zip", "role": "package"} in workshop["files"]
    groups = {c.split(".")[0] for c in manifest["runtime"]["commands"]}
    listed = {p.split(":")[1] for p in workshop["permissions"] if p.startswith("commands:")}
    assert listed >= groups, sorted(groups - listed)
    for f in workshop["files"]:
        assert "asset" in f or (ROOT / f["path"]).is_file(), f
    # SolidCraft offers the next release on the plugin's card, however it was installed
    assert manifest["updates"] == {"github": "TomasDJo/solidcraft-woodwork"}, manifest.get("updates")


def test_the_oldest_app_is_the_one_ci_tests_on(approval):
    manifest = parts.load()
    ci = (ROOT / ".github" / "workflows" / "build.yml").read_text(encoding="utf-8")
    tested = re.search(r"^  SOLIDCRAFT: (\S+)", ci, re.M)[1]
    assert manifest["min_host_version"] == tested, (manifest["min_host_version"], tested)


def test_fuel_covers_apply_settings_on_a_bench(approval):
    """Apply settings rebuilds every cabinet and then runs Base and Worktop again, which used up
    500 million fuel on a back-to-back bench. Ask for 20 billion, well under SolidCraft's default
    host ceiling of 100 billion, so no user has to raise a preference."""
    manifest = parts.load()
    fuel = manifest["runtime"]["limits"]["fuel"]
    assert 10_000_000_000 <= fuel <= 100_000_000_000, fuel


def test_a_torsion_box_shows_nothing_it_refuses(approval):
    """With Construction Torsion box the Worktop dialog hides what a torsion box refuses or
    ignores (a side wing, the corner joint's mitre, a solid top's thickness, worktop stock), the
    torsion box's fields hide for Solid, and Material starts at Birch plywood (#380)."""
    from build import holds
    manifest = parts.load()
    fields = next(e for e in manifest["runtime"]["entries"] if e["name"] == "worktop")["input_schema"]["properties"]
    shown = lambda key, values: holds(fields[key].get(WHEN, {"all": []}), values)
    torsion = {"construction": "torsion", "layout": "runs", "material": "Oak", "wing": "none"}
    for key in ("joint", "thickness", "stock_depth", "stock_length", "wing"):
        assert not shown(key, torsion), key
    # Side wing hidden matches nothing: its length and support hide with it
    for key in ("wing_length", "wing_support"):
        assert not shown(key, {**torsion, "wing": None}), key
    solid = {**torsion, "construction": "solid"}
    for key in ("box_height", "compartments", "compartments_y", "openings", "opening_margin"):
        assert shown(key, torsion) and not shown(key, solid), key
    rule = fields["material"]["x-solidcraft-defaults"][0]
    assert holds(rule["when"], torsion) and rule["value"] == "Birch plywood"
    assert not holds(rule["when"], solid) and fields["material"]["default"] == "Oak"


def test_an_entry_that_saves_a_file_has_no_preview(approval):
    # #438: a Preview runs without the approved folders, so with Save as filled in the app refused
    # it: "permission denied: files.write:cutlists", whatever folder was chosen.
    entries = parts.load()["runtime"]["entries"]
    saving = [e for e in entries if "file" in e["input_schema"]["properties"]]
    assert [e["name"] for e in saving] == ["cutlist"], saving
    assert all(e["input_schema"].get("x-solidcraft-preview") is False for e in saving), saving


def test_every_entry_file_is_listed_once(approval):
    # #465: manifest/entries.txt is the order of the entries; a file it misses or a name it lacks fails the build.
    listed = (ROOT / "manifest" / "entries.txt").read_text(encoding="utf-8").split()
    files = sorted(p.name for p in (ROOT / "manifest" / "entries").glob("*.json"))
    assert sorted(listed) == files, set(listed) ^ set(files)
    names = [e["name"] for e in parts.load()["runtime"]["entries"]]
    assert len(set(names)) == len(names) and [n + ".json" for n in names] == listed, names


def test_hardware_items_are_picked_in_cabinet_and_settings(approval):
    """#496: Hinge, Drawer slide, Shelf pin, Knob, Pull, Leg and Caster are hook-listed fields of
    Cabinet (beside the field they belong to, shown with it) and of their settings section (with
    Keep); the item dialog shows each measurement for its types only; Slide type is slides or a
    runner, its old kinds still taken from scripts."""
    entries = {e["name"]: e["input_schema"]["properties"] for e in parts.load()["runtime"]["entries"]}
    cabinet = entries["cabinet"]
    doors = {"field": "doors", "in": list(range(1, 12))}
    when = {
        "hinge": {"any": [doors, {"field": "corner_doors", "in": ["hinged left", "hinged right"]}]},
        "slide": {"field": "drawers", "in": list(range(1, 9))},
        "shelf_pin": {"field": "shelf_pins", "eq": True},
        "knob": {"any": [{"field": "door_handles", "eq": "knob"}, {"field": "handles", "eq": "knob"}]},
        "pull": {"any": [{"field": "door_handles", "eq": "pull"}, {"field": "handles", "eq": "pull"}]},
        "leg": {"field": "plinth_type", "eq": "legs"},
        "caster": {"field": "plinth_type", "eq": "casters"},
    }
    sections = {"hinge": "doors", "slide": "drawers", "shelf_pin": "general", "knob": "fronts", "pull": "fronts",
                "leg": "plinth", "caster": "plinth"}
    for key, condition in when.items():
        field = cabinet[key]
        assert field["x-solidcraft-choices"] == "hook" and field[WHEN] == condition, key
        setting = entries[f"settings-{sections[key]}"][key]
        assert setting["x-solidcraft-choices"] == "hook" and setting["default"] == "keep", key
    assert cabinet["shelf_pin"]["x-solidcraft-defaults"] == [
        {"when": {"field": "shelf_support", "eq": "strips"}, "value": "Shelf pilaster strip"}]
    drawers = entries["settings-drawers"]
    assert "oneOf" not in drawers["slide_type"] and drawers["slide_type"]["x-solidcraft-choices"] == "hook"
    assert drawers["slide"][WHEN] == {"field": "slide_type", "in": ["keep", "slides"]}
    item = entries["hardware-item"]
    assert list(item)[:2] == ["type", "name"]
    assert item["cup_d"][WHEN] == {"field": "type", "eq": "Hinge"}, item["cup_d"][WHEN]
    assert item["extension"][WHEN] == {"field": "type", "eq": "Drawer slide"}
    # a script still sends an old Slide type: Slides and that slide, as before
    results = cli([plugin(approval, "settings", {"slide_type": "under_full"}), plugin(approval, "cabinet", {"drawers": 2}),
                   MEASURE])
    assert "Cabinet Drawer 1 Front" in boxes(results[2]), boxes(results[2])


def test_rollouts_show_beside_drawers(approval):
    # #477: Dividers is hidden with drawers, so Rollouts must not hang on it alone there
    entry = next(e for e in parts.load()["runtime"]["entries"] if e["name"] == "cabinet")
    rule = entry["input_schema"]["properties"]["rollouts"]["x-solidcraft-visible-when"]
    either = next(c["any"] for c in rule["all"] if "any" in c and any(x["field"] == "dividers" for x in c["any"]))
    assert {x["field"] for x in either} == {"dividers", "drawers"}, either
