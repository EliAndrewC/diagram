# The event log's guard taken out of l7r_queue (497 T93, 2026-12-21)

The question: of the six tool crates still over 20k lines on 2026-12-20 (`l7r_guard_run_state`, `l7r_records`, `l7r_gate_measure_time`,
`l7r_queue`, `l7r_gate_checks`, `l7r_gate_lane_batch`), which cut saves most over a week of commits, and what does the first one's cut do
to what a commit recompiles? The task: `specs/497-lane-builder-followups-6/tasks.md`, T93 (one hand-in a crate, in the ranked order).

## Method

- `rank.py` ranks the six over develop's commits since 2026-12-14 (tree `c55689f970`): for each commit to a crate, the lines it would
  save if every top-level module were its own crate - the crate's own lines past 15k, and the dependents no longer built because they
  name none of the touched modules. An optimistic bound, the same for all six (`rank.txt`).
- `graph.py` reads `l7r_queue`'s module graph (`graph-before.txt`: each module's library and test lines and the modules it names).
- `replay-candidates.py` laid the week over three cuts before any file moved, each dependent's pieces read from what its library names
  (`replay-candidates.txt`); `replay-after.py` lays the same 39 commits over the crates as built, before (develop's tip) and after, each
  crate's dependents read from the manifests' own `[dependencies]` (`replay.txt`). Lines are each crate's `.rs` lines, tests counted.

## The ranking

| crate | lines | commits | saved (optimistic, M lines) |
|---|---|---|---|
| `l7r_queue` | 37.3k | 39 | 4.52 |
| `l7r_gate_checks` | 37.6k | 84 | 1.89 |
| `l7r_records` | 40.9k | 27 | 1.52 |
| `l7r_gate_lane_batch` | 35.7k | 55 | 1.14 |
| `l7r_guard_run_state` | 42.8k | 33 | 0.92 |
| `l7r_gate_measure_time` | 40.9k | 27 | 0.70 |

`l7r_queue` first: 42 crates are built on it, and 18 of them name its event log's guard and nothing else of it.

## The cut

`l7r_queue`'s module graph is one knot: `builder_queue::policy` names the root, `facts`, `repairs`, `staging_start`, `set_down_hooks`
and more, and each of those names `policy` back (`graph-before.txt`). The one module outside it is `guards::event_log_hooks`, whose only
edge in is three agent readers of `set_down_hooks/builders.rs`. Those readers (`builder_brief`, `agent_builder`, `page_session_brief`,
`page_session_listed`, `session_dispatched`, `parent_of`, `task_ids`, `meta`, `prompt_text`) name nothing of the queue, so they moved
with the guard into `l7r_event_log` (`rust/guard/shared/event_log/`, `agents.rs`). It builds on `base`, `records`, `hooks` and `lane`, and
the queue builds on it.

## What each commit recompiles

39 commits since 2026-12-14 touched `l7r_queue` (`replay.txt`).

| mean lines a commit | before | after |
|---|---|---|
| the crates it edits | 37.3k | 28.0k |
| the largest crate it edits | 37.3k | 27.2k |
| with every crate built on them | 636.0k | 530.6k |

Crates built on `l7r_queue`: 42 before, 33 after; `arbiter`, `bundle`, `measure`, `pages`, `pool`, `reviews`, `land_run` and the
guard's `tree_rules` now name the event log alone, and `task_base` named the queue for nothing.

## What it shows

1. **A queue commit's rebuild falls 17%** (636.0k to 530.6k lines with what is built on it), as nine crates no longer build on it.
2. **An event log commit rebuilds as much as before**: the queue builds on the event log, so its 8 commits still reach all 42.
3. **`l7r_queue` stays at 29.4k**, over the task's 10-20k: the rest is the knob of `policy`, `repairs`, `facts` and the set-down guard's
   readings, which no file move parts. Filed as a follow-up (the plan's section of T93).

## Limits

- Compile memory and wall seconds were NOT measured; the figures are lines alone, and rustc's work is not weighed by them.
- The candidates' replay read each dependent's pieces from the names in its sources; the after replay from its manifest, which is
  what cargo rebuilds by, so the two do not agree to the line (571.8k against 530.6k for the same cut).
