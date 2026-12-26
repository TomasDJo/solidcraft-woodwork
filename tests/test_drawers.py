"""Drawers: a cabinet's drawers changed one at a time, each its own height and kind (#393)."""
from helpers import *


def drawers(approval, pick, **params):
    """Drawers with a board picked: `action` on that drawer, or on top with a cabinet's board."""
    return (select(pick), plugin(approval, "drawers", params))


def fronts(box):
    return [box[f"Cabinet Drawer {n} Front"][2:6:3] for n in range(1, 9) if f"Cabinet Drawer {n} Front" in box]


def test_drawers_on_top_above_below_change_and_remove(approval):
    # A 600 x 720 cabinet on dado runners: 240 and 140 on top (the cabinet picked), 140 above
    # drawer 2, a 160 sled below drawer 2 (the two 140s move up 162 mm), drawer 3 removed (the
    # one above moves down), the sled changed to a 180 box drawer in place. Apply settings keeps
    # the stack.
    run = lambda pick, **p: drawers(approval, pick, **p)
    results = cli([setting(approval, {"slide_type": "wood"}),
                   plugin(approval, "cabinet", {"shelves": 0}),
                   *run("Cabinet Side L", action="top", front=240), *run("Cabinet Side L", action="top", front=140),
                   *run("Cabinet Drawer 2 Front", action="above", front=140),
                   *run("Cabinet Drawer 2 Left", action="below", front=160, kind="sled"), MEASURE,
                   *run("Cabinet Drawer 3 Front", action="remove"), MEASURE,
                   *run("Cabinet Drawer 2 Bottom", action="change", front=180, kind="box"), MEASURE,
                   plugin(approval, "rebuild", {"selection": [{"type": "body", "name": "Cabinet Side L"}]}), MEASURE])
    message = results[9]["result"]["message"]
    assert message == "Drawers from the bottom: 240 mm box, 160 mm sled, 140 mm box, 140 mm box; 30 mm open above.", message
    box = boxes(results[10])
    assert fronts(box) == [[2, 242], [244, 404], [406, 546], [548, 688]], fronts(box)
    # the sled: no box, its 18 mm bottom 5 mm over its front's lower edge, across into its
    # grooves (13 mm in from the outside),
    # its edges rabbeted from below to a 6 mm tongue 6 mm wide, in a 9 mm dado in the front
    assert "Cabinet Drawer 2 Left" not in box and "Cabinet Drawer 1 Left" in box, sorted(box)
    bottom = box["Cabinet Drawer 2 Bottom"]
    assert [bottom[0], bottom[2], bottom[3], bottom[5]] == [-287, 249, 287, 267], bottom
    deep = bottom[4] - bottom[1]
    # #261: the tongue notched where it reaches into the sides and the play off them (all 6 mm
    # of it, 6 thick) from the bottom's front to 20 mm behind the carcass front (-280) plus the travel (544 * 2/3, 363),
    # so it runs in the stopped grooves only behind its travel, and their end stops it
    notches = 2 * 6 * 6 * (-280 + 20 + 363 - bottom[1])
    assert abs(volume(results[10], "Cabinet Drawer 2 Bottom") - (deep * (574 * 18 - 2 * 6 * 12) - notches)) < 1, deep
    assert abs(volume(results[10], "Cabinet Drawer 2 Front") - (596 * 18 * 160 - 574 * 9 * 18)) < 1
    assert bottom[1] == box["Cabinet Drawer 2 Front"][1] + 9, (bottom, box["Cabinet Drawer 2 Front"])
    # drawer 3 removed: the top 140 down where it was, and no fourth drawer
    assert fronts(boxes(results[13])) == [[2, 242], [244, 404], [406, 546]], fronts(boxes(results[13]))
    # the sled a 180 box drawer: the 140 above it 20 mm higher, a box behind it now
    box = boxes(results[16])
    assert fronts(box) == [[2, 242], [244, 424], [426, 566]] and "Cabinet Drawer 2 Left" in box, fronts(box)
    assert fronts(boxes(results[18])) == fronts(box), fronts(boxes(results[18]))


def test_drawers_on_metal_slides_and_on_a_cabinet_made_with_drawers(approval):
    # On metal slides a box drawer gets its slides and a sled is refused. A cabinet made with
    # Drawers 3 builds as before, from the stack its fields give; Drawers works on it.
    run = lambda pick, **p: drawers(approval, pick, **p)
    results = cli([plugin(approval, "cabinet", {"shelves": 0}), *run("Cabinet Side L", action="top", front=240), MEASURE])
    assert cylinders(results[3], "Cabinet Drawer 1 Left") == 2, cylinders(results[3], "Cabinet Drawer 1 Left")
    why = refused([plugin(approval, "cabinet", {"shelves": 0}), *run("Cabinet Side L", action="top", front=160, kind="sled")])
    assert "a sled has no sides for slides" in why, why
    three = cli([plugin(approval, "cabinet", {"drawers": 3}), MEASURE,
                 *run("Cabinet Drawer 2 Front", action="change", front=140), MEASURE])
    box = boxes(three[1])
    assert fronts(box) == [[2, 239.333], [241.333, 478.667], [480.667, 718]], fronts(box)
    assert len([n for n in box if " Drawer " in n]) == 3 * 6, sorted(box)
    assert fronts(boxes(three[4])) == [[2, 239.333], [241.333, 381.333], [383.333, 620.667]], fronts(boxes(three[4]))
    why = refused([plugin(approval, "cabinet", {"drawers": 3}), *run("Cabinet Side L", action="top", front=140)])
    assert "Front height: 140 mm doesn't fit; 0 mm is left" in why, why
    # #460: a 260 mm deep cabinet takes drawers on 200 mm slides, two holes in each box side
    shallow = cli([plugin(approval, "cabinet", {"drawers": 2, "depth": 260}), MEASURE])
    assert cylinders(shallow[1], "Cabinet Drawer 1 Left") == 2, cylinders(shallow[1], "Cabinet Drawer 1 Left")
    slides = [n for n in boxes(shallow[1], models=True) if n.startswith("HW slide drawer 200 mm")]
    assert slides, sorted(boxes(shallow[1], models=True))


def test_drawers_on_the_runner_pitch(approval):
    # #259 with the stack: the worked example (pitch 64, 706 mm: fronts 254, 254, 190), drawer 2
    # removed (the 190 down a slot of 4 pitches), a 130 added on top rounded up to 3 pitches
    # (190), then changed to a 126 sled whose tongue runs in the grid's grooves: still 11 a side.
    run = lambda pick, **p: drawers(approval, pick, **p)
    timeline = {"command": "document.inspect", "params": {"bodies": False, "timeline": True}}
    results = designed(approval, {"slide_type": "wood", "runner_pitch": 64}, [
        plugin(approval, "cabinet", {"drawers": 3, "height": 706, "plinth": "no", "shelves": 0}), MEASURE,
        *run("Cabinet Drawer 2 Front", action="remove"), MEASURE,
        *run("Cabinet Side L", action="top", front=130), MEASURE,
        *run("Cabinet Drawer 3 Front", action="change", front=126, kind="sled"), MEASURE, timeline,
        faces("Cabinet Side L")])
    assert fronts(boxes(results[1])) == [[2, 256], [258, 512], [514, 704]], fronts(boxes(results[1]))
    assert fronts(boxes(results[4])) == [[2, 256], [258, 448]], fronts(boxes(results[4]))
    message = results[6]["result"]["message"]
    assert message.endswith("; 64 mm open above. Front height: 130 mm rounded to 3 pitches, 190 + 2 mm reveal."), message
    assert fronts(boxes(results[7])) == [[2, 256], [258, 448], [450, 640]], fronts(boxes(results[7]))
    box = boxes(results[10])
    assert fronts(box) == [[2, 256], [258, 448], [450, 576]], fronts(box)
    # the sled's bottom 12 mm lower than a box drawer's (18 less 6): its tongue's top at the
    # top of a box bottom in slot 8, so in the grid's groove (450 + 26 + 6 = 482)
    bottom = box["Cabinet Drawer 3 Bottom"]
    assert [bottom[2], bottom[5]] == [464, 482], bottom
    names = [f["name"] for f in results[11]["timeline"]]
    assert "Cabinet Side L runners" in names and "Cabinet Side L runner 3" not in names, names
    # #261: they stop 20 mm behind the front (-280), so an empty slot shows a clean face, and
    # run to the back's groove (262; on behind it out through the side's back edge): the
    # grooves' floors in front of it centred between
    floors = [f for f in results[12]["faces"] if abs(f["centroid"][0] + 288) < 0.01]
    grooves = [f for f in floors if f["centroid"][1] < 262]
    assert len(grooves) == 11 and len(floors) == 22, [f["centroid"] for f in floors]
    assert all(abs(f["centroid"][1] - (-260 + 262) / 2) < 0.01 for f in grooves), [f["centroid"] for f in grooves]


def no_overlaps(box):
    """The drawer fronts' z ranges, bottom up, none over another; and a box (or a sled's
    bottom) for each front."""
    spans = sorted(fronts(box))
    assert all(a[1] <= b[0] for a, b in zip(spans, spans[1:])), spans
    drawers = {n.split(" ")[2] for n in box if n.startswith("Cabinet Drawer ")}
    assert len(drawers) == len(spans), (sorted(drawers), spans)
    return spans


def test_a_cabinet_edit_of_drawers_changes_the_stack(approval):
    # Drawers adds two to a cabinet; Cabinet's Edit then sets Drawers to 3: one set of drawers,
    # the stack's, with a third box drawer on top sharing out the open space; Drawers 1 removes
    # the top ones; with no room left, more is refused.
    run = lambda pick, **p: drawers(approval, pick, **p)
    results = cli([plugin(approval, "cabinet", {"shelves": 0}),
                   *run("Cabinet Side L", action="top", front=240), *run("Cabinet Side L", action="top", front=140),
                   select("Cabinet Side L"), plugin(approval, "edit", {"drawers": 3, "shelves": 0}), MEASURE,
                   select("Cabinet Side L"), plugin(approval, "edit", {"drawers": 1, "shelves": 0}), MEASURE])
    spans = no_overlaps(boxes(results[7]))
    assert spans == [[2, 242], [244, 384], [386, 718]], spans
    assert no_overlaps(boxes(results[10])) == [[2, 242]]


def test_a_stack_is_fitted_when_its_room_shrinks(approval):
    # A stack filling the cabinet with overlay fronts (240 and 140 from Drawers, a third from
    # Cabinet's Drawers sharing the rest: 332), then Apply settings to inset fronts: 36 mm less
    # room, taken from the top drawer (332 to 296), not refused, and nothing overlaps. Back to
    # overlay, the full stack's top drawer grows again.
    run = lambda pick, **p: drawers(approval, pick, **p)
    again = plugin(approval, "rebuild", {"with": "settings"})
    results = cli([plugin(approval, "cabinet", {"shelves": 0}),
                   *run("Cabinet Side L", action="top", front=240), *run("Cabinet Side L", action="top", front=140),
                   select("Cabinet Side L"), plugin(approval, "edit", {"drawers": 3, "shelves": 0}), MEASURE,
                   setting(approval, {"fronts": "inset"}), again, MEASURE,
                   setting(approval, {"fronts": "overlay"}), again, MEASURE])
    measures = [r for r in results if isinstance(r, dict) and "bodies" in r]
    assert no_overlaps(boxes(measures[0])) == [[2, 242], [244, 384], [386, 718]]
    spans = no_overlaps(boxes(measures[1]))
    assert spans == [[20, 260], [262, 402], [404, 700]], spans
    assert no_overlaps(boxes(measures[2])) == [[2, 242], [244, 384], [386, 718]]


def test_apply_settings_puts_an_existing_cabinet_on_a_pitch_it_does_not_fit(approval):
    # The user's case (#259): a 720 mm cabinet on dado runners, no drawers yet, then Runner
    # pitch 40 and Apply settings. 720 is not whole pitches of 40: 17 of them from the bottom,
    # the rest open at the top, not refused; the 17 grooves are there before any drawer. Then
    # Add on top 140 rounds up to 4 pitches (158).
    run = lambda pick, **p: drawers(approval, pick, **p)
    results = cli([setting(approval, {"slide_type": "wood"}),
                   plugin(approval, "cabinet", {"shelves": 0}),
                   setting(approval, {"slide_type": "wood", "runner_pitch": 40}),
                   plugin(approval, "rebuild", {"with": "settings"}),
                   faces("Cabinet Side L"),
                   *run("Cabinet Side L", action="top", front=140), MEASURE,
                   *run("Cabinet Side L", action="top", front=20, kind="sled"), MEASURE])
    replies = [r for r in results if isinstance(r, dict)]
    # a 1-pitch sled on top (38 mm): its tongue (188 to 194) in slot 5's groove (187 to 195)
    box = boxes(replies[-1])
    assert fronts(box) == [[2, 160], [162, 200]], fronts(box)
    bottom = box["Cabinet Drawer 2 Bottom"]
    assert [bottom[2], bottom[5]] == [176, 194], bottom
    side = next(r for r in replies if "faces" in r)
    # the grooves' floors in front of the back's groove (#261: they run on behind it)
    grooves = sorted(f["centroid"][2] for f in side["faces"] if abs(f["centroid"][0] + 288) < 0.01 and f["centroid"][1] < 262)
    assert [round(z - 4, 3) for z in grooves] == [27 + 40 * i for i in range(17)], grooves
    message = next(r["result"]["message"] for r in replies if "result" in r and "Drawers from" in str(r["result"].get("message", "")))
    assert message.endswith("Front height: 140 mm rounded to 4 pitches, 158 + 2 mm reveal."), message
    first = next(r for r in replies if "bodies" in r)
    assert fronts(boxes(first)) == [[2, 160]], fronts(boxes(first))


def test_a_front_that_does_not_fit_rounded_up_is_rounded_down(approval):
    # The user's design (#259): 720 mm on a 100 mm plinth, the cabinet's pitch 50 (built so),
    # 198 and 248 from Drawers (4 and 5 pitches), 168 mm open. 151 and its reveal round up to 4
    # pitches (198), more than is left: 3 that fit (148), filling the stack, its top drawer
    # taking the 18 mm over the whole pitches; not refused.
    run = lambda pick, **p: drawers(approval, pick, **p)
    results = cli([setting(approval, {"slide_type": "wood", "runner_pitch": 50}),
                   plugin(approval, "cabinet", {"shelves": 0, "plinth": 100}),
                   *run("Cabinet Side L", action="top", front=198), *run("Cabinet Side L", action="top", front=248),
                   *run("Cabinet Drawer 2 Front", action="above", front=151), MEASURE])
    replies = [r for r in results if isinstance(r, dict)]
    message = replies[-2]["result"]["message"]
    assert message.endswith("Front height: 151 mm rounded down to fit to 3 pitches, 148 + 2 mm reveal."), message
    spans = no_overlaps(boxes(replies[-1]))
    assert spans == [[102, 300], [302, 550], [552, 718]], spans


def test_drawers_with_no_front_show_the_boxs_own_front(approval):
    # #433: drawer front None: no Front board, the box's 12 mm front (between its sides) is the
    # face, a reveal before the carcass; the cut list has no front, the slides stay hardware
    results = cli([setting(approval, {"drawer_front": "none"}),
                   plugin(approval, "cabinet", {"shelves": 0, "drawers": 2, "handles": "pull"}), MEASURE,
                   select("Cabinet Side L"), plugin(approval, "cutlist"),
                   setting(approval, {"drawer_front": "separate"}),
                   select("Cabinet Side L"),
                   plugin(approval, "cabinet", {"name": "T", "shelves": 0, "drawers": 2, "place": "right"}), MEASURE])
    box = boxes(results[2])
    assert "Cabinet Drawer 1 Front" not in box and "Cabinet Drawer 2 Front" not in box, sorted(box)
    front = box["Cabinet Drawer 1 Box front"]
    assert front[4] - front[1] == 12 and front[1] == -282, front  # a box board, 2 mm before the carcass
    assert cylinders(results[2], "Cabinet Drawer 1 Box front") >= 2  # the pull's two holes
    cutlist = results[4]["result"]
    parts = str(cutlist["parts"])
    assert "Drawer 1 Box front" in parts and "Drawer 1 Front" not in parts, parts
    assert any("slide" in h["item"].lower() for h in cutlist["hardware"]), cutlist["hardware"]
    # a cabinet made with separate fronts after it keeps its front boards
    assert "T Drawer 1 Front" in boxes(results[-1])


def test_a_no_front_drawer_on_strip_runners_has_the_height_the_check_reads(approval):
    # #433: the hand hole check reads the box front's height (`box_front_mm`); built, it is that
    results = cli([setting(approval, {"drawer_front": "none", "slide_type": "strips"}),
                   plugin(approval, "cabinet", {"shelves": 0, "drawers": 6}), MEASURE])
    front = boxes(results[2])["Cabinet Drawer 1 Box front"]
    # the unit test `a_drawer_with_no_front_is_sized_by_the_boxs_own_front` puts the hand hole's
    # limit at this height: 35 mm of wall and inset round a 39 mm hole
    assert abs(front[5] - front[2] - 74.667) < 0.01, front


def test_a_hand_hole_goes_through_the_box_front_of_a_drawer_with_no_front(approval):
    # #433: 100 x 30 mm slot through the 12 mm box front
    results = cli([setting(approval, {"drawer_front": "none", "handles": "hand"}),
                   plugin(approval, "cabinet", {"shelves": 0, "drawers": 2}),
                   setting(approval, {"handles": "none"}),
                   select("Cabinet Side L"),
                   plugin(approval, "cabinet", {"name": "P", "shelves": 0, "drawers": 2, "place": "right"}), MEASURE])
    plain, holed = volume(results[-1], "P Drawer 1 Box front"), volume(results[-1], "Cabinet Drawer 1 Box front")
    assert 100 * 30 * 12 * 0.9 < plain - holed < 100 * 30 * 12, (plain, holed)



def test_friction_drawers_run_on_a_board_under_each(approval):
    # #460: Slide type Friction: no slides, groove or strips; each box slides on a board across
    # the opening under it (a panel, 18 mm, thick), joined to the sides as fixed shelves
    # are (dowels here), the lowest on the carcass bottom with no board; the box a play (1 mm)
    # off each side, and the boards in the cut list, no slides counted. 200 mm deep works too.
    results = designed(approval, {"slide_type": "friction", "joints_inner": "dowels"}, [
        plugin(approval, "cabinet", {"drawers": 3}), MEASURE, plugin(approval, "cutlist")])
    b = boxes(results[1])
    assert "Cabinet Runner board 1" not in b, sorted(b)
    assert round(b["Cabinet Drawer 1 Bottom"][2], 3) == round(b["Cabinet Bottom"][5], 3), (b["Cabinet Drawer 1 Bottom"], b["Cabinet Bottom"])
    for n in (2, 3):
        board = b[f"Cabinet Runner board {n}"]
        assert (board[0], board[3], round(board[5] - board[2], 3)) == (-300 + 18, 300 - 18, 18), board
        bottom = b[f"Cabinet Drawer {n} Bottom"]
        assert round(board[5], 3) == round(bottom[2], 3), (board, bottom)
        assert cylinders(results[1], f"Cabinet Runner board {n}") >= 4, cylinders(results[1], f"Cabinet Runner board {n}")
    assert round(b["Cabinet Drawer 1 Left"][0], 3) == -300 + 18 + 1, b["Cabinet Drawer 1 Left"]
    assert not [n for n in b if " strip " in n], sorted(b)
    assert not [n for n in boxes(results[1], models=True) if n.startswith("HW slide")], "slide models"
    cutlist = results[2]["result"]
    assert not [h for h in cutlist["hardware"] if "slide" in h["item"].lower()], cutlist["hardware"]
    parts = [n for p in cutlist["parts"] for n in p["parts"]]
    assert "Cabinet Runner board 2" in parts and "Cabinet Runner board 3" in parts, parts
    # the lowest on the carcass bottom whatever lifts its front: inset fronts under doors, and a
    # grip edge at the bottom
    for settings, params in [({"fronts": "inset"}, {"drawers": 1, "doors": 1, "drawers_at": "bottom"}),
                             ({"handles": "grip", "handle_position": "bottom"}, {"drawers": 2})]:
        low = designed(approval, {"slide_type": "friction", **settings}, [plugin(approval, "cabinet", params), MEASURE])
        lb = boxes(low[1])
        assert "Cabinet Runner board 1" not in lb, sorted(lb)
        assert round(lb["Cabinet Drawer 1 Bottom"][2], 3) == round(lb["Cabinet Bottom"][5], 3), (settings, lb["Cabinet Drawer 1 Bottom"], lb["Cabinet Bottom"])
    # one drawer, 200 mm deep: on the carcass bottom, no board, and still no slides counted
    shallow = designed(approval, {"slide_type": "friction", "false_back": 0}, [
        plugin(approval, "cabinet", {"drawers": 1, "depth": 200}), MEASURE, plugin(approval, "cutlist")])
    assert not [n for n in boxes(shallow[1]) if "Runner board" in n], sorted(boxes(shallow[1]))
    hardware = shallow[2]["result"]["hardware"]
    assert not [h for h in hardware if "slide" in h["item"].lower()], hardware


def test_a_slide_item_sizes_the_boxes_the_length_and_the_members(approval):
    # #498's worked example: a 600 wide cabinet on a slide with Side clearance 13 and Lengths
    # 300, 400, 500; boxes about 470 deep: 538 wide outside, Auto takes 400
    item = {"type": "Drawer slide", "name": "My range", "fitting": "side", "extension": "full",
            "lengths": "300, 400, 500", "side_clear": 13}
    with own_settings():
        results = designed(approval, NONE, [
            plugin(approval, "hardware-item", item),
            plugin(approval, "cabinet", {"drawers": 1, "width": 600, "depth": 500, "slide": "My range"}),
            MEASURE, select("Cabinet Side L"), plugin(approval, "cutlist")])
    box = boxes(results[2])
    width = round(box["Cabinet Drawer 1 Right"][3] - box["Cabinet Drawer 1 Left"][0], 3)
    assert width == 538, width
    slides = [h["item"] for h in results[4]["result"]["hardware"] if h["item"].startswith("My range")]
    assert slides == ["My range, 400 mm, pair"], results[4]["result"]["hardware"]
    # the cabinet member 13 / 12.7 of 6 mm thick, 45 high, 400 long
    member = boxes(results[2], models=True)["HW slide cabinet 400 mm t13"]
    size = sorted(round(member[i + 3] - member[i], 2) for i in range(3))
    assert size == [6.14, 45, 400], size


def test_a_three_member_slide_s_middle_moves_half_as_far(approval):
    # #498: a 450 mm over-travel slide (travel 475; boxes about 470 deep): drive only the
    # drawer's joint; the middle members follow at half, each member always on its neighbour
    joints = {"command": "joint.list", "params": {}}
    results = designed(approval, NONE, [
        plugin(approval, "cabinet", {"name": "Cab", "drawers": 1, "depth": 500,
                                     "slide": "Drawer slide, over-travel"}),
        MEASURE, drive("Cab Drawer 1 slide", 237.5), MEASURE, drive("Cab Drawer 1 slide", 475), MEASURE, joints])
    listed = results[-1]
    drawer = next(j for j in listed["joints"] if j["name"] == "Cab Drawer 1 slide")
    assert drawer["values"][0]["limits"] == [0, 475], drawer
    assert [round(link["ratio"], 3) for link in listed["links"]] == [0.5], listed["links"]

    def member(measure, kind):
        """The left member's Y range, from its front end (min Y) back."""
        found = sorted(v for n, v in boxes(measure, models=True).items()
                       if n.startswith(f"HW slide {kind} 450 mm (") and "Woodwork hardware" not in n)
        assert found, sorted(boxes(measure, models=True))
        return found[0][1], found[0][4]
    poses = [results[1], results[3], results[5]]
    cabinet = [member(m, "cabinet") for m in poses]
    middle = [member(m, "middle") for m in poses]
    drawer_m = [member(m, "drawer") for m in poses]
    out = lambda ranges: [round(ranges[0][0] - r[0], 2) for r in ranges]  # noqa: E731
    assert out(cabinet) == [0, 0, 0], cabinet
    assert out(middle) == [0, 118.75, 237.5], middle
    assert out(drawer_m) == [0, 237.5, 475], drawer_m
    overlap = lambda a, b: round(min(a[1], b[1]) - max(a[0], b[0]), 2)  # noqa: E731
    assert [overlap(c, m) for c, m in zip(cabinet, middle)] == [450, 331.25, 212.5]
    assert [overlap(m, d) for m, d in zip(middle, drawer_m)] == [450, 331.25, 212.5]
