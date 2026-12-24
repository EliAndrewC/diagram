# What to move out of the three shared crates (519 T23, 2026-12-23)

The question: an edit of `rust/guard/shared/base`, `shared/lane` or `shared/queue` makes nearly every crate stale. Which of their
often-edited code should move, and how much would each move save? The task: `specs/519-lane-builder-followups-12/tasks.md`, T23. Nothing
was compiled and no source was changed.

## The answer

Moving whole modules into crates of their own saves little. With every module of all three made a crate, which could not even be
built, 5.0% of the lines recompiled since 2026-12-20 are saved. The often-edited modules are named by the crates in the middle
(`records`, `hooks`, `event_log`, `queue`, `plan`), so everything above those is stale either way. Three smaller changes save 5.9%.

| rank | crate | verdict | crate builds saved | lines saved (M) | compile hours saved (modeled) |
|---|---|---|---|---|---|
| 1 | `shared/queue` | pays: what six crates read of it is read from below it, no split | 388 | 4.99 | 1.46 |
| 2 | `shared/lane` | pays: the list of knobs in `tiers.rs` becomes a settings file, no split | 365 | 4.38 | 1.94 |
| 3 | `shared/lane` with `shared/base` | pays, least: `coordinator`, `behind` and `guard_files` into one small crate | 47 | 1.59 | 0.64 |
| - | `shared/base` | leave it, but for `guard_files` | 114 at most | 3.80 at most | 1.53 at most |

- All three together save 816 of 16,854 crate builds, 11.20 of 188.77 M lines and 4.11 of 73.3 modeled hours.
- The tasks: T26 (the queue), T27 (the knobs) and T28 (the small crate) of feature 519 build them.
- The median commit stays at 18 stale crates and the mean goes from 31.2 to 29.6. Most commits that edit a shared crate edit another
  crate low in the graph too.
- These are what a build of the whole workspace after each commit would recompile. A builder's check compiles only the crates it
  changed and what they need, so a builder waits on less than this.
- With the commits that change comments alone left out, the same changes save 7.5% of the lines and the order stands.

## `shared/queue`: 46 crates above it, 27 after

- **What is edited.** 58 commits. `builder_queue/policy` was edited by 29 of them, `repairs` by 14, `readings` by 11, `handout/idle` and
  `builder_queue.rs` by 10 each.
- **Why no split.** 17 of its 23 modules are one knot, each reaching every other. A crate for each saves 0.1%.
- **The change.** Six of the crates that name it name only a few things that need nothing of the queue:

| step | crates freed from naming the queue | what moves | crates above | lines saved (M), steps added up |
|---|---|---|---|---|
| 1 | `rustc`, `land_base`, `land_carry`, `measure_session` | nothing: `FILE`, `FIXUP`, `INTEGRATE`, `Repair` and `WHY_ON_TOP` are `l7r_lane::repair_type`'s, re-exported | 45 | 0.68 |
| 2 | `measure_time` | a task's class tags (`bugfix`, `blocking`, `detection`, `measurement`), `BUILDERS` and `recorded` | 43 | 1.80 |
| 3 | `plan` | the reading of a queue line: `Entry`, `parse` and the word readers it calls in `elsewhere`, `gm` and `lane` | 27 | 4.99 |

- **Step 3 is the one that pays.** `plan` has 35 crates above it and names the queue once, `builder_queue::parse` in
  `plan/procedure/close/scope.rs`. Two commits touched the reading of a line since 2026-12-20, one of them comments alone.
- `parse` needs `l7r_records::procedure` and `l7r_base::names`, both below `l7r_lane`, so no new crate is needed.

## `shared/lane`: 62 crates above it

- **What is edited.** 63 commits: `lane_log` and `lane_wake` by 13 each, `tiers` by 12, `builder_brief` by 8, `pool_hold` by 7,
  `coordinator` by 6.
- **`tiers.rs`.** 10 of its 12 commits add a knob to the list `KNOBS`, or reword what one says it sets. Read from a settings file as the
  tools run, such an edit makes no crate stale. 7 of the 10 touch little else, and those give the whole saving.
- Kept in Rust, in a crate above with `describe` and `set`, the list saves 3.07 M lines and 1.54 h in place of 4.38 and 1.94.
- 499 T83, open, plans one settings file for counts and toggles, so the list belongs in that file.
- **`coordinator` and `behind`** (322 lines) say which paths the coordinating session may keep or be behind on. Four crates name them,
  with 22 above. With `base`'s `guard_files` (123 lines, a list of folders) they make one crate with 27 above.
- **Not worth it.** Each cut below moves 2k to 16k lines, and saves less for each line moved than the three above:

| cut | crates above what moves | lines saved (M) | hours saved (modeled) |
|---|---|---|---|
| all but the three modules `event_log` names (16.2k lines) | 58 | 2.01 | 0.56 |
| the log, the wake and what reads them (9.7k) | 56 | 1.57 | 0.66 |
| the wake alone (5.1k) | 53 | 1.06 | 0.38 |
| eight modules few crates name (2.0k) | 33 | 1.00 | 0.39 |

  Added to the three changes that pay, the first row brings 1.43 M lines more and the wake alone 1.08 M (`replay.txt`, "all, and ...").

## `shared/base`: leave it

- **What is edited.** 44 commits, each making 78 crates stale. `tool.rs` was edited by 9 and `builder_pool.rs` by 8, by commits
  with no subject in common, so nothing in them is a list to take out.
- `tool` alone would still have 76 crates above it and `builder_pool` 77. Both out save 0.19 M lines, and `builder_pool` and
  `layout` name each other.
- Eight modules few crates name (2.3k lines) save 1.18 M lines and 0.38 h, over a third of the lines `guard_files`'.

## Method

- `model.py` reads each crate's manifest and the names its library holds, tests and comments out, `use`d names followed. It lays the
  commits to `rust/` since 2026-12-20 00:00 at `0c81341e4f`, merges out, over that graph: 541, of which 411 change code.
- `replay.py` charges a commit the pieces it edits and, unless it edits tests alone, every crate built on one (501 T90's method,
  `../../2026-12-22/501-t90-four-crate-splits/results.md`). `cuts.py` holds the cuts, `replay.txt` their figures.
- `modules.txt` gives each module alone: its commits and the crates above it. `graph.py`, `knot.py` and `outside.py` print what names
  what. `edges.py` drops one crate's dependency at a time, which is how `plan`'s was found.
- A commit was called a knob commit by reading its change to `tiers.rs` (`KNOB_COMMITS` in `cuts.py`).
- Modeled seconds are 501 T90's straight lines over measured crates: 0.95 s + 0.98 s a thousand lines at opt-level 0, 12.06 s + 4.15 s
  at opt-level 2. They are compile time; whether anyone waited on it was not measured.

To rerun, from the tree's root: `python3 <this folder>/replay.py . . "2026-12-20 00:00" <rev>`, with `each` after it for `modules.txt`.

## Limits

- The task's figures (77, 62 and 47 stale; 433 commits; 51 and 45 edits) were taken at `6333c65634` from cargo's own graph. These read the
  manifests, a few hours later, and charge a file whose crate was split since to the crate that holds it now, so they differ a little:
  78, 63 and 47 stale with the crate itself; 63 and 58 edits.
- An edit of code that a cut moves by name (`parse`, the class tags) is still charged to the crate it left.
- A knob commit that also adds a function reading the knob would edit the crate that uses it. That is not charged, so the knobs' figure
  is a little high.
- The week was one of splits and comment sweeps, which touch many crates at once. A quieter week would give the cuts a larger share.
