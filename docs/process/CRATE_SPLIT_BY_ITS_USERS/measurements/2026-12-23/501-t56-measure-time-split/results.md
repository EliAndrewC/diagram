# l7r_gate_measure_time split by who uses its parts into four crates (501 T56, 2026-12-23)

The question: `l7r_gate_measure_time` (41.1k lines, 48 commits since 2026-12-16) was the last tool crate 499 T99 left over 20k lines.
Which cut separates the groups that use its parts (RN-251), and what does it do to what a commit recompiles? The task:
`specs/501-lane-builder-followups-8/tasks.md`, T56. Everything below was read at `3bdd5abbba`.

## Method

- `graph.py` (`graph-before.txt`, 501 T46's with its paths changed): a node a module, its lib and test lines, the commits that touched
  it, and each line that names another module.
- `candidates.py` (`candidates.txt`): the 860 commits to `rust/` since 2026-12-16 charged to five cuts before one was built. A commit is
  charged the crates it edits and, where it edits code that is not a test, every crate built on them.
- `replay.py` (`replay.txt`): the same commits over the crates as they stood and as built, both read from their manifests.

## Who used which part

| part | lines | read by |
|---|---|---|
| the event lines, where-time, the feature report, and the names shared with the task times | 12.9k | `measure`, `measure_lane`, `measure_session`, `land_hand_in` |
| the usage log | 5.0k | `measure`, `land_hand_in` (and through it the landing crates) |
| the task times, figures, spent, prompt heads | 16.9k | `measure`, `measure_lane` |
| the sampler | 6.6k | `measure` |

What tied them together was small: the booking categories, a command's class, the pool's holds, the ticks, the `SINCE=last` marker, a time
as text and the samples' file names. They stand in `measure_where`'s `shared` module.

## The cuts weighed

| cut | its commits, lines each with all built on them | saved, its own commits |
|---|---|---|
| as it stood | 523.2k | |
| two: where-time below the rest | 516.3k | 0.33M |
| three: the usage log and the sampler above it, as one | 505.0k | 0.87M |
| four: the usage log apart from the sampler (taken) | 500.8k | 1.07M |
| five: the event lines apart too | 498.7k | 1.17M |

## As built

| over the week's commits | before | after |
|---|---|---|
| the split crates' own lines, a commit to them | 41.1k | 18.4k |
| with every crate built on them, a commit to them | 523.2k | 501.0k |
| all commits to `rust/` | 258.23M | 256.91M |

- Crates above each: `measure_where` 17, `measure_usage` 13, `measure_time` 4, `measure_sampler` 3; `l7r_gate_measure_time` had 14.
- The saving with dependents is 4% of a commit's lines, not half, because most of those commits edit other crates too, whose
  dependents are rebuilt all the same.

## Limits

- Lines alone: compile seconds and memory were NOT measured. The replay counts no dev-dependency, and holds the week to today's sizes.
