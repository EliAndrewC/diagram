# l7r_guard_run_state split along its module graph into three crates (501 T46, 2026-12-21)

The question: the first of the two tool crates 499 T99 left over 20k lines, in 497 T93's ranking (`../497-t93-queue-split/rank.txt`),
is `l7r_guard_run_state` (43.3k lines at staging's tip `186995f060`, 45 commits since 2026-12-14). Which cut of its module graph gives
crates of about 10-20k, and what does it do to what a commit recompiles? The task: `specs/501-lane-builder-followups-8/tasks.md`, T46
(one hand-in a crate, in the ranked order).

## Method

- The module graph: `graph.py` over `186995f060`'s `rust/guard/run_state/src/guards/` (`graph-before.txt`): a node a guard, its lib and
  test lines, the commits that touched it, and each line that names another guard.
- `candidates.py` (`candidates.txt`) charges the week's commits to five cuts of that graph before any was built.
- `replay.py` (499 T99's, its paths changed) lays the same commits over the crates as built, before (`186995f060`'s `rust/`, extracted
  to a scratch directory) and after (this tree); lines are each crate's `.rs` lines, tests counted (`replay.txt`).

## The graph

- 22 guards, no knot but one: `finished_run_hooks` and `stall_watchdog_hooks` name each other.
- `scratch_sweep_hooks` (8.1k), `clone_sync_hooks` (2.7k) and `idle_tests_hooks` (1.4k) name no guard and none names them.
- `make_only_hooks`, `guard_file_hooks`, `readme_hooks`, `context_cap_hooks`, `static_runs_hooks`, `no_poll_hooks`, `shell_check_hooks`
  and `gate_hooks` name one another alone, but for `static_runs_hooks`' test, which runs `measure_hooks`. `gate_write_hooks` names both
  `make_only_hooks` and `finished_run_hooks`' `Procs`.
- `l7r_guard_session` read the crate in four places: `finished_run_hooks::runs`, `stall_watchdog_hooks::pass`, the context cap's
  figure (a copy of `l7r_lane::context::CAP_TOKENS`) and `clone_sync_hooks::solo`, which no other module read.

## The cuts weighed

| cut | lines | its own crates, a commit | with every crate built on them |
|---|---|---|---|
| as it stood | 43.3k | 43.3k | 76.1k |
| the sweeps out alone | 31.0k, 12.3k | 27.1k | 49.7k |
| three, `run_state` over the command rules | 16.6k, 14.4k, 12.3k | 19.2k | 45.9k |
| three, the command rules over `run_state`, the session on both | 14.7k, 16.3k, 12.3k | 19.5k | 45.7k |
| the same, the session on `run_state` alone (taken) | 14.7k, 16.3k, 12.3k | 19.5k | 38.1k |

## What each commit recompiles, as built

| mean lines a commit (45 commits) | before | after |
|---|---|---|
| the crates it edits | 43.3k | 20.7k |
| the largest crate it edits | 43.3k | 15.3k |
| with every crate built on them | 76.1k | 38.7k (median 22.7k) |

- `l7r_guard_run_state` 14.7k, `l7r_guard_command_rules` 16.3k, `l7r_guard_upkeep` 12.2k; commits touching each 20, 20 and 21.
- `l7r_guard_session` (28.7k) and `l7r_guard_command_rules` build on `run_state`; `l7r_guard` alone builds on the other two.
- As built is 0.6k over the candidate's figure with dependents and 1.2k over its own-crate one: two commits of the week edited `solo`,
  now the session's own file, and are charged the session.

## Limits

- Compile memory and wall seconds were NOT measured; the figures are lines alone. The replay counts no dev-dependency, and holds the
  week's commits to today's sizes.
