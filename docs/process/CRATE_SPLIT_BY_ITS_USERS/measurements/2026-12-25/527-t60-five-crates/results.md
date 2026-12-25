# Five tool crates past 20,000 lines: which to split (527 T60, 2026-12-25)

The question: for `l7r_gate_rustc`, `l7r_gate_reviews`, `l7r_queue`, `l7r_gate_lane_dispatch` and `l7r_gate_lane_batch`, does a split spare
compiling, and which should come first? Nothing was compiled to answer it.

## The answer

- **Split: `l7r_gate_reviews`**, in three by who uses what. Replayed on the moved tree, the week's 1,318 commits to `rust/` recompile
  521.80M lines where they recompiled 527.17M, 5.37M fewer (1.0%), and 193.35 modeled compile hours where they took 194.60 (0.64% fewer).
- **Left whole: the other four.** The best cut found for each saves next to nothing, or costs time.

| crate | lines | its best cut | lines saved (M) | modeled hours saved | verdict |
|---|---|---|---|---|---|
| `l7r_gate_reviews` | 30.8k | what a delta owes out, and the ledger out | 5.40 | 1.34 (0.69%) | split |
| `l7r_gate_rustc` | 34.1k | the running of a cargo call (slots, locks, `World`) below | 0.57 | 0.03 (0.02%) | whole |
| `l7r_queue` | 28.6k | the facts, the memo and the staging start below | 0.16 | -0.05 | whole |
| `l7r_gate_lane_dispatch` | 26.9k | the tier review's bundle and `moot` below | 0.04 | -0.22 | whole |
| `l7r_gate_lane_batch` | 23.4k | the fix-up's carry above, or four small modules below | 0.00 | -0.26 | whole |

- **Why `reviews` pays.** 46 crates stood above it, and most read one part of it. Now 28 stand above what a delta owes (14.4k lines), 32
  above the ledger (8.8k) and 48 above what is left (7.2k), the two new crates among them.
- **Why the others do not.** `rustc` has one crate of ours above it, the program that runs it. In the queue and the two lane crates, the same crates use
  every part, so a cut adds a crate to build and spares none.
- **Another cut of the queue, by another script.** Its idle handout, declined by 519 T35, was priced again with that task's `cuts.py`
  over the same commits: 1,196 of 754,974 modeled seconds saved (0.16%), and 382 crate builds added. That script fits its seconds to other builds
  and reads three more shared crates as cut by module, so its figure does not compare with the table's.

## What would reopen each

The replay run again over a later week, showing a cut of one of the four that saves more than 0.45% of the modeled hours (the ident's GUESS).
For `rustc`, more crates built on it.

## Method

- `graph.py` (501 T90's) prints each crate's modules, what each names, and the knots of modules that name each other.
- `replay.py` (501 T90's, with the two flat lane crates read as if under one folder) lays each commit since 2026-12-18, at staging's
  `7520b6a5b7`, over the cuts in `cuts.py`. A commit is charged each piece it edits and, unless it edits tests alone, every crate built on one.
- `replay.txt` is the run on the tree before the move, `replay-after.txt` on the moved tree. Since 2026-12-22 alone, the same cut of `reviews` still
  leads (4.77M lines, 1.23 hours) and none of the other four's reaches 0.01 hours.

To rerun, from a tree's root: `python3 <this folder>/replay.py . . 2026-12-18 7520b6a5b7`.

## Limits

- Compile seconds are modeled, by a straight line through 477 T664's builds of whole crates. No compile was timed before or after.
- The four's cuts are the ones their module graphs suggested, not every cut there could be.
- The test fixtures' crate, `l7r_gate_review_worlds`, is built for tests alone and is not charged: an edit of it rebuilds the tests of three.
