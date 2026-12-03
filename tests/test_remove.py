"""Remove: the picked part, or the cabinet, worktop or base it belongs to, and what referred to it
built again without it."""
from helpers import *

PARAMS = {"command": "parameters.list", "params": {}}
LIST = {"command": "component.list", "params": {}}


def remove(approval, body):
    return (select(body), plugin(approval, "rebuild", {"with": "remove"}))


def again(approval):
    """Apply settings over every cabinet, as made: it must go through after a Remove (#359)."""
    return plugin(approval, "rebuild", {"with": "made"})


def features(listing):
    return [f for c in listing["components"] for f in c["features"]]


def names(listing):
    return [c["name"] for c in listing["components"]]


def test_a_cabinet_under_a_worktop(approval):
    # A and B side by side, bolted, under one worktop; B is held to A. Remove A: its boards,
    # parameters and the bolt holes in B go, B is grounded where it stands, and the worktop is
    # built again over B alone: 600 wide plus its overhangs. Apply settings goes through after.
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", "width": 600}), select("A Side R"),
        plugin(approval, "cabinet", {"name": "B", "width": 600, "place": "right"}),
        pick("A Side L", "B Side L"), plugin(approval, "bolts", {}),
        pick("A Side L", "B Side L"), plugin(approval, "worktop", {"name": "Top"}),
        MEASURE, *remove(approval, "A Side L"), MEASURE, PARAMS, LIST, again(approval), MEASURE])
    before, removed, after = boxes(results[7]), results[9]["result"], boxes(results[10])
    assert removed["removed"] == "A" and removed["rebuilt"] == ["Top"], removed
    assert not [n for n in after if n.startswith("A ")], sorted(after)
    assert after["B Side L"] == before["B Side L"], (before["B Side L"], after["B Side L"])
    top = [after["Top"][0], after["Top"][3]]
    assert top[0] >= after["B Side L"][0] - 50 and top[1] - top[0] < 700, (top, after["B Side L"])
    params = [p["name"] for p in results[11]["parameters"]]
    assert not [p for p in params if p.startswith("A_")], params
    assert not [f for f in features(results[12]) if " to A " in f], features(results[12])
    assert results[13]["result"]["applied"] == ["B"], results[13]["result"]
    assert boxes(results[14])["B Side L"] == after["B Side L"]


def test_a_worktop_on_only_the_removed_cabinet_is_refused(approval):
    error = refused([
        plugin(approval, "cabinet", {"name": "A", "shelves": 0}), select("A Top"),
        plugin(approval, "worktop", {"name": "Top"}), *remove(approval, "A Side L")])
    assert "`Top` stands only on `A`: remove the worktop first" in error, error


def test_a_cabinet_on_a_base(approval):
    # A and B on the base Bench; Remove B: the frame is made again under A alone, A stays on it,
    # and Apply settings goes through after.
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", "width": 600}), select("A Side R"),
        plugin(approval, "cabinet", {"name": "B", "width": 400, "place": "right"}),
        pick("A Side L", "B Side L"), plugin(approval, "base", {"name": "Bench"}),
        *remove(approval, "B Side L"), MEASURE, again(approval), MEASURE,
        {"command": "component.metadata", "params": {"component": "Bench"}}])
    removed, box = results[6]["result"], boxes(results[7])
    assert removed["removed"] == "B" and removed["rebuilt"] == ["Bench"], removed
    assert not [n for n in box if n.startswith("B ")], sorted(box)
    assert box["Bench Frame front"][0] == -300 and box["Bench Frame front"][3] == 300, box["Bench Frame front"]
    assert box["A Side L"][2] == 170, box["A Side L"]
    assert results[8]["result"]["applied"] == ["A"], results[8]["result"]
    assert boxes(results[9])["A Side L"][2] == 170
    assert results[10]["metadata"]["io.github.tomasdjo.woodwork"]["cabinets"] == ["A"]


def test_a_base_goes_and_its_cabinet_stands_on_the_floor_at_its_height(approval):
    # A, 900 tall, on a base that keeps the overall height (lift 170): A was 730 tall on it.
    # Remove the base: A is on the floor, 900 tall again.
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", "width": 600, "height": 900, "shelves": 0, "doors": 0}),
        pick("A Side L"),
        plugin(approval, "base", {"name": "Bench", "under": "casters", "keep_height": "yes"}),
        *remove(approval, "Bench Frame front"), MEASURE, LIST, again(approval)])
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
        *remove(approval, "B Door L"), *remove(approval, "B End panel L"), MEASURE, again(approval)])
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
        *remove(approval, "Top"), MEASURE, LIST, again(approval)])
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
        MEASURE, *remove(approval, "Top box Side L"), *remove(approval, "Bench Kick front"),
        MEASURE, PARAMS])
    before, after = boxes(results[5]), boxes(results[10])
    assert "Top box Side L" in before and not [n for n in after if n.startswith("Top")], sorted(after)
    assert "Bench Kick front" in before and not [n for n in after if " Kick " in n], sorted(after)
    assert "Bench Frame front" in after, sorted(after)
    params = [p["name"] for p in results[11]["parameters"]]
    assert not [p for p in params if p.startswith("Top_")], params
