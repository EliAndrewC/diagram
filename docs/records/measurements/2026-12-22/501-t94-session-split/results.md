# l7r_guard_session split along its module graph into three crates (501 T94, 2026-12-22)

The question: 501 T90 (`../501-t90-four-crate-splits/results.md`) says to split `l7r_guard_session` in three. Does its cut still win when
weighed again before it is built, and what does a commit recompile once it is? The task:
`specs/501-lane-builder-followups-8/tasks.md`, T94.

## The answer

A commit's own crates recompile 13.7k lines against 29.2k, and 18.7k against 34.2k with the crate built on them. The crates:

| crate | lines | guards | builds on |
|---|---|---|---|
| `l7r_guard_session` | 10.5k | `agent_model`, `agent_prefix`, `builder_brief`, `coordinator`, `review_round`, `workflow` | no family |
| `l7r_guard_builders` | 11.0k | `builder_confine`, `last_run`, `builder_stop`, `pool_idle` | `run_state` |
| `l7r_guard_questions` | 7.7k | `escalation`, `wake_calls` | `run_state` |

## Method

- `cuts.py` is T90's cuts of this crate and one more; T90's own `replay.py`, run beside it, charged the 700 commits to `rust/` since
  2026-12-15 09:23:29 -0500 at `c2c9c04bc6` to each (`candidates.txt`). Nothing was built for this step.
- `replay.py` (501 T46's, its paths changed) lays the 48 commits that touched `rust/guard/session/src/` over the crates as built, before
  (`c2c9c04bc6`'s `rust/`) and after (this tree). Lines are each crate's `.rs` lines, tests counted (`replay.txt`).

## The cuts weighed

| cut | a commit's own crates | with the crates built on them | saved a week over every commit (M lines) |
|---|---|---|---|
| the pool's idle guard out alone | 21.8k | 26.8k | 0.38 |
| the builders' and the pool's guards out | 17.1k | 22.1k | 0.69 |
| three, the questions building on `session` (T90's) | 13.1k | 19.8k | 1.35 |
| three, none building on another (taken) | 13.1k | 18.1k | 1.48 |

- T90's three left the questions reading two helpers of `session`, so each edit of `session` rebuilt them too.
- `lines_kept` (Python's `str.splitlines(keepends=True)`) moved to `l7r_base::py_text`, where the crate's other readers take it.
- `common_of` needed no move: `l7r_base::layout::common_git_dir` answers the same directory.

## As built

| mean lines a commit (48 commits) | before | after |
|---|---|---|
| the crates it edits | 29.2k | 13.7k |
| the largest crate it edits | 29.2k | 10.8k |
| with every crate built on them | 34.2k | 18.7k (median 17.5k) |

- Commits touching each: `builders` 39, `session` 16, `questions` 8.
- `session` no longer names `run_state`, so an edit of `run_state`'s library recompiles 56.3k lines against 66.8k.

## Limits

- Compile seconds and memory after the split were NOT measured. T90's model puts the largest test build near 0.32 GiB against 0.52.
- The 48 commits are those since the crate has existed; the 117 in `candidates.txt` count its guards' older places too.
- The replay counts no dev-dependency, and holds the week's commits to today's sizes.
