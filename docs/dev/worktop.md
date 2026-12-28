# Worktop

Worktop over selected cabinets, and boards bought to length.

- A board is a worktop, bought to length and not laid out on sheets, when its name contains
  `Worktop` (`cutlist::worktop`) and its material is not one of `material::SHEETS` (#295: a
  plywood, MDF or melamine worktop is laid out and priced like a board); `worktop_stock` counts
  the stock lengths (`cutlist::stock_count`, first fit decreasing with the kerf, wings too, each piece
  `along_stock` of `_stock_depth`; `_stock_length`/`_stock_depth`, which `lib.rs` passes: the
  first worktop's (by name) saved `stock_length`/`stock_depth` (`worktop::stock`, #397), else
  the old settings', else 3000 x 610; not in the PDF), at its world box (`cutlist::turned` leaves it out, so a
  mitred or cut-out piece is not measured by mesh). A worktop named otherwise is a board, and
  so is a name with ` Tool ` in it (the tool station's shelf and battens).
- A worktop (`worktop`) is numeric: measured from the cabinets' Side L, Side R, Back and Back
  return world boxes, made at world coordinates in a component in the active component, which
  must stand on the origin, unturned. Every size and position it sends the app carries its
  unit (mm), so an inch design reads them as mm (the wing hinge's point excepted, which the app
  takes in mm) (#323). It does not follow a cabinet; running Worktop again with
  its name (or a piece picked) deletes its component and makes it again over the cabinets it
  remembers (`cabinets` in its metadata, entry `worktop`): with nothing picked, its remembered
  values; with a piece picked, its remembered values (material, thickness, stock) under the
  dialog's fields, which the dialog hook (as Base's, `worktop::file_owner`, `fields`) starts at
  the values in `worktop/<prefix>.json` (`worktop::kept`: the dialog's fields only, written by
  each run; a worktop made before has none) and Name's hint "Editing <name>"; with a cabinet
  picked too, the dialog's. A picked board of a base (`base::owner`) stands for the cabinets
  its component remembers; any other body is left out when something usable is picked, else
  refused. Under the default name with cabinets picked (#486), the worktops that list
  one of them (and a picked piece's) are the ones replaced, keeping the first's name; with none and
  a `Worktop` standing over other cabinets, the new one is `worktop::next_name` (`Worktop B`; not
  `Worktop 2`, which is `Worktop`'s second piece). Only worktops with a file are looked at, and
  `Worktop` itself; with only pieces picked nothing is looked up, so another worktop over the same
  cabinet stays.
  A picked piece belongs to the longest worktop
  name it fits (`worktop::owners`). Quarter turns only (a side that does
  not fill 80 % of its box is refused). A corner cabinet's leg is as deep as its end panel is
  long. Runs are grouped by the way they face; two facing the same way must share a wall, and
  facing each other only with a run across (a U). In a butt corner the longer run passes through
  (equal: the first found). End panels and fillers are not part of the footprint: give an end
  overhang. `back_overhang` (#295) moves each run's `wall` past its cabinets' backs and makes it that much
  deeper, so corners still close. `layout: island` (#295, `worktop::island`): one `Piece` over the
  bounding rectangle of every foot (as `base::plans` frames them), `right`/`back` from the first
  cabinet's first foot, at the highest top; lower cabinets allowed (summary `not_under_top`), the
  share of the rectangle outside the cabinets' own boxes as `uncovered`, refused under half covered;
  `joint` hidden. The runs path is unchanged; its three refusals say "or choose Layout: Island or bench". Split (#295, `worktop::split`, `joints`): the island
  piece into pieces at most `[length, depth]`: `stock_length`/`stock_depth` (Worktop's fields,
  3000 and 610, shown with Material Oak, #397) for worktop stock, or
  for a `material::SHEETS` top `_sheet` (the cut list's sheet less twice its trim, set by `lib.rs`
  each run after any remembered values); joints on `Island::edges` (the cabinets' boxes) from half
  the stock on, else at the stock's reach, clear of forbidden stretches (`CLEAR` 50 mm); strips
  along the piece, numbered front to back then left to right. The cut-out (with its ledge) and the tool's opening are the forbidden
  rectangles. A cut-out **from a sketch** (#328, `worktop::sketch`): the picked sketch is read
  again on every run (`sketch.inspect`, as for a line) and put in `_sketch`; its plane must be
  horizontal, at any height; its outline is the arcs chorded so that no chord is
  more than 0.5 mm off the arc (at most 512 chords, which holds for every radius a worktop
  cut-out can have). Unlike the plain cut-out's opening it is not a forbidden rectangle: an
  island's joint may run through it, and the cut takes every piece it crosses. On a torsion box
  the cut goes through the top skin only (`<piece> box Top`), as the rectangular cut-out's does,
  and is made last, after the boxes moved into place, as the sketch is in the world's frame. The cut is one `solid.extrude` of the sketch itself (`operation: cut`),
  both ways from the plane it is drawn on (`direction: symmetric`, `distance` twice the reach to the far face of the top, plus 2 mm, so it passes the whole top however the app counts it), into every piece the
  outline crosses (`Worktop cut-out`), refused when it holds all four corners of a piece (`Sketch::swallows`: a line of the face's projected edges would cut the whole skin; notches past an edge and outlines over a joint are cut), naming the profile the picked curve is in by the reply's
  own number: a sketch with two separate closed profiles cuts only that one (the app extrudes
  all of them by default), and a pick in no profile names none, so the curve alone is cut. A
  sketch drawn on the old top's face (#470) is anchored on that body and its feature, so it would
  fail once the top is deleted and the run with it: before the old top is deleted, each such sketch
  (`timeline.inspect`: `plane.anchor.target.body` is one of its bodies) is set to a `custom` plane
  where it stands (`timeline.edit`). Moving the new top earlier in the history (`timeline.roll_to`)
  does not help: the anchor names the old component and feature, which the new top does not have.
  A sketch that is gone makes the top without the cut-out and
  says so in the reply (`sketch_gone`), which the base and Apply settings carry up in their own
  reply (`worktops`). The outline is a **sample** of the curve: the arcs are chorded, so the box
  can be half a millimetre smaller than the curve and a piece the curve only just touches may be
  missed. A **spline** in the picked profile is refused: the app does not hand over the curve
  sampled, so the outline would be its control polygon, which is bigger than the curve and can
  miss a piece the curve crosses (`Cut-out: the sketch has a spline; draw the outline with lines
  and arcs`). The app's reply does carry a spline's `degree`, `control` and `tangent_handles`
  (and its control points), so the curve could be evaluated instead of refused; the code does not.
  The reply does not say which way an arc goes round (the app does not: an arc is its centre, start
  and end): it is
  worked out from the curve before it, else from the loop's signed area; when neither is known —
  and when the curve before it comes back along the arc's own tangent, a cusp, where a smooth
  joint in a clockwise loop looks the same and an arc tangent to the sides that hold it (a sink's
  corner) runs against the loop — the arc is sampled both ways, so the box may be larger than the
  outline needs (the reply's profile carries `area_mm2`, which could tell the two apart; the code
  does not use it). The two runs are kept in the points end to start — the box holds the outline
  either way — but the join between them, the chord from the arc's end back to its start, is not
  the outline's edge: the pieces are chosen by the outline's real edges, so a piece only that
  chord reaches is not cut.
  Features on an island (#295) go on the whole piece (`first`, its front left
  corner): the cut-out and the tool's opening cut every piece (`targets`); dog holes one grid over
  the whole, per piece one cylinder and pattern (`<piece> dog hole(s)`, the names without a
  piece when one) of the grid points `EDGE` and half a hole clear of its inner edges (the holes `dog_d` across on a
  `dog_spacing` grid, 20 and 96 mm by default, #380; refused under 5 mm, a spacing under 76.2 mm
  (3 in: many small holes make a slow run) or the hole and 10 mm, and on a torsion box under the hole, a board and 10 mm, which the ribs stand
  between: `worktop::ribs` snaps to that grid); a side wing only
  when every piece is the whole depth. On runs, dog holes and the cut-out go into piece 1 only.
  Tool station (`tool: benchtop`, `worktop::under`): an opening in piece 1 and, in the one
  selected cabinet whose two sides (each square to the way the cabinet faces, by its own
  `toward`, #295) stand either side of it with its middle within their depth (battens along the
  piece when the cabinet faces its end, `Under::across`); a cabinet lower than the top takes the
  shelf as usual, carries the tool on its own top (no shelf or battens, bolt holes refused) when
  the shelf would be at its top, and refuses one above it with the height to add or the Tool
  height that fits; `<Name> Tool shelf` (18 mm) on `Tool batten L`/`R` (18 x 40),
  numeric like the rest, Birch plywood (`lib.rs` assigns it after the worktop's material). The
  cabinet's `Top` or `Rail front`/`Rail back` crossing the tool's space get the opening too
  (`worktop::crossing`; `lib.rs` cuts them in the cabinet's component with `inside`, the box
  taken into its frame by `worktop::local`); any other body of the cabinet in that space, or in
  the shelf and battens' box, is refused, and so is an opening past the back's front face. Bolt holes
  for the tool's feet (#172): `bolt_x`, `bolt_y`, a rectangle of `BOLT_D` 8 mm cylinder cuts through
  the shelf round the tool's middle, each checked to be on the shelf; summary `tool.bolt_holes`. Side wing (#172):
  `wing` (none, left, right) and `wing_length`, `<Name> Wing` a box past piece 1's end (square
  ends only: a mitred end is refused), as deep and thick, on `<Name> Wing Leg 1`/`2` (`LEG` 40 mm
  square, `LEG_IN` 30 in from the free end and the edges) from the lowest point of the picked
  cabinets' bodies to the top's underside; `fittings::is_leg` takes them (hardware, not boards).
  Fold-down wing (#172, `wing_support: fold`): no legs; the wing box is made in a sub-component
  `<Name> Wing` (`component.create` in the worktop's commands, then back to the worktop's) on
  `joint.as_built` revolute `<Name> Wing hinge` at the end's lower front corner, its axis the
  piece's `back` (towards the wall on the right end, away on the left) so 0 to 90 folds it down.
  Numeric like the worktop; brackets and hinges are neither modelled nor counted. The cut list
  measures it by mesh, so at any angle (`cutlist::turned` always takes a worktop name ending ` Wing`). That cut is not remembered: Edit cabinet drops it, and a tool moved on a run again
  leaves the old one. `piece_of` counts the three tool parts as the worktop's, so a run again
  replaces them and picking one makes the worktop again.
- Keep overall height (#421, `keep_height`, No by default): with Yes each box or corner cabinet
  under the worktop is built again lower by `worktop::kept_height` (its `thickness`, a torsion
  box's `box_height`), before the worktop is built on the new tops (measured again). The record
  is the Base's (`base::fitted`, `docs/dev/base.md`): `base_lift` the sum taken off, the base's
  part read from the base the cabinet reaches (`reached_base`: its `lift` when it keeps the
  overall height) plus the worktop's, `worktop_lift` the worktop's part, so a base made before or
  after takes off only the difference, a run with No gives the worktop's part back, and a deleted
  base leaves the worktop's part (Edit and Apply settings, `lib.rs` `worktop_part`: only while a
  worktop in the design, one with a file, still lists the cabinet; a deleted worktop gives its
  part back too). No rebuild when the sum is the same
  (a base making the worktop again with `_remake`). A worktop with no `keep_height` (made before)
  does not touch its cabinets; run again with No (the dialog's default), the run takes Yes
  instead when a cabinet it lists stands on a base that keeps the overall height (`lib.rs`
  `kept_before`, by the old worktop's metadata), so a run from the dialog changes no height
  unasked, and the reply's `message` says so (the hook, a read entry, may not read metadata); a base counts such a worktop with
  its own Keep overall height, as before #421. The cabinets are checked with `lost` first
  (`lib.rs` `refit`, shared with Base): what Woodwork did not make stops the run, naming it
  ("Worktop would lose ..."), unless `rebuild_anyway` is in the parameters; the reply has `lost`.
  The sizes are checked (`worktop::build`) before any cabinet is built again. Worktop is a job
  (`"job": true`, so no Preview), as rebuilding cabinets takes more than an ordinary run's 256
  commands and 30 s.
- Torsion box (#380, `construction: torsion`, `worktop::Torsion`): each piece is a regular cabinet,
  `<piece> box`, built by `cabinet::build` (no boards of the worktop's own): `_cabinet` (Woodwork
  settings as a new cabinet takes them, in mm, set by `lib.rs`) under the size (the piece's length
  and depth, `box_height`), `dividers` and the internal options `_skins`, `_front`, `_openings`,
  `back: frame`, `_crate` (an egg-crate), `_divider_at`, `_cross_at` and `_opening_margin` (`docs/dev/cabinet.md`),
  `_existing` from the design's parameters with its prefix (`_params`), so a box made again
  changes them. Ribs (`worktop::ribs`), along and across: `compartments` and `compartments_y`
  cells evenly from frame board centre to frame board centre, with dog holes each rib moved to
  the nearest line midway between rows (from the grid's first centre on that piece); refused
  under three boards a cell or two in one gap, naming Compartments along or across. A top
  remembered with `rib_spacing_x` or `rib_spacing_y` (before the counts) gets
  `round((length - t) / spacing)` (`Torsion::counts`). Openings (`OPENINGS`: `fs` and `bs`
  spelt out as `front_sides`, `back_sides` for the cabinet): refused with a margin under
  `MARGIN` 5 mm, or slots under 20 mm either way (along for front and back, across for sides). In the worktop's commands each box is `component.create` (the cabinet's
  commands, back with `component.activate`); dog holes and the cut-out (`targets` `<box> Top`, a
  skin thick) and the tool (`Torsion::tool`: skins cut, the ribs it crosses cut a board wider,
  `<box> Tool lining front|back|L|R` between the skins) are cut in its frame (`in_box`: from the
  piece's middle, X along, Y to the wall), activating it again; then, last, `occurrence.move`
  with `_component` (`lib.rs`'s `component` puts in the occurrence `component.create` gave) and
  the matrix that turns X to the piece's `right`, Y to its `back`, and moves it to the piece's
  middle at the top's underside. Moved first, what is made in a component after it moved is not
  placed (0.53). Refused: `_sheet` smaller than a piece, a mitred piece, a material not in
  `material::SHEETS`, `wing`, the sizes in the plan, and past `LIMIT` (230 commands) the
  compartments along and across that fit, a compartment fewer each way at a time
  (`Torsion::too_many`). `piece_of`
  and `file_owner` take the box's boards (`box_part`: ` box Top`, ` 2 box Divider 3`, ...), and the
  run checks a picked body for a worktop's piece before a cabinet's (its boards have a `Side L`);
  `cutlist::turned` leaves them out (`box_board`). Apply settings makes a box's worktop again
  (`_remake`) after the cabinets, with the settings. `_cabinet` and `_params` are not remembered.
  Its boards' material is Worktop's `material` (#397), refused unless in `material::SHEETS`.
  The dialog hides what a torsion box refuses or ignores (`wing`, so its length and support;
  `joint`; `thickness`; the stock sizes: visible-when on `construction`), and `material`'s
  default is Birch plywood with it (an `x-solidcraft-defaults` rule on `construction`, the hook's
  `worktop_fields`, and a run with no `material`); Oak and None stay refused (a choice can't be
  hidden alone), and so do a wing or mitre a script still sends.
- Materials (#397): Worktop's `material`, `thickness`, `stock_depth`, `stock_length` are its
  dialog's (saved in its file); the hook starts them at the old settings' (`worktop_fields`)
  under a picked worktop's saved values. Material's All of it (`lib.rs` `whole`): a worktop's
  pieces (`piece_of`, not the tool's shelf and battens or `fittings::is_leg`), a base's boards
  (`base::owner`, not `is_foot`; a timber frame refused), else the cabinet's parts; a worktop
  or base gets `material` in its metadata and file, checked first (a torsion box only in a
  sheet). Made again, a worktop's boards with another material than the one it remembers get
  theirs back (`worktop::own_materials`).
