A validation batch stopped by what no change of it wrote ejects none, and forms again on a `develop` that can pass

A validation batch runs on a frozen snapshot of `develop`. These rules begin where `make land`'s first pass refuses it on a row naming no
change of it, or its gate is red on such content. A row that `staging` has mended since, or that the batch's one fix-up can mend, is
taken there first.

- `foreign_row_ejects_nothing`: one such row, and no change is ejected in that attempt, even one that another row names. The batch ends,
  waits or stops by the rules below. The one exception is a part of a bisection: there a row that names a file is that part's red.
- `named_file_ends_batch`: where the rows name files, the batch ends with nothing landed or ejected. One `owed` line gives each file, its
  owner and the command that mends it; the next batch refused on the same files ends without a line.
- `tip_asked_before_batch`: after such an end, each later tip of `develop` is asked the refusing check once, and no batch forms until a tip
  passes. One forms at once where the row there names a change waiting to land.
- `no_file_waits_on_develop`: where the rows name no file and none beside them names a change, the batch waits and its snapshot is not run
  again. Each later tip is asked the rows' checks once. The first that refuses them stops the runner, and the tips after it are still
  asked; on the first that passes, the batch ends and its changes form again. This happens once: a batch formed again so and refused so
  again waits too, but the tip that passes wakes the session to end it.
  The wait's first line wakes the session, and of the later ones only that last.
- `stale_snapshot_reforms`: a batch the two rules above do not end or hold ends once `develop` is past its snapshot, at the stop or at the
  runner's next start, and its changes form again. The first end is only logged; a later one in a row wakes the session.
- `whole_red_reforms`: a gate stopped at its preflight, every refusal on content no change of the batch wrote, ends the batch the same
  way where `develop` is past the snapshot.
- `shared_growth_no_builders`: a file over its size limit (20,000 bytes, or its own row's, `MARKDOWN_SIZE_CAPPED`) that several changes of
  the batch hold counts as a row naming no change. One that a single change holds goes to that change.
- `unrun_gate_is_no_red`: a gate refused before it ran anything, by another live gate's lock on its tree or by the build cache's disk
  floor, is no red: nothing is halved, searched or ejected. The runner waits the lock out, or drops free trees for room, and runs the
  gate again; where neither can help, it stops with the batch open. A gate beside a tier review is dropped, read neither way.
- `stop_after_green_is_no_red`: where the gates ran green and the landing stopped after them, on the claims round or on a green-gate stamp
  still refusing, the runner stops with the batch open, its line naming what is owed. Nothing is halved, searched or ejected.

There is no escape. A batch that should not wait is ended by `make lane-end BATCH=<id> REASON="<why>"`, on the round arbiter's ruling.
