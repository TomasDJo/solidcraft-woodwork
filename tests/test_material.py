"""Materials, and the cut list in an inch design."""
from helpers import *


def test_materials(approval):
    # Materials: oak doors on a melamine cabinet, next to a plywood one.
    results = cli([plugin(approval, "cabinet", {"name": "A", "doors": 2}),
                   plugin(approval, "cabinet", {"name": "A", "material": "none"}),  # taken: becomes A 2
                   pick("A Top"),
                   plugin(approval, "material", {"material": "White melamine"}),
                   pick("A Door L", "A Door R"),
                   plugin(approval, "material", {"material": "Oak", "scope": "parts"}),
                   {"command": "inspect.measure", "params": {}},
                   plugin(approval, "cutlist")])
    material = {b["name"]: b["material"] for b in results[6]["bodies"]}
    assert material["A Side L"] == material["A Back"] == "White melamine", material
    assert material["A Door L"] == material["A Door R"] == "Oak", material
    assert material["A 2 Side L"] == "Default", material  # untouched: another cabinet
    sheets = results[7].get("result", results[7])["sheets"]
    assert {s["material"] for s in sheets} == {"White melamine", "Oak", "Default"}, sheets


def test_inches(approval):
    # Inches: a 24 x 30 x 22 in cabinet in a design set to inches.
    results = cli([{"command": "document.units", "params": {"units": "in"}},
                   plugin(approval, "cabinet", {"width": 24 * 25.4, "height": 30 * 25.4, "depth": 22 * 25.4,
                                                "thickness": 0.75 * 25.4, "back_thickness": 0.25 * 25.4}),
                   plugin(approval, "cutlist")])
    cutlist = results[2].get("result", results[2])
    assert cutlist["units"] == "in", cutlist
    assert '2,30,22,3/4,"Birch plywood",yes,L1,"Cabinet Side L, Cabinet Side R"' in cutlist["csv"], cutlist["csv"]



def test_own_board_in_the_material_lists(approval):
    # #416: a board saved for the user is in Material's list: the doors become Walnut with its
    # color, and a board nobody saved is refused (the hook's list, or Woodwork's own message).
    with own_settings():
        results = cli([plugin(approval, "material-item", {"name": "Walnut", "thickness": 19,
                                                          "color": "#5a3a22"}),
                       plugin(approval, "cabinet", {"name": "A", "doors": 2}),
                       pick("A Door L", "A Door R"),
                       plugin(approval, "material", {"material": "Walnut", "scope": "parts"}),
                       {"command": "inspect.measure", "params": {}},
                       {"command": "material.list", "params": {}}])
        material = {b["name"]: b["material"] for b in results[4]["bodies"]}
        assert material["A Door L"] == material["A Door R"] == "Walnut", material
        made = results[5].get("materials", results[5])
        walnut = [m for m in made if m["name"] == "Walnut"]
        assert walnut and walnut[0]["appearance"]["color"].lower() == "#5a3a22", walnut
        error = refused([plugin(approval, "cabinet", {"name": "B", "material": "Cherry"})])
        assert "unknown material `Cherry`" in str(error), error
