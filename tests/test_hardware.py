"""Hinges and drawer slides: their holes, every size from the shared HW_ parameters."""
from helpers import *


def holes(faces, radius):
    """The middles of a body's round faces of that radius, from `model.faces`: x, y, z rounded."""
    found = [f for f in faces["faces"] if abs((f.get("cylinder") or {}).get("radius", 0) - radius) < 0.01]
    return sorted([round(v, 1) for v in f["centroid"]] for f in found)


def change(name, expression):
    return {"command": "parameters.change", "params": {"name": name, "expression": expression}}


def test_hinges_cut_cups_and_plate_holes(approval):
    # Two doors on a 600 x 720 x 560 cabinet: a 35 mm cup 22.5 mm in from each door's hinge edge,
    # 13 deep from its back face (y = -282), about 100 mm from its ends, on the pins' grid (z = 98 and 610, from the bottom panel's top
    # face at 18: 18 + 16 + 32k); and a plate's
    # two 5 mm holes, 10 deep, in each side's inner face, 37 behind its front edge (the pins'
    # line), 16 above and below each cup.
    looked = [MEASURE, faces("Cabinet Door L"), faces("Cabinet Door R"), faces("Cabinet Side L"), faces("Cabinet Side R")]
    results = cli([plugin(approval, "cabinet", {"doors": 2}), *looked,
                   {"command": "document.inspect", "params": {"bodies": False, "timeline": False}},
                   change("HW_cup_d", "40 mm"), change("Cabinet_width", "800 mm"), change("Cabinet_height", "900 mm"), *looked,
                   drive("Cabinet Door L hinge", 90), faces("Cabinet Door L"), faces("Cabinet Side L"),
                   plugin(approval, "cabinet", {"name": "B", "doors": 1})],
                  "--save", str(ROOT / "dist" / "hinges.sc"))
    assert holes(results[2], 17.5) == [[-275.5, -288.5, 98], [-275.5, -288.5, 610]], holes(results[2], 17.5)
    assert holes(results[3], 17.5) == [[275.5, -288.5, 98], [275.5, -288.5, 610]], holes(results[3], 17.5)
    assert holes(results[4], 2.5) == [[-287, -243, z] for z in (82, 114, 594, 626)], holes(results[4], 2.5)
    assert holes(results[5], 2.5) == [[287, -243, z] for z in (82, 114, 594, 626)], holes(results[5], 2.5)
    # the shared sizes are parameters, made once (the second cabinet makes none)
    params = {p["name"]: p for p in results[6]["params"]}
    assert params["HW_cup_d"]["expression"] == "35 mm" and params["HW_slide_t"]["expression"] == "12.7 mm"
    # A bigger cup in Parameters cuts every door again; a resize moves the holes with the edges.
    assert holes(results[11], 20) == [[-375.5, -288.5, 98], [-375.5, -288.5, 802]], holes(results[11], 20)
    assert holes(results[12], 20) == [[375.5, -288.5, 98], [375.5, -288.5, 802]], holes(results[12], 20)
    assert holes(results[14], 2.5) == [[387, -243, z] for z in (82, 114, 786, 818)], holes(results[14], 2.5)
    # Open, the door takes its cups along; the side's holes stay.
    opened = holes(results[16], 20)
    assert len(opened) == 2 and opened != holes(results[11], 20), opened
    assert holes(results[17], 2.5) == holes(results[13], 2.5)
    assert results[18]["result"]["name"] == "B"


def test_plate_holes_go_into_the_pin_holes_or_clear_of_them(approval):
    # 800 x 900 on a 100 plinth with shelf pins: pin rows 118 + 32k (k = 2 to 21) on the line 37
    # behind the front (y = -163). The cups snap to 198 and 806, so the plates' holes are at
    # 182 and 214 (the pins of k = 2 and 3: the same holes) and 790 (k = 21) and 822, above the
    # top row. None runs half into a pin hole; nor with the doors over a drawer, from the rail.
    cabinet = {"width": 800, "height": 900, "depth": 400, "shelves": 2, "plinth": 100, "shelf_pins": True, "doors": 2}
    for drawers in ({}, {"drawers": 1, "drawers_at": "bottom", "drawer_height": 200}):
        results = cli([plugin(approval, "cabinet", cabinet | drawers), faces("Cabinet Side L")])
        round_faces = holes(results[1], 2.5)
        pins = [h[1:] for h in round_faces if h[0] == -388]  # 12 deep from the inner face at -382
        plates = [h[1:] for h in round_faces if h[0] == -387]  # 10 deep
        assert len(pins) >= 20 and len(pins) + len(plates) == len(round_faces), round_faces
        for y, z in plates:
            assert all(abs(y - py) >= 5 or abs(z - pz) >= 5 for py, pz in pins), (drawers, y, z)
        if not drawers:
            assert plates == [[-163, 822]] and [-163, 182] in pins and [-163, 790] in pins, plates
        else:
            assert len(plates) < 4, plates  # over the rail too, some of them are pin holes


def test_plate_holes_that_are_all_pin_holes_give_no_warning(approval):
    # 720 high, every plate hole of both sides is a pin hole: SolidCraft 0.65 warns in the
    # history about a cut that removes nothing, so the plates are cut before the pins. A new
    # height moves the upper plates, at 800 clear of the pins' top row, at 900 in pin holes again.
    looked = [{"command": "document.inspect", "params": {"bodies": False, "timeline": True}}, faces("Cabinet Side L")]
    results = cli([plugin(approval, "cabinet", {"doors": 2, "shelf_pins": True}), *looked,
                   change("Cabinet_height", "800 mm"), *looked, change("Cabinet_height", "900 mm"), *looked])
    for height, at, clear in ((720, 1, 0), (800, 4, 1), (900, 7, 0)):
        warned = [(f["name"], f["warning"]) for f in results[at]["timeline"] if f["warning"]]
        assert not warned, (height, warned)
        plates = [h for h in holes(results[at + 1], 2.5) if h[0] == -287]  # 10 deep, a pin hole 12
        assert len(plates) == clear, (height, plates)


def test_three_doors_and_a_right_hung_one(approval):
    # Three doors over two dividers (#157): the end doors hinge on the sides (plate holes in
    # both), so only the middle one hinges on a divider, which it covers half of: half overlay
    # hinges (the 9.5 mm cranked model, and their own line in the cut list's hardware), and
    # no plate holes in the divider. Inset, the three alternate as before (left, right, left):
    # the third hangs on a divider, so Side R gets no plate holes. A single door hinged right:
    # the plate on Side R. Inches.
    results = designed(approval, NONE, [plugin(approval, "cabinet", {"name": "T", "width": 900, "dividers": 2, "doors": 3}),
                   plugin(approval, "cabinet", {"name": "R", "width": 18 * 25.4, "height": 30 * 25.4, "depth": 12 * 25.4,
                                                "thickness": 0.75 * 25.4, "back_thickness": 0.25 * 25.4, "doors": 1, "door_hinge": "right"}),
                   plugin(approval, "cabinet", {"name": "I", "width": 900, "dividers": 2, "doors": 3, "fronts": "inset"}),
                   MEASURE, faces("R Door"), faces("R Side R"), plugin(approval, "cutlist")])
    measure = results[3]
    assert [cylinders(measure, f"T Door {n}") for n in (1, 2, 3)] == [2, 2, 2]
    assert (cylinders(measure, "T Side L"), cylinders(measure, "T Side R")) == (4, 4)
    cranked = sorted(n.split(" (")[1] for n in models(measure, "HW hinge crank 9.5 (T:1/"))
    assert len(cranked) == 2 and all(n.startswith("T:1/T Door 2:1/") for n in cranked), cranked
    hardware = {h["item"]: h["qty"] for h in results[-1]["result"]["hardware"]}
    assert (hardware["Hinge, cup"], hardware["Hinge, cup, half overlay"]) == (4 + 2 + 6, 2), hardware
    assert (cylinders(measure, "I Side L"), cylinders(measure, "I Side R")) == (4, 0)
    assert cylinders(measure, "R Side L") == 0 and len(holes(results[5], 2.5)) == 4
    # 18 in wide: the right edge at 9 in less the reveal, the cup 22.5 mm in from it
    assert [h[0] for h in holes(results[4], 17.5)] == [round(9 * 25.4 - 2 - 22.5, 1)] * 2, holes(results[4], 17.5)


def test_slides_drill_the_sides_and_the_boxes(approval):
    # Two drawers: each box 600 - 2 x 18 - 2 x 12.7 wide, its sides drilled for the slide (500 mm,
    # the longest that fits the 532 mm box; 3 mm, 8 deep from outside, 37 and 37 + 13 x 32 = 453
    # mm behind the box's front, in the middle of the box side's
    # height), and the carcass sides beside them (5 mm, as far behind their front edge). Under
    # rails the drawers are drilled as under a top. A thinner slide in Parameters makes every box wider.
    results = designed(approval, NONE, [plugin(approval, "cabinet", {"drawers": 2}), MEASURE,
                   faces("Cabinet Drawer 1 Left"), faces("Cabinet Side L"),
                   plugin(approval, "cabinet", {"name": "S", "top": "rails", "drawers": 2}), MEASURE,
                   drive("Cabinet Drawer 1 slide", 200), faces("Cabinet Drawer 1 Left"), faces("Cabinet Side L"),
                   change("HW_slide_t", "10 mm"), MEASURE,
                   plugin(approval, "cabinet", {"name": "N", "drawers": 1, "thickness": 9}), faces("N Side L")],
                  "--save", str(ROOT / "dist" / "slides.sc"))
    box = boxes(results[1])
    assert box["Cabinet Drawer 1 Left"][0] == -300 + 18 + 12.7 and box["Cabinet Drawer 1 Right"][3] == 300 - 18 - 12.7
    z = round((box["Cabinet Drawer 1 Left"][2] + box["Cabinet Drawer 1 Left"][5]) / 2, 1)
    left = holes(results[2], 1.5)
    assert left == [[round(-300 + 18 + 12.7 + 4, 1), -282 + 37 + d, z] for d in (0, 416)], (left, z)
    side = holes(results[3], 2.5)
    assert len(side) == 4 and [[-287, -243 + d, z] for d in (0, 416)] == [h for h in side if h[2] == z], side
    assert cylinders(results[5], "S Side L") == 4 and cylinders(results[5], "S Drawer 1 Right") == 2
    # drawn out, the box takes its holes along; the carcass side's stay
    assert [h[1] for h in holes(results[7], 1.5)] == [h[1] - 200 for h in left]
    assert holes(results[8], 2.5) == side
    assert boxes(results[10])["Cabinet Drawer 1 Left"][0] == -300 + 18 + 10
    # in a 9 mm side the holes stop 3 mm short of its outside: 6 deep from the inner face at -291
    assert [h[0] for h in holes(results[12], 2.5)] == [-294] * 2, holes(results[12], 2.5)


def test_the_slide_sits_at_the_bottom_the_middle_or_the_top_of_the_box_side(approval):
    # #279: the slide's place on the drawer box's side, from the Woodwork settings: the
    # middle of the side's height, its lower edge 5 mm above the box's lower edge, or its
    # upper edge 5 mm below the side's top edge. The hole in the box side, the one in the
    # carcass side beside it and the slide's model are at that height.
    for position in ("middle", "bottom", "top"):
        results = designed(approval, NONE | {"slide_position": position},
                           [plugin(approval, "cabinet", {"drawers": 2}), MEASURE,
                            faces("Cabinet Drawer 1 Left"), faces("Cabinet Side L")])
        box = boxes(results[1])["Cabinet Drawer 1 Left"]
        low, high = box[2], box[5]
        z = round({"middle": (low + high) / 2, "bottom": low + 27.5,
                   "top": high - 27.5}[position], 1)
        left = holes(results[2], 1.5)
        side = holes(results[3], 2.5)
        assert [h[2] for h in left] == [z, z], (position, left)
        assert [h[2] for h in side if h[2] == z] == [z, z], (position, side)
        # the slide's models move with them: the cabinet member, 45 mm high, about the hole
        members = [b for name, b in models(results[1]).items()
                   if name.startswith("HW slide cabinet") and " (" in name]
        heights = sorted(round((b[2] + b[5]) / 2, 1) for b in members)
        assert len(heights) == 4 and heights[:2] == [z, z], (position, heights)


def test_the_slide_at_the_bottom_clears_the_bottom_groove(approval):
    # #279: at the bottom of the box side, the slide's hole is clear of the bottom groove: the
    # groove's band in the side is from BOTTOM_UP (10 mm) above the box's lower edge to the
    # bottom's thickness above it, so the hole stands a hole's diameter above the groove's top.
    # With the thickest bottom there is (19 mm), it still is.
    for bottom in (6, 19):
        results = designed(approval, NONE | {"slide_position": "bottom"},
                           [plugin(approval, "cabinet", {"drawers": 2, "drawer_bottom": bottom}),
                            MEASURE, faces("Cabinet Drawer 1 Left")])
        box = boxes(results[1])["Cabinet Drawer 1 Left"]
        low = box[2]
        z = round(low + max(27.5, 13 + bottom), 1)
        found = holes(results[2], 1.5)
        assert [h[2] for h in found] == [z, z], (bottom, found, z)
        # the hole's lower edge above the groove's top, or it opens into the groove
        assert z - 1.5 >= low + 10 + bottom, (bottom, z)


def test_the_slide_clears_the_bottom_groove_on_a_short_side(approval):
    # #279: a side at its minimum height (50 mm) with a bottom of 12 mm is too short for the
    # slide and the groove at once: the groove's band in the side is from BOTTOM_UP (10 mm)
    # above the box's lower edge to the bottom's thickness (22 mm) above it. The hole stays
    # clear of it in every position: the top one (22.5 mm) would open into the groove, where
    # the middle one (25 mm) and the bottom one do not.
    for position in ("middle", "bottom", "top"):
        results = designed(approval, NONE | {"slide_position": position},
                           [plugin(approval, "cabinet", {"drawers": 2, "drawer_side_height": 50,
                                                         "drawer_bottom": 12}),
                            MEASURE, faces("Cabinet Drawer 1 Left")])
        box = boxes(results[1])["Cabinet Drawer 1 Left"]
        low, high = box[2], box[5]
        found = holes(results[2], 1.5)
        assert len(found) == 2, (position, found)
        z = found[0][2]
        assert found[1][2] == z, (position, found)
        # the hole's lower edge above the groove's top, or it opens into the groove
        assert z - 1.5 >= low + 10 + 12, (position, z, low)
        # and inside the side
        assert z + 1.5 <= high, (position, z, high)


def test_apply_settings_moves_the_slide_and_an_edit_keeps_it(approval):
    # #279: the slide's place on the box side is a design-wide setting: Apply settings gives it
    # to the cabinets made before, and an Edit keeps the cabinet's own (an Edit does not read
    # the settings).
    picked = {"selection": [{"type": "body", "name": "Cabinet Side L"}]}
    results = cli([setting(approval, {"slide_position": "bottom"}),
                   plugin(approval, "cabinet", {"drawers": 2}), MEASURE, faces("Cabinet Drawer 1 Left"),
                   setting(approval, {"slide_position": "top"}),
                   plugin(approval, "rebuild", picked), MEASURE, faces("Cabinet Drawer 1 Left"),
                   setting(approval, {"slide_position": "bottom"}),
                   select("Cabinet Side L"),
                   plugin(approval, "edit", {"width": 650}), MEASURE, faces("Cabinet Drawer 1 Left")])

    def slide(measure, faces):
        """The slide's hole's height in the box side, and the side's own lower and upper edges."""
        box = boxes(results[measure])["Cabinet Drawer 1 Left"]
        return [h[2] for h in holes(results[faces], 1.5)], box[2], box[5]

    bottom, low, high = slide(2, 3)
    assert bottom == [round(low + 27.5, 1)] * 2, bottom
    top, low, high = slide(6, 7)
    assert top == [round(high - 27.5, 1)] * 2, top
    assert results[5]["result"]["changed"] == {"Cabinet": ["slide_position"]}, results[5]
    kept, low, high = slide(11, 12)
    assert kept == top, (kept, top)


def test_the_cut_list_counts_hinges(approval):
    results = cli([plugin(approval, "cabinet", {"doors": 2, "drawers": 1}), plugin(approval, "cutlist")])
    hardware = {h["item"]: h["qty"] for h in results[1]["result"]["hardware"]}
    assert hardware["Hinge, cup"] == 4 and hardware["Drawer slide, full extension, 500 mm, pair"] == 1, hardware


def models(measure, model="HW "):
    """The hardware models' boxes, from a measure through the CLI (the plugin's own leave them out)."""
    return {name: box for name, box in boxes(measure, models=True).items() if name.startswith(model)}


INSPECT = {"command": "document.inspect", "params": {}}


def hidden(inspect):
    """The names of the bodies `document.inspect` says are hidden."""
    return {b["name"] for b in inspect["bodies"] if not b["visible"]}


def middle(box):
    return [round((box[i] + box[i + 3]) / 2, 1) for i in range(3)]


def test_models_show_and_move_with_the_doors_and_drawers(approval):
    # One door and one drawer: a hinge model (cup and arm) in each cup, in the door's component,
    # and its mounting plate on the side, in the cabinet's; a slide's drawer
    # member on each box side in the drawer's component, its cabinet member on each carcass side.
    # The definitions are made once, hidden, in a component at the root.
    results = cli([plugin(approval, "cabinet", {"doors": 1, "drawers": 1}), MEASURE, faces("Cabinet Door"),
                   drive("Cabinet Door hinge", 90), drive("Cabinet Drawer 1 slide", 200), MEASURE,
                   change("Cabinet_width", "700 mm"), drive("Cabinet Door hinge", 0), drive("Cabinet Drawer 1 slide", 0), MEASURE,
                   plugin(approval, "cabinet", {"name": "B", "doors": 1}),
                   {"command": "component.list", "params": {"compact": True}}, INSPECT],
                  "--save", str(ROOT / "dist" / "models.sc"))
    shut, opened, wider = models(results[1]), models(results[5]), models(results[9])
    hinges = sorted(n for n in shut if n.startswith("HW hinge (Cabinet:1/Cabinet Door:1/"))
    drawer = sorted(n for n in shut if n.startswith("HW slide drawer 500 mm (Cabinet:1/Cabinet Drawer 1:1/"))
    carcass = sorted(n for n in shut if n.startswith("HW slide cabinet 500 mm (Cabinet:1/HW"))
    plates = sorted(n for n in shut if n.startswith("HW hinge plate (Cabinet:1/HW"))
    assert (len(hinges), len(plates), len(drawer), len(carcass)) == (2, 2, 2, 2), sorted(shut)
    # the slides as long as the 500 mm slide that fits the box; the plates on Side L's inner
    # face (x = -282), 8.5 thick and 40 deep, centred on the plate holes 37 behind its front edge
    assert all(abs(shut[n][4] - shut[n][1] - 500) < 0.01 for n in drawer + carcass)
    assert all(shut[n][0] == -282 and shut[n][3] == -273.5 and shut[n][4] - shut[n][1] == 40
               and middle(shut[n])[1] == -243 for n in plates), [shut[n] for n in plates]
    # a hinge is its cup with a 40 mm rim on the door, a boss and an arm; the plate a cross (#140)
    assert all(round(shut[n][5] - shut[n][2], 2) == 40 for n in hinges), [shut[n] for n in hinges]
    assert all(round(shut[n][5] - shut[n][2], 2) == 48 for n in plates), [shut[n] for n in plates]
    # a cross, not a full block: the 40 x 8.5 x 16 middle and the 12 x 3 x 48 wings (40 * 8.5 * 48 = 16320 as a block)
    assert all(volume(results[1], n) == 40 * 8.5 * 16 + 12 * 3 * (48 - 16) for n in plates), [volume(results[1], n) for n in plates]
    # each hinge's cup is in a cup hole: its middle on the hole's axis, half the depth in
    cups = holes(results[2], 17.5)
    for name, cup in zip(hinges, sorted(cups, key=lambda c: c[2])):
        x, _, z = middle(shut[name])
        assert abs(x - cup[0]) < 0.2 and abs(z - cup[2]) < 0.2, (name, shut[name], cup)
    for name in [*hinges, *plates, *carcass, *drawer]:  # the copies stand on the floor
        assert shut[name][2] > 0, (name, shut[name])
    definitions = {"HW hinge", "HW hinge plate", "HW slide cabinet 500 mm", "HW slide middle 500 mm",
                   "HW slide drawer 500 mm"}
    assert {n for n in shut if "(" not in n} == definitions
    assert hidden(results[-1]) == definitions  # and only they are hidden
    # open: the hinges swing with the door, the drawer members slide 200 out, the cabinet members stay
    assert all(opened[n] != shut[n] for n in hinges)
    # (the middle members, on a full extension slide, on their own slider, half as far: #498)
    middles = sorted(n for n in shut if n.startswith("HW slide middle 500 mm (Cabinet:1/Cabinet Drawer 1 Slide:1/"))
    assert len(middles) == 2, sorted(shut)
    assert all(abs(opened[n][1] - (shut[n][1] - 200)) < 0.01 for n in drawer)
    assert all(abs(opened[n][1] - (shut[n][1] - 100)) < 0.01 for n in middles)
    assert all(opened[n] == shut[n] for n in carcass + plates)
    # wider in Parameters: the models follow, as the holes do
    assert abs(abs(middle(wider[carcass[-1]])[0] - middle(shut[carcass[-1]])[0]) - 50) < 0.2
    # a second cabinet copies the same definitions
    tree = {c["name"]: c for c in results[11]["components"]}
    assert [c for c in tree if c.startswith("Woodwork hardware")] == ["Woodwork hardware"]
    assert len(tree["HW hinge"]["occurrences"]) == 1 + 2 + 2


def test_models_off_is_the_same_cabinet_without_them(approval):
    # The boards, their holes and the cut list are the same with the models as without; the
    # cut list counts no model, and its hardware is counted once.
    cabinet = {"doors": 2, "drawers": 1, "handles": "pull"}
    def made(mode):
        results = designed(approval, {"hardware_models": mode}, [plugin(approval, "cabinet", cabinet), MEASURE, plugin(approval, "cutlist")])
        measure = {b["name"]: (b["bbox"], round(b["volume_mm3"]), b["face_types"]) for b in results[1]["bodies"]}
        return measure, results[2]["result"]
    (on, on_list), (off, off_list) = made("on"), made("off")
    assert {n: v for n, v in on.items() if not model(n)} == off, set(on) ^ set(off)
    assert any(n.startswith("HW hinge (") for n in on) and not any(n.startswith("HW") for n in off)
    assert on_list["csv"] == off_list["csv"] and on_list["hardware"] == off_list["hardware"]
    assert {h["item"]: h["qty"] for h in on_list["hardware"]}["Hinge, cup"] == 4


def test_models_can_cut_the_cups(approval):
    # `cut` (for SolidCraft 0.47): the hinge models cut the cups instead of cylinders. The
    # doors come out the same, the cut list counts the cups.
    def door(mode):
        results = designed(approval, {"hardware_models": mode}, [plugin(approval, "cabinet", {"doors": 1}), MEASURE,
                       faces("Cabinet Door"), plugin(approval, "cutlist"),
                       {"command": "document.inspect", "params": {"bodies": False, "timeline": "summary"}}])
        features = [f["name"] for f in results[4]["timeline"]]
        hardware = {h["item"]: h["qty"] for h in results[3]["result"]["hardware"]}
        return volume(results[1], "Cabinet Door"), holes(results[2], 17.5), hardware, features
    on, cut = door("on"), door("cut")
    assert abs(on[0] - cut[0]) <= 1 and on[1] == cut[1] and on[2] == cut[2], (on[:3], cut[:3])
    assert "Cabinet Door hinge cup 1" in cut[3]


def test_edit_makes_the_models_again_and_keeps_the_definitions(approval):
    results = cli([plugin(approval, "cabinet", {"doors": 1}), select("Cabinet Side L"),
                   plugin(approval, "edit", {"doors": 2}), MEASURE,
                   select("Cabinet Side L"), plugin(approval, "edit", {"hardware_models": "off"}), MEASURE,
                   {"command": "component.list", "params": {"compact": True}}])
    assert len([n for n in models(results[3], "HW hinge (") if "Cabinet Door" in n]) == 4, sorted(models(results[3]))
    assert not models(results[6], "HW hinge (")
    tree = {c["name"]: c for c in results[7]["components"]}
    assert len(tree["HW hinge"]["occurrences"]) == 1 and "Woodwork hardware" in tree


def test_slide_type_and_hinge_angle_set_the_joints_limits(approval):
    # A 165 degree hinge opens the door that far; a partial extension 500 mm slide pulls the
    # drawer out 375 mm and stops there, with no middle member; the cut list names the slide.
    results = designed(approval, {"hinge_angle": "165", "slide_type": "partial"}, [plugin(approval, "cabinet", {"doors": 1, "drawers": 1}),
                   {"command": "joint.list", "params": {}}, MEASURE,
                   drive("Cabinet Drawer 1 slide", 600), drive("Cabinet Door hinge", 200), MEASURE,
                   plugin(approval, "cutlist")])
    limits = {j["name"]: j["values"][0]["limits"] for j in results[1]["joints"]}
    assert limits == {"Cabinet Door hinge": [0, 165], "Cabinet Drawer 1 slide": [0, 375]}, limits
    assert results[3]["values"][0]["value"] == 375 and results[4]["values"][0]["value"] == 165
    shut, out = boxes(results[2]), boxes(results[5])
    assert abs(out["Cabinet Drawer 1 Front"][1] - (shut["Cabinet Drawer 1 Front"][1] - 375)) < 0.01
    assert not models(results[2], "HW slide middle")
    hardware = {h["item"]: h["qty"] for h in results[6]["result"]["hardware"]}
    assert hardware["Drawer slide, partial extension, 500 mm, pair"] == 1, hardware


def test_definitions_made_later_stay_hidden(approval):
    # The first cabinet makes Woodwork hardware and hides it; a later one adds definitions to it
    # (a cranked hinge for an inset door, another slide length): hidden too, after saving, and
    # their copies in their cups.
    results = cli([plugin(approval, "cabinet", {"doors": 1, "drawers": 1}),
                   plugin(approval, "cabinet", {"name": "B", "doors": 1, "fronts": "inset", "drawers": 1,
                                                "depth": 450, "place": "origin"}),  # 400 mm slides
                   MEASURE, faces("B Door")], "--save", str(ROOT / "dist" / "later.sc"))
    shut = models(results[2])
    definitions = {n: b for n, b in shut.items() if "(" not in n}
    assert {"HW hinge crank 18", "HW slide drawer 400 mm", "HW hinge"} <= set(definitions), sorted(definitions)
    assert hidden(cli([INSPECT], "--in", str(ROOT / "dist" / "later.sc"))[0]) == set(definitions)
    cups = holes(results[3], 17.5)
    hinges = sorted(n for n in shut if n.startswith("HW hinge crank 18 (B:1/B Door:1/"))
    assert len(hinges) == 2 and all(abs(middle(shut[n])[2] - z) < 0.2 for n, (_, _, z) in zip(hinges, sorted(cups, key=lambda c: c[2]))), (hinges, cups)


def flat(steps):
    out = []
    for step in steps:
        out += step if isinstance(step, list) else [step]
    return out


def misplaced(steps):
    """The hinge copies that are not in a cup hole and the plates more than 12 mm from a plate
    hole, after `steps`; and the counts of hinge copies and of cups that should have one (all
    but a corner's fold door's, which has cups and no model)."""
    results = cli(flat(steps) + [MEASURE, {"command": "joint.list", "params": {}}])
    measure, joints = results[-2], results[-1]
    folds = [j["name"][:-len(" fold")] for j in joints["joints"] if j["name"].endswith(" fold")]
    names = [b["name"] for b in measure["bodies"]]
    boards = [n for n in names if not n.startswith("HW ") and (" Door" in n or " Side " in n or " Divider " in n)]
    found = cli(flat(steps) + [faces(n) for n in boards])[-len(boards):]
    round_faces = [(f["cylinder"]["radius"], f["centroid"], n) for n, each in zip(boards, found)
                   for f in each["faces"] if f.get("cylinder")]
    cups = [c for r, c, n in round_faces if abs(r - 17.5) < 0.01 and n not in folds]
    fold_cups = [c for r, c, n in round_faces if abs(r - 17.5) < 0.01 and n in folds]
    screws = [c for r, c, _ in round_faces if abs(r - 2.5) < 0.01]
    box = {b["name"]: b["bbox"] for b in measure["bodies"]}
    far = lambda b, p: sum(max(b["min"][i] - p[i], 0, p[i] - b["max"][i]) ** 2 for i in range(3)) ** 0.5
    hinges = [n for n in names if n.startswith("HW hinge") and "(" in n and not n.startswith("HW hinge plate")]
    plates = [n for n in names if n.startswith("HW hinge plate (")]
    off = [h for h in hinges if min((far(box[h], c) for c in cups), default=99) > 0.5]
    # no model in a fold door's cups
    off += [h for h in hinges if min((far(box[h], c) for c in fold_cups), default=99) <= 0.5]
    off += [p for p in plates if min((far(box[p], c) for c in screws), default=99) > 12]
    return off, len(hinges), len(cups)


def test_double_dividers(approval):
    # Woodwork settings' Double dividers (#176): three overlay doors on two dividers of two
    # boards each, 18 mm, so each compartment is (900 - 6 * 18) / 3 = 264 wide. The middle door
    # (hinged left) hangs on divider 1's right board: plain hinges, plates in that board, and no
    # half overlay line in the hardware list. Two doors on two dividers keep single ones.
    results = designed(approval, {**NONE, "double_dividers": "yes"}, [
        plugin(approval, "cabinet", {"name": "W", "width": 900, "dividers": 2, "doors": 3}),
        plugin(approval, "cabinet", {"name": "S", "width": 900, "dividers": 2, "doors": 2, "place": "origin"}),
        MEASURE, plugin(approval, "cutlist")])
    measure = results[2]
    box = boxes(measure)
    left, right = box["W Divider 1 L"], box["W Divider 1 R"]
    assert (round(left[3] - left[0], 3), round(right[0] - left[3], 3)) == (18, 0), (left, right)
    assert round(left[0] - box["W Side L"][3], 3) == 264, (left, box["W Side L"])
    assert [cylinders(measure, f"W {b}") for b in ("Side L", "Divider 1 L", "Divider 1 R", "Divider 2 L", "Divider 2 R", "Side R")]         == [4, 0, 4, 0, 0, 4]
    assert not models(measure, "HW hinge crank 9.5 (W:1/")
    assert "S Divider 1" in box and "S Divider 1 L" not in box
    hardware = {h["item"]: h["qty"] for h in results[-1]["result"]["hardware"]}
    assert "Hinge, cup, half overlay" not in hardware and hardware["Hinge, cup"] == 6 + 4, hardware


def test_every_hinge_sits_in_its_cup_and_every_plate_on_its_holes(approval):
    # Box cabinets (doors made after a drawers-only cabinet made the hardware component, inset,
    # a door on a divider, and on a double divider's board), L-shaped corners left and right hung on either end, inset, and the
    # diagonal door; and after Edit of a box and a corner cabinet that stand off the origin
    # (no copies left behind: as many hinges as cups). A corner's fold door has cups but no
    # hinge models.
    cab = lambda p: plugin(approval, "cabinet", p)
    away = lambda name: [{"command": "occurrence.ground", "params": {"occurrence": f"{name}:1", "grounded": False}},
                         {"command": "occurrence.move", "params": {"occurrence": f"{name}:1", "translate": [1500, 700, 0], "axis": [0, 0, 1], "angle": "90 deg"}},
                         {"command": "occurrence.ground", "params": {"occurrence": f"{name}:1", "grounded": True}}]
    cases = {
        "box": [cab({"drawers": 2}), cab({"name": "B", "doors": 2, "place": "origin"}),
                cab({"name": "I", "doors": 1, "fronts": "inset", "place": "origin"}),
                cab({"name": "T", "width": 900, "dividers": 2, "doors": 3, "place": "origin"})],
        "double": [setting(approval, {"double_dividers": "yes"}),
                   cab({"name": "W", "width": 900, "dividers": 2, "doors": 3, "door_hinge": "right"})],
        "L": [cab({"name": f"L{i}", "shape": "L-shaped", "corner": corner, "corner_doors": doors, "fronts": fronts, "place": "origin"})
              for i, (corner, doors, fronts) in enumerate([("left", "hinged left", "overlay"), ("left", "hinged right", "overlay"),
                                                           ("right", "hinged left", "overlay"), ("right", "hinged right", "inset")])],
        "diagonal": [cab({"name": f"D{i}", "shape": "diagonal", "corner": corner, "corner_doors": doors, "place": "origin"})
                     for i, (corner, doors) in enumerate([("left", "hinged left"), ("right", "hinged right")])],
        "edit": [cab({"name": "E", "doors": 2, "fronts": "inset"}), *away("E"), select("E Side L"), plugin(approval, "edit", {"shelves": 2}),
                 cab({"name": "C", "shape": "L-shaped", "corner_doors": "hinged left", "place": "origin"}), *away("C"),
                 select("C Side L"), plugin(approval, "edit", {"shelves": 2})],
    }
    for label, steps in cases.items():
        off, hinges, cups = misplaced(steps)
        assert not off and hinges == cups, (label, off, hinges, cups)


def test_undermount_slides(approval):
    # Slide type Undermount full: the box 42 mm narrower inside than the opening (564 - 42),
    # as long as the slide (500 mm in 542 inside), its bottom 13 mm up, the back notched and
    # drilled for the runners' hooks, a runner model under each side; full travel; the cut list
    # names the slides.
    results = designed(approval, {"slide_type": "under_full"}, [
        plugin(approval, "cabinet", {"drawers": 2}), {"command": "joint.list", "params": {}}, MEASURE,
        drive("Cabinet Drawer 1 slide", 600), MEASURE, plugin(approval, "cutlist")])
    limits = {j["name"]: j["values"][0]["limits"] for j in results[1]["joints"]}
    assert limits["Cabinet Drawer 1 slide"] == [0, 500], limits
    box = boxes(results[2])
    inside = box["Cabinet Drawer 1 Box front"]
    assert round(inside[3] - inside[0], 3) == 564 - 42, inside
    left = box["Cabinet Drawer 1 Left"]
    assert round(left[4] - left[1], 3) == 500, left
    assert round(box["Cabinet Drawer 1 Bottom"][2] - left[2], 3) == 13, box["Cabinet Drawer 1 Bottom"]
    back = next(b for b in results[2]["bodies"] if b["name"] == "Cabinet Drawer 1 Box back")
    assert back["face_types"]["cylinder"] == 2, back
    runners = [n for n in models(results[2], "HW slide under 500") if "(Cabinet:" in n]
    assert len(runners) == 4 and not models(results[2], "HW slide drawer"), runners
    out = boxes(results[4])
    assert abs(out["Cabinet Drawer 1 Front"][1] - (box["Cabinet Drawer 1 Front"][1] - 500)) < 0.01
    hardware = {h["item"]: h["qty"] for h in results[5]["result"]["hardware"]}
    assert hardware.get("Drawer slide, undermount full extension, 500 mm, pair") == 2, hardware


def test_undermount_slides_screw_a_profile_to_the_carcass_sides(approval):
    # #400: 3 drawers. Each carcass side has a slide's two 5 mm screw holes per drawer where a
    # side-mount slide's are (37 and 453 mm behind the front), a profile on its inner face as
    # long as the slide, the holes level with the flange's middle; the box sides have none.
    # Hardware models off: the same holes, no models.
    script = [plugin(approval, "cabinet", {"drawers": 3}), MEASURE,
              faces("Cabinet Side L"), faces("Cabinet Side R")]
    results = designed(approval, {"slide_type": "under_full"}, script)
    measure, left, right = results[1], holes(results[2], 2.5), holes(results[3], 2.5)
    assert len(left) == 6 and len(right) == 6, (left, right)
    assert {h[1] for h in left} == {-243, 173} == {h[1] for h in right}, (left, right)
    assert [cylinders(measure, f"Cabinet Drawer {n} {side}") for n in (1, 2, 3) for side in ("Left", "Right")] == [0] * 6
    profiles = [box for name, box in models(measure, "HW slide under profile 500").items() if "(Cabinet:" in name]
    assert len(profiles) == 6, profiles
    # on the inner faces at -282 and 282, reaching 40 mm in, 500 mm from the box
    assert sorted({(b[0], b[3]) for b in profiles}) == [(-282, -242), (242, 282)], profiles
    assert {(b[1], b[4]) for b in profiles} == {(-282, 218)}, profiles
    assert {round(b[5] - b[2], 1) for b in profiles} == {45}, profiles
    # flange 3 x 45, floor 40 x 2 (3 x 2 of it in the flange) and web 2 x 5, all 500 long
    bodies = [b for b in measure["bodies"] if b["name"].startswith("HW slide under profile 500")]
    assert {round(b["volume_mm3"]) for b in bodies} == {219 * 500}, bodies
    middles = {(b[2] + b[5]) / 2 for b in profiles}
    assert len(middles) == 3
    for hole in left + right:
        assert min(abs(hole[2] - m) for m in middles) < 0.11, (middles, hole)
    off = designed(approval, {"slide_type": "under_full", "hardware_models": "off"}, script)
    assert (holes(off[2], 2.5), holes(off[3], 2.5)) == (left, right)
    assert not models(off[1], "HW slide")


def apart(a, b):
    """Whether two bounding boxes share no room."""
    return any(a[i + 3] <= b[i] + 0.01 or b[i + 3] <= a[i] + 0.01 for i in range(3))


def test_rollouts_behind_a_door(approval):
    # #477's cabinet: 500 wide, 695 deep, 19 mm panels, four trays behind one door on 21 in
    # (533.4 mm) undermount slides, a 19 mm spacer on the hinge side. Each tray 42 mm narrower
    # inside than what the spacer leaves of the opening (500 - 2*19 - 19), clear of the door,
    # its hinges and every other board, shut and pulled out; the slides' screw holes in both
    # sides and through the spacers; the cut list has the boxes, the spacers and the slides.
    tall = {"width": 500, "depth": 695, "height": 900, "thickness": 19, "doors": 1, "shelves": 0}
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {**tall, "rollouts": 4, "rollout_spacer": 19, "slide_length": "21 in",
                                     "rollout_positions": "8, 200, 400, 560"}),
        MEASURE, faces("Cabinet Side L"), faces("Cabinet Side R"), faces("Cabinet Rollout 2 Spacer L"),
        plugin(approval, "cutlist"), drive("Cabinet Rollout 2 slide", 533), MEASURE])
    box = boxes(results[1])
    front, left = box["Cabinet Rollout 1 Box front"], box["Cabinet Rollout 1 Left"]
    assert round(front[3] - front[0], 3) == 500 - 3 * 19 - 42, front
    assert round(left[4] - left[1], 1) == 533.4 and round(left[5] - left[2], 3) == 100, left
    assert [round(box[f"Cabinet Rollout {n} Left"][2] - box["Cabinet Bottom"][5], 3) for n in (1, 2, 3, 4)] == [8, 200, 400, 560]
    spacer = box["Cabinet Rollout 1 Spacer L"]
    assert round(spacer[3] - spacer[0], 3) == 19 and "Cabinet Rollout 1 Spacer R" not in box, sorted(box)
    every = boxes(results[1], models=True)
    trays = {n: b for n, b in every.items() if "Rollout" in n and "HW " not in n and "Spacer" not in n}
    rest = {n: b for n, b in every.items() if n.startswith("HW hinge") and "(Cabinet:" in n or n.startswith("Cabinet ") and n not in trays}
    rest = {n: b for n, b in rest.items() if n != "Cabinet Back"}
    clash = [(a, b) for a in trays for b in rest if not apart(trays[a], rest[b])]
    assert trays and not clash, clash
    # 37 mm and 14 whole pitches further behind the tray's front, 10 mm in the opening
    along = {-347.5 + 10 + 37, -347.5 + 10 + 37 + 32 * 14}
    for side in (2, 3):
        drilled = {round(y, 1) for x, y, z in holes(results[side], 2.5) if z < 890}
        assert along <= drilled, (along, drilled)
    assert len({(y, z) for x, y, z in holes(results[4], 2.5)}) == 2, results[4]
    listed = results[5]["result"]
    names = " ".join(n for part in listed["parts"] for n in part["parts"])
    assert "Rollout 1 Left" in names and "Rollout 2 Spacer L" in names, names
    hardware = {h["item"]: h["qty"] for h in listed["hardware"]}
    assert hardware.get("Drawer slide, undermount full extension, 21 in, pair") == 4, hardware
    out = boxes(results[7])
    assert abs(out["Cabinet Rollout 2 Left"][1] - (box["Cabinet Rollout 2 Left"][1] - 533)) < 0.01


def test_rollouts_through_edit_and_parameters(approval):
    # Evenly spaced under a shelf; Edit gives the cabinet one tray more and keeps the height set
    # in Parameters; without them the shelf is back in the middle.
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"doors": 2, "rollouts": 1, "shelves": 1}), MEASURE,
        change("Cabinet_rollout_height", "150 mm"), select("Cabinet Top"),
        plugin(approval, "edit", {"rollouts": 2}), MEASURE,
        select("Cabinet Top"), plugin(approval, "edit", {"rollouts": 0}), MEASURE])
    one, two, none = (boxes(results[i]) for i in (1, 5, 8))
    assert one["Cabinet Shelf 1"][2] > one["Cabinet Rollout 1 Left"][5] and "Cabinet Rollout 2 Left" not in one
    trays = [two[f"Cabinet Rollout {n} Left"] for n in (1, 2)]
    assert [round(b[5] - b[2], 3) for b in trays] == [150, 150], trays
    # the same gap over each tray (to the next one's foot, 8 mm under it) and over the shelf
    shelf, top = two["Cabinet Shelf 1"], two["Cabinet Top"]
    gaps = [trays[1][2] - 8 - trays[0][5], shelf[2] - trays[1][5], top[2] - shelf[5]]
    assert max(gaps) - min(gaps) < 0.01, gaps
    assert not [n for n in none if "Rollout" in n], sorted(none)
    middle = none["Cabinet Shelf 1"]
    assert abs((middle[2] - none["Cabinet Bottom"][5]) - (none["Cabinet Top"][2] - middle[5])) < 0.01, middle


def test_your_own_undermount_slide(approval):
    # #477: an undermount Drawer slide item with the numbers from its maker's sheet sizes the box
    # and drills the cabinet's sides.
    item = {"type": "Drawer slide", "name": "My undermount", "fitting": "under", "extension": "full",
            "lengths": "533", "recess": 15, "narrower": 49, "shorter": 10, "hole_height": 20,
            "holes": "37, 69, 261"}
    with own_settings():
        results = designed(approval, NONE, [
            plugin(approval, "hardware-item", item),
            plugin(approval, "cabinet", {"drawers": 2, "depth": 695, "slide": "My undermount"}),
            MEASURE, faces("Cabinet Side L"), plugin(approval, "cutlist")])
    box = boxes(results[2])
    front, left = box["Cabinet Drawer 1 Box front"], box["Cabinet Drawer 1 Left"]
    assert round(front[3] - front[0], 3) == 564 - 49 and round(left[4] - left[1], 3) == 523, (front, left)
    assert round(box["Cabinet Drawer 1 Bottom"][2] - left[2], 3) == 15, box["Cabinet Drawer 1 Bottom"]
    drilled = {(round(y + 347.5, 1), round(z - left[2], 1)) for x, y, z in holes(results[3], 2.5) if z < left[5]}
    assert drilled == {(37, 20), (69, 20), (261, 20)}, drilled
    hardware = {h["item"]: h["qty"] for h in results[4]["result"]["hardware"]}
    assert hardware.get("My undermount, 533 mm, pair") == 2, hardware


def test_pilaster_strips_clear_the_hinge_plates(approval):
    # Pilaster strips with doors: the front strip stands 68 mm behind the opening's front, so
    # its strip (and dado) is clear of each hinge plate (37 +- 20 mm) on every board a door
    # hangs on: sides, a double divider's boards, inset, both ends of a corner, inset there.
    # (A diagonal door's hinges have no plate models.)
    strips = {"shelves": 2, "shelf_pins": True, "shelf_support": "strips", "place": "origin"}
    cabinets = {"B": {"doors": 2}, "I": {"doors": 1, "fronts": "inset"},
                "W": {"width": 900, "dividers": 2, "doors": 3},
                "WI": {"width": 900, "dividers": 2, "doors": 3, "fronts": "inset"},
                "L": {"shape": "L-shaped", "corner_doors": "hinged left"},
                "R": {"shape": "L-shaped", "corner_doors": "hinged right", "fronts": "inset"}}
    script = [plugin(approval, "cabinet", {"name": n, **p, **strips}) for n, p in cabinets.items()]
    measure = designed(approval, {**NONE, "double_dividers": "yes"}, [*script, MEASURE])[-1]
    every = boxes(measure, models=True)
    apart = lambda a, b: any(a[i + 3] <= b[i] + 0.01 or b[i + 3] <= a[i] + 0.01 for i in range(3))
    for name in cabinets:
        plates = [b for n, b in every.items() if n.startswith(f"HW hinge plate ({name}:1/")]
        posts = [b for n, b in every.items() if n.startswith(f"{name} ") and " pilaster " in n]
        assert plates and len(posts) >= 4, (name, sorted(every))
        clash = [(p, s) for p in plates for s in posts if not apart(p, s)]
        assert not clash, (name, clash)


def test_hw_cup_from_end_moves_the_cups(approval):
    # 100 mm from the door's ends by default; 3 in (76.2 mm) moves each cup toward its end, still on the 32 mm grid
    looked = [faces("Cabinet Door L")]
    results = cli([plugin(approval, "cabinet", {"doors": 2}), *looked,
                   change("HW_cup_from_end", "76.2 mm"), *looked])
    before, after = (sorted(z for _, _, z in holes(r, 17.5)) for r in (results[1], results[3]))
    assert before == [98, 610] and after == [66, 642], (before, after)
    assert all((z - 18 - 16) % 32 == 0 for z in after), after


def test_a_hinge_item_sizes_the_cups_and_its_model(approval):
    # #497: a 26 mm cup 11 deep, 4 mm in from the door's edge: centred 17 mm in from the hinge
    # edge (x = -298 + 17); its model is named and sized by the item, its cup, arm and rim
    narrow = {"type": "Hinge", "name": "Narrow", "cup_d": 26, "cup_depth": 11, "boring": 4,
              "plate_t": 6, "plate_d": 40, "plate_h": 44, "arm_l": 48}
    with own_settings():
        results = designed(approval, NONE, [plugin(approval, "hardware-item", narrow),
                                            plugin(approval, "cabinet", {"doors": 1, "hinge": "Narrow"}),
                                            faces("Cabinet Door"), MEASURE])
    cups = holes(results[2], 13)
    assert len(cups) == 2 and all(c[0] == -281 for c in cups), cups
    assert not holes(results[2], 17.5)
    model = boxes(results[3], models=True)["HW hinge 26x11 p6x40x44 a48"]
    # the 31 mm rim across and up, the 11 deep cup to the 48 mm arm's end
    size = [round(model[i + 3] - model[i], 2) for i in range(3)]
    assert size == [31, 59, 31], (model, size)
    assert "HW hinge plate 6x40x44" in boxes(results[3], models=True)


def door_at(approval, motion, degrees):
    """Door L's and Door R's centres of mass on a two-door cabinet at each of `degrees`, with
    Hinge motion `motion`, and the reply of a sweep of Door L from 1 to 110 against the cabinet."""
    where = [{"command": "occurrence.properties", "params": {"occurrence": f"Cabinet {d}:1"}} for d in ("Door L", "Door R")]
    steps = [plugin(approval, "cabinet", {"doors": 2})]
    for deg in degrees:
        steps += [drive("Cabinet Door L hinge", deg), drive("Cabinet Door R hinge", deg), *where]
    steps += [drive("Cabinet Door L hinge", 1), {"command": "joint.sweep", "params": {
        "joint": "Cabinet Door L hinge", "from": 1, "to": 110, "occurrences": ["Cabinet Door L:1"],
        "against": ["Cabinet:1"]}}]
    results = designed(approval, {**NONE, "hardware_models": "off", "hinge_motion": motion}, steps)
    centres = [r["total"]["center_of_mass"] for r in results if isinstance(r, dict) and "total" in r]
    return [centres[i:i + 2] for i in range(0, len(centres), 2)], results[-1]


def test_real_hinge_moves_the_door_out_and_round(approval):
    # #497: with Real hinge the door turns as with Simple, and its hinge line moves as the
    # linkage of Woodwork's hinge moves it (its worked example, 18 mm doors, 2 mm reveal):
    # across the door and to the front at 45 degrees, into the cabinet at 110. The right door
    # mirrors the left.
    simple, _ = door_at(approval, "simple", [45, 110])
    real, sweep = door_at(approval, "real", [45, 110])
    for (s, r), (dx, dy) in zip(zip(simple, real), [(5.984, -2.723), (14.306, 17.098)]):
        for door, sign in ((0, 1), (1, -1)):
            moved = [r[door][0] - s[door][0], r[door][1] - s[door][1]]
            assert abs(moved[0] - sign * dx) < 0.1 and abs(moved[1] - dy) < 0.1, (moved, dx, dy)
    # it opens all the way without running into the cabinet
    assert sweep["stopped_at"] is None, sweep


def test_an_edited_real_hinge_cabinet_makes_its_cams_again(approval):
    # #497: Edit builds the cabinet again: its carriers, sliders and cams once, the door driven
    joints = {"command": "joint.list", "params": {}}
    results = designed(approval, {**NONE, "hardware_models": "off", "hinge_motion": "real"}, [
        plugin(approval, "cabinet", {"doors": 2}), select("Cabinet Top"),
        plugin(approval, "edit", {"width": 800}), drive("Cabinet Door L hinge", 60), joints])
    listed = results[-1]
    names = sorted(j["name"] for j in listed["joints"])
    assert names.count("Cabinet Door L hinge X") == 1 and names.count("Cabinet Door R hinge Y") == 1, names
    assert len(listed["links"]) == 4 and not listed["conflicts"], (listed["links"], listed["conflicts"])
    assert results[-2]["moved"], results[-2]


def test_a_cabinet_made_before_keeps_its_fixed_axis_until_built_again(approval):
    # #497: Hinge motion set to Real hinge later changes nothing until Apply settings builds the
    # cabinet again; then its doors get the carriers under the same joint names
    saved = ROOT / "dist" / "simple-doors.sc"
    joints = {"command": "joint.list", "params": {}}
    designed(approval, {**NONE, "hardware_models": "off"}, [plugin(approval, "cabinet", {"doors": 2})],
             "--save", str(saved))
    results = cli([entry_step(approval, "settings-doors", {"hinge_motion": "real"}), joints,
                   plugin(approval, "rebuild", {}), joints], "--in", str(saved))
    names = [sorted(j["name"] for j in r["joints"]) for r in (results[1], results[3])]
    assert names[0] == ["Cabinet Door L hinge", "Cabinet Door R hinge"], names[0]
    assert results[2]["result"]["applied"] == ["Cabinet"], results[2]
    assert {"Cabinet Door L hinge", "Cabinet Door L hinge X", "Cabinet Door R hinge Y"} <= set(names[1]), names[1]


def test_shelf_pin_strip_and_clip_items_size_the_holes_strips_and_clips(approval):
    # #499: a 1/4 in pin drills 6.35 mm holes; a 12 x 4 strip with your 8 x 5 clip gives strips
    # 4 thick off the face and 12 wide, and clips 8 out, 12 wide, 5 high
    items = [{"type": "Shelf pin", "name": "Quarter pin", "pin_d": 6.35},
             {"type": "Shelf pilaster strip", "name": "Thin", "strip_w": 12, "strip_t": 4},
             {"type": "Shelf clip", "name": "Small clip", "clip_out": 8, "clip_h": 5}]
    shelves = {"shelves": 1, "shelf_pins": True, "place": "origin"}
    with own_settings():
        results = designed(approval, NONE, [
            *[plugin(approval, "hardware-item", i) for i in items],
            plugin(approval, "cabinet", {"name": "P", **shelves, "shelf_pin": "Quarter pin"}),
            plugin(approval, "cabinet", {"name": "S", **shelves, "shelf_support": "strips", "shelf_pin": "Thin"}),
            faces("P Side L"), MEASURE])
    assert holes(results[5], 6.35 / 2) and not holes(results[5], 2.5), "no 6.35 mm pin holes"
    box = boxes(results[6])
    size = lambda b: [round(b[i + 3] - b[i], 2) for i in range(3)]  # noqa: E731
    strip = next(b for n, b in box.items() if n.startswith("S Side L pilaster front ("))
    assert size(strip)[:2] == [4, 12], size(strip)
    clip = box["S Shelf 1 clip"]
    assert size(clip) == [8, 12, 5], size(clip)


def test_a_pull_item_spaces_its_holes(approval):
    # #500: a 160 mm pull on a 600 wide drawer front: its two holes 160 apart about the middle
    # (220 and 380 from the front's left edge), and the cut list buys the 160 mm pull
    pull = {"type": "Pull", "name": "Pull, 128 mm", "spacing": 160}
    with own_settings():
        results = designed(approval, NONE, [
            plugin(approval, "hardware-item", pull),
            plugin(approval, "cabinet", {"drawers": 1, "width": 600, "handles": "pull", "place": "origin"}),
            faces("Cabinet Drawer 1 Front"), select("Cabinet Side L"), plugin(approval, "cutlist")])
    xs = sorted(x for x, _, _ in holes(results[2], 2.5))
    assert xs == [-80, 80], xs
    pulls = [h for h in results[4]["result"]["hardware"] if h["item"].startswith("Pull")]
    assert [h["item"] for h in pulls] == ["Pull, 160 mm"], results[4]["result"]["hardware"]


def test_leg_and_caster_items_size_the_feet(approval):
    # #501: 30 mm legs 60 in from the carcass's edges; a `Caster, 50 mm` under a 100 mm plinth
    # is one body 60 x 60 (its plate) by 100 high
    leg = {"type": "Adjustable leg", "name": "Slim leg", "leg_d": 30, "leg_inset": 60}
    caster = {"type": "Caster", "name": "Caster, 50 mm", "plate": 60, "plate_screws": 44,
              "wheel_d": 50, "least_plinth": 65}
    with own_settings():
        results = designed(approval, NONE, [
            plugin(approval, "hardware-item", leg),
            plugin(approval, "hardware-item", caster),
            # the plinth type is Woodwork settings', so the item fields it shows are set there too
            plugin(approval, "settings", {"plinth_type": "legs", "leg": "Slim leg"}),
            plugin(approval, "cabinet", {"name": "A", "plinth": 100, "place": "origin"}),
            plugin(approval, "settings", {"plinth_type": "casters", "caster": "Caster, 50 mm"}),
            select("A Side L"),
            plugin(approval, "cabinet", {"name": "B", "plinth": 100, "place": "right"}),
            MEASURE, faces("A Leg 1")])
    box = boxes(results[5], models=True)
    x0, y0 = box["A Side L"][0], box["A Side L"][1]
    assert box["A Leg 1"] == [x0 + 45, y0 + 45, 0, x0 + 75, y0 + 75, 100], box["A Leg 1"]
    radii = {round(f["cylinder"]["radius"], 3) for f in results[6]["faces"] if f.get("cylinder")}
    assert radii == {15}, radii
    b = box["B Caster 1"]
    assert [round(b[3] - b[0], 3), round(b[4] - b[1], 3), b[5] - b[2]] == [60, 60, 100], b


def test_a_confirmat_item_sizes_the_joint_holes(approval):
    # #502: a 6 / 4 / 40 Confirmat screw: 6 mm holes through the sides, 4 mm pilots in the bottom
    confirmat = {"type": "Confirmat screw", "name": "Short confirmat", "clearance": 6, "pilot": 4, "length": 40}
    with own_settings():
        results = designed(approval, {"joints": "confirmat", "joints_inner": "none"}, [
            plugin(approval, "hardware-item", confirmat),
            plugin(approval, "cabinet", {"width": 600, "height": 720, "place": "origin"}),
            faces("Cabinet Side L"), faces("Cabinet Bottom")])
    radii = lambda r: {round(f["cylinder"]["radius"], 3) for f in r["faces"] if f.get("cylinder")}
    assert radii(results[2]) == {3}, radii(results[2])
    assert radii(results[3]) == {2}, radii(results[3])
