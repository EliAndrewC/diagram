# The land and task crates split by their module graphs (497 T92, 2026-12-20)

The question: `l7r_gate_land` (59.0k lines) and `l7r_gate_task` (57.4k) were the two largest tool crates, and most of a week's commits
touched one. What does cutting each into six crates by its module graph do to what a commit recompiles? The task:
`specs/497-lane-builder-followups-6/tasks.md`, T92.

## Method

`graph.py` reads each crate's `use` and `super::` edges by module (`graph-before.txt`: the import cycles, and each module's lines and
the modules it reads). `replay.py` laid develop's commits since 2026-12-13 over candidate cuts before any file moved
(`replay-candidates.txt`), and the cut with every piece was taken. `replay-after.py` lays the same week over the crates as built
(`replay.txt`): each crate's dependencies are its manifest's own, a file's crate today is `moved.json`'s (583 old paths to their new ones).
A commit is charged every crate it edits and, for an edit outside the tests, every crate built on one; the other crates it edits are
left out of both sides. The lines are each crate's `.rs` lines, tests counted.

## What each commit recompiles

242 commits since 2026-12-13 touched either crate (`replay.txt`).

| mean lines a commit | before | after |
|---|---|---|
| the crates it edits | 72.2k | 26.1k |
| the largest crate it edits | 58.4k | 15.8k |
| with every land, task and lane crate and the binary built on them | 186.9k | 133.8k |

The pieces most often touched: `task_brief` 96 commits, `land_hand_in` 69, `land_carry` 54, `land_filing` 48.

## The cut

Lines: `task_base` 2.1k, `task_tree` 17.8k, `task_tick` 9.0k, `task_brief` 18.7k, `task_add` 9.8k, `task` 0.1k; `land_base` 2.6k,
`land_carry` 17.6k, `land_filing` 12.3k, `land_run` 12.1k, `land_hand_in` 14.3k, `land` 0.2k.

- task's two import cycles and land's three were closed by moving small items down into the base crates; files were moved, not rewritten.
- No facade: each lane crate names the pieces it reads, so `lane_base` builds on `land_base` and `task_base` alone.
- The command lines (`task`, `land`) hold only their dispatch; their tests check every verb reaches its piece.
- Test fixtures shared across crates moved behind each crate's `testkit` feature (`task_base`, `task_tree`'s `world.rs`, `land_base`,
  `land_run`), and the `task_tree` tests that drove the brief, the queue or the hand-in moved up into `task_brief`.

## What it shows

1. **A commit's own crates recompile 64% fewer lines** (72.2k to 26.1k), and its largest crate a quarter of what it was.
2. **What stands above moves less**: 28% fewer lines with the lane and the binary, since an edit low in `task_tree` or `land_base`
   still rebuilds most of the lane.
3. **`land_hand_in` builds on nine of the eleven other pieces**: the hand-in asks the landing's first pass and the task gate's brief.

## Limits

- Compile memory and wall seconds were NOT measured here (494 T35 measured them for the lane's split); the figures are lines alone.
- The replay counts lines, not rustc's work: a crate's generic code and its dependencies' build are not weighed.
