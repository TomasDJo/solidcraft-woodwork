# Known limits

The remaining known limits: dialog memory, world bounding boxes, grounding and placing of cabinets, exact-fit parts, labels, a mesh over the plugin budget, a design made by a newer version.

- The dialog cannot remember the last values (only Woodwork settings' stored defaults).
- `select` and cabinet placement (`place`) read world bounding boxes, so they are wrong for
  a cabinet that is rotated off the axes. Screws on hidden sides counts a cabinet turned a
  quarter turn (a board's thinnest way is its thickness whichever way it is turned) and a
  turn off the axes counts for none: a board then measures fat and hides no side.
- A cabinet made with Screws on hidden sides is built at its component's origin and placed afterwards
  (along its line, against the cabinet it was placed against). Its boards and joints are cut
  in that build, so a cabinet made At the origin or Along a line that lands within 1 mm of
  another, unlinked cabinet's board keeps its method on that side until its next Edit or
  Apply settings. Building it again in the same run would need a second build, and a cabinet's
  own build may already use 230 of the run's 256 commands.
- A cabinet built again by Edit or Apply settings works its hidden sides out at the sizes it is
  about to be built with (`sides_as_built`) but at the place it was measured at. A cabinet the
  rebuild moves — Along a line, whose place is set after the build, or one lifted onto a base —
  is judged where it stood, so a line moved under it or a base made under it counts at its next
  Edit or Apply settings.
- A cabinet with doors or drawers cannot be made inside a component that has been moved:
  the hinge cup holes fail with "not on a face of a body" (the shift described above).
- A drawer's slide is `joint.as_built` at a fixed point from creation time. That is harmless
  for a slide (only its direction matters), but it is off if the cabinet is made inside a
  component that has already been moved.
- A cabinet is grounded at the end of a run, because a joint only moves against something
  fixed. Moving it later means ungrounding it first. A cabinet placed against another is
  held by its link instead; moving it means deleting that joint (and grounding it, or its
  doors do not open). Deleting the first cabinet of a run leaves the rest floating.
- A cabinet on top keeps its place sideways when the one under it changes width or depth:
  that link follows upwards only. So does any link to a cabinet made before 0.1.8.
- The first cabinet of a run is grounded on its own middle and grows to both sides, also a
  corner cabinet: half of a longer return then goes to the back. Held to a neighbour it
  grows away from it.
- A corner cabinet for a left corner placed right of a cabinet (or the mirror image) has
  its return's end there, not a back corner: it gets the older link.
- Parts are modelled as an exact fit, with no clearance for the back panel or shelves.
- A run's shared parameter takes the value, not the expression, when the first cabinet's
  expression names one of its own parameters, or any other parameter whose name starts with
  its own: another cabinet's (`Cabinet` and `Cabinet 2`: a height over `Cabinet_2_height`
  gives the group a number) or the user's own (`Cabinet_foo`: the group takes its value and
  the expression is lost).
- A cabinet matched after a base with Keep overall height takes the selected cabinet's lift
  (`kit::matched`, #347). The base built again with another lift changes the cabinets on it,
  not this one: its height keeps the old lift until it is matched or edited again. A run's
  owner whose height Edit made a number of its own still names the run, so a cabinet matched to
  it joins that run.
- A field's tooltip does not follow the design's units (the dialog hook cannot change it), so a
  size in one is given in mm and inches.
- A design set to inches after Woodwork was first run in it keeps the metric defaults of Woodwork
  settings (a 100 mm plinth), so that Apply settings changes no cabinet.
- A board's label (`Kit::label`, the `labels` field) is its name only, not its size: text built
  from parameters takes whole parameters (`number(Width)`), not expressions. A board is told
  from its one size that is a thickness parameter, so the drawer boxes' 12 mm boards get
  none. The label sits in the middle of the board's bounding box, which on a corner
  cabinet's L-shaped board can be over the cut-out; a side's label is on its left face.
- A height with an expression of the user's own is kept when a base lowers it (#346), but the
  plugin's own term in it (`... - 170 mm`) is found by its text (`kit::own`): an expression the
  user edited by hand so that its last term is the same number as the lift is taken for the
  plugin's, and the user's own term is not kept — the expression is the plugin's again (the
  rest of it, less the new lift), worth the height the design had plus the difference in the
  lift, not the height the user's own expression would give. When the term is not there at all —
  the expression was rewritten, the terms folded into one (`Tall - 100 mm - 170 mm` as
  `Tall - 270 mm`) — the expression is derived from the height the cabinet was made with
  (`kit::derived`): its last term is changed, or the lift is added as a term of its own when
  that term is not a length the plugin can read (`Tall + Offset`), so that the expression is
  worth the height without the base again, and the height the base asks for is right. The
  derived expression is not the one the user wrote, though: an expression the user edited by
  hand (the lift is not in it) has its own term changed or a term added to it. A matched
  cabinet still follows the run's shared parameter through the run handling (`kit::group`):
  only the expression capture does not keep that name alone, and an expression over it
  (`Run_A_height + 100 mm`) is the user's own and is kept.
- A board whose 5 mm `model.mesh` is still over SolidCraft's plugin transfer budget stops the
  cut list and the drawing: the app discards the whole run when a plugin's app command is
  refused (measured on 0.51.2 and 0.53.0), so the plugin cannot carry on without that board
  (#392). A 20 mm hole is about 20 triangles at 5 mm, so more than about 810 in one board reaches
  the 16 384 limit.
- A design made by a newer version is not migrated (no backwards compatibility, `AGENTS.md`).
  An older version refuses to build a cabinet with **Back rails** again ("back must be none,
  overlay, groove or rabbet": it does not know `rails`), and builds one with **Bottom rails**
  with a full bottom board instead, `bottom` being unknown to it. Merely opening the design
  there changes nothing: only a cabinet built again (Edit, Apply settings, Rebuild) is affected.
- A cabinet's Runner pitch (#259) is checked when the cabinet is built: a `Name_height` or
  `Name_runner_pitch` changed in Parameters afterwards leaves its fronts and grooves where they
  were built (the stack's own fronts are mm constants, the pattern's count fixed) until the
  next Edit or Apply settings builds it again. The grid starts at
  each cabinet's own `drawer_z`, so cabinets with different plinths or board thicknesses do not
  line up drawer for drawer.
- The plinth board's joinery (#402) is checked when the cabinet is built: a `Name_plinth` or
  `Name_finger_width` changed in Parameters afterwards is not checked again until the next Edit
  or Apply settings. The biscuit slot is centred on the live height parameter, so a plinth
  shortened below the biscuit's length plus 2 mm no longer leaves a millimetre at each end; and
  a plinth below twice the finger width leaves the side pattern with no copy, so nothing
  interlocks with the board's own finger.
