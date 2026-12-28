"""Worktop: pieces over the selected cabinets, measured where they stand, joined in corners."""
import json
import math
import subprocess

from build import CLI
from helpers import *

LIST = {"command": "component.list", "params": {}}


def unground(name):
    return {"command": "occurrence.ground", "params": {"occurrence": f"{name}:1", "grounded": False}}


def move(name, x, y=0):
    return {"command": "occurrence.move", "params": {"occurrence": f"{name}:1", "translate": [x, y, 0]}}


def reopen(approval, body, **changes):
    """Worktop opened on a piece, as the dialog does: its hook fills the fields from the worktop's
    file; `changes` are the fields the user changes."""
    from build import PKG
    pick_field = [{"type": "face", "body": body, "index": 0}]
    return {"command": "plugin.run", "params": {"path": str(PKG), "approval": approval, "entry": "worktop",
            "params": {"selection": pick_field, **changes}}}


def worktops(results):
    """The components named Worktop in a component.list reply."""
    return [c for c in results["components"] if c["name"] == "Worktop"]


def test_a_straight_run_with_a_gap_made_again(approval):
    # A on the origin (x -300 to 300, back at y = 280), B 600 further right, a dishwasher's gap
    results = cli([plugin(approval, "cabinet", {"name": "A"}), plugin(approval, "cabinet", {"name": "B"}),
                   unground("B"), move("B", 1200), pick("A Top", "B Shelf 1"),
                   plugin(approval, "worktop", {"left_overhang": 10, "right_overhang": 15}), MEASURE,
                   plugin(approval, "cutlist"),
                   # B moved on: Worktop run again with the same name replaces it
                   move("B", 200), pick("A Top", "B Top"), plugin(approval, "worktop"), MEASURE, LIST,
                   # with only the worktop picked: over the cabinets it remembers
                   pick("Worktop"), reopen(approval, "Worktop"), LIST])
    made, measure = results[5]["result"], results[6]
    assert made["bodies"] == ["Worktop"] and made["cabinets"] == ["A", "B"], made
    # over the gap, the back on the wall, 40 past the carcass fronts, on the tops
    box = boxes(measure)
    assert box["Worktop"] == [-310, -320, 720, 1515, 280, 758], box["Worktop"]
    assert {b["name"]: b["material"] for b in measure["bodies"]}["Worktop"] == "Oak"
    # bought to length in the cut list
    listed = results[7]["result"]["worktops"]
    assert [(w["part"], w["length"], w["width"], w["thickness"]) for w in listed] == [("Worktop", 1825, 600, 38)], listed
    assert results[10]["result"]["replaced"] == ["Worktop"], results[10]
    assert boxes(results[11])["Worktop"] == [-300, -320, 720, 1700, 280, 758], boxes(results[11])["Worktop"]
    assert len(worktops(results[12])) == 1, worktops(results[12])
    assert results[14]["result"]["cabinets"] == ["A", "B"], results[14]
    assert len(worktops(results[15])) == 1, worktops(results[15])


def test_a_back_overhang(approval):
    # A on the origin, its back at y = 280: the top runs 50 past it, as on a free-standing bench
    results = cli([plugin(approval, "cabinet", {"name": "A"}), pick("A Top"),
                   plugin(approval, "worktop", {"back_overhang": 50}), MEASURE])
    assert boxes(results[3])["Worktop"] == [-300, -320, 720, 300, 330, 758], boxes(results[3])["Worktop"]


def turned(name, matrix):
    return [unground(name), {"command": "occurrence.move", "params": {"occurrence": f"{name}:1", "to_matrix": matrix}}]


def mobile_bench(approval):
    """A and the lower saw cabinet S facing the front (-Y), C behind them back to back (y = 280),
    and E across their right end facing +X: x -300 to 1460, y -280 to 840."""
    return [plugin(approval, "cabinet", {"name": "A"}),
            plugin(approval, "cabinet", {"name": "S", "height": 600}), unground("S"), move("S", 600),
            plugin(approval, "cabinet", {"name": "C", "width": 1200}),
            *turned("C", [-1, 0, 0, 300, 0, -1, 0, 560, 0, 0, 1, 0]),
            plugin(approval, "cabinet", {"name": "E", "width": 1120}),
            *turned("E", [0, -1, 0, 1180, 1, 0, 0, 280, 0, 0, 1, 0]),
            pick("A Top", "S Top", "C Top", "E Top")]


def test_an_island_over_a_mobile_bench(approval):
    results = cli([*mobile_bench(approval), plugin(approval, "worktop", {"layout": "island", "back_overhang": 40}),
                   MEASURE, pick("Worktop 1"), reopen(approval, "Worktop 1"), MEASURE, LIST,
                   # in deeper stock it is one piece
                   pick("A Top", "S Top", "C Top", "E Top"),
                   plugin(approval, "worktop", {"layout": "island", "back_overhang": 40, "stock_depth": 1200}), MEASURE])
    made = results[11]["result"]
    assert made["layout"] == "island" and made["not_under_top"] == ["S"], made
    # the rectangle round them all, 40 past the front and the back, on the highest top, in two
    # pieces of 610 mm stock meeting on the back-to-back line
    box = boxes(results[12])
    assert box["Worktop 1"] == [-300, -320, 720, 1460, 280, 758], box["Worktop 1"]
    assert box["Worktop 2"] == [-300, 280, 720, 1460, 880, 758], box["Worktop 2"]
    # run again from a piece: as it was
    assert results[14]["result"]["replaced"] == ["Worktop"], results[14]
    assert boxes(results[15])["Worktop 2"] == [-300, 280, 720, 1460, 880, 758], boxes(results[15])["Worktop 2"]
    assert len(worktops(results[16])) == 1, worktops(results[16])
    box = boxes(results[-1])
    assert box["Worktop"] == [-300, -320, 720, 1460, 880, 758] and "Worktop 1" not in box, box


def test_an_island_in_an_inch_design(approval):
    # In an inch design the island top's pieces are the same as in mm: every size and position
    # it sends the app carries its unit, so an inch design reads it as mm (#323).
    results = cli([{"command": "document.units", "params": {"units": "in"}},
                   *mobile_bench(approval),
                   plugin(approval, "worktop", {"layout": "island", "front_overhang": 1.5 * 25.4, "back_overhang": 40,
                                                "thickness": 1.5 * 25.4, "stock_depth": 24 * 25.4, "stock_length": 120 * 25.4}),
                   MEASURE])
    box = boxes(results[-1])
    # the rectangle round them all, 40 past the back and 1.5 in (38.1 mm) past the front, in
    # two pieces of 24 in (609.6 mm) stock meeting on the back-to-back line, 1.5 in thick
    assert box["Worktop 1"] == [-300, -318.1, 720, 1460, 280, 758.1], box["Worktop 1"]
    assert box["Worktop 2"] == [-300, 280, 720, 1460, 880, 758.1], box["Worktop 2"]


def test_a_plywood_island_made_again_by_name_takes_the_trim_now(approval):
    # 1200 deep fits a 1220 sheet less 10 mm trim each side; with 50 mm trim it no longer does
    results = cli([*mobile_bench(approval),
                   plugin(approval, "worktop", {"layout": "island", "back_overhang": 40, "material": "Birch plywood"}),
                   setting(approval, {"trim": 50}), {"command": "select.clear", "params": {}},
                   plugin(approval, "worktop", {"name": "Worktop"}), MEASURE])
    assert results[11]["result"]["bodies"] == ["Worktop"], results[11]["result"]
    made = results[-2]["result"]
    assert made["bodies"] == ["Worktop 1", "Worktop 2"], made
    assert "Worktop 2" in boxes(results[-1]), boxes(results[-1])


def test_an_island_in_an_own_board_is_split_to_fit_its_own_sheet(approval):
    # #416: 1200 deep fits the global 1220 sheet (one piece in plywood, above), not the user's
    # Walnut's 2440 x 1000 one: two pieces
    walnut = {"name": "Walnut", "thickness": 38, "sheet_length": 2440, "sheet_width": 1000,
              "price": 180, "grain": True}
    with own_settings():
        results = cli([plugin(approval, "material-item", walnut), *mobile_bench(approval),
                       plugin(approval, "worktop", {"layout": "island", "back_overhang": 40, "material": "Walnut"})])
    assert results[-1]["result"]["bodies"] == ["Worktop 1", "Worktop 2"], results[-1]["result"]
    # removed from the user's list after a cut list kept it: made again on the snapshot's sheet
    with own_settings():
        results = cli([plugin(approval, "material-item", walnut), *mobile_bench(approval),
                       plugin(approval, "worktop", {"layout": "island", "back_overhang": 40, "material": "Walnut"}),
                       plugin(approval, "cutlist", {}),
                       plugin(approval, "materials", {"item": "Walnut 38", "action": "remove"}),
                       {"command": "select.clear", "params": {}}, plugin(approval, "worktop", {"name": "Worktop"})])
    assert results[-1]["result"]["bodies"] == ["Worktop 1", "Worktop 2"], results[-1]["result"]


def test_an_island_in_the_cut_list(approval):
    island = {"layout": "island", "back_overhang": 40}
    results = cli([*mobile_bench(approval), plugin(approval, "worktop", {**island, "material": "Birch plywood"}),
                   plugin(approval, "cutlist"),
                   pick("A Top", "S Top", "C Top", "E Top"), plugin(approval, "worktop", island),
                   plugin(approval, "cutlist")])
    # in plywood: one piece, as it fits a sheet less its trim, laid out like a board
    ply = results[12]["result"]
    laid = [p["part"] for layout in ply["layouts"] for p in layout["parts"]]
    assert "Worktop" in laid and ply["worktops"] == [] and ply["worktop_stock"] == [], (laid, ply["worktops"])
    # in oak stock: two 1760 mm pieces, two 3000 mm lengths to buy
    oak = results[-1]["result"]
    assert [w["part"] for w in oak["worktops"]] == ["Worktop 1", "Worktop 2"], oak["worktops"]
    assert oak["worktop_stock"] == [{"material": "Oak", "thickness_mm": 38, "length_mm": 3000, "count": 2}], oak["worktop_stock"]


def test_worktop_stock_counts_a_wing_and_takes_the_worktops(approval):
    # 1800 + a 1300 wing do not fit one 3000 mm length; in 3600 mm stock (the worktop's own,
    # #397) they do
    wing = {"wing": "right", "wing_length": 1300}
    results = cli([plugin(approval, "cabinet", {"name": "A", "width": 1800}), pick("A Top"),
                   plugin(approval, "worktop", wing), plugin(approval, "cutlist"),
                   pick("A Top"), plugin(approval, "worktop", {**wing, "stock_length": 3600}),
                   plugin(approval, "cutlist")])
    assert results[3]["result"]["worktop_stock"][0]["count"] == 2, results[3]["result"]["worktop_stock"]
    longer = results[-1]["result"]["worktop_stock"][0]
    assert (longer["length_mm"], longer["count"]) == (3600, 1), longer


def test_a_table_saw_in_the_low_cabinet_of_an_island(approval):
    # S (600 high) under the 758 mm surface: a saw 300 high on a shelf in it, its top cut too;
    # then one 158 high standing on S's own top. The opening clears the back-to-back joint.
    saw = {"layout": "island", "back_overhang": 40, "tool": "benchtop", "tool_x": 900, "tool_y": 300,
           "tool_width": 400, "tool_depth": 300}
    results = cli([*mobile_bench(approval), plugin(approval, "worktop", {**saw, "tool_height": 300}), MEASURE,
                   pick("A Top", "S Top", "C Top", "E Top"),
                   plugin(approval, "worktop", {**saw, "tool_height": 158, "dog_holes": "zone", "zone_x": 1300,
                                                "zone_y": 100, "zone_length": 400, "zone_width": 1000}), MEASURE])
    made, measure = results[11]["result"], results[12]
    assert made["tool"]["cabinet"] == "S" and made["tool"]["cut"]["targets"] == ["S Top"], made["tool"]
    box = boxes(measure)
    # the shelf between S's sides, its top 458 up
    assert box["Worktop Tool shelf"][5] == 458, box["Worktop Tool shelf"]
    assert box["Worktop Tool shelf"][0] == 318 and box["Worktop Tool shelf"][3] == 882, box["Worktop Tool shelf"]
    # the opening through the front piece only, the joint still on the back-to-back line
    opening = 406 * 306 * 38
    assert abs(volume(measure, "Worktop 1") - (1760 * 600 * 38 - opening)) < 10, volume(measure, "Worktop 1")
    assert volume(measure, "Worktop 2") == 1760 * 600 * 38, volume(measure, "Worktop 2")
    # on S's top: no shelf, and the dog holes in both pieces on one grid
    made, box = results[-2]["result"], boxes(results[-1])
    assert made["tool"]["bodies"] == [] and "Worktop Tool shelf" not in box, made["tool"]
    holes = cylinders(results[-1], "Worktop 1") + cylinders(results[-1], "Worktop 2")
    assert made["dog_holes"] == holes and holes > 0, (made["dog_holes"], holes)


def test_a_tool_in_the_cabinet_turned_across_an_island(approval):
    # E faces +X (x 900 to 1460, y -280 to 840): its shelf runs from its back's front face (x 918) to its front
    # and between its sides (y -262 to 822); the battens lie along X, against those sides
    tool = {"layout": "island", "back_overhang": 40, "tool": "benchtop", "tool_x": 1450, "tool_y": 600,
            "tool_width": 300, "tool_depth": 400, "tool_height": 300, "stock_depth": 1200}
    results = cli([*mobile_bench(approval), plugin(approval, "worktop", tool), MEASURE])
    made, box = results[11]["result"], boxes(results[12])
    assert made["tool"]["cabinet"] == "E" and made["tool"]["cut"]["targets"] == ["E Top"], made["tool"]
    assert box["Worktop Tool shelf"][:2] == [918, -262] and box["Worktop Tool shelf"][3:5] == [1460, 822], box["Worktop Tool shelf"]
    left, right = box["Worktop Tool batten L"], box["Worktop Tool batten R"]
    assert left[4] - left[1] == 18 and right[4] - right[1] == 18 and left[3] - left[0] == 542, (left, right)


def corner_kitchen(approval):
    """K in a left corner (walls at x = -450 and y = 450), C on its return, A right of it and
    B 600 further on, a gap. Then everything picked."""
    return [plugin(approval, "corner", {"name": "K", "corner": "left"}),
            select("K Side L"), plugin(approval, "cabinet", {"name": "C", "place": "auto"}),
            select("K Side R"), plugin(approval, "cabinet", {"name": "A", "place": "auto"}),
            plugin(approval, "cabinet", {"name": "B"}), unground("B"), move("B", 1950, 170),
            pick("K Top", "A Top", "B Top", "C Top")]


def test_an_l_over_a_corner_cabinet(approval):
    saved = ROOT / "dist" / "worktop-corner.sc"
    results = cli([*corner_kitchen(approval), plugin(approval, "worktop"), MEASURE,
                   pick("Worktop 2", "K Top"), plugin(approval, "worktop", {"joint": "mitre"}), MEASURE,
                   plugin(approval, "cutlist"), LIST], "--save", str(saved))
    made = results[9]["result"]
    assert made["bodies"] == ["Worktop 1", "Worktop 2"] and made["cabinets"] == ["K", "A", "B", "C"], made
    # butt: the back run is longer, over the gap and through to the left wall; the return's
    # piece stops against its front edge
    box = boxes(results[10])
    assert box["Worktop 1"] == [-450, -150, 720, 2250, 450, 758], box["Worktop 1"]
    assert box["Worktop 2"] == [-450, -1050, 720, 150, -150, 758], box["Worktop 2"]
    # mitre, run again from a piece and a cabinet picked, so with the dialog's values: both to
    # the walls, cut corner to corner
    box = boxes(results[13])
    assert box["Worktop 1"] == [-450, -150, 720, 2250, 450, 758], box["Worktop 1"]
    assert box["Worktop 2"] == [-450, -1050, 720, 150, 450, 758], box["Worktop 2"]
    half = 600 * 600 / 2 * 38
    assert volume(results[13], "Worktop 1") == 2700 * 600 * 38 - half, volume(results[13], "Worktop 1")
    assert volume(results[13], "Worktop 2") == 1500 * 600 * 38 - half, volume(results[13], "Worktop 2")
    # bought at its whole length, the mitre's point included
    listed = results[14]["result"]["worktops"]
    assert sorted((w["part"], w["length"], w["width"]) for w in listed) == [("Worktop 1", 2700, 600), ("Worktop 2", 1500, 600)], listed
    assert len(worktops(results[15])) == 1


def test_a_diagonal_corner_and_what_is_refused(approval):
    # the same square L as an L-shaped corner cabinet: K is 900 x 900 on the origin
    results = cli([plugin(approval, "corner", {"name": "K", "shape": "diagonal", "corner": "left"}),
                   pick("K Top"), plugin(approval, "worktop", {"front_overhang": 20}), MEASURE])
    box = boxes(results[3])
    assert box["Worktop 1"] == [-450, -450, 720, 130, 450, 758], box["Worktop 1"]
    assert box["Worktop 2"] == [130, -130, 720, 450, 450, 758], box["Worktop 2"]
    refused = []
    for steps in ([plugin(approval, "cabinet", {"name": "A"}), plugin(approval, "cabinet", {"name": "H", "height": 900}),
                   unground("H"), move("H", 600), pick("A Top", "H Top"), plugin(approval, "worktop")],
                  [plugin(approval, "cabinet", {"name": "A"}), plugin(approval, "cabinet", {"name": "F"}), unground("F"),
                   {"command": "occurrence.move", "params": {"occurrence": "F:1", "translate": [0, -2000, 0], "axis": [0, 0, 1], "angle": "180 deg"}},
                   pick("A Top", "F Top"), plugin(approval, "worktop")]):
        script = ROOT / "dist" / "refused.json"
        script.write_text(json.dumps(flat(steps)), encoding="utf-8")
        done = subprocess.run([CLI, "run", str(script), "--quiet"], capture_output=True, text=True)
        refused.append(done.stderr if done.returncode else "")
    assert "`H` is not as high as `A`" in refused[0], refused[0]
    assert "face opposite ways: make one worktop per run, with different names" in refused[1], refused[1]


def test_a_bench_top_with_dog_holes_and_a_rebated_cut_out(approval):
    zone = {"dog_holes": "zone", "zone_x": 100, "zone_y": 100, "zone_length": 800, "zone_width": 400}
    cutout = {"cutout": "rebated", "cutout_length": 300, "cutout_width": 200, "cutout_x": 1400, "cutout_y": 300}
    saved = ROOT / "dist" / "worktop-bench.sc"
    results = cli([plugin(approval, "cabinet", {"name": "A", "width": 1800, "height": 900, "doors": 2}), pick("A Top"),
                   plugin(approval, "worktop", {"name": "Bench top", "material": "Birch plywood", **zone, **cutout}),
                   MEASURE, plugin(approval, "cutlist"),
                   # run again from its piece with the dialog's defaults: kept as it was
                   pick("Bench top"), reopen(approval, "Bench top"), MEASURE, LIST], "--save", str(saved))
    made, measure = results[2]["result"], results[3]
    # 9 by 4 holes in the zone, on the 96 mm grid: one cylinder and its pattern
    assert made["dog_holes"] == 36 and cylinders(measure, "Bench top") == 36, (made, cylinders(measure, "Bench top"))
    assert boxes(measure)["Bench top"] == [-900, -320, 900, 900, 280, 938], boxes(measure)["Bench top"]
    holes = 36 * math.pi * 10 ** 2 * 38
    opening = 300 * 200 * 38 + (320 * 220 - 300 * 200) * 10
    assert abs(volume(measure, "Bench top") - (1800 * 600 * 38 - holes - opening)) < 100, volume(measure, "Bench top")
    # not named Worktop: a board laid out on the sheets like any other
    listed = results[4]["result"]
    assert listed["worktops"] == [], listed["worktops"]
    assert any("Bench top" in p["part"] for layout in listed["layouts"] for p in layout["parts"]), listed["layouts"]
    again = results[6]["result"]
    assert again["name"] == "Bench top" and again["dog_holes"] == 36 and again["replaced"] == ["Bench top"], again
    assert cylinders(results[7], "Bench top") == 36 and volume(results[7], "Bench top") == volume(measure, "Bench top")
    names = [c["name"] for c in results[8]["components"]]
    assert names.count("Bench top") == 1 and "Worktop" not in names, names


def test_a_tool_station_flush_with_the_top(approval):
    # S is 900 wide and 650 deep, moved 1000 along X: x 550 to 1450, y -325 to 325, top at 720
    tool = {"tool": "benchtop", "tool_width": 640, "tool_depth": 540, "tool_height": 300,
            "tool_x": 450, "tool_y": 345, "tool_clearance": 3}
    saved = ROOT / "dist" / "worktop-tool.sc"
    results = cli([plugin(approval, "cabinet", {"name": "S", "width": 900, "depth": 650, "shelves": 0}),
                   unground("S"), move("S", 1000), pick("S Top"), plugin(approval, "worktop", tool), MEASURE, plugin(approval, "cutlist"),
                   # run again from its piece with the dialog's defaults: made as it was, tool and all
                   pick("Worktop"), reopen(approval, "Worktop"), MEASURE,
                   # the cabinet as it was made, for its top's volume
                   plugin(approval, "cabinet", {"name": "T", "width": 900, "depth": 650, "shelves": 0}), MEASURE],
                  "--save", str(saved))
    made, measure = results[4]["result"], results[5]
    assert made["tool"]["cut"]["targets"] == ["S Top"], made
    # the cabinet's top has the same opening, so the tool drops through
    whole = volume(results[11], "T Top")
    assert abs(volume(measure, "S Top") - (whole - 646 * 546 * 18)) < 1, (volume(measure, "S Top"), whole)
    assert made["tool"]["cabinet"] == "S" and made["tool"]["shelf_z"] == 458, made
    box = boxes(measure)
    # the opening, 646 x 546, through the worktop
    assert box["Worktop"] == [550, -365, 720, 1450, 325, 758], box["Worktop"]
    assert volume(measure, "Worktop") == 900 * 690 * 38 - 646 * 546 * 38, volume(measure, "Worktop")
    # the shelf between the sides' inner faces, from the back's front face to the sides' front
    # edge, its top 300 under the surface (758)
    back = box["S Back"][1]
    assert box["Worktop Tool shelf"] == [568, -325, 440, 1432, back, 458], (box["Worktop Tool shelf"], back)
    # a batten under it against each side
    assert box["Worktop Tool batten L"] == [568, -325, 400, 586, back, 440], box["Worktop Tool batten L"]
    assert box["Worktop Tool batten R"] == [1414, -325, 400, 1432, back, 440], box["Worktop Tool batten R"]
    materials = {b["name"]: b["material"] for b in measure["bodies"]}
    assert materials["Worktop"] == "Oak" and materials["Worktop Tool shelf"] == "Birch plywood", materials
    # the shelf and battens are boards in the cut list, the worktop is bought to length
    listed = results[6]["result"]
    assert [w["part"] for w in listed["worktops"]] == ["Worktop"], listed["worktops"]
    rows = [name for row in listed["parts"] for name in row["parts"]]
    for part in ("Worktop Tool shelf", "Worktop Tool batten L", "Worktop Tool batten R"):
        assert part in rows, rows
    again = results[8]["result"]
    assert again["replaced"] == ["Worktop"] and again["tool"]["shelf_z"] == 458, again
    assert boxes(results[9])["Worktop Tool shelf"] == box["Worktop Tool shelf"]
    assert volume(results[9], "Worktop") == volume(measure, "Worktop")
    assert volume(results[9], "S Top") == volume(measure, "S Top")
    # put back where it stood
    assert boxes(results[9])["S Side L"] == box["S Side L"], boxes(results[9])["S Side L"]


def test_a_tool_too_short_is_refused(approval):
    steps = [plugin(approval, "cabinet", {"name": "S", "width": 900, "depth": 650}), pick("S Top"),
             plugin(approval, "worktop", {"tool": "benchtop", "tool_x": 450, "tool_y": 345, "tool_height": 20})]
    script = ROOT / "dist" / "refused-tool.json"
    script.write_text(json.dumps(flat(steps)), encoding="utf-8")
    done = subprocess.run([CLI, "run", str(script), "--quiet"], capture_output=True, text=True)
    assert done.returncode and "the shelf would be above the worktop's underside" in done.stderr, done.stderr


def test_bolt_holes_for_the_tools_feet(approval):
    # Bolt spacing 400 across and 300 front to back: four 8 mm holes through the tool's shelf,
    # round the tool's middle. One spacing only: a pair.
    tool = {"tool": "benchtop", "tool_width": 640, "tool_depth": 540, "tool_height": 300,
            "tool_x": 450, "tool_y": 345, "tool_clearance": 3, "bolt_x": 400, "bolt_y": 300}
    cabinet = plugin(approval, "cabinet", {"name": "S", "width": 900, "depth": 650, "shelves": 0})
    results = cli([cabinet, pick("S Top"), plugin(approval, "worktop", tool), MEASURE])
    made, measure = results[2]["result"], results[3]
    assert made["tool"]["bolt_holes"] == 4, made["tool"]
    assert cylinders(measure, "Worktop Tool shelf") == 4, cylinders(measure, "Worktop Tool shelf")
    shelf = boxes(measure)["Worktop Tool shelf"]
    whole = (shelf[3] - shelf[0]) * (shelf[4] - shelf[1]) * 18
    assert abs(volume(measure, "Worktop Tool shelf") - (whole - 4 * 3.14159 * 16 * 18)) < 30, volume(measure, "Worktop Tool shelf")
    pair = cli([cabinet, pick("S Top"), plugin(approval, "worktop", {**tool, "bolt_y": 0}), MEASURE])
    assert cylinders(pair[3], "Worktop Tool shelf") == 2
    # in an inch design the holes land in the same place, through the shelf, which is 0.35 mm
    # less deep: a new inch design's cabinet backs are 1/4 in
    inch = cli([{"command": "document.units", "params": {"units": "in"}}, cabinet, pick("S Top"),
                plugin(approval, "worktop", tool), MEASURE])
    assert cylinders(inch[4], "Worktop Tool shelf") == 4, cylinders(inch[4], "Worktop Tool shelf")
    there = boxes(inch[4])["Worktop Tool shelf"]
    assert all(abs(a - b) < 0.36 for a, b in zip(there, shelf)), (there, shelf)


def test_side_wing_on_two_legs(approval):
    # A 600 mm wing past the run's right end: as deep and thick as the top, on two legs to the
    # floor; in an inch design the same.
    cabinet = plugin(approval, "cabinet", {"name": "S", "width": 600, "shelves": 0})
    for units in ("mm", "in"):
        steps = [cabinet, pick("S Top"), plugin(approval, "worktop", {"wing": "right", "wing_length": 600}), MEASURE]
        if units == "in":
            steps.insert(0, {"command": "document.units", "params": {"units": "in"}})
        measure = cli(steps)[-1]
        found = boxes(measure)
        top, side = found["Worktop"], found["Worktop Wing"]
        assert [round(v, 1) for v in side] == [round(v, 1) for v in [top[3], top[1], top[2], top[3] + 600, top[4], top[5]]], side
        for n in (1, 2):
            leg = found[f"Worktop Wing Leg {n}"]
            assert round(leg[2], 1) == round(found["S Side L"][2], 1) and round(leg[5], 1) == round(top[2], 1), leg
            assert round(leg[3], 1) == round(top[3] + 570, 1), leg
    # fold-down: no legs, and driven open (90) it hangs down from the end's lower edge
    fold = {"wing": "right", "wing_length": 400, "wing_support": "fold"}
    drive = lambda value: {"command": "joint.drive", "params": {"joint": "Worktop Wing hinge", "value": value}}  # noqa: E731
    results = cli([cabinet, pick("S Top"), plugin(approval, "worktop", fold), MEASURE, drive(90), MEASURE,
                   drive(45), plugin(approval, "cutlist"), drive(0.1), plugin(approval, "cutlist")])
    flat_box, down = boxes(results[3]), boxes(results[5])
    # half way down, or barely off level, it is still bought at its own size, not its box
    for listed in (results[7], results[9]):
        wing = next(w for w in listed["result"]["worktops"] if w["part"] == "Worktop Wing")
        assert [wing["length"], wing["width"], wing["thickness"]] == [600, 400, 38], wing
    top = flat_box["Worktop"]
    assert "Worktop Wing Leg 1" not in flat_box
    assert [round(v, 1) for v in flat_box["Worktop Wing"]] == [round(v, 1) for v in [top[3], top[1], top[2], top[3] + 400, top[4], top[5]]]
    hung = down["Worktop Wing"]
    assert [round(v, 1) for v in hung] == [round(v, 1) for v in [top[3], top[1], top[2] - 400, top[3] + 38, top[4], top[2]]], hung
    # a wing too short for its legs is refused
    script = ROOT / "dist" / "refused-wing.json"
    script.write_text(json.dumps(flat([cabinet, pick("S Top"),
                                       plugin(approval, "worktop", {"wing": "right", "wing_length": 40})])), encoding="utf-8")
    done = subprocess.run([CLI, "run", str(script), "--quiet"], capture_output=True, text=True)
    assert done.returncode and "wing length must be at least 70 mm" in done.stderr, done.stderr


def test_a_picked_piece_opens_the_worktop_with_its_values(approval):
    # The dialog hook starts the fields at the worktop's (the back overhang too): a run with
    # only the piece picked and the left overhang changed keeps the rest.
    raw = reopen(approval, "Worktop", left_overhang=30)
    results = cli([plugin(approval, "cabinet", {"name": "A"}), pick("A Top"),
                   plugin(approval, "worktop", {"back_overhang": 50, "left_overhang": 10}), MEASURE,
                   pick(), raw, MEASURE, LIST])
    assert boxes(results[3])["Worktop"] == [-310, -320, 720, 300, 330, 758], boxes(results[3])["Worktop"]
    assert results[5]["result"]["replaced"] == ["Worktop"], results[5]
    assert boxes(results[6])["Worktop"] == [-330, -320, 720, 300, 330, 758], boxes(results[6])["Worktop"]
    assert len(worktops(results[7])) == 1


def test_a_picked_base_board_means_the_cabinets_on_that_base(approval):
    results = cli([plugin(approval, "cabinet", {"name": "A"}), pick("A Side L"),
                   plugin(approval, "base", {"name": "Bench"}), pick("Bench Frame front"),
                   plugin(approval, "worktop"), MEASURE])
    assert results[4]["result"]["cabinets"] == ["A"], results[4]
    assert "Worktop" in boxes(results[5])


def test_two_worktops_may_not_share_their_saved_values(approval):
    # `Bench top` and `Bench-top` have the same file name prefix: the second would take over the first's values
    steps = [plugin(approval, "cabinet", {"name": "A"}), select("A Side R"), plugin(approval, "cabinet", {"name": "B", "place": "right"}),
             pick("A Top"), plugin(approval, "worktop", {"name": "Bench top"}),
             pick("B Top"), plugin(approval, "worktop", {"name": "Bench-top"})]
    script = ROOT / "dist" / "refused-shared-name.json"
    script.write_text(json.dumps(flat(steps)), encoding="utf-8")
    done = subprocess.run([CLI, "run", str(script), "--quiet"], capture_output=True, text=True)
    assert done.returncode and "would share its saved values with `Bench top`" in done.stderr, done.stderr


def sketch(name, z, x0, y0, w, d, radius, flip=False):
    """A closed sketch with rounded corners, on a level plane at `z`, `w` by `d` from `x0, y0`.

    The sketch is made before the cabinets, so that its feature id (the pick's `sketch`) is 1:
    the app's feature numbers are global, and the cabinets would take the first ones."""
    return [{"command": "sketch.create", "params": {"name": name, "flip": flip,
                "plane": {"origin": [x0, y0, z], "x_dir": [1, 0, 0], "y_dir": [0, 1, 0]}}},
            {"command": "sketch.rectangle.rounded", "params": {"sketch": name, "p0": [0, 0],
                "p1": [w, d], "radius": radius}},
            {"command": "sketch.finish", "params": {}}]


def test_a_worktop_made_again_without_its_sketch_says_so(approval):
    # the sketch is gone: the top is made again without the cut-out, and says so
    outline = {"type": "sketch_curve", "sketch": 1, "id": "l1"}
    sink = sketch("Sink", 758, -250, -300, 500, 400, 30)
    results = cli([*sink, plugin(approval, "cabinet", {"name": "A"}), pick("A Top"),
                   plugin(approval, "worktop", {"cutout": "sketch", "cutout_sketch": [outline]}),
                   MEASURE,
                   {"command": "timeline.delete", "params": {"feature": 1}},
                   plugin(approval, "worktop", {"name": "Worktop"}), MEASURE,
                   # a base makes the top again: it says so there too
                   pick("A Side L"), plugin(approval, "base", {"name": "Bench"}), MEASURE,
                   # and Apply settings, which makes the base (and the top) again
                   plugin(approval, "rebuild", {"with": "made"})])
    gone = "the cut-out's sketch is gone: made without the cut-out"
    assert volume(results[-8], "Worktop") < 600 * 600 * 38, volume(results[-8], "Worktop")
    made = results[-6]["result"]
    assert made["sketch_gone"] == gone, made
    assert volume(results[-5], "Worktop") == 600 * 600 * 38, volume(results[-5], "Worktop")
    # the base's reply carries the sentence as well
    assert results[-3]["result"]["worktops"] == [{"name": "Worktop", "sketch_gone": gone}], results[-3]
    # and Apply settings', which makes the base (and the top) again
    assert results[-1]["result"]["worktops"] == [{"name": "Worktop", "sketch_gone": gone}], results[-1]


def test_a_sketch_drawn_the_other_way_round_is_cut_down(approval):
    # the sketch's plane the other way round (its normal points down): the cut still goes down
    # through the top, and the volume is the outline's own
    outline = {"type": "sketch_curve", "sketch": 1, "id": "l1"}
    sink = sketch("Sink", 758, -250, 100, 500, 400, 30, flip=True)
    results = cli([*sink, plugin(approval, "cabinet", {"name": "A"}), pick("A Top"),
                   plugin(approval, "worktop", {"cutout": "sketch", "cutout_sketch": [outline]}),
                   MEASURE])
    area = 500 * 400 - (4 - math.pi) * 30 ** 2
    cut = volume(results[-1], "Worktop")
    assert abs((600 * 600 * 38 - cut) - area * 38) < 100, cut


def test_a_line_of_the_worktops_own_edge_is_refused(approval):
    # a sketch drawn on the top's face shows its edges as l1..l4; cutting that profile would take
    # the whole top: refused, naming the fix (#470)
    steps = [plugin(approval, "cabinet", {"name": "A"}), pick("A Top"), plugin(approval, "worktop"),
             {"command": "sketch.create", "params": {"name": "Sink", "plane": {"face": [0, 0, 758]}}},
             {"command": "sketch.rectangle.center", "params": {"center": [0, 0], "corner": [50, 50]}},
             {"command": "sketch.finish", "params": {}},
             {"command": "select.clear", "params": {}},
             plugin(approval, "worktop", {"cutout": "sketch",
                                          "cutout_sketch": [{"type": "sketch_curve", "sketch": "Sink", "id": "l1"}]})]
    script = ROOT / "dist" / "refused-edge.json"
    script.write_text(json.dumps(flat(steps)), encoding="utf-8")
    done = subprocess.run([CLI, "run", str(script), "--quiet"], capture_output=True, text=True)
    assert done.returncode and "pick a line of your own outline, not the worktop's edge" in done.stderr, done.stderr


def test_a_sketch_on_the_floor_plane_cuts_the_top(approval):
    # the sketch far below the top (on XY at 0) cuts it straight down all the same, and only it
    outline = {"type": "sketch_curve", "sketch": 1, "id": "l1"}
    sink = sketch("Sink", 0, -250, -300, 500, 400, 30)
    results = cli([*sink, plugin(approval, "cabinet", {"name": "A"}), pick("A Top"),
                   plugin(approval, "worktop", {"cutout": "sketch", "cutout_sketch": [outline]}), MEASURE])
    area = 500 * 400 - (4 - math.pi) * 30 ** 2
    cut = volume(results[-1], "Worktop")
    assert abs((600 * 600 * 38 - cut) - area * 38) < 100, cut
    assert volume(results[-1], "A Side L") == volume(results[-1], "A Side R")


def test_a_sketch_with_two_profiles_cuts_only_the_picked_one(approval):
    # Two separate closed profiles in one sketch: the app extrudes every profile of the sketch
    # by default, so the cut names the one the picked curve is in — the other stays whole.
    outline = {"type": "sketch_curve", "sketch": 1, "id": "l6"}
    sink = [{"command": "sketch.create", "params": {"name": "Sink",
                "plane": {"origin": [-250, -300, 758], "x_dir": [1, 0, 0], "y_dir": [0, 1, 0]}}},
            {"command": "sketch.rectangle.two_point", "params": {"sketch": "Sink", "p0": [0, 0], "p1": [400, 300]}},
            {"command": "sketch.rectangle.two_point", "params": {"sketch": "Sink", "p0": [0, 400], "p1": [200, 500]}},
            {"command": "sketch.finish", "params": {}}]
    results = cli([*sink, plugin(approval, "cabinet", {"name": "A"}), pick("A Top"),
                   plugin(approval, "worktop", {"cutout": "sketch", "cutout_sketch": [outline]}),
                   MEASURE])
    cut = volume(results[-1], "Worktop")
    # the second profile only, 200 by 100 (the first is 400 by 300)
    assert abs((600 * 600 * 38 - cut) - 200 * 100 * 38) < 100, cut


def test_a_cut_out_from_a_sketch_cuts_the_top_and_follows_its_edits(approval):
    # The kitchen's L: two pieces meeting at the corner (y = -150), a sink outline over it, 500
    # by 400 with 30 mm rounded corners, drawn on the top's face (758).
    outline = {"type": "sketch_curve", "sketch": 1, "id": "l1"}
    sink = sketch("Sink", 758, -440, -300, 400, 300, 30)
    results = cli([*sink, *corner_kitchen(approval),
                   plugin(approval, "worktop", {"cutout": "sketch", "cutout_sketch": [outline]}),
                   MEASURE,
                   # the sketch made 20 % longer: the cut follows it
                   {"command": "sketch.edit", "params": {"sketch": "Sink"}},
                   {"command": "sketch.scale", "params": {"sketch": "Sink", "factor": 1.2, "base": [0, 0],
                    "entities": ["l1", "l2", "l3", "l4", "a1", "a2", "a3", "a4"]}},
                   {"command": "sketch.finish", "params": {}},
                   plugin(approval, "worktop", {"name": "Worktop"}), MEASURE])
    made, measure = results[-7]["result"], results[-6]
    assert made["bodies"] == ["Worktop 1", "Worktop 2"], made
    # the outline's area, its corners rounded
    area = 400 * 300 - (4 - math.pi) * 30 ** 2
    # the two pieces lose the part of the outline in each of them
    one, two = volume(measure, "Worktop 1"), volume(measure, "Worktop 2")
    whole = 2700 * 600 * 38 + 600 * 900 * 38
    assert abs((whole - one - two) - area * 38) < 100, (whole, one, two)
    assert one < 2700 * 600 * 38 and two < 600 * 900 * 38, (one, two)
    # the sketch made longer: the cut follows it
    longer = 480 * 360 - (4 - math.pi) * 36 ** 2
    one, two = volume(results[-1], "Worktop 1"), volume(results[-1], "Worktop 2")
    assert abs((whole - one - two) - longer * 38) < 200, (whole, one, two)


def test_a_cut_out_from_a_sketch_needs_a_line(approval):
    # nothing picked, or a pick that names a sketch but no curve: the plugin's own refusal,
    # not the app's answer about a null sketch
    for field in ([], [{"type": "sketch_curve", "sketch": 1}]):
        steps = [plugin(approval, "cabinet", {"name": "A"}), pick("A Top"),
                 plugin(approval, "worktop", {"cutout": "sketch", "cutout_sketch": field})]
        script = ROOT / "dist" / "refused-sketch.json"
        script.write_text(json.dumps(flat(steps)), encoding="utf-8")
        done = subprocess.run([CLI, "run", str(script), "--quiet"], capture_output=True, text=True)
        assert done.returncode and "pick a line of the cut-out's sketch" in done.stderr, done.stderr


def test_a_cut_out_from_a_sketch_with_a_spline_is_refused(approval):
    # A closed outline with a spline in it: the picked profile holds the spline, so the
    # cut-out is refused. The app's own reply types that curve "spline", which is the
    # word the refusal reads (#368).
    outline = {"type": "sketch_curve", "sketch": 1, "id": "l1"}
    sink = [{"command": "sketch.create", "params": {"name": "Sink",
                "plane": {"origin": [-250, -300, 758], "x_dir": [1, 0, 0], "y_dir": [0, 1, 0]}}},
            {"command": "sketch.spline.control_point", "params": {"points": [[0, 0], [100, 50], [200, 0]]}},
            {"command": "sketch.line", "params": {"points": [[200, 0], [200, 100]], "closed": False}},
            {"command": "sketch.line", "params": {"points": [[200, 100], [0, 100]], "closed": False}},
            {"command": "sketch.line", "params": {"points": [[0, 100], [0, 0]], "closed": False}},
            {"command": "sketch.finish", "params": {}}]
    steps = [*sink, plugin(approval, "cabinet", {"name": "A"}), pick("A Top"),
             plugin(approval, "worktop", {"cutout": "sketch", "cutout_sketch": [outline]})]
    script = ROOT / "dist" / "refused-spline.json"
    script.write_text(json.dumps(flat(steps)), encoding="utf-8")
    done = subprocess.run([CLI, "run", str(script), "--quiet"], capture_output=True, text=True)
    assert done.returncode and "Cut-out: the sketch has a spline; draw the outline with lines and arcs" in done.stderr, done.stderr


def test_a_base_makes_the_worktop_again_with_the_cut_out_from_its_sketch(approval):
    # A with a sink outline over it, on a base: the base makes the top again, and the cut is
    # still there, cut from the sketch as it is now.
    outline = {"type": "sketch_curve", "sketch": 1, "id": "l1"}
    sink = sketch("Sink", 758, -250, -300, 500, 400, 30)
    results = cli([*sink, plugin(approval, "cabinet", {"name": "A"}), pick("A Side L"),
                   plugin(approval, "worktop", {"cutout": "sketch", "cutout_sketch": [outline]}),
                   MEASURE,
                   # the base makes the top again (the cabinets keep their height, so the top
                   # stays where the sketch is)
                   pick("A Side L"), plugin(approval, "base", {"name": "Bench", "keep_height": "yes"}), MEASURE])
    area = 500 * 400 - (4 - math.pi) * 30 ** 2
    cut = volume(results[-4], "Worktop")
    assert abs((600 * 600 * 38 - cut) - area * 38) < 100, cut
    assert volume(results[-1], "Worktop") == cut, volume(results[-1], "Worktop")


# A 2420 x 1200 island over one 1200 wide cabinet, as a torsion box (#380) of 18 mm birch
# plywood, the Worktop dialog's Material (#397).
TORSION = {"name": "Bench", "material": "Birch plywood", "layout": "island", "left_overhang": 610, "right_overhang": 610,
           "front_overhang": 320, "back_overhang": 320, "construction": "torsion"}


def within(x0, y0, x1, y1, z0=738, z1=822):
    """The bodies in a box between the skins of the torsion box on A (its underside at 720)."""
    return {"command": "inspect.measure", "params": {"within": {"min": [x0, y0, z0], "max": [x1, y1, z1]}, "names_only": True}}


def test_a_sketch_drawn_on_the_worktop_survives_making_it_again(approval):
    # #470: the sketch is anchored on the top's body, so the new top goes before it in the
    # history; the top made again is cut by that very sketch
    outline = {"type": "sketch_curve", "sketch": "Sink", "id": "l5"}
    results = cli([plugin(approval, "cabinet", {"name": "A"}), pick("A Top"), plugin(approval, "worktop"), MEASURE,
                   {"command": "sketch.create", "params": {"name": "Sink", "plane": {"face": [0, 0, 758]}}},
                   {"command": "sketch.rectangle.center", "params": {"center": [0, 0], "corner": [50, 50]}},
                   {"command": "sketch.finish", "params": {}},
                   plugin(approval, "worktop", {"name": "Worktop"}), MEASURE,
                   pick("Worktop"), plugin(approval, "worktop", {"cutout": "sketch", "cutout_sketch": [outline]}), MEASURE])
    whole = volume(results[3], "Worktop")
    assert volume(results[-4], "Worktop") == whole, (volume(results[-4], "Worktop"), whole)
    assert abs(whole - volume(results[-1], "Worktop") - 100 * 100 * 38) < 100, (whole, volume(results[-1], "Worktop"))


def test_a_cut_out_set_with_nothing_picked_is_not_dropped(approval):
    # #470: picking the sketch for the Cut-out field leaves no worktop picked; the run made again
    # by name must still take the dialog's cut-out, not only what the top remembers
    outline = {"type": "sketch_curve", "sketch": "Sink", "id": "l5"}
    results = cli([plugin(approval, "cabinet", {"name": "A"}), pick("A Top"), plugin(approval, "worktop"), MEASURE,
                   {"command": "sketch.create", "params": {"name": "Sink", "plane": {"face": [0, 0, 758]}}},
                   {"command": "sketch.rectangle.center", "params": {"center": [0, 0], "corner": [50, 50]}},
                   {"command": "sketch.finish", "params": {}},
                   {"command": "select.clear", "params": {}},
                   plugin(approval, "worktop", {"cutout": "sketch", "cutout_sketch": [outline]}), MEASURE])
    assert abs(volume(results[3], "Worktop") - volume(results[-1], "Worktop") - 100 * 100 * 38) < 100, \
        (volume(results[3], "Worktop"), volume(results[-1], "Worktop"))


def test_a_torsion_box_gets_a_sketch_cut_out_through_its_top_skin(approval):
    # the sink outline (500 by 400, 30 mm corners) cut out of the top skin only, as the
    # rectangular cut-out is: the top is at 840
    outline = {"type": "sketch_curve", "sketch": 1, "id": "l1"}
    sink = sketch("Sink", 840, -250, -200, 500, 400, 30)
    results = cli([*sink, plugin(approval, "cabinet", {"name": "A", "width": 1200}), pick("A Top"),
                   plugin(approval, "worktop", {**TORSION, "cutout": "sketch", "cutout_sketch": [outline]}), MEASURE])
    measure = results[-1]
    area = 500 * 400 - (4 - math.pi) * 30 ** 2
    # the skins alike but for the dowel holes of the frame: the top lost the outline's area
    lost = volume(measure, "Bench box Bottom") - volume(measure, "Bench box Top")
    assert abs(lost - area * 18) < 5000, (lost, area * 18)


def test_a_torsion_box_ignores_screws_on_hidden_sides(approval):
    # The frame boards have no side a neighbour hides: with the box ticked a torsion box of 40 mm
    # panels is built as before, not refused for 50 mm screws it never uses (#469).
    results = designed(approval, {"joints": "pocket", "screw_hidden": True, "thickness": 40}, [
        plugin(approval, "cabinet", {"name": "A", "width": 1200}), pick("A Top"),
        plugin(approval, "worktop", TORSION), MEASURE])
    assert results[2]["result"]["construction"] == "torsion", results[2]
    assert "Bench box Top" in boxes(results[3])


def test_a_torsion_box_bench_top(approval):
    saved = ROOT / "dist" / "worktop-torsion.sc"
    # the dog holes' columns (x) and rows (y) on the 96 mm grid, 70 mm in from the edges
    columns = [-1210 + 106 + 96 * i for i in range(24)]
    rows = [-600 + 72 + 96 * j for j in range(12)]
    results = cli([plugin(approval, "cabinet", {"name": "A", "width": 1200}), pick("A Top"),
                   plugin(approval, "worktop", {**TORSION, "dog_holes": "all", "openings": "front"}), MEASURE,
                   plugin(approval, "cutlist"),
                   *[within(x - 10, -600, x + 10, 600) for x in columns],
                   *[within(-1210, y - 10, 1210, y + 10) for y in rows]], "--save", str(saved))
    made, measure, listed = results[2]["result"], results[3], results[4]["result"]
    box = boxes(measure)
    parts = [b for b in box if b.startswith("Bench box ")]
    # 2 skins, 4 frame boards, 6 compartments along (5 ribs front to back) and 3 across (2 ribs
    # from side to side, an egg-crate), each rib midway between two hole rows: a cabinet where
    # a solid top would be, its top at 840
    assert len(parts) == 2 + 4 + 5 + 2 and made["construction"] == "torsion", (len(parts), made)
    assert box["Bench box Top"] == [-1210, -600, 822, 1210, 600, 840], box["Bench box Top"]
    assert box["Bench box Bottom"] == [-1210, -600, 720, 1210, 600, 738], box["Bench box Bottom"]
    assert box["Bench box Side L"] == [-1210, -600, 738, -1192, 600, 822], box["Bench box Side L"]
    assert box["Bench box Front"] == [-1192, -600, 738, 1192, -582, 822], box["Bench box Front"]
    assert box["Bench box Back"] == [-1192, 582, 738, 1192, 600, 822], box["Bench box Back"]
    assert box["Bench box Divider 1"] == [-777, -582, 738, -759, 582, 822], box["Bench box Divider 1"]
    assert box["Bench box Divider 5"] == [759, -582, 738, 777, 582, 822], box["Bench box Divider 5"]
    assert box["Bench box Cross divider 1"] == [-1192, -201, 738, 1192, -183, 822], box["Bench box Cross divider 1"]
    assert made["dog_holes"] == 288, made
    # dog holes through the top skin only, none over a rib: a column of holes meets no rib
    # front to back, a row no rib across
    for result in results[5:5 + 24]:
        names = {b["name"] for b in result["bodies"]}
        assert not any(" Divider " in n and "Cross" not in n for n in names), names
    for result in results[5 + 24:]:
        names = {b["name"] for b in result["bodies"]}
        assert not any("Cross divider" in n for n in names), names
    # one rounded slot per cell in the front: 2 cells 415 wide inside, 4 of 366, each slot the
    # cell less the 20 mm margin each side, 44 high with round ends; the back has none (it has a
    # few more fastener holes, on the stretches the front's slots take, so within 1 %)
    slot = lambda w: (w - 40 - 44) * 44 + math.pi * 22 ** 2
    slots = 2 * slot(415) + 4 * slot(366)
    gone = volume(measure, "Bench box Back") - volume(measure, "Bench box Front")
    assert abs(gone - slots * 18) < 0.01 * slots * 18, (gone, slots * 18)
    # the boards on the worktop material's sheets, the ribs of one length counted together
    laid = [p["part"] for layout in listed["layouts"] for p in layout["parts"]]
    assert "Bench box Top" in laid and "Bench box Cross divider 2" in laid and listed["worktops"] == [], laid
    assert {layout["material"] for layout in listed["layouts"]} == {"Birch plywood"}, listed["layouts"]
    assert {b["name"]: b["material"] for b in measure["bodies"]}["Bench box Top"] == "Birch plywood"


def test_a_torsion_box_made_again_from_a_rib(approval):
    results = cli([plugin(approval, "cabinet", {"name": "A", "width": 1200}), pick("A Top"),
                   plugin(approval, "worktop", TORSION),
                   # opened on a rib: its values (the dialog shows Torsion box, so the count with
                   # it), fewer compartments
                   pick("Bench box Divider 3"),
                   reopen(approval, "Bench box Divider 3", construction="torsion", compartments=4), MEASURE, LIST])
    first, again, measure = results[2]["result"], results[4]["result"], results[5]
    assert len(first["ribs"][0]["along"]) == 5, first["ribs"]
    assert again["ribs"][0]["along"] == [609.5, 1210, 1810.5] and again["replaced"] == ["Bench"], again
    assert again["construction"] == "torsion" and again["thickness"] == 120, again
    dividers = [b for b in boxes(measure) if b.startswith("Bench box Divider ")]
    assert len(dividers) == 3, dividers
    names = [c["name"] for c in results[6]["components"]]
    assert names.count("Bench") == 1 and names.count("Bench box") == 1, names


def materials(measure, prefix):
    """The material of each body whose name starts with `prefix`."""
    return {b["name"]: b["material"] for b in measure["bodies"] if b["name"].startswith(prefix)}


def test_material_on_a_torsion_box_kept_by_apply_settings(approval):
    # Oak, the Worktop dialog's default, is refused for a torsion box (#397)
    oak = refused([plugin(approval, "cabinet", {"name": "A", "width": 1200}), pick("A Top"),
                   plugin(approval, "worktop", {**TORSION, "material": "Oak"})])
    assert "choose Birch plywood, MDF or White melamine as Material" in oak, oak
    # Material, All of it, from one rib: every board of the box; then one board alone; Apply
    # settings makes the worktop again and keeps both
    results = cli([plugin(approval, "cabinet", {"name": "A", "width": 1200}), pick("A Top"),
                   plugin(approval, "worktop", TORSION),
                   pick("Bench box Divider 3"), plugin(approval, "material", {"material": "MDF", "scope": "cabinet"}),
                   pick("Bench box Front"), plugin(approval, "material", {"material": "White melamine", "scope": "parts"}),
                   MEASURE, plugin(approval, "rebuild", {"with": "settings"}), MEASURE])
    first, made, after = materials(results[7], "Bench box "), results[8]["result"], materials(results[9], "Bench box ")
    assert first["Bench box Front"] == "White melamine" and first["Bench box Top"] == "MDF", first
    assert set(first.values()) == {"MDF", "White melamine"}, first
    assert "Bench" in made["applied"], made
    assert after == first, after


def test_material_on_a_solid_worktop_kept_when_made_again(approval):
    results = cli([plugin(approval, "cabinet", {"name": "A"}), pick("A Top"), plugin(approval, "worktop"),
                   pick("Worktop"), plugin(approval, "material", {"material": "MDF", "scope": "cabinet"}),
                   MEASURE, pick("Worktop"), reopen(approval, "Worktop"), MEASURE])
    assert materials(results[5], "Worktop")["Worktop"] == "MDF", materials(results[5], "Worktop")
    # run again from its piece: the dialog starts at MDF, which it now remembers
    assert materials(results[8], "Worktop")["Worktop"] == "MDF", materials(results[8], "Worktop")


def test_own_board_on_a_torsion_box_kept_after_it_is_removed_from_the_list(approval):
    # #416: the box front in the user's Walnut; a cut list keeps Walnut in the design's
    # snapshot; Walnut is then removed from the user's list, and Apply settings still keeps it
    walnut = {"name": "Walnut", "thickness": 18, "sheet_length": 2500, "sheet_width": 1250,
              "price": 180, "grain": True}
    with own_settings():
        results = cli([plugin(approval, "material-item", walnut),
                       plugin(approval, "cabinet", {"name": "A", "width": 1200}), pick("A Top"),
                       plugin(approval, "worktop", TORSION),
                       pick("Bench box Front"), plugin(approval, "material", {"material": "Walnut", "scope": "parts"}),
                       plugin(approval, "cutlist", {}),
                       plugin(approval, "materials", {"item": "Walnut 18", "action": "remove"}),
                       plugin(approval, "rebuild", {"with": "settings"}), MEASURE])
    assert "Bench" in results[8]["result"]["applied"], results[8]
    assert materials(results[9], "Bench box ")["Bench box Front"] == "Walnut", materials(results[9], "Bench box ")


def test_openings_tunnel_through_the_ribs(approval):
    # Front and sides: each front slot goes on through the cross dividers behind it, the back
    # stays closed; each side slot through both sides and every divider. The slots' round ends
    # (22 mm radius) line up: the same axes in each board.
    def ends(result, axis):
        """The (across, up) of each slot end's axis, round to the mm, in a model.faces reply."""
        found = set()
        for face in result["faces"]:
            c = face.get("cylinder")
            if c and abs(c["radius"] - 22) < 0.01 and abs(abs(c["axis"][axis]) - 1) < 1e-6:
                o = c["origin"]
                found.add((round(o[1 - axis]), round(o[2])))
        return found
    results = cli([plugin(approval, "cabinet", {"name": "A", "width": 1200}), pick("A Top"),
                   plugin(approval, "worktop", {**TORSION, "dog_holes": "all", "openings": "fs"}), MEASURE,
                   faces("Bench box Front"), faces("Bench box Cross divider 1"), faces("Bench box Back"),
                   faces("Bench box Side L"), faces("Bench box Divider 2")])
    front, cross, back = ends(results[4], 1), ends(results[5], 1), ends(results[6], 1)
    assert len(front) == 12 and cross == front and not back, (front, cross, back)
    side, divider = ends(results[7], 0), ends(results[8], 0)
    assert len(side) == 6 and divider == side, (side, divider)


def test_the_ribs_are_an_egg_crate(approval):
    # where a cross divider crosses a divider each is notched half way, a board and 0.5 mm wide:
    # the divider from its bottom edge, the cross divider from its top (box from 738 to 822)
    def notch(result, axis):
        """The planes across `axis` (0 x, 1 y) of a board's notches: (position, middle height)."""
        found = []
        for face in result["faces"]:
            n = face.get("plane_normal")
            if n and abs(abs(n[axis]) - 1) < 1e-6:
                found.append((round(face["centroid"][axis], 2), round(face["centroid"][2], 1)))
        return found
    results = cli([plugin(approval, "cabinet", {"name": "A", "width": 1200}), pick("A Top"),
                   plugin(approval, "worktop", {**TORSION, "dog_holes": "all"}),
                   faces("Bench box Divider 2"), faces("Bench box Cross divider 1")])
    # cross divider 1 at 408 from the front (y -192), divider 2 at 826 from the left (x -384)
    divider = [f for f in notch(results[3], 1) if -210 < f[0] < -170]
    assert sorted(divider) == [(-201.25, 759.0), (-182.75, 759.0)], divider
    cross = [f for f in notch(results[4], 0) if -400 < f[0] < -360]
    assert sorted(cross) == [(-393.25, 801.0), (-374.75, 801.0)], cross


def test_dog_holes_of_another_size_and_spacing(approval):
    # 3/4 in holes on a 4 in grid in an inch design: the holes measure 19.05 mm across, their
    # centres 101.6 mm apart along and across
    results = cli([{"command": "document.units", "params": {"units": "in"}},
                   plugin(approval, "cabinet", {"name": "A", "width": 1200}), pick("A Top"),
                   plugin(approval, "worktop", {"dog_holes": "all", "dog_d": 0.75 * 25.4, "dog_spacing": 4 * 25.4,
                                                "front_overhang": 1.5 * 25.4, "thickness": 1.5 * 25.4, "stock_depth": 24 * 25.4,
                                                "stock_length": 120 * 25.4}),
                   faces("Worktop")])
    made, found = results[3]["result"], results[4]["faces"]
    holes = [f["cylinder"] for f in found if f.get("cylinder")]
    assert holes and all(abs(h["radius"] - 9.525) < 1e-3 for h in holes), holes[:2]
    xs = sorted({round(h["origin"][0], 3) for h in holes})
    ys = sorted({round(h["origin"][1], 3) for h in holes})
    assert all(abs(b - a - 101.6) < 1e-3 for a, b in zip(xs, xs[1:])), xs
    assert all(abs(b - a - 101.6) < 1e-3 for a, b in zip(ys, ys[1:])), ys
    assert made["dog_holes"] == len(xs) * len(ys), (made["dog_holes"], len(xs), len(ys))


def test_keep_overall_height_with_a_base_in_either_order(approval):
    # #421: A, 900 tall, a 100 mm riser keeping the overall height and a 38 mm worktop with
    # Keep overall height: base then worktop, or worktop then base, end the same (A 762 tall,
    # its top at 862, the worktop's at 900). The base deleted, A keeps the worktop's part;
    # the worktop run again with No gives it back.
    a = plugin(approval, "cabinet", {"name": "A", "width": 600, "height": 900, "shelves": 0, "doors": 0})
    riser = plugin(approval, "base", {"name": "Bench", "under": "none", "frame_height": 100})
    top = plugin(approval, "worktop", {"front_overhang": 0, "keep_height": "yes"})
    first_base = designed(approval, NONE, [a, pick("A Side L"), riser, pick("A Side L"), top, MEASURE])
    results = designed(approval, NONE, [
        a, pick("A Side L"), top, MEASURE, pick("A Side L"), riser, MEASURE,
        {"command": "component.delete", "params": {"component": "Bench"}},
        plugin(approval, "rebuild", {}), MEASURE,
        reopen(approval, "Worktop", keep_height="no"), MEASURE])
    box = boxes(results[3])
    assert box["A Side L"][2] == 0 and box["A Side L"][5] == 862, box["A Side L"]
    assert box["Worktop"][2] == 862 and box["Worktop"][5] == 900, box["Worktop"]
    for box in (boxes(first_base[5]), boxes(results[6])):
        assert box["A Side L"][2] == 100 and box["A Side L"][5] == 862, box["A Side L"]
        assert box["Worktop"][2] == 862 and box["Worktop"][5] == 900, box["Worktop"]
    # the base gone: A keeps the worktop's part, 862 tall, where it stands
    side = boxes(results[9])["A Side L"]
    assert side[5] - side[2] == 862, side
    # run again with No: A 900 tall again, the worktop on it
    box = boxes(results[11])
    assert box["A Side L"][5] - box["A Side L"][2] == 900, box["A Side L"]
    assert box["Worktop"][2] == box["A Side L"][5], (box["A Side L"], box["Worktop"])


def test_keep_overall_height_under_a_torsion_box(approval):
    # #421: a torsion box takes its box height (120 mm) off the cabinet: its top stays at 720
    results = cli([plugin(approval, "cabinet", {"name": "A", "width": 1200}), pick("A Top"),
                   plugin(approval, "worktop", {**TORSION, "keep_height": "yes"}), MEASURE])
    box = boxes(results[3])
    assert box["A Side L"][5] == 600 and box["Bench box Top"][5] == 720, (box["A Side L"], box["Bench box Top"])


def test_keep_overall_height_names_what_the_cabinets_would_lose(approval):
    # #421: a fillet the user put on A's door would be lost when Worktop builds A again lower:
    # refused, naming it, as Base and Apply settings do
    error = refused([
        plugin(approval, "cabinet", {"name": "A", "doors": 2}),
        {"command": "component.activate", "params": {"component": "A"}},
        {"command": "solid.fillet", "params": {"body": "A Door L", "radius": "5 mm", "name": "Fillet 1",
                                               "edges": [{"body": "A Door L", "index": 1}]}},
        {"command": "component.activate", "params": {"component": "Untitled"}},
        pick("A Top"), plugin(approval, "worktop", {"keep_height": "yes"})])
    assert error.removeprefix("Woodwork: ") == (
        "Worktop would lose what Woodwork did not make: `A`: features `Fillet 1`. Move them out "
        "of the cabinets first, or run Apply settings with Rebuild anyway."), error


def test_an_old_worktop_run_from_its_dialog_keeps_the_heights(approval):
    # #421: a worktop made before Keep overall height (its metadata without the field), then a
    # riser that keeps it, which takes the worktop's 38 mm off A too: run from its dialog with
    # only an overhang changed and the field at its default No, the run keeps it as it applied,
    # says so, and A's top stays at 862
    saved = ROOT / "dist" / "worktop-old.sc"
    a = plugin(approval, "cabinet", {"name": "A", "width": 600, "height": 900, "shelves": 0, "doors": 0})
    made = designed(approval, NONE, [a, pick("A Side L"), plugin(approval, "worktop", {"front_overhang": 0}),
                                     {"command": "component.metadata", "params": {"component": "Worktop"}}],
                    "--save", str(saved))
    key = "io.github.tomasdjo.woodwork"
    blob = made[3]["metadata"][key]
    del blob["params"]["keep_height"]
    results = cli([{"command": "component.metadata.set", "params": {"component": "Worktop", "values": {key: blob}}},
                   pick("A Side L"), plugin(approval, "base", {"name": "Bench", "under": "none", "frame_height": 100}),
                   MEASURE, reopen(approval, "Worktop", front_overhang=10, keep_height="no"), MEASURE], "--in", str(saved))
    for i in (3, 5):
        box = boxes(results[i])
        assert box["A Side L"][5] == 862 and box["Worktop"][5] == 900, (i, box["A Side L"], box["Worktop"])
    assert "Keep overall height is Yes" in results[4]["result"]["message"], results[4]


def test_a_deleted_worktop_gives_its_part_back(approval):
    # #421: the worktop and the base deleted, Apply settings gives A all its 900 back
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "A", "width": 600, "height": 900, "shelves": 0, "doors": 0}),
        pick("A Side L"), plugin(approval, "worktop", {"front_overhang": 0, "keep_height": "yes"}),
        pick("A Side L"), plugin(approval, "base", {"name": "Bench", "under": "none", "frame_height": 100}),
        MEASURE,
        {"command": "component.delete", "params": {"component": "Worktop"}},
        {"command": "component.delete", "params": {"component": "Bench"}},
        plugin(approval, "rebuild", {}), MEASURE])
    side = boxes(results[5])["A Side L"]
    assert side[5] - side[2] == 762, side
    side = boxes(results[9])["A Side L"]
    assert side[5] - side[2] == 900, side


def test_other_cabinets_get_their_own_worktop(approval):
    # #486: a top each side of a cooktop. A second run over other cabinets adds a worktop; a run
    # over a worktop's own cabinets makes that one again.
    results = cli([plugin(approval, "cabinet", {"name": "A"}), plugin(approval, "cabinet", {"name": "B"}),
                   unground("B"), move("B", 1200),
                   pick("A Top"), plugin(approval, "worktop"),
                   pick("B Top"), plugin(approval, "worktop"), MEASURE, LIST,
                   pick("B Top"), plugin(approval, "worktop", {"left_overhang": 10}), MEASURE,
                   pick("A Top"), plugin(approval, "worktop"),
                   # both picked: one top over them takes the two's place
                   pick("A Top", "B Top"), plugin(approval, "worktop"), MEASURE])
    second = results[7]["result"]
    assert second["name"] == "Worktop B" and "replaced" not in second, second
    box = boxes(results[8])
    assert box["Worktop"] == [-300, -320, 720, 300, 280, 758], box
    assert box["Worktop B"] == [900, -320, 720, 1500, 280, 758], box
    again = results[11]["result"]
    assert again["name"] == "Worktop B" and again["replaced"] == ["Worktop B"], again
    assert boxes(results[12])["Worktop B"][0] == 890, boxes(results[12])
    assert results[14]["result"]["replaced"] == ["Worktop"], results[14]
    both = results[16]["result"]
    assert both["name"] == "Worktop" and both["replaced"] == ["Worktop", "Worktop B"], both
    assert "Worktop B" not in boxes(results[17]), boxes(results[17])


def test_a_piece_picked_leaves_another_worktop_over_its_cabinet(approval):
    # #486: Worktop over A and B, Bench over A too. Worktop changed from its piece alone: Bench stays
    results = cli([plugin(approval, "cabinet", {"name": "A"}), plugin(approval, "cabinet", {"name": "B"}),
                   unground("B"), move("B", 1200),
                   pick("A Top", "B Top"), plugin(approval, "worktop"),
                   pick("A Top"), plugin(approval, "worktop", {"name": "Bench"}),
                   pick(), reopen(approval, "Worktop", left_overhang=30), MEASURE])
    made = results[9]["result"]
    assert made["replaced"] == ["Worktop"] and made["cabinets"] == ["A", "B"], made
    box = boxes(results[10])
    assert box["Worktop"][0] == -330 and "Bench" in box, box
