# Cut list, nesting, PDF, DXF, cost

Cut list, edge banding and grain, door clashes, hardware list, cutting layouts, DXF, PDF and cost.

- The cut list lists Woodwork's own parts only (#334): a cabinet's boards (by their names, a
  cabinet is recognised by its `<Cabinet> Side L` body, `select::owner`), a worktop's pieces and
  a base's boards (by the files the plugin wrote for them, `worktop/<name>.json` and
  `base/<name>.json`, `worktop::file_owner` and `base::owner`), and a body whose name starts
  with `Worktop` (the plugin writes a file for a worktop, but a worktop made under v0.6.0 or
  earlier has none, and one the user drew has none either: the rule brings the old ones under
  the default name back, and gives a simple rule for one drawn by hand). A body the user added,
  a plain box for a stand-in, is none of ours and stays out of the list, of the sheets to buy
  and of the cost estimate. `cutlist::our_bodies` picks them out of `inspect.measure`'s reply,
  and the entry gives the cut list only those. The reply's `left_out` names the bodies it left
  out (`cutlist::left_out`), and its `message` how many, so that nothing disappears without notice.
  The entry passes those names to the cut list (`params`'s `_left_out`), which tells a design with
  none of Woodwork's own bodies from a design with no bodies at all: the first has no boards to
  list, so the reply is empty and names the bodies it left out; the second is refused.
  The filter is the board list's (and the hardware's): the door-clash check keeps the whole
  design, so a front of the user's own beside a cabinet is checked for a clash too. A cabinet
  whose `<Cabinet> Side L` body is gone (the user deleted or renamed that one board) is no
  cabinet to the plugin, so none of its boards are listed: the same recognition Edit, the
  selection and the drawings use. The plugin's files are the mark for made by Woodwork until the
  app has one of its own (#301), and a name that starts with `Worktop` is a mark of its own: a
  design whose files are gone loses its base's boards, the base's frame-joint hardware (counted
  from the base's `Frame front` body) and the pieces of a worktop not named `Worktop ...` (the
  reply names them in `left_out`).

- Units (#408): in a design set to inches or feet the rows, the banding's and the worktop stock's
  sizes are inches to 1/32 (`cutlist::inches`, text), the reply's `units` `in`; so is the sheet's
  size in the PDF (`pdf::sheet_size`: the tile, the sheets note and over each diagram, 96 1/16 ×
  48 1/32 in for 2440 × 1220). The other notes that name a size in mm (the tape, kerf, trim,
  oversize, timber section) go through
  `units::listed`: from 1/8 in up the rows' rounding to 1/32, under it (the tape, a thin kerf)
  as `units::text` and the dialogs' messages, an exact 64th as a fraction, else three decimals
  (1 mm tape is 0.039 in). The
  layouts (`layout_units`), the `_mm` keys and the DXF stay mm (its header has `$INSUNITS` 4);
  the cost lines keep their mm names, as they are the keys the Prices are matched by.
- The cut list measures a board by its world bounding box when the board fills that box, and
  otherwise (an open door, a turned cabinet) by `model.mesh` in the body's own component: one
  extra command per such board, so about 250 of them at most. A board turned inside its own
  component (a sketch drawn at an angle) is measured by its smallest enclosing box, its
  thickness across its largest flat faces (`cutlist::extents`). A worktop's torsion box's board
  (`worktop::box_board`, #380) stands square, turned by quarter turns, so it goes by its box
  whatever its dog holes or slots take out (its top skin's mesh is over the app's 16384
  triangles). The mesh is asked at a chord tolerance of 5 mm: `extents` and `open_corner` read
  only the board's outer corners, exact at any tolerance on flat faces, and a drilled board's
  holes then take few triangles. A mesh still
  over SolidCraft's 16 384-triangle budget for a plugin is refused, and the app then discards
  the whole run (measured on 0.51.2 and 0.53.0), so no fallback in the plugin can rescue it: a
  board denser than about 810 20 mm holes still stops the cut list (#392).
- Boards are grouped by their sizes in tenths of a mm (`cutlist::in_tenths`), rounded to a
  hundredth first: a 3/4 in board, 19.05 mm, lies on the half, and the measure gives
  19.049999999999955 on one part and 19.050000000000004 on another, which rounded straight to a
  tenth split one board into a 19.0 and a 19.1 row, with two sheet counts and two banding lines
  (#455).

- Door clashes (`cutlist::clashes`, #140, the reply's `clashes` and `Clash` CSV lines): a box
  cabinet's edge door (the one nearest a side with `<Side> hinge plate` features) and any other
  cabinet's ` Door`, ` Front` or integrated ` Box front` (its drawer has no `Front`) body within
  60 mm beyond that edge (an integrated front starts a side and a slide's gap in), in the same front plane
  (30 mm) and overlapping in height, both shut (thin across the front, 40 mm): opened past 90
  degrees the door swings in front of it. From names and world boxes only; corner cabinets
  (a `Back return`) and fronts open in the design are skipped. The bodies are the whole
  design's, not only Woodwork's own (#334): the door is ours (only a Woodwork cabinet has the
  `<Side> hinge plate` feature that names it), but the front it meets may be the user's own.
  The door's hinge line, its front edge on the hinge side, is already the effective pivot of a
  concealed hinge (the open door stands within the cabinet's width, thrown forward by its
  thickness), so no linkage is modelled.
- The hardware list is counted from feature and body names (`hinge cup`, `handle`, `pins`, `Left slide 1 (<length>)`,
  `joint`, `Drawer n Front`, `Leg n`, `Caster n`), so renaming those breaks it. A feature counts
  only under one of Woodwork's own names: a cabinet's name (`<Cabinet> Side L`), or a body of
  `our_bodies` (a worktop's piece, a base's board). A feature under no such name belongs to a
  body the user added, so it is dropped also when the design names no cabinet at all (a worktop
  alone): there the old fallback kept every feature, and counted a handle of the user's own body
  (#334). Joinery at build counts from parameters (below). For a design drilled by the removed
  Joinery function (0.2.0 and before), the cut list still counts its screws and dowels: the round
  holes in `Bottom`, `Top`, `Rail front`, `Rail back` of a cabinet with a feature `<Name> joint
  Side L Bottom pilot` (confirmat) or `... dowel end` (dowels).
- The cutting layouts (`nesting::nest`) are greedy guillotine packing into the free pieces of
  all open sheets: eight tries (four orders, best area or best short side fit, each piece split
  along its shorter leftover), the fewest sheets wins, then the emptiest last sheet. With `cut_order`
  `rip` a part at the sheet's edge starts a strip along its whole length and the strip is only cut
  across: what is left above a narrower part in it is waste. Each try is made with strips of one
  width and with narrower parts let in; the fewest sheets wins, then the fewest parts to trim to
  width, then the emptiest last sheet. Free pieces are never joined again, so a cutting optimiser may save a sheet on a big job (the
  sample kitchen's 18 mm melamine: 13 sheets for 10.4 sheets of area). `cutlist::SHEETS` holds six sheets in exact mm (`48x96in`, `49x97in` are the American ones; the reply's
  `sheet_title` names them for the PDF, empty for metric). The Cut list settings hook lists them
  with `settings::LISTED`; in an inch design it puts the two inch sheets first, and a design started in
  inches (`settings::in_inches`) has `48x96in` as its sheet until one is stored, for the dialog and, through
  `settings::sheet`, the cut list and a sheet-material worktop's split. A part bigger than the
  sheet is only reported (`oversize`), not split. A corner's one-piece L board (`cutlist::l_boards`: its `<Board> notch` cut) is laid out
  as its square; `lib.rs` reads its open corner from the `model.mesh` it already takes (it fills
  no box: `turned`), `cutlist::open_corner` (the box corner no point reaches), passed as
  `_corners`, and each laid part carries `corner` (along x and y, at its far corner), which
  `dxf::part_outline` draws as an L in the DXF and the PDF's diagrams, the label on the bigger leg.
- Edge banding and grain in the cut list go by the part's name (`cutlist::role`), with no
  per-part override (that would need `storage@0.1`). A cabinet's width axis is across its
  `Side L` in the world, or X for a board measured in its own component, so a cabinet turned
  off a quarter turn is right only for its turned boards. An L-shaped or diagonal corner
  shelf gets one front edge marked, not its two (or slanted) front edges. A material that is
  not ours has no grain (`material::grained`: the built-in boards' `GRAINED`, or an own board
  saved with Grain).
- Own boards and hardware (#416, `src/own/`): `lib.rs` reads the user's `materials` and
  `hardware` (`_user_get`, user-storage; none without a user settings folder) and merges the
  design's snapshot after them (`stored.document.priced`, marked `snapshot`). The boards go to
  `cutlist::cutlist` as `_own_materials`: a saved board's material and thickness (`own::board`,
  within 0.05 mm, as the list's thicknesses are tenths: a 3/4 in board saved as 19.05 is its
  19.1) is laid out on its own `sheet` (the sheets row gets `sheet_mm`, the PDF names it beside
  the material), a name among them that is not a built-in board is a sheet material (a worktop in
  it is laid out, not bought as stock; Oak saved for its price stays stock), and its grain comes
  from the item of that name and thickness (`material::grained`). `cost::estimate` takes both lists after Prices: the design's Prices
  text always wins, so old designs price as before; then the user's item, then the snapshot.
  A line of a cabinet's item (#496, `cutlist::items`: hinges, slides, shelf pins and strips,
  knobs, pulls, legs, casters) says which item it is (`of`): `hardware` is counted for each
  cabinet on its own (`by_cabinet`: its bodies and the features under its name, then the rest),
  and each line gets the cabinet's item from its Edit file's `items` (those not Woodwork's
  default, by type and name; none, Woodwork's of the line's type, a slide's by the kind the line
  names). A user's item renames the line (`Soft hinge, half overlay`); the same line of two
  cabinets is one. `estimate` prices it by the item of that id, else as below. A
  hardware item fits a line that starts with its type and, with a size, names it as words of
  its own (`5 mm` is not in `35 mm`); with a size beats without. The items that priced a line
  (`used`) are written with `storage.patch {priced}` when they differ from what is stored, so a
  cut list run that prices from items is an undo step; the reply does not carry `used`.
- DXF (`dxf::holes`): `model.faces` answers in world coordinates, also for a moved cabinet, a
  door in its sub-component and an open door, so a board's own axes are taken from its flat
  faces (the biggest is the thickness), not from the bounding box. Face areas are of the
  tessellation (a 5 mm hole's is 10 % short), so a hole's depth comes from its round face's
  centroid, half way down. Only holes along the thickness are drawn; holes into an edge are
  counted (`dxf_edge_holes`), grooves are not drawn. One `model.faces` per board with a round
  face (`face_types.cylinder` in `inspect.measure`), so past the command limit the rest get
  outlines only (`dxf_holes_skipped`). Holes are placed from the part's middle, so at Cut
  sizes they are up to half the banding off, and the part's length is told from its width by
  size, so a nearly square part's holes can be turned a quarter. Layer names write a decimal
  point as `P` (R12 takes no `.`).
