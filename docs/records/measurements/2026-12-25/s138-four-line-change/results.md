# What a 4-line change of a gate crate takes, step by step (S138)

2026-12-25. The question, the GM's, of 524 T71's 32.6 minutes: "Why should a 4 line change take even 10 minutes?!"

**Answer.** It should take about 1 minute of machine time, and in a tree whose last build is current it took about 2 on the loaded machine.
T71's own 33 minutes were mostly compiling crates its change did not touch: 804 s went on a build of the whole gate tool, which S134 has
since cut to 4 crates, and 342 s on compiling 23 crates where 1 was needed. Two causes stand and are filed: the hand-in (S166) and crates
compiled again though their content had not changed (S167). The time before the compile is S156's already. No step was taken out or added.

## 524 T71, second by second

Tree b7, 2026-12-25 06:23:36 to 06:56:32 UTC, 1,976 s, from its transcript and the event log. The work waited on every row.

| what the builder did | seconds |
|---|---|
| tree handed out, brief read | 34 |
| the cause found | 166 |
| the edit | 24 |
| plan section and `make decide`, first ask | 58 |
| `make builder-checks`: before the compile | 186 |
| the same: waiting for a compiler place | 109 |
| the same: compiling 23 crates | 342 |
| the same: 1 s of tests and its close | 3 |
| `make builder-checks` again, the plan files having moved | 91 |
| its own build of the whole gate tool, 78 crates, to run the changed check once over the tree | 804 |
| `make builder-done` | 145 |
| between the steps | 14 |

The second `make decide` (41 s) and the plan review (27 s) ran beside the checks. The tool build is the one the first notes could not trace:
the builder asked for it by `L7R_GATE_OWN_BUILD=1`.

## Each step, now, beside what it should take

One 4-line change of `rust/gate/crates/checks/src/checks/research_pointers.rs`, the file T71 changed, in tree b9 at a load of 26 to 47 on 22
cores. "Quiet" is not a run made here: the load was never under 15 in the two days before, and other sessions' work was not stopped for
this. It is the median of the logged runs of 2026-12-17 to 12-25 made at a load under 10 (`steps_by_load.txt`). "Should" is an estimate
from what the step has to read or compile, not a measurement.

| step | loaded, build current | loaded, tree just freed | quiet, from the logs | should | over twice? |
|---|---|---|---|---|---|
| before the compile | 23 s, 21 s | 9 s, 26 s, 20 s | none logged under 10; 21.8 s at a load of 10 to 25 (31 runs) | 3 s: some git reads and one changed file | yes: S156 |
| wait for a compiler place | 0 s | over 105 s, 8 s, 60 s | in the build's figure | 0 s | yes: S148 and S157 hold the builds that fill the places |
| compile | 13 s, 10 s: 1 crate | about 160 s over two runs: 24 crates | 5.5 s for this crate alone (6 runs); 105 s for 20 to 26 crates (3 runs) | 6 s: 1 crate and its tests | in a freed tree, yes: S167 |
| its covering tests, 26 of 350 | 0.3 s | 0.3 s | - | 0.3 s | no |
| `make decide` and `make plan-delta` | 0.6 s and 0.8 s on this task's own section, no bundle built; 11.6 s logged at 25 to 50 (322 calls) | the same | 1.6 s (7 calls) | 2 s | on the median under load, yes; not filed: the load, not a step of its own |
| the gate command run from the tree's own code | - | 75 s, 25 of them its wait and build of 4 crates | - | 20 s | not filed: S134 landed hours before; the other 50 s were not traced |
| `make builder-done` | 62 s, median of 402 passed on 12-24 and 25 | the same | 10.1 s (19 runs) | 5 to 10 s: a fetch, a pick, a commit, some refs | yes: S166 |

Whole calls: `make builder-checks` 39 s with the build current; `make rust-test ONLY=` 19 s; `make builder-checks` with nothing changed since
the last 35 s. Brief reading and the edit are the model's own time and were timed in T71 alone.

The just-freed run was cut twice by this measurement's own 165 s limit, set below the 170 s the checks are built to outlive, so its compile is
summed from the files the build wrote (10:16:16 to 10:18:26) and the third run (29 s after its wait), and its total is not given.

## Why 23 crates for a change in one

Cargo judges a crate by its files' TIMES, and compiles again everything built on it. `checks` is built on some 22 crates of the workspace,
and `l7r_base` is under nearly all of them, so a new time on one file of `l7r_base` compiles them all.

- **T71**: since b7's last build two files of `l7r_base` (`transcript/backward.rs`, `transcript/grown.rs`) had changed, in COMMENT lines alone.
  That alone is enough for all 23. The slot-tell row's "a workspace file ... moved" was the slot's own judgment, for comments
  added to `rust/Cargo.toml` and `.cargo/config.toml`; cargo compiles nothing for those (S150), so it was not the cause. S161 holds the rest.
- **b9 today**: 24 crates, though between its last build and this task no library file of theirs had other content (one test file had).
  The hand-in took S129's work out and put it back, and the park at develop did so again (reflog, 10:03:50 to 10:11:44); each wrote
  `l7r_base/src/diff.rs` and others with a new time.
- **Shown by trial**: with the build current, `touch` on that one file and a 4-line change compiled 22 crates in 46.9 s, where the change
  alone compiled 1 in 10 to 13 s.

How often, over the 447 handouts of b1 to b11 that followed a hand-in, 2026-12-23 to 12-25 (`file_times.txt`): 237 gave a library file a new
time at the content the tree last held; for 87 one of them was in `l7r_base` with no real change there. `l7r_base` had really changed in 213,
33 of them in comment lines alone. These are counted from commits: whether each tree had built that content was not checked, so 87 is the
most it can be.

## Filed, largest first

| task | what | worth, estimated |
|---|---|---|
| S166 | the hand-in, 62 s at the median against 10 s on a quiet machine | up to 210 builder-minutes a day: 244 hand-ins a day at 52 s; load is part of the 52 |
| S156 (open already) | the checks before the compile | its own figures |
| S167 | crates compiled again at the same content | up to 20 builder-minutes a day: 33 handouts at 36 s |

## How to run it again

`steps_by_load.py <tsv of utc and load>` and `file_times.py <since>`; `runs.txt` has the timed runs, each followed by its Phase rows in the event log.
