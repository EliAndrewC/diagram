# The three names the lane reads of `l7r_gate_rustc`, moved below it (501 T98, 2026-12-22)

The question: 501 T90 (`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-22/501-t90-four-crate-splits/results.md`) said to move three names out of `l7r_gate_rustc` in place of a split.
With them moved, how many crates are built on it, and how many lines does an edit of it rebuild? The task:
`specs/501-lane-builder-followups-8/tasks.md`, T98.

## The answer

| crate | lines | crates built on it | lines with them |
|---|---|---|---|
| `l7r_gate_rustc` before (`c05891e5ac`) | 35,682 | 11 | 150,634 |
| `l7r_gate_rustc` after | 35,350 | 2 | 36,654 |
| `l7r_gate_rustc_base`, new | 438 | 12 | 150,740 |

- An edit of the checks rebuilds 36.7k lines, not 150.6k. T90's 38.8k against 134.8k is the mean a commit over a week's commits, most of
  which touch other crates too.
- The two left are the program that carries the `rust` verb, `l7r_gate_program_rest`, and `l7r_gate` over it.
- An edit of the new crate still rebuilds everything the old one did. T90 found at most 8 of the week's 109 commits touching what moved.

## Method

`built_on.py` reads each manifest's `[dependencies]` under `rust/`, follows them upward from the crate named, and adds up the `.rs`
lines (tests counted, `target` left out). Before is `git archive c05891e5ac rust` in a scratch directory; after is this task's tree.

To rerun: `python3 built_on.py <tree> l7r_gate_rustc l7r_gate_rustc_base`.

## Limits

- The plan section's 437 lines for the new crate were counted before a test's one-line rule citation was added; the table is the tree handed in.
- Lines, not seconds or memory: no build was timed.
- Dev-dependencies are not counted, as in T90. `l7r_gate_lane_runner`'s, the one that named `rustc`, names the new crate now.
