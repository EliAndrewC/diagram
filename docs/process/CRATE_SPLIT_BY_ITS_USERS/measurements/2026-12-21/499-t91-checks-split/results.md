# The process checks taken out of l7r_gate_checks (499 T91, 2026-12-21)

The question: of the five tool crates 497 T93 left over 20k lines, the first in its ranking (`../497-t93-queue-split/rank.txt`) is
`l7r_gate_checks` (37.7k lines, 84 commits in the week). Which cut of its module graph gives crates of about 10-20k, and what does it do
to what a commit recompiles? The task: `specs/499-lane-builder-followups-7/tasks.md`, T91 (one hand-in a crate, in the ranked order).

## Method

- `graph.py` reads the crate's module graph at staging's tip `f0694f0c02` (`graph-before.txt`: each module under `checks/`, its library
  and test lines and the modules it names).
- `replay.py` (497 T93's `replay-after.py`, its paths changed) lays develop's commits to the crate since 2026-12-14 over the crates as
  built, before (`f0694f0c02`'s tree) and after (this tree). Each crate's dependents are read from the manifests' `[dependencies]`;
  lines are each crate's `.rs` lines, tests counted (`replay.txt`).

## The cut

Four modules form one cluster: `process_idents` (11.6k with tests), `process_self_assessment` (4.1k), `process_coverage` (1.4k) and
`decision_quiz` (3.5k). They name each other, and outside the cluster they name only `checks.rs`'s `Outcome` and `git_z`,
`file_scale`'s `delta_files`, `md_size`'s bar and, in one test, `documents`' frontmatter reader. No other module names them; only
`checks.rs`'s command line does. They moved whole to `l7r_gate_process_checks` (`rust/gate/crates/process_checks/`). The five
shared items went down to `l7r_gate_tree`'s `checks.rs`, which both crates already build on.

The direction: `l7r_gate_checks` builds on the process checks, because its command line asks them by name. In the week, 44 commits
touched only the rest of the crate and 30 only the process checks, so the rest is the side kept off the other's rebuild.
`land_carry`, `lane_dispatch` and `lane` named only `process_idents`, so they now build on the process checks alone.

## What each commit recompiles

| mean lines a commit (86 commits) | before | after |
|---|---|---|
| the crates it edits | 37.7k | 21.1k |
| the largest crate it edits | 37.7k | 18.8k |
| with every crate built on them | 189.5k | 153.9k |

Crates built on `l7r_gate_checks`: 16 before, 13 after. 56 of the commits touch the rest of the crate, 42 the process checks.

## Limits

- Compile memory and wall seconds were NOT measured; the figures are lines alone.
- The replay counts no dev-dependency, so a test build's reach is not in the figures.
