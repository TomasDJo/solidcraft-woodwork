"""Remove (#406): each entry's Remove choice takes the picked part, or the cabinet, worktop or base it
belongs to, and updates what referred to it."""
from helpers import *

PARAMS = {"command": "parameters.list", "params": {}}
LIST = {"command": "component.list", "params": {}}


FIELD = {"cabinet": "mode", "panel": "kind", "worktop": "layout", "base": "under"}


def remove(approval, body, entry="cabinet"):
    """The entry's Remove (its `remove` choice) on the picked body."""
    return (select(body), plugin(approval, entry, {FIELD[entry]: "remove"}))


def again(approval):
    """Apply settings over every cabinet, as made: it must go through after a Remove (#359)."""
    return plugin(approval, "rebuild", {"with": "made"})


def features(listing):
    return [f for c in listing["components"] for f in c["features"]]


def names(listing):
    return [c["name"] for c in listing["components"]]


def test_a_cabinet_under_a_worktop(approval):
    # A and B side by side, bolted, under one worktop; B is held to A. Cabinet's Remove on A: its
    # boards, parameters and the bolt holes in B go, B is grounded where it stands, and the
    # worktop forgets A (Cabinet has 256 commands: the message says to run Worktop). Worktop
    # run on a piece of it: over B alone, 600 wide plus its overhangs. Apply settings after.
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", "width": 600}), select("A Side R"),
        plugin(approval, "cabinet", {"name": "B", "width": 600, "place": "right"}),
        pick("A Side L", "B Side L"), plugin(approval, "bolts", {}),
        pick("A Side L", "B Side L"), plugin(approval, "worktop", {"name": "Top"}),
        MEASURE, *remove(approval, "A Side L"), PARAMS, LIST,
        select("Top"), plugin(approval, "worktop", {"name": "Top"}), MEASURE, again(approval), MEASURE])
    before, removed = boxes(results[7]), results[9]["result"]
    assert removed["removed"] == "A", removed
    assert "run Worktop with a piece of Top picked" in removed["message"], removed
    after = boxes(results[14])
    assert not [n for n in after if n.startswith("A ")], sorted(after)
    assert after["B Side L"] == before["B Side L"], (before["B Side L"], after["B Side L"])
    top = [after["Top"][0], after["Top"][3]]
    assert top[0] >= after["B Side L"][0] - 50 and top[1] - top[0] < 700, (top, after["B Side L"])
    params = [p["name"] for p in results[10]["parameters"]]
    assert not [p for p in params if p.startswith("A_")], params
    assert not [f for f in features(results[11]) if " to A " in f], features(results[11])
    assert results[15]["result"]["applied"] == ["B"], results[15]["result"]
    assert boxes(results[16])["B Side L"] == after["B Side L"]


def test_a_worktop_on_only_the_removed_cabinet_is_refused(approval):
    error = refused([
        plugin(approval, "cabinet", {"name": "A", "shelves": 0}), select("A Top"),
        plugin(approval, "worktop", {"name": "Top"}), *remove(approval, "A Side L")])
    assert "`Top` stands only on `A`: remove the worktop first" in error, error


def test_a_cabinet_on_a_base_under_a_worktop(approval):
    # A, B, C and D in a run on the base Bench under the worktop Top. Cabinet's Remove on C goes
    # through in Cabinet's 256 commands: Bench and Top forget C, and D (held to C) is grounded
    # where it stands. Worktop on a piece of Top, then Apply settings builds Bench again under A,
    # B and D.
    cabinets = [plugin(approval, "cabinet", {"name": "A", "width": 400})]
    for prev, name in zip("ABC", "BCD"):
        cabinets += [select(f"{prev} Side R"), plugin(approval, "cabinet", {"name": name, "width": 400, "place": "right"})]
    results = designed(approval, NONE, [
        *cabinets, pick("A Side L", "B Side L", "C Side L", "D Side L"), plugin(approval, "base", {"name": "Bench"}),
        pick("A Side L", "B Side L", "C Side L", "D Side L"), plugin(approval, "worktop", {"name": "Top"}), MEASURE,
        *remove(approval, "C Side L"), MEASURE, {"command": "component.metadata", "params": {"component": "Bench"}},
        select("Top"), plugin(approval, "worktop", {"name": "Top"}), again(approval), MEASURE])
    before, removed, after = boxes(results[11]), results[13]["result"], boxes(results[14])
    assert removed["removed"] == "C" and "Apply settings fits the base" in removed["message"], removed
    assert not [n for n in after if n.startswith("C ")], sorted(after)
    assert after["D Side L"] == before["D Side L"], (before["D Side L"], after["D Side L"])
    assert results[15]["metadata"]["io.github.tomasdjo.woodwork"]["cabinets"] == ["A", "B", "D"]
    assert sorted(results[18]["result"]["applied"]) == ["A", "B", "D"], results[18]["result"]
    final = boxes(results[19])
    assert final["D Side L"][2] == before["D Side L"][2], final["D Side L"]
    assert not [n for n in final if n.startswith("C ")], sorted(final)


def test_a_base_goes_and_its_cabinet_stands_on_the_floor_at_its_height(approval):
    # A, 900 tall, on a base that keeps the overall height (lift 170): A was 730 tall on it.
    # Remove the base: A is on the floor, 900 tall again.
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", "width": 600, "height": 900, "shelves": 0, "doors": 0}),
        pick("A Side L"),
        plugin(approval, "base", {"name": "Bench", "under": "casters", "keep_height": "yes"}),
        *remove(approval, "Bench Frame front", "base"), MEASURE, LIST, again(approval)])
    box = boxes(results[5])
    assert not [n for n in box if n.startswith("Bench ")], sorted(box)
    assert box["A Side L"][2] == 0 and box["A Side L"][5] == 900, box["A Side L"]
    assert "Bench" not in names(results[6])
    assert not [f for f in features(results[6]) if "frame screw" in f], features(results[6])
    assert results[7]["result"]["applied"] == ["A"], results[7]["result"]


def test_one_drawer_a_shelf_the_doors_and_an_end_panel(approval):
    # Each part goes alone and the cabinet stays: drawer 2 of three (the drawer builder's
    # Remove: the third moves down), then a shelf, the doors and an end panel of B.
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", "drawers": 3, "doors": 0, "shelves": 0}),
        plugin(approval, "cabinet", {"name": "B", "shelves": 2, "doors": 2}),
        {"command": "occurrence.move", "params": {"occurrence": "B:1", "translate": [1000, 0, 0], "move_grounded": True}},
        pick("B Side L"), plugin(approval, "panel", {"kind": "end", "side": "left"}),
        MEASURE,
        *remove(approval, "A Drawer 2 Front"), *remove(approval, "B Shelf 1"),
        *remove(approval, "B Door L"), *remove(approval, "B End panel L", "panel"), MEASURE, again(approval)])
    before, after = boxes(results[5]), boxes(results[14])
    assert "A Drawer 3 Front" in before and "A Drawer 3 Front" not in after, sorted(after)
    assert after["A Drawer 2 Front"][2] < before["A Drawer 3 Front"][2], after["A Drawer 2 Front"]
    assert "B Shelf 1" in after and "B Shelf 2" not in after, sorted(after)
    assert not [n for n in after if n.startswith("B Door")], sorted(after)
    assert "B End panel L" in before and "B End panel L" not in after, sorted(after)
    assert sorted(results[15]["result"]["applied"]) == ["A", "B"], results[15]["result"]


def test_a_worktop(approval):
    # A worktop over A goes; A stays as it was, and Apply settings goes through after.
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", "shelves": 0}), select("A Top"),
        plugin(approval, "worktop", {"name": "Top"}), MEASURE,
        *remove(approval, "Top", "worktop"), MEASURE, LIST, again(approval)])
    before, after = boxes(results[3]), boxes(results[6])
    assert "Top" in before and "Top" not in after, sorted(after)
    assert after["A Side L"] == before["A Side L"]
    assert "Top" not in names(results[7])
    assert results[8]["result"]["applied"] == ["A"], results[8]["result"]


def test_a_torsion_box_worktop_and_a_kick_board(approval):
    # A board of a torsion box takes its whole worktop, with the box's parameters; a kick board
    # takes only the base's kick boards, and the frame stays.
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", "shelves": 0}), select("A Top"),
        plugin(approval, "worktop", {"name": "Top", "construction": "torsion"}),
        pick("A Side L"), plugin(approval, "base", {"name": "Bench", "under": "feet", "kick": "yes", "setback": 50}),
        MEASURE, *remove(approval, "Top box Side L", "worktop"), *remove(approval, "Bench Kick front", "base"),
        MEASURE, PARAMS])
    before, after = boxes(results[5]), boxes(results[10])
    assert "Top box Side L" in before and not [n for n in after if n.startswith("Top")], sorted(after)
    assert "Bench Kick front" in before and not [n for n in after if " Kick " in n], sorted(after)
    assert "Bench Frame front" in after, sorted(after)
    params = [p["name"] for p in results[11]["parameters"]]
    assert not [p for p in params if p.startswith("Top_")], params


def test_the_first_cabinet_of_a_run_on_a_base(approval):
    # A on the base Bench, B held to A. Remove A: B is held to Bench now, so Apply settings still
    # finds the base through it and builds it again under B alone.
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", "width": 600}), select("A Side R"),
        plugin(approval, "cabinet", {"name": "B", "width": 400, "place": "right"}),
        pick("A Side L", "B Side L"), plugin(approval, "base", {"name": "Bench"}), MEASURE,
        *remove(approval, "A Side L"), again(approval), MEASURE,
        {"command": "component.metadata", "params": {"component": "B"}}])
    before, after = boxes(results[5]), boxes(results[9])
    assert after["B Side L"] == before["B Side L"], (before["B Side L"], after["B Side L"])
    assert after["Bench Frame front"][0] == before["B Side L"][0], after["Bench Frame front"]
    assert results[10]["metadata"]["io.github.tomasdjo.woodwork"]["link"] == {"to": "Bench", "place": "base"}
