"""Top Rails (#282): two rails instead of a top, otherwise a standard cabinet."""
from helpers import *


def test_rails_instead_of_a_top(approval):
    # 600 x 720 x 560, a grooved back (12 mm from the rear, 6 thick: the shelves' depth ends at
    # y = 280 - 18 = 262). No top: a front rail flush at the front, a back rail in front of the
    # back, 100 deep, their top faces at 720. Two doors that turn; confirmat screws into the
    # rails, chosen by Edit. An Edit adds a shelf, as on any cabinet.
    results = designed(approval, NONE, [plugin(approval, "cabinet", {"name": "S", "top": "rails", "doors": 2, "shelves": 0}), MEASURE,
                   select("S Side L"), plugin(approval, "edit", {"joints": "confirmat"}), drive("S Door L hinge", 90),
                   MEASURE, plugin(approval, "cutlist"), select("S Side L"), plugin(approval, "edit", {"doors": 1, "shelves": 1}), MEASURE,
                   {"command": "component.metadata", "params": {"component": "S"}}],
                  "--save", str(ROOT / "dist" / "rails.sc"))
    box = boxes(results[1])
    assert "S Top" not in box, sorted(box)
    assert box["S Rail front"] == [-282, -280, 702, 282, -180, 720], box["S Rail front"]
    assert box["S Rail back"] == [-282, 162, 702, 282, 262, 720], box["S Rail back"]
    assert box["S Door L"][5] == 718, box["S Door L"]
    assert boxes(results[5])["S Door L"][1] < -500  # turned out on its hinge
    # 3 screws a joint at the bottom, one in each rail
    assert cylinders(results[5], "S Rail front") == 2 and cylinders(results[5], "S Rail back") == 2
    assert cylinders(results[5], "S Bottom") == 6
    # the cut list counts the rails' screws too: 2 x 3 into the bottom, 2 x 2 into the rails
    hardware = {h["item"]: h["qty"] for h in results[6]["result"]["hardware"]}
    assert hardware["Confirmat screw, 7 x 50 mm"] == 6 + 4, hardware
    # Edit keeps the rails, drills them again, and the shelf comes as on any cabinet
    box = boxes(results[9])
    assert "S Top" not in box and "S Door" in box and "S Shelf 1" in box, sorted(box)
    assert cylinders(results[9], "S Rail back") == 2
    assert results[10]["metadata"]["io.github.tomasdjo.woodwork"]["params"]["top"] == "rails"


def test_drawer_inside_on_rails(approval):
    # #282: drawers sized by their inside, on rails, get the same boxes as under a top: 500 x 450
    # inside each. Top Auto: rails on a floor cabinet, a top on one with a wall mount.
    sized = {"drawers": 3, "sizing": "drawer", "drawer_width": 500, "drawer_depth": 450, "place": "origin"}
    results = designed(approval, NONE, [plugin(approval, "cabinet", {**sized, "name": "R", "top": "rails"}),
                   plugin(approval, "cabinet", {**sized, "name": "F", "top": "full"}),
                   plugin(approval, "cabinet", {"name": "A", "top": "auto", "place": "origin"}),
                   plugin(approval, "cabinet", {"name": "W", "top": "auto", "wall_mount": "cleat", "back": "groove",
                                                "place": "origin"}), MEASURE])
    box = boxes(results[4])
    assert "R Top" not in box and "R Rail front" in box and "F Top" in box, sorted(box)
    for part in ("Drawer 1 Left", "Drawer 1 Right", "Drawer 1 Box back", "Drawer 3 Front", "Side R"):
        assert box[f"R {part}"] == box[f"F {part}"], part
    left, right, back = box["R Drawer 1 Left"], box["R Drawer 1 Right"], box["R Drawer 1 Box back"]
    assert round(right[0] - left[3], 3) == 500 and round(back[1] - left[1], 3) == 450 + 12, (left, right, back)
    assert "A Top" not in box and "A Rail back" in box and "W Top" in box, sorted(box)


def test_back_rails_instead_of_a_back_panel(approval):
    # #306: two upright 100 mm rails at the back instead of a back panel: no Back body, the
    # shelves stop in front of them (542 deep), the rails' rear faces flush with the sides' back
    # edges. With top rails as well, the upright rail is the top back rail: three rails in all.
    results = designed(approval, NONE, [plugin(approval, "cabinet", {"name": "S", "back": "rails"}), MEASURE,
                                         plugin(approval, "cabinet", {"name": "T", "back": "rails", "top": "rails",
                                                                      "place": "origin"}), MEASURE,
                                         select("S Side R"),
                                         plugin(approval, "cabinet", {"name": "N", "back": "rails", "place": "right"}),
                                         MEASURE, plugin(approval, "cutlist", {})])
    box = boxes(results[1])
    assert "S Back" not in box and "S Back groove" not in box, sorted(box)
    assert box["S Rail back top"] == [-282, 262, 602, 282, 280, 702], box["S Rail back top"]
    assert box["S Rail back bottom"] == [-282, 262, 18, 282, 280, 118], box["S Rail back bottom"]
    # the shelves stop in front of the rails: 560 - 18 = 542
    assert box["S Shelf 1"][1] == -280 and box["S Shelf 1"][4] == 262, box["S Shelf 1"]
    # with top rails the upright rail is the top back rail: no flat one, and its top face at
    # the cabinet's height
    box = boxes(results[3])
    assert "T Rail back" not in box, sorted(box)
    assert box["T Rail back top"] == [-282, 262, 620, 282, 280, 720], box["T Rail back top"]
    assert box["T Rail back bottom"] == [-282, 262, 18, 282, 280, 118], box["T Rail back bottom"]
    assert box["T Rail front"] == [-282, -280, 702, 282, -180, 720], box["T Rail front"]
    # a cabinet right of it: the seats are the sides' back corners, and they still link the two
    assert results[5]["result"]["linked"] is True, results[5]["result"]
    assert boxes(results[6])["N Side L"][0] == 300, boxes(results[6])["N Side L"]
    # the cut list: the two rails, and no back panel
    parts = {name: p for p in results[7]["result"]["parts"] for name in p["parts"]}
    assert "S Back" not in parts, sorted(parts)
    for name in ("S Rail back top", "S Rail back bottom"):
        assert (parts[name]["length"], parts[name]["width"], parts[name]["thickness"]) == (564.0, 100.0, 18.0), parts[name]


def test_the_back_rails_in_a_dado_and_with_finger_joints(approval):
    # #306: in a dado the back rail reaches into the sides by the dado depth (6 mm), as the top
    # rails do: 564 + 2 x 6 = 576 wide, centred, its ends in the sides' grooves. With finger
    # joints it is butted (a finger joint in the middle of a side would be a closed mortise):
    # 564 wide, flush with the sides' inner faces and inside the cabinet. The joinery is a
    # Woodwork setting, so the second cabinet is made after it is changed.
    results = designed(approval, {"joints": "dado", "joints_inner": "none"}, [
        plugin(approval, "cabinet", {"name": "D", "back": "rails"}), MEASURE,
        setting(approval, {"joints": "finger"}),
        plugin(approval, "cabinet", {"name": "F", "back": "rails", "place": "origin"}), MEASURE])
    box = boxes(results[1])
    assert box["D Rail back top"] == [-288, 262, 602, 288, 280, 702], box["D Rail back top"]
    # the rail's ends are 6 mm inside the sides' inner faces, in their grooves
    assert box["D Side L"][3] == -282 and box["D Side R"][0] == 282, (box["D Side L"], box["D Side R"])
    box = boxes(results[3])
    assert box["F Rail back top"] == [-282, 262, 602, 282, 280, 702], box["F Rail back top"]
    assert box["F Side L"][3] == -282 and box["F Side R"][0] == 282, (box["F Side L"], box["F Side R"])


def test_a_thick_frame_screws_the_back_rail_too(approval):
    # #304: the count of the frame screws is the frame's, not the rails': the frame board's
    # middle line must fall inside the back rail, and with the default boards that needs a
    # frame over 45 mm thick — a timber frame is 48 by default. The cabinet is then screwed
    # down at the front and at the back.
    results = designed(approval, NONE, [plugin(approval, "cabinet", {"name": "D", "drawers": 3, "bottom": "rails",
                                                                      "plinth": "no"}),
                                         pick("D Side L"),
                                         plugin(approval, "base", {"name": "Bench", "frame_material": "timber"}),
                                         MEASURE])
    assert results[2]["result"]["screws"] == 4, results[2]["result"]
    assert cylinders(results[3], "D Rail bottom front") == 2, results[3]
    assert cylinders(results[3], "D Rail bottom back") == 2, results[3]


def test_bottom_rails_instead_of_a_bottom_board(approval):
    # #304: two 100 mm rails at the bottom, front and back, instead of a bottom board, on a
    # cabinet with only drawers. The drawers are as they are with a full bottom.
    results = designed(approval, NONE, [plugin(approval, "cabinet", {"name": "D", "drawers": 3, "bottom": "rails",
                                                                      "plinth": "no"}), MEASURE,
                                         plugin(approval, "cabinet", {"name": "F", "drawers": 3, "plinth": "no"}), MEASURE,
                                         plugin(approval, "cutlist", {})])
    box = boxes(results[1])
    assert "D Bottom" not in box, sorted(box)
    assert box["D Rail bottom front"] == [-282, -280, 0, 282, -180, 18], box["D Rail bottom front"]
    # the back one ends where the shelves' depth ends: 542 - 100 = 442
    assert box["D Rail bottom back"] == [-282, 162, 0, 282, 262, 18], box["D Rail bottom back"]
    # the drawers are as they are with a full bottom
    full = boxes(results[3])
    for part in ("Drawer 1 Left", "Drawer 3 Front", "Drawer 1 Box back"):
        assert box[f"D {part}"] == full[f"F {part}"], part
    # the cut list: the two rails, and no bottom board
    parts = {name: p for p in results[4]["result"]["parts"] for name in p["parts"]}
    assert "D Bottom" not in parts, sorted(parts)
    for name in ("D Rail bottom front", "D Rail bottom back"):
        assert (parts[name]["length"], parts[name]["width"], parts[name]["thickness"]) == (564.0, 100.0, 18.0), parts[name]


def test_edit_switches_the_rails(approval):
    # Edit can switch a cabinet to or from the bottom rails and the back rails: the boards are
    # made again. Drawers is sent with the change: the app wants the value of the field the
    # bottom's is shown by.
    results = designed(approval, NONE, [plugin(approval, "cabinet", {"name": "D", "drawers": 3, "plinth": "no"}),
                                         select("D Side L"),
                                         plugin(approval, "edit", {"bottom": "rails", "drawers": 3}), MEASURE,
                                         select("D Side L"),
                                         plugin(approval, "edit", {"bottom": "full", "back": "rails", "drawers": 3}), MEASURE])
    box = boxes(results[3])
    assert "D Bottom" not in box and "D Rail bottom front" in box, sorted(box)
    box = boxes(results[6])
    assert "D Bottom" in box and "D Back" not in box and "D Rail back top" in box, sorted(box)


def test_only_the_front_bottom_rail_is_screwed_to_the_base(approval):
    # #304: the frame screws go down through the bottom rails, as through a bottom board — but
    # only two of them, not the four a full bottom gets: the back rail ends where the shelves'
    # depth ends (542 mm from the front, at the front face of the base's back board), so the
    # board's middle line, where base::screws puts the screw, is past the rail's end. That is
    # the default (an 18 mm frame): what decides it is the frame's thickness against the rail's
    # end, so a frame over 45 mm thick with the default boards — a timber frame is 48 by
    # default — brings the middle line inside the rail, and the cabinet is screwed down at the
    # back as well. The rails' places are the specs', so this is not a mistake.
    results = designed(approval, NONE, [plugin(approval, "cabinet", {"name": "D", "drawers": 3, "bottom": "rails",
                                                                      "plinth": "no"}),
                                         pick("D Side L"), plugin(approval, "base", {"name": "Bench"}), MEASURE,
                                         plugin(approval, "cutlist", {})])
    assert results[2]["result"]["screws"] == 2, results[2]["result"]
    assert cylinders(results[3], "D Rail bottom front") == 2, results[3]
    # the back rail gets none: the board's middle line is past its end
    assert cylinders(results[3], "D Rail bottom back") == 0, results[3]
    hardware = {h["item"]: h["qty"] for h in results[4]["result"]["hardware"]}
    assert hardware.get("Frame screw, 4 x 50 mm") == 2, hardware
    # the holes are where the frame's front board is under the rail
    front = boxes(results[3])["Bench Frame front"]
    assert front[1] == -280 and front[4] == -262, front


def test_a_base_made_again_moves_the_screws_in_the_bottom_rails(approval):
    # #304: a screw's name holds where it is, so a frame made again with other sizes finds its
    # old holes stale and deletes them before it cuts the new ones. The bottom rails take the
    # screws as the bottom board does, so their old holes must go the same way: a rail's name
    # is not `Name Bottom` but `Name Rail bottom front` (or `... back`).
    results = designed(approval, NONE, [plugin(approval, "cabinet", {"name": "D", "drawers": 3, "bottom": "rails",
                                                                      "plinth": "no"}),
                                         pick("D Side L"), plugin(approval, "base", {"name": "Bench"}), MEASURE,
                                         plugin(approval, "base", {"name": "Bench", "frame_material": "timber"}),
                                         MEASURE, plugin(approval, "cutlist", {})])
    # the 18 mm board frame reaches the front rail only: two screws through it
    assert results[2]["result"]["screws"] == 2, results[2]["result"]
    assert cylinders(results[3], "D Rail bottom front") == 2, results[3]
    # the 48 mm timber frame moves that board's middle line back, and reaches the back rail:
    # four screws, at new places, and no old hole left on the front rail
    assert results[4]["result"]["screws"] == 4, results[4]["result"]
    assert cylinders(results[5], "D Rail bottom front") == 2, results[5]
    assert cylinders(results[5], "D Rail bottom back") == 2, results[5]
    hardware = {h["item"]: h["qty"] for h in results[6]["result"]["hardware"]}
    assert hardware.get("Frame screw, 4 x 50 mm") == 4, hardware


def test_a_quarter_turned_cabinet_with_back_rails_keeps_the_bases_front(approval):
    # #306: the base reads the cabinet's facing from its `Back` body (`base::front`). Back rails
    # stand where the back board would and leave no `Back` body, so a quarter-turned cabinet fell
    # back to -Y and the toe recess and kick board went on the wrong face. A is turned a quarter,
    # so its back faces -X and its front +X; a cabinet with its back in a groove is the control:
    # the base lands on the same face, board for board.
    turn = [{"command": "occurrence.ground", "params": {"occurrence": "A:1", "grounded": False}},
            {"command": "occurrence.move", "params": {"occurrence": "A:1", "to_matrix": [
                0, -1, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0]}},
            {"command": "occurrence.ground", "params": {"occurrence": "A:1", "grounded": True}}]

    def made(back):
        results = designed(approval, NONE, [plugin(approval, "cabinet", {"name": "A", "back": back,
                                                                         "place": "origin"}), *turn,
                                            pick("A Side L"),
                                            plugin(approval, "base", {"name": "Bench", "setback": 75,
                                                                      "kick": "yes"}), MEASURE])
        return boxes(results[6])

    control, rails = made("groove"), made("rails")
    # the cabinet spans x -280 .. 280 after the turn (its depth); front +X
    assert rails["A Side L"][0] == -280 and rails["A Side R"][3] == 280, (rails["A Side L"], rails["A Side R"])
    assert rails["Bench Kick front"] == control["Bench Kick front"], (rails["Bench Kick front"], control["Bench Kick front"])
    assert (rails["Bench Kick front"][0], rails["Bench Kick front"][3]) == (199, 205), rails["Bench Kick front"]
    frame = lambda box: sorted(tuple(b) for n, b in box.items() if n.startswith("Bench Frame"))
    assert frame(rails) == frame(control), frame(rails)
