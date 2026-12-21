# `rust/gate/crates/lane_batch/src/fixup_carry/` - an ended batch's fix-up carried onto `staging`

The `lane_batch` crate's rows for `fixup_carry/stands.rs`, moved whole out of `rust/gate/crates/lane/CLAUDE.md` (477 T328, repair r438)
when 477 T341's row took that file past its `docs/settings/md-size-baseline.jsonl` row; the crate's other rows stay there.
A path a row names bare is under the crate's `src/`.

One entry a line (468 T03): add an entry as its own row, never inside another's.

| | look here when | |
|---|---|---|
|  | `fixup_carry/stands.rs` (468 T265): an ended batch's fix-up carried onto `staging` leaves out each hunk `staging` already holds at its place (its base lines and 3 either side, the base there lacking it), a commit of the rest on the delta's parent, so git's merge never lays it twice (lane-224's r273, 7ed9cb4470's E0428); the carry's message names the paths |  |
|  | `fixup_carry/stands.rs`'s `whole` (468 T270): in a `.rs` file a fix-up hunk inserting only whole items (column 0 to a closing `}` there, braces balanced) is left out too where `staging` holds that block byte for byte anywhere in the file and the base nowhere - a test `staging` laid 4 or more lines off is never laid twice |  |
|  | `fixup_carry/stands.rs`'s `items` (468 T272): such a hunk inserting several items is cut after each column-0 `}` closing all it opened, and each whole item `staging` holds anywhere (the base nowhere) is left out alone, the rest carried |  |
|  | `fixup_carry/onto.rs` (491 T17, plan D1): the carry onto `staging` as a decider (`next`, on the outcomes so far) and an actor (`act`, one call: the tip, the narrowing, the merge, the conflicts, the compile check, the commit, the swap); `conflicts.rs` the same for a carry's conflicts (the tasks.md union, a hunk take, a scratch index's edits); `scratch.rs` git's plumbing they call (`builds`, `outside`); the kept real-git tests are `tests/e2e.rs`'s four |  |
