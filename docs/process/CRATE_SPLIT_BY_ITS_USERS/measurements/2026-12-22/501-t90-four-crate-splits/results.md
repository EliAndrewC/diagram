# Four tool crates over 25k lines: which to split, and where (501 T90, 2026-12-22)

The question: `l7r_gate_rustc`, `l7r_gate_reviews`, `l7r_guard_session` and `l7r_gate_plan` stand on no split list. What would splitting
each save, and which is worth it now? The task: `specs/501-lane-builder-followups-8/tasks.md`, T90. Nothing was compiled and no source
was changed.

## The answer

Ranked by the lines a week of commits would no longer recompile. "Every commit" counts all 694 commits to `rust/`, not only the
crate's own, so it includes what a split costs when a crate below it changes.

| rank | crate | lines | verdict | saved, its own commits (M lines) | saved, every commit (M lines) | saved, every commit (compile hours, modeled) |
|---|---|---|---|---|---|---|
| 1 | `rust/gate/crates/reviews` | 32.5k | split now: `wait_reply` out | 11.56 | 8.94 | 2.57 |
| 2 | `rust/gate/crates/rustc` | 35.7k | do not split; move three names out | 10.47 | 6.50 | 1.86 |
| 3 | `rust/gate/crates/plan` | 28.0k | split now: the procedures' verbs out | 3.82 | 6.23 | 1.78 |
| 4 | `rust/guard/session` | 29.1k | split now, in three | 1.67 | 1.35 | 0.25 |

- The first three save because fewer crates rebuild, not because the crate gets smaller. 41, 11 and 35 crates are built on them.
- `session` is last by this measure, since only `l7r_guard` is built on it. It is first by what builders wait for: its own builds took
  3,840 s a day, against 1,581 to 2,218 s for the others. It compiles at opt-level 2, about four times the seconds a line.
- The four savings overlap (one commit can touch two of the crates), so they do not add up to one total.
- The tasks: T93 (`reviews`), T94 (`session`) and T96 (`plan`) build the cuts below. T98 moves `rustc`'s three names, in place of T92.

## Each crate

### `reviews`: split now

- **The graph.** 17 modules, two small knots: `owed`, `glyph`, `readings`, `prereq` and `checkpoint`; and `closing` with `gm_review`.
- **The cut.** `wait_reply` (2.6k lines) was edited by 41 of the week's 71 commits. `lane_dispatch` and the program alone read it. It
  names only `tier_review` and the reply helper, so it goes above the crate, and the crate's command line moves up with it.
- **After.** A commit rebuilds 238.7k lines with all built on it, against 401.5k.
- **What stays.** Taking out `tier_review`, and parting what a delta owes from the ledger, adds 0.84M lines to the 8.94M.
- **The risk.** 18 of the 41 edits fell on 2026-12-15 and 16, as the close-out workflow was written. Since 2026-12-19 it is 14 of 31, and
  the cut still saves most of what any cut of this crate does (2.98M of 3.36M lines).

### `rustc`: move three names, do not split

- **The graph.** 17 modules are one knot, through `kept`, `slot`, `phase`, `lint`, `cover` and `prewarm`, and most name the root's `World`.
- **The finding.** Eleven crates rebuild on each edit for three names: `BUILD_CRITICAL` (`lane_base`, `lane_tier`), `unit_tests_only`
  (`lane_snapshot`) and `declared` (`lane_tier`). `lane_batch` lists the crate and names it only in comments; `lane_runner` names it in a test.
- **After.** With the three below, 2 crates are built on it and a commit rebuilds 38.8k lines against 134.8k.
- **Why no split.** Parting the slots and `World` from the checks, and the pre-warm from both, adds 1.64M lines to the 6.50M. It needs
  `World` moved down, 18 references mended and one test kit shared by three crates.

### `plan`: split now

- **The graph.** 11 modules (`sections`, `status`, `task`, `procedure`, `lint` and more) are one knot.
- **The cut.** `procedure/close`, `apply` and `take` (3.9k lines with their tests) were edited by 49 of the week's 88 commits. Nothing in the knot calls
  them but the command line, and only `land_hand_in` and `task_brief` read them from outside. They go above, the command line with them.
- **After.** 16 crates are built on them, against 35. A commit rebuilds 241.0k lines against 284.3k.
- **What stays.** Parting the bundle, the record and the approach gate from the knot adds 1.03M lines to the 6.23M, for 13 references mended.

### `session`: split now, in three

- **The graph.** 12 guards, one knot (`builder_confine_hooks` with `last_run_hooks`), and only nine other pairs where one guard names another.
- **The cut.** The builders' and the pool's guards (`builder_confine`, `last_run`, `builder_stop`, `pool_idle`: 10.8k); the questions
  (`escalation`, `wake_calls`: 7.7k); the rest (10.5k), which the questions build on. No reference needs mending.
- **After.** A commit recompiles 12.9k lines of its own against 29.1k, and the largest test build peaks near 0.31 GiB against 0.52 (modeled).
- **Two or three.** Two crates save 0.69M lines over every commit and three 1.35M. Taking `pool_idle` out alone saves 0.38M and, modeled,
  costs compile time.

## Builders' own compile seconds

Builds of the crate alone that compiled just that crate, from the event log. The last column scales the day's seconds by the modeled
seconds of a commit's own crates after the cut.

| crate | builds | median (s) | 90th (s) | seconds a day | saved a day (modeled) |
|---|---|---|---|---|---|
| `session` (3.0 days, since it exists) | 165 | 41.2 | 165.2 | 3,840 | about 1,850 |
| `rustc` | 399 | 24.8 | 75.8 | 2,218 | 0 |
| `reviews` | 352 | 19.8 | 62.1 | 1,643 | about 850 |
| `plan` | 355 | 20.8 | 60.8 | 1,581 | about 450 |

## Method

- `graph.py` reads each crate's modules, their library and test lines, what each names, and the knots (`graph.txt`).
- `replay.py` lays the commits of develop since 2026-12-15 09:23:29 -0500 at `b8e6fdfbe2` over each cut in `cuts.py` (`replay.txt`), as 497
  T93 did. A commit is charged the pieces it edits and, unless it edits tests alone, every crate built on one. Lines count tests.
- `replay-since-19.txt` is the same from 2026-12-19, to show whether the week's early days decide the result. They do for the order:
  there `plan` saves 3.38M lines, `rustc` 3.18M, `reviews` 2.98M and `session` 0.74M over every commit. No verdict changes.
- The event log's build seconds are `builds.py`'s (`builds.txt`).
- Modeled seconds and memory: straight lines fitted over 32 crates of 477 T664's table
  (`docs/process/RUST_BUILD_SETTINGS/measurements/2026-12-16/477-t664-crate-peak-rss/ranked.tsv`). A test build takes 0.95 s + 0.98 s a thousand lines at opt-level 0
  (R2 0.92), 12.06 s + 4.15 s at opt-level 2 (R2 0.88), and peaks at 0.19 GiB + 0.0115 GiB a thousand lines (R2 0.99).

To rerun, from the tree's root: `python3 replay.py . . "<since>" <rev>`, `python3 graph.py rust/<crate>/src <main folder>` and
`python3 builds.py <git common dir> <since> <until>`.

## Limits

- Compile seconds and memory after a cut are MODELED. Each split's builder can measure its own with `make crate-split-build`.
- The model charges a whole test build a crate. Incremental builds cost less, and a landing builds several commits at once, so the hours
  rank the cuts and do not forecast a day.
- "As it stands" reads the crates' real dependencies; a cut reads the names in the sources, so a listed dependency no code uses drops out.
  Dev-dependencies are not counted on either side.
- References a root file makes to its own modules by a bare name are not seen as cycles. In `reviews`, `rustc` and `plan` those are the
  command line's calls, which is why it must move up.
- For `rustc`, edits to the moved functions are charged to the crate they left. At most 8 of the 109 commits touched them, so its 10.47M
  could be about 0.8M lower.
- The week's commits are held to today's sizes. A file whose crate was split within the week is charged to the crate that holds it now.
