A full `make done` takes minutes, and a red it ends on is often one a check of seconds would have found: one wave's gate went
red about six times, each time on such a cause - a file edited while the gate ran, `building-programs.md` stale twice, stub
research pointers in found rows, two untested lines. So the gate checks what is cheap before what is dear, and a green says
something only of the tree it ran on.

- **`cheap_first`: a red the preflight finds costs seconds; the same red at the gate's end costs the whole gate.** The phase
  stops at its first failure, saying which step, and prints each derived file its regeneration changed so it is committed with
  the change. A probe test file a diagnosis left behind is refused first, since it would run in the full suite and could turn
  it red on its own. The record build is kept though it is most of the phase (43 of its 51 s at load 7.4 when it was built):
  the phase costs about a tenth of a gate. Measured since: a median of 17 s and a 90th percentile of 63 s over December's 200
  green gates, 11.9% of their time (`measurements/results/2026-12-13T10-59-29Z/`). The changed lines' coverage is not
  checked here: the gate's own coverage floor judges every changed line.
- **`verified_skips`: a tree already verified runs no test.** The gate's reuse path, for a tree nothing the gate exercises has
  changed on since its last green, starts nothing, and the preflight would start `make quick`. Its limit: a stale derived file
  is invisible to the reuse key, so this path does not catch it; `derived_in_quick` catches it at a builder's
  `make quick`, and `FULL=1` runs the preflight whatever the key says.
- **`derived_in_quick`: a stale derived file is found where it costs a builder seconds.** Each check is 0.4 to 0.7 s warm
  (2026-12-12), and it names the command that regenerates the file; found first at `make done`, it cost a red gate.
  `derived_quick.rs` refuses a `make quick` that misses one of the preflight's derived files.
- **`quick_engine_last`: the engine build is the one slow line of `make quick`.** `mode-a building-programs --check` builds
  `l7r-mode-a` from the tree's sources where stale, 342 s cold and 0.7 s warm (measured 2026-12-12), against 0.07 to 3.4 s
  for every other line; a cheap check behind it went red only after about 100 s. `derived_quick.rs` names each check that
  stands after an engine line.
- **`tree_still`: a green vouches for the tree the gate read, and no other.** An edit, a commit or a checkout while the gate
  runs may be one the gate never tested. The snapshot is taken after the preflight, which itself rewrites derived files. It
  reads tracked files alone (`git diff HEAD`), on a private index: the gate-write guard asks it while the gate runs, and a diff
  on the tree's own index took its lock and killed the gate's own commit there. A new untracked file is not seen, a limit its sources leave unexplained. A HEAD move is read file by file
  across the two commits, so a commit of bytes the gate already had moves nothing; a HEAD move that cannot be read is named as
  `HEAD`. A tracked map file rewritten mid-gate is a move whatever wrote it. Fired on 22 of 3,068 recorded gates, the last on
  2026-11-27.
- **`unseen_changes`: the claims round and the landing write records while a gate runs, and none is read by a phase of it.**
  Failing the gate on them would void it for a change it never vouched for. `known-seeds.txt` is the one tracked file the gate
  writes itself, measured on a gate run. Any other path, a record of another feature among them, is a move. The gate-write
  guard, which refuses an edit to a gated tree, asks this rule before it refuses, so an edit it passes cannot void the gate.
- **`PREFLIGHT_OK`**: skips the preflight, its reason required and logged; the tree check still runs. Its sources name no case
  it is for and none has been used since 2026-10-01; what to do instead is fix the red the preflight names and run again.
