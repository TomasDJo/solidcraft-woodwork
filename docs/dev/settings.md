# Settings, Apply settings and Edit

Woodwork settings (storage, sections, design-wide choices, see-through boards), Apply settings (`rebuild`) and Edit (one cabinet's own fields).

  **Settings' sections (#128 step 2):** an entry per group, `settings-general`, `-fronts`
  (what doors and drawer fronts share), `-doors` (hinge opening, double dividers),
  `-drawers`, `-plinth`, `-joinery`, `-cutlist`, `-display` (menu "<Group> settings", the
  settings icon), each with only its fields. The ribbon group also holds `materials` and
  `hardware` (Own materials, Hardware, #416) after Cut list: not settings sections, nothing in
  the design's storage, but the user's own lists (`src/own/`, `docs/dev/cutlist.md`). The
  `material` field of Cabinet, Material and Worktop is hook-listed (`x-solidcraft-choices`):
  `lib.rs` `dialog` adds the built-in boards, the user's own and None (not in Material), plus the
  value the dialog has now, so a part in a board since removed still opens; Material has a hook
  for this alone. Same `execute` branch and storage: a run sends only
  its fields, so `patch` leaves the rest as stored. All but `-display` are `"job": true` only
  so their dialogs have no Preview box (a settings run only stores, nothing to preview; a job
  is otherwise the same run, a few commands); Display keeps it for See-through boards. The hook (`settings::fields`) answers only
  the entry's fields (`settings::SECTIONS`), as a reply naming a field the schema lacks is
  ignored whole; a refusal (`settings::trouble`) is hinted only when its field is in the entry.
  A schema condition cannot name another entry's field: Finger-joint the bottom too (Joinery) is
  hidden by the hook when the stored `plinth_type` is legs or casters.
  **About (#336):** General's last field, `about`, under an `x-solidcraft-section` heading (0.52),
  is a one-choice dropdown whose title `build.py` sets to "Woodwork <version>" in the package from
  manifest/plugin.json's `version` (no copy in the source); its `x-solidcraft-help` opens README.md's top heading (the repo's front page; help links must name a docs heading).
  `patch` keeps only `kept()` keys, so it is never stored, applied or reported as changed.
  There is no bare `settings` entry (it showed as an empty button): scripts and agents
  run the section entries, and `build.plugin(approval, "settings", {...})` splits the fields
  into one run a section (`build.settings_steps`). `runtime.ribbon_groups` (SolidCraft 0.50, tangency-labs/solidcraft#20089)
  puts the section entries behind one "Woodwork settings" button in the Model tab's Plugins
  group; it affects only those buttons, not the Plugins menu or the slot tabs, and an entry a
  user pinned keeps its own button. `tests/test_manifest.py` checks the group lists exactly the
  section entries.
- **Woodwork settings (0.46, `storage@0.1` and `dialog@0.1`).** `settings` writes its fields
  into our data in the design (`storage.patch {patch: {settings: ...}}`, lengths in mm,
  `data_format` 1; `settings::patch`). `cabinet` and `corner` have `dialog_hook`: the dialog
  calls `update-fields` (world `command-dialog-plugin` in `wit/plugin.wit`, added to our 0.1
  wit as upstream allows), `lib.rs`'s `dialog` reads `storage.get {plugin: "woodwork"}` (the
  hook runs outside a run, so it must name us) and `settings::fields` answers each stored value
  as the field's `default`, lengths in mm. The hook is a read entry on a copy
  of the design, 250 ms and 10M fuel: one command. `plugin.run` and the tools call it once
  before the entry, filling only keys left out; a hook entry's tool schema has no `required`
  (checked after the hook, with "is required" and no field name). The hook cannot write, so
  the last used values are not remembered; settings are per design, not per user. `camera`
  (`keep`, `fit`, `leave`) is stored like the choices but is no Cabinet field, so
  `settings::fields` skips it and the Settings dialog starts at Keep. `settings` has
  the hook too: its numbers start at the stored value or the Cabinet default, so the app
  draws them as drag fields kept within their bounds, and `settings::patch` leaves out a value
  equal to the stored one (or the default), as the hook fills omitted keys for scripts too.
  **Design-wide settings** (`settings::CHOICES` and `joint::SIZES`): `joints`, `joints_inner`,
  the joint sizes, `biscuit`, `pocket_face`, `hardware_models`, `hinge_angle`, `hinge_motion` (absent: Simple), `slide_type`,
  `slide_position` (#279: where the slide sits on the drawer box's side)
  are no Cabinet or Corner field. **Hardware items (#496):** `hinge`, `slide`, `shelf_pin`,
  `knob`, `pull`, `leg`, `caster` are settings (`slide` `Box`, the rest `Cabinets`; default
  Woodwork's item, `own::items::FIELDS`) and Cabinet fields (`edit::CABINETS`, `slide` in
  `BOX_ONLY`), in `PER_CABINET`: a cabinet without one (made before) counts as Woodwork's, so
  Apply settings does not rebuild it. Their choices come from the hook (`lib.rs`'s `items`:
  Woodwork's and the user's of the field's types, the current value, Keep in settings); the
  Cabinet hook gives the stored item as the default (`settings::FIELDS`) and hides Drawer slide
  on runners. `make` resolves them (`own::items::resolve`: the user's item, Woodwork's, the
  remembered one) into `_items`, which the cabinet remembers. `slide_type` is `slides`, `wood`,
  `strips` or `friction`; an old kind is `slides` plus Woodwork's slide of it
  (`items::normal_slide`) in `design`, `patch` and `fields` (stored settings and scripts; a
  `slide` given wins), and in a remembered cabinet by `edit::migrate_3`. `lib.rs` fills a new cabinet's params with them
  (`settings::design`: stored, else the default; only keys absent, as
  the unit tests give them; a corner skips `joints_inner`, `slide_type` and `slide_position`,
  and takes dowels for a stored dado, and no `screw_hidden`, #305), so
  `make` remembers them and Edit rebuilds from those,
  not from the settings.
  Over `plugin.run` and the tools they cannot be passed (undeclared, refused on an entry with
  conditions): a script runs the settings' section entries first. The Settings dialog's choices keep `keep` (the
  test helper sends schema defaults) but the hook answers the stored value or the default, so
  each size's `x-solidcraft-visible-when` on the method works; `build.plugin` sends Settings no
  number (the hook fills them). Slide length stays per cabinet: Auto at build (it goes by the
  depth); a cabinet keeps what it was built with until Rebuild cabinets. Tests: `designed` and
  `setting` in `tests/helpers.py` (settings results left out, so indices stay the cabinets').
  Since then also `back`, `back_thickness` (box only), `fronts`, `handle_position`, `plinth`
  (the height, 100 mm by default), `plinth_type`, `plinth_setback`, `labels` (stored `yes`/`no`,
  given as a bool), `cleat_height`, `cleat_thickness`, `drawer_thickness`, `drawer_bottom` (box only, parameters while the cabinet has boxes),
  `drawer_side_height`, `drawer_back_height` (#221: box only, 0 the full height and the sides', a
  parameter only when set, the board's height `min(<box>, <param>)`, the back's too (#242: lower or taller
  than the sides; its corners join them over `min(<side>, <param>)`, whole above) per drawer, so a taller value (dialog, Parameters, Edit) is capped, not refused; `input` refuses only 1 to 49 mm; on finger joints too
  (#233): the back corners' fingers over the back's own height, their own pair of rows when it
  differs from the sides', `fingers 3` and `4`); the cut list's `banding`, `cut_sizes`
  (its field `size`), `sheet`, `kerf`, `trim` (mm in every unit, `Def::Mm`); and, in no
  section since #397 (the dialogs took them over), General's `material` and the worktop's
  `worktop_material`, `worktop_thickness`, `worktop_stock_depth`, `worktop_stock_length`: what
  an older design stored still starts the Cabinet dialog (`FIELDS`) and the Worktop dialog
  (`settings::worktop_fields`, the hook's defaults under a picked worktop's saved values), and
  fills a script's worktop that leaves them out (`To::Worktop`). `settings::table` is the one list: key, the entry's field,
  `Def` (choice, or length with bounds) and `To` (who takes it). A length's field has the same
  default and bounds in mm (`the_settings_dialogs_bounds_are_the_settings`).
  **Units (#408).** Every length is in mm everywhere: in the dialogs' `"unit": "mm"` fields
  (plugin-platform.md), in what is stored and in what a part remembers. `src/units.rs` has what
  still differs in a design set to inches (`_units`, the last key of `document.inspect`):
  - A new part gets `unit: in` (`executed`), which it remembers: `units::expression` writes its
    parameters in inches, and its slides are the inch lengths. It is no dialog field.
  - A new part starts at `units::STARTS` (the hook's defaults, `units::start`). The hook is sent
    an untouched field's default in mm, not its own reply, so `units::started` swaps it before
    the form is checked.
  - The settings' defaults are `settings::INCHES` in a design Woodwork started in inches:
    `settings::start` notes `{"defaults": "in"}` beside our stored `settings` at the first run
    that finds nothing of ours: nothing stored, and no body named as a cabinet's (`_made`,
    `settings::made`: one from before 0.5.0 has no file; `tests/fixtures/inches-0.4.0.sc`). A design with settings or files from before has no note and keeps
    the metric defaults, as 0.8.0 stored only what differed from them.
  - Messages and hints are written in mm (`kit::length`), and `execute` and `dialog` turn them
    (`units::text`). So a number in a message needs its ` mm`; a name is safe between backticks.
  - What 0.8.0 and older remembered in inches (`units: in`) is turned to mm (`units::to_mm`): a
    cabinet's by `edit::migrate_1`, panels, worktops and our files as they are read
    (`units::remembered`). `units::LENGTHS` lists those keys: it is history, a new field is not
    added to it. Stored settings were in mm already; their `units` key is read by nothing.
  Cabinet and Corner keep
  `plinth` as `yes`/`no` (`design` makes it the settings' height or 0; Match selected still
  takes the selected cabinet's in `Kit`); Edit's `plinth` is `keep`/`yes`/`no`
  (`settings::edit_plinth` before `merge`: Yes keeps a plinth the cabinet has, else the settings'
  height and type). `execute` reads the settings for `cutlist` too. Over `plugin.run` a size that
  a choice shows must come with that choice (the app checks the controller first: "is
  required"). `build.plugin` turns a test's moved fields into a group (Settings, the entry,
  Settings back to the defaults) that `build.cli` runs as one step (`flat`), and gives a cabinet
  without a plinth Plinth No; it sends Settings only `material`, `handles`, `camera`
  (the hook fills the rest).
  Settings only stores (no `apply` or `selection` field: Apply settings builds cabinets again).
  **See-through boards** (`see_through`, in `CHOICES` but no cabinet's: `design` skips it): each
  Settings run gives our design materials (`material.list`'s `user: true`, of `BOARDS`) the
  stored opacity, `SEE_THROUGH` 0.35 or 1, by `material.edit` of each that differs. It takes
  `opacity` only with `color` or `appearance`, so the look is given again, and a library
  appearance's preset PBR is opaque only ("opaque PBR requires numeric opacity 1"): `pbr: null`
  while see-through, left out (preset back) when solid. `material::assign` reads the setting
  (`storage.get`, one command, only when it creates a material) and creates it see-through.
  Oak is built into the app (`material.edit` refuses built-ins), so it stays solid. Display
  settings is an edit entry (not a job), so its preview shows the change.
  **Edit (one cabinet, its own fields).** Edit is Cabinet with `mode` `edit` ("Edit picked";
  `new` by default, never switched by what is picked, as a picked side means Match selected):
  `execute` and `dialog` turn it into the internal `edit` (no entry of its own any more;
  `build.entry_step` sends `edit` so). New-only fields (name, match, place, thickness,
  material, corner, boards, reveal) show with `mode eq new`, Edit-only ones (handles,
  handle position, back, plinth type, labels) with `mode eq edit`; Fronts shows in both (#473: pocket doors are per cabinet) and starts at the setting (`settings::FIELDS`); a box's Shape is greyed on Box
  by the hook (`enabled: false`), and a corner refuses Box. Mode `auto` (the default) is decided by
  `select::auto` in both the hook and `execute`: a door, front, shelf, divider or drawer part
  picked is Edit (the hook answers Edit's patch with `edit::NEW_ONLY` hidden; Place is shown in Edit, see line.md), a carcass board
  (Side, Top, Bottom, Back) or nothing is New (`edit::EDIT_ONLY` hidden; hidden fields are still
  sent, so `execute` drops them); Mode's hint says which. The hook cannot set Mode itself (a
  reply that does is refused whole by 0.49). `build.entry_step` sends Cabinet `mode: new`. Shelf pin holes is Cabinet's tick box
  (old files' `yes` read as true). Edit changes exactly one cabinet (`selection`
  `maxItems` 1; more is refused) and has only what is per cabinet: sizes (width, height, depth,
  a corner's return), top or corner shape, doors, drawers with their height and side, shelves,
  pins, dividers, hinge side, fronts, handles and position, back, plinth yes/no and type, wall
  mount, labels (`edit::CABINETS`, `BOX_ONLY`, `CORNER_ONLY`; the Drawers entry runs as an
  Edit whose only change is `edit::DRAWER`, see cabinet.md). Drawer settings' `sled_bottom` (#393, 18 mm) is a sled's
  bottom, the parameter `<Prefix>_sled_bottom` (`edit::SIZES`). Drawer settings' `runner_pitch` (#259)
  reaches only a cabinet without doors on dado runners after the settings (`settings::apply`),
  and one made before, with none, reads as 0: the setting 0 skips it (cabinet.md). What is design-wide (joinery,
  hardware, hinge opening, slide type, slide position, thickness, reveal, plinth height and set-back) is Woodwork
  settings' and Rebuild cabinets'; `merge` refuses it (`build.plugin` turns such an Edit field into
  Settings, Rebuild cabinets and the setting back). Every field is required with a default and
  the hook starts each at the cabinet's value, so a run left as shown builds nothing
  (`edit::changed`, numbers as numbers, a value left out as `edit::assumed`, what the builder
  takes; a build lists `changed`). The other kind's fields are hidden and left out of the run
  (`edit::taken`). A conditional field given to `plugin.run` needs its controllers given too
  (`door_hinge` with `doors`): the host checks it against the schema defaults, not the hook's.
  A read entry may not read `component.metadata` (an edit command), so `make` keeps each
  cabinet's `edit::copy` (`edit::shown`, `entry`, the shape it was written in as `spec`,
  `unit`, its boards' first words `parts`) in a file of ours, `edit/<Prefix>.json`
  (`edit::blob`, the `_put_blob` pseudo-command), not in our main document, which every hook
  parses with 10M fuel. The hook stays light: the pick from the field (else the design's
  selection, `_selection`: only `document.inspect`'s `selection` is parsed, as the reply has
  every parameter; `selection.get` is an edit command to a read entry), the cabinet from our
  files' names (`storage.get`; a board is a cabinet's only if its file's `parts` lists its
  first word, so "Cabinet 2" without a file never gets "Cabinet"'s),
  that file (`_get_blob`), and its sizes as they are now (`_params`: `kit::param_value` finds
  `<Prefix>_width`... in the reply's text, in mm, without parsing it), then `edit::fields`.
  The release profile is `opt-level = 3` (less fuel than `s`). A cabinet made before has no
  file: the hook only hides the other kind's fields (`edit::hidden`, one
  `document.inspect {bodies: "names"}`), and the run writes the file and takes a field at the
  dialog's default as unchanged (`edit::unshown`; a change to exactly the default is lost that once). A failed read answers `{}`.
  **Older cabinets are migrated, not rebuilt (#298).** A cabinet remembers the shape of its
  params as `spec` beside the release that wrote it (`version`), and `edit::migrate` brings
  an older shape up to date at the start of `merge`. The chain is a list of steps
  (`edit::STEPS`), one per change to what a cabinet remembers, and `SPEC` is its length
  (`STEPS.len()`), so the two cannot drift apart: a new step is a new function, the last
  in the chain. A step is
  `migrate_<n>`, from spec `n` to `n + 1`, and changes only the keys it is about. A step is
  **idempotent** (it does nothing when the params are already at the shape it makes) and
  never fails: a migration that cannot be applied leaves the params as they are, rather
  than refusing the cabinet. **An absent `spec` means the oldest shape** (spec 0), on
  purpose: that is what every cabinet made before this release has, and the steps being
  idempotent is what makes it safe for every design in the wild. **A cabinet with a `spec`
  above `SPEC`** (made by a newer Woodwork) is **refused**: this release may read its values
  wrong, and the message names it ("`A` was made by a newer Woodwork (spec 2): update
  Woodwork to edit it"). The first step is the handles split (#246): before it, `handles`
  was the handle of *every* front of the cabinet, the doors' and the drawer fronts' alike, and
  the split made two (`handles` the drawer fronts', `door_handles` the doors'); a cabinet made
  before reads an absent `door_handles` as none (`fittings::door_handles`), so its doors lose
  their pull on the next Edit or Apply settings. `migrate_0` gives the doors the old handle
  when it is one they take (knob, pull, grip or groove); with `handles` absent, `none` or
  `tab`, or a handle the doors do not take at all, `door_handles` becomes `none` (the doors
  never took a bottom tab, and `fittings::door_handles` would refuse the rest). The old
  default goes with the old value: the doors' default was the old `handles` default, so
  `_defaults` is given `door_handles` too, and Apply settings compares the migrated handle
  with it: a cabinet that took the old default keeps following the settings, one that chose
  another keeps its own. A cabinet made before 0.5.0 has no `_defaults` at all: Apply
  settings compares against the built-in defaults, and the migrated handle is the cabinet's
  own. The drawer fronts keep the handle they had.
  The file the dialog reads (`edit/<Prefix>.json`) remembers the shape it was written in too
  (`spec`, as `copy` writes it, absent in a file written before this release), and
  `edit::fields` migrates it from there: a file from a release that did not know the field
  would show "none", and the run would undo the migration with it; a file of this release is
  not migrated again, so nothing is filled in for it. The file is rewritten from the
  migrated params at the next rebuild. The refusal of a newer `spec` is checked by
  `edit::refuse_newer`, which a run over several cabinets (Base, and Apply settings through it)
  calls for every one before it builds any: the refusal is known from the metadata, so no
  design is left half-changed by it. Each release that changed the shape has a fixture
  (`src/edit/fixtures/`): the blob that release wrote and the design's parameters, rebuilt
  by a test in `src/edit/tests.rs`. The first is `0.5.0.json`, a cabinet with doors, two
  drawers and `handles: pull`, made by the plugin of that release (a worktree at the tag). `0.8.0.json` is a cabinet
  made in inches, for `migrate_1`; `tests/fixtures/inches-0.8.0.sc` is the design it is from, which
  `tests/test_edit.py` builds again. `0.9.0.json` (#460, for `migrate_2`) is two drawers and a door, edited with that
  release to Doors 0: it remembers Shelves 1, which open shelves would read now.

**Apply settings** (entry `rebuild`, `"job": true`, SolidCraft 0.48): a long job (10 min, about a million
host calls, no Preview, Cancel leaves the design as it was). `lib.rs` `apply(params, stored, all,
settings)`: the cabinets of the bodies in its `selection` field (Cabinets, any part of each), or every
cabinet's `Side L` when it is empty (not the design's selection: the field is required, and a call
that leaves it out is refused — the app checks it, for the dialog and for a script's call, and the
plugin refuses it too, with a message that says what to do), by `select::cabinets_of` (cabinet name
prefixes; a hinge or slide model's copy, which
measures hide, the first name of its `(A:1/...)` path); box and corner only. Its dialog hook
puts `select::applies_to` on the field as a hint, with the prefixes from our files' names
(`storage.get`, no design read for the 10M fuel), so the dialog names the same cabinets as the
run; a board of a cabinet made before it had a file (pre-0.5.0) by its name before its board
word (`select::BOARD_WORDS`: `Base 1 Door 2` is `Base 1`'s). Only a body with neither, such as
a hardware model's definition, is "not part of a cabinet". Each one's `edit::merge` with no changes (sizes from Parameters), then `settings::apply`
(what the settings give it now: the design-wide ones stored or default, the hook's four only
stored, the plinth's only on a cabinet with one, and only what its entry takes; `None` when it
has them all; a cabinet whose hardware items resolve to other values than its `_items`, an item
edited in Hardware since, is built again all the same, `changed` naming `hardware`:
`items_changed`) or as made, then `rebuild` (Edit's path, shared: delete, `make`, the extras it
remembers — panels before it is placed, connector bolts after — materials, place, links), with a
`_progress` pseudo-command per cabinet and per base made again (a base and its worktops take as
long as several cabinets) that the guest's `run` turns into `control.progress`. Before any of
them is built, each cabinet's sizes are settled (`settle`: its drawers' outside, and its line
read again) and its `rebuild` is checked for what it would lose (`lost`, #297): if one holds
something Woodwork did not make, nothing is built and the run is refused with the list per
cabinet, unless its `rebuild_anyway` field is ticked, in which case the reply's `lost` and
message say what was dropped. The settle is for the check: each build settles again, so a line
on a cabinet built earlier in the run is read where that cabinet then stands. The check lists,
it does not validate: a builder that refuses the settled parameters may build once a cabinet it
depends on has been rebuilt first, so the rebuild itself refuses what still cannot be built, and
it validates before it deletes the component. That check covers
the cabinets the run builds; the bases made again at the end are checked too, and so are the
cabinets one of them rebuilds: the base entry checks them before it rebuilds them and refuses,
naming them, unless the run's `rebuild_anyway` is ticked (the base's own run has no tick, so
it refuses and says what to do instead). A cabinet on a base
gets no plinth, also one that still remembers one (made before #281): built with one, its sides
changed under a line picked along them and the base built it again. The reply: `applied`, `changed` (each cabinet's fields that
changed), `skipped` (with `why`) and `message`. A cabinet without a plinth keeps its plinth type
and set-back too, so it is skipped when nothing else differs. The finger width is a mode, not a
width: 0 is "as wide as the boards are thick", a number a width of its own, and the two are
different choices though the same width today, so Apply settings tells them apart and a change
between them is reported and applied (#333). The mode is read from the design parameter's
expression (`<Prefix>_thickness` is the auto): a parameter written by hand that means the
thickness in another way is classified as a fixed width, not as the auto. Apply settings
treats it as one: a change to the auto is reported and applied, and the parameter is given
the thickness's expression. Until then the parameter keeps its own expression, and it follows
the thickness as that expression says.
With Screws on hidden sides (`screw_hidden`, #305) the sides a neighbour hides are worked out again (`lib.rs` `hidden`)
before the cabinet is built, and a cabinet whose hidden sides changed is built again and
reports `hidden` in what changed, though no setting did. An Edit that changes no field works
them out too, and builds the cabinet again when they moved. The touching rule reads the world's
boxes, so the measure then covers every cabinet, not only the ones built again: with the
settings the joinery is design-wide, so the stored setting says whether it is in use; as they
were made, each cabinet's own does. A Base builds the cabinets on it again too, and its
measure covers every cabinet when one of them screws hidden sides: a cabinet standing beside one
and on no base still hides its side.
Apply settings never overwrites what was chosen for a cabinet. Design-wide (applied):
material, thickness, reveal, joinery and its sizes, hardware models, hinge angle, slide type,
slide position, fastener models, back/drawer/cleat thicknesses, plinth height and set-back (on a cabinet with a
plinth). Per cabinet with a Settings default (`settings::PER_CABINET`): plinth Yes/No (by its
height), plinth type, handles, handle position, fronts, back, labels: it follows the new setting
only when the cabinet's value equals the default it was made with, which it remembers as
`_defaults` in its params (`settings::defaults`, set when made, updated by Apply settings; a
cabinet made before 0.5.0 has none: the built-in defaults). A hand-set value equal to that
default counts as the default and follows (the ambiguous case). Per cabinet only (never a
setting, kept): sizes, shape, top, doors, drawers, drawers at, shelves, shelf pins, dividers,
door hinge, wall mount.
A cabinet made by an older release is brought up to date first (`edit::migrate`, see Edit
above), so its values are read as the release that wrote them meant them. Apply settings is
how an old design is brought up to date.
