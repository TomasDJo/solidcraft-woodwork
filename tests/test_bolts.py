"""Connector bolts: M6 bolts through the touching sides of picked cabinets, without a base (#260)."""
from helpers import *


def at(occurrence, by):
    """`occurrence` moved by `by` in the world: ungrounded for the move and grounded again."""
    ground = lambda on: {"command": "occurrence.ground", "params": {"occurrence": occurrence, "grounded": on}}
    return [ground(False), {"command": "occurrence.move", "params": {"occurrence": occurrence, "translate": by}}, ground(True)]


def pair_cuts(a, b):
    """The timeline names of the connector cuts between sides `a` and `b` (the first by name)."""
    return [f"{first} connector {what} {n} to {second}"
            for n in range(1, 5) for first, second, what in ((a, b, "bolt"), (a, b, "counterbore"),
                                                             (b, a, "hole"), (b, a, "counterbore"))]


def across(holes):
    """9 mm hole centres on the two axes along the side: the axis the bolt goes along is not one."""
    return sorted((hole[1], hole[2]) for hole in holes)


def test_connector_bolts_without_a_base(approval):
    # A and B side by side on the floor: four 9 mm holes through A Side R and B Side L, each with
    # a 20 mm counterbore 6 mm deep on the side's outer face (A Side R's at x 282, B Side L's at
    # 318, the sides meeting at 300). Run again, nothing is cut twice. The cut list counts four
    # bolts and eight washers.
    bare = {"width": 600, "shelves": 0, "doors": 0}
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", **bare}), select("A Side R"),
        plugin(approval, "cabinet", {"name": "B", "place": "right", **bare}),
        pick("A Side L", "B Side L"), plugin(approval, "bolts", {}),
        pick("B Side R", "A Side R"), plugin(approval, "bolts", {}), MEASURE,
        plugin(approval, "cutlist", {}), faces("A Side R"), faces("B Side L")])
    assert results[4]["result"]["bolts"] == 4, results[4]["result"]
    measure = results[7]
    for touching, free in (("A Side R", "A Side L"), ("B Side L", "B Side R")):
        assert cylinders(measure, touching) - cylinders(measure, free) == 8, (touching, cylinders(measure, touching))
    hardware = {h["item"]: h["qty"] for h in results[8]["result"]["hardware"]}
    assert hardware.get("Connector bolt, M6") == 4 and hardware.get("Washer, M6") == 8, hardware
    for result, outer in ((results[9], 282), (results[10], 318)):
        bores = [f for f in result["faces"] if abs((f.get("cylinder") or {}).get("radius", 0) - 10) < 0.01]
        # the counterbore's wall: half way into it, 3 mm in from the outer face
        assert len(bores) == 4 and all(abs(abs(f["centroid"][0] - outer) - 3) < 0.5 for f in bores), bores


def test_cabinets_that_do_not_touch_are_refused(approval):
    bare = {"width": 600, "shelves": 0, "doors": 0}
    error = refused([plugin(approval, "cabinet", {"name": "A", **bare}),
                     plugin(approval, "cabinet", {"name": "B", **bare}),
                     pick("A Side L", "B Side L"), plugin(approval, "bolts", {})])
    assert "touching" in error, error


def test_an_edit_drills_the_connector_bolts_again(approval):
    # #299: A and B bolted, then A edited. A comes back with its four holes and counterbores in
    # Side R, B's are untouched and not cut twice, and the cut list still counts four bolts.
    bare = {"width": 600, "shelves": 0, "doors": 0}
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", **bare}), select("A Side R"),
        plugin(approval, "cabinet", {"name": "B", "place": "right", **bare}),
        pick("A Side L", "B Side L"), plugin(approval, "bolts", {}),
        MEASURE,
        select("A Top"), plugin(approval, "edit", {"shelves": 2}), MEASURE,
        plugin(approval, "cutlist", {})])
    before, after = results[5], results[8]
    for measure in (before, after):
        for touching, free in (("A Side R", "A Side L"), ("B Side L", "B Side R")):
            assert cylinders(measure, touching) - cylinders(measure, free) == 8, (touching, cylinders(measure, touching))
    assert results[7]["result"]["edited"] is True and "A Shelf 2" in boxes(after), results[7]
    hardware = {h["item"]: h["qty"] for h in results[9]["result"]["hardware"]}
    assert hardware.get("Connector bolt, M6") == 4, hardware


def test_an_edit_that_changes_the_overlap_drops_the_bolts(approval):
    # #382: A is made 220 mm lower. A pattern at a quarter and three quarters of the new overlap
    # would sit at z 125 and 375 where B still has its holes at 180 and 540, so no hole is cut:
    # the entry leaves A's list with that reason, the edit builds, and B keeps its own holes.
    bare = {"width": 600, "shelves": 0, "doors": 0}
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", **bare}), select("A Side R"),
        plugin(approval, "cabinet", {"name": "B", "place": "right", **bare}),
        pick("A Side L", "B Side L"), plugin(approval, "bolts", {}),
        select("A Top"), plugin(approval, "edit", {"height": 500}), MEASURE,
        faces("A Side R"), faces("B Side L")])
    reply = results[6]["result"]
    assert reply["edited"] is True, reply
    assert reply["extras_dropped"] == [
        "bolts with B: the overlap changed, the holes would not line up"], reply
    measure = results[7]
    assert boxes(measure)["A Side R"][5] == 500, boxes(measure)["A Side R"]
    assert cylinders(measure, "A Side R") - cylinders(measure, "A Side L") == 0, cylinders(measure, "A Side R")
    # B was not rebuilt: its four holes and four counterbores are still there
    assert cylinders(measure, "B Side L") - cylinders(measure, "B Side R") == 8, cylinders(measure, "B Side L")
    assert not boltholes(results[8]), results[8]
    assert len(boltholes(results[9])) == 4, results[9]


def test_an_edit_after_the_height_changed_in_parameters_drops_the_bolts(approval):
    # #382: A's height was changed in Parameters (720 to 650 mm) before the Edit, so the holes
    # B still has are where they were drilled, at the old heights. A pattern of the overlap now
    # would miss them: the entry leaves A's list with that reason, no hole is cut in A, and B
    # keeps its own four holes and four counterbores.
    bare = {"width": 600, "shelves": 0, "doors": 0}
    shorter = {"command": "parameters.change",
               "params": {"name": "A_height", "expression": "650 mm"}}
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", **bare}), select("A Side R"),
        plugin(approval, "cabinet", {"name": "B", "place": "right", **bare}),
        pick("A Side L", "B Side L"), plugin(approval, "bolts", {}),
        shorter, select("A Top"), plugin(approval, "edit", {"shelves": 2}), MEASURE,
        faces("A Side R"), faces("B Side L")])
    reply = results[7]["result"]
    assert reply["edited"] is True, reply
    assert reply["extras_dropped"] == [
        "bolts with B: the overlap changed, the holes would not line up"], reply
    measure = results[8]
    assert boxes(measure)["A Side R"][5] == 650, boxes(measure)["A Side R"]
    assert cylinders(measure, "A Side R") - cylinders(measure, "A Side L") == 0, cylinders(measure, "A Side R")
    # B was not rebuilt: its four holes and four counterbores are still there, where they were
    # drilled
    assert cylinders(measure, "B Side L") - cylinders(measure, "B Side R") == 8, cylinders(measure, "B Side L")
    assert not boltholes(results[9]), results[9]
    assert len(boltholes(results[10])) == 4, results[10]
    assert sorted({hole[2] for hole in boltholes(results[10])}) == [180.0, 540.0], results[10]


def test_an_edit_that_keeps_the_overlap_keeps_the_bolts_in_line(approval):
    # #382: A is made taller than B, so where they touch is B's side as it was: the holes stay at
    # the same places on both sides, and the restored holes line up with the holes B never lost.
    bare = {"width": 600, "shelves": 0, "doors": 0}
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", **bare}), select("A Side R"),
        plugin(approval, "cabinet", {"name": "B", "place": "right", **bare}),
        pick("A Side L", "B Side L"), plugin(approval, "bolts", {}),
        select("A Top"), plugin(approval, "edit", {"height": 900}), MEASURE,
        faces("A Side R"), faces("B Side L")])
    reply = results[6]["result"]
    assert reply["edited"] is True and "extras_dropped" not in reply, reply
    assert len(boltholes(results[8])) == 4 and len(boltholes(results[9])) == 4, (results[8], results[9])
    # the axis is x, so the holes line up when their y and z centres agree
    across = lambda hole: (hole[1], hole[2])
    assert sorted(map(across, boltholes(results[8]))) == sorted(map(across, boltholes(results[9]))), \
        (boltholes(results[8]), boltholes(results[9]))


def test_apply_settings_as_made_drills_a_dropped_pair_again(approval):
    # #382: after A's edit drops the bolts, B is made again on its own: Edit with nothing changed
    # makes no cabinet and Apply settings with the settings skips B, but Build again As made
    # rebuilds it, and both sides get the pattern at the overlap as it is now, lined up.
    bare = {"width": 600, "shelves": 0, "doors": 0}
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", **bare}), select("A Side R"),
        plugin(approval, "cabinet", {"name": "B", "place": "right", **bare}),
        pick("A Side L", "B Side L"), plugin(approval, "bolts", {}),
        select("A Top"), plugin(approval, "edit", {"height": 500}),
        select("B Top"), plugin(approval, "edit", {}),
        plugin(approval, "rebuild", {"with": "settings", "selection": [{"type": "body", "name": "B Top"}]}),
        plugin(approval, "rebuild", {"with": "made", "selection": [{"type": "body", "name": "B Top"}]}),
        faces("A Side R"), faces("B Side L")])
    assert results[6]["result"]["extras_dropped"] == [
        "bolts with B: the overlap changed, the holes would not line up"], results[6]
    assert results[8]["result"]["edited"] is False, results[8]
    assert "B" in [s["cabinet"] for s in results[9]["result"]["skipped"]], results[9]
    assert results[10]["result"]["applied"] == ["B"], results[10]
    a, b = boltholes(results[11]), boltholes(results[12])
    assert len(a) == 4 and len(b) == 4, (a, b)
    across = lambda hole: (hole[1], hole[2])
    assert sorted(map(across, a)) == sorted(map(across, b)), (a, b)


def test_an_edit_drops_a_bolts_entry_whose_side_is_too_thin(approval):
    # #382 (and the thin-side case of #299): a side under the counterbore's 6 mm and the 6 mm
    # shoulder behind it cannot take the bolt. A is made 10 mm thick in Parameters, then edited:
    # the entry is dropped with that reason, the edit still builds, and no hole is cut.
    bare = {"width": 600, "shelves": 0, "doors": 0}
    thin = {"command": "parameters.change", "params": {"name": "A_thickness", "expression": "10 mm"}}
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", **bare}), select("A Side R"),
        plugin(approval, "cabinet", {"name": "B", "place": "right", **bare}),
        pick("A Side L", "B Side L"), plugin(approval, "bolts", {}),
        thin, select("A Top"), plugin(approval, "edit", {"shelves": 1}), MEASURE])
    reply = results[7]["result"]
    assert reply["edited"] is True, reply
    assert reply["extras_dropped"], reply
    assert "too thin for a counterbored connector bolt" in reply["extras_dropped"][0], reply
    measure = results[8]
    assert boxes(measure)["A Side R"][3] - boxes(measure)["A Side R"][0] == 10, boxes(measure)["A Side R"]
    assert "A Shelf 1" in boxes(measure), sorted(boxes(measure))
    assert cylinders(measure, "A Side R") - cylinders(measure, "A Side L") == 0, cylinders(measure, "A Side R")


def test_editing_a_cabinet_moved_clear_of_the_run_drops_its_bolts(approval):
    # #382: A, B and C bolted in one run, C then moved clear of B. Editing C leaves the A–B
    # pattern, but none of C's pairs has a hole: C's entry is dropped and the A–B and B–C holes
    # are exactly where they were.
    bare = {"width": 600, "shelves": 0, "doors": 0}
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", **bare}),
        plugin(approval, "cabinet", {"name": "B", "place": "origin", **bare}), *at("B:1", [600, 0, 0]),
        plugin(approval, "cabinet", {"name": "C", "place": "origin", **bare}), *at("C:1", [1200, 0, 0]),
        pick("A Side L", "B Side L", "C Side L"), plugin(approval, "bolts", {}),
        faces("A Side R"), faces("B Side L"), faces("B Side R"), faces("C Side L"),
        *at("C:1", [1000, 0, 0]),
        select("C Top"), plugin(approval, "edit", {"shelves": 1}),
        faces("A Side R"), faces("B Side L"), faces("B Side R"), faces("C Side L"), MEASURE])
    assert results[10]["result"]["bolts"] == 8, results[10]["result"]
    before = [boltholes(results[i]) for i in (11, 12, 13, 14)]
    assert [len(holes) for holes in before] == [4, 4, 4, 4], before
    reply = results[19]["result"]
    assert reply["edited"] is True, reply
    assert reply["extras_dropped"] == ["bolts with A, B: no longer touching"], reply
    after = [boltholes(results[i]) for i in (20, 21, 22, 23)]
    assert after[:3] == before[:3], (before, after)
    assert after[3] == [], after[3]


def test_a_pair_with_no_holes_left_is_drilled_again_and_the_run_kept(approval):
    # #382: A, B and C bolted in one run; the A–B cuts are then deleted from the design, so only
    # the B–C holes are left. Editing A moves its pattern with B, and since no A–B hole is left
    # to miss, both sides are drilled again at the new overlap and the entry stays. The B–C cuts
    # are skipped: they are exactly where they were.
    bare = {"width": 600, "shelves": 0, "doors": 0}
    gone = {"command": "timeline.delete",
            "params": {"features": pair_cuts("A Side R", "B Side L")}}
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", **bare}),
        plugin(approval, "cabinet", {"name": "B", "place": "origin", **bare}), *at("B:1", [600, 0, 0]),
        plugin(approval, "cabinet", {"name": "C", "place": "origin", **bare}), *at("C:1", [1200, 0, 0]),
        pick("A Side L", "B Side L", "C Side L"), plugin(approval, "bolts", {}),
        gone,
        faces("A Side R"), faces("B Side L"), faces("B Side R"), faces("C Side L"),
        select("A Top"), plugin(approval, "edit", {"height": 500}),
        faces("A Side R"), faces("B Side L"), faces("B Side R"), faces("C Side L"), MEASURE])
    assert results[10]["result"]["bolts"] == 8, results[10]["result"]
    assert boltholes(results[12]) == [] and boltholes(results[13]) == [], results[12:14]
    kept = [boltholes(results[14]), boltholes(results[15])]
    assert [len(holes) for holes in kept] == [4, 4], kept
    reply = results[17]["result"]
    assert reply["edited"] is True and "extras_dropped" not in reply, reply
    a, b = boltholes(results[18]), boltholes(results[19])
    assert len(a) == 4 and len(b) == 4, (a, b)
    assert boxes(results[22])["A Side R"][5] == 500, boxes(results[22])["A Side R"]
    # the A–B pattern is re-cut at the overlap as it is now, and lines up
    assert across(a) == across(b), (a, b)
    assert sorted({hole[2] for hole in a}) == [125.0, 375.0], a
    # the B–C cuts were skipped: still where they were
    assert boltholes(results[20]) == kept[0] and boltholes(results[21]) == kept[1], results[20:22]


def test_bolts_keep_the_item_they_were_drilled_with(approval):
    # #502: bolted with an 8 mm `Bolt, M5` of yours, then a `Bolt, A` saved (first by name now):
    # the cut list names the drilled one, and an Edit of A drills 8 mm holes again and keeps it
    bare = {"width": 600, "shelves": 0, "doors": 0}
    m5 = {"type": "Connector bolt", "name": "Bolt, M5", "bolt_hole": 8, "counterbore": 16, "counterbore_depth": 4}
    other = {"type": "Connector bolt", "name": "Bolt, A", "bolt_hole": 10}
    with own_settings():
        results = designed(approval, NONE, [
            plugin(approval, "hardware-item", m5),
            plugin(approval, "cabinet", {"name": "A", **bare}), select("A Side R"),
            plugin(approval, "cabinet", {"name": "B", "place": "right", **bare}),
            pick("A Side L", "B Side L"), plugin(approval, "bolts", {}),
            plugin(approval, "hardware-item", other),
            plugin(approval, "cutlist", {}),
            select("A Top"), plugin(approval, "edit", {"shelves": 2}),
            plugin(approval, "cutlist", {}), faces("A Side R")])
    for cutlist in (results[7], results[10]):
        hardware = {h["item"]: h["qty"] for h in cutlist["result"]["hardware"]}
        assert hardware.get("Bolt, M5") == 4 and "Bolt, A" not in hardware, hardware
    radii = {round(f["cylinder"]["radius"], 3) for f in results[11]["faces"] if f.get("cylinder")}
    assert 4 in radii and 5 not in radii and 4.5 not in radii, radii
