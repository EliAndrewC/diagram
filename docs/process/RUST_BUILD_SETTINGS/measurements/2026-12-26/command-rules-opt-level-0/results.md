# `l7r_guard_command_rules` at opt-level 0 against 2 in test builds (S1594, 2026-12-26)

On 2026-12-25 it was the crate that cost most to compile. 19.4k lines, 10.5k of them tests. A `git clone --shared` of `0c12f5ecb9` with a
target of its own, one build slot, load 23 to 45, toolchain 1.87.0. Libraries at 2 on both sides.

| its own test build, processor s (user) | at 2 | at 0 |
|---|---|---|
| from nothing, libraries kept | 144, 115, 130, 144 | 18 (one run; wall 21) |
| after an edit of a used function | not measured | 4.3, 4.2, 3.8 |
| after one test added | 15.1, 5.6 | 4.2 |

At 2 the edits tried were of functions nothing calls (1.4 and 1.7 s), so that row has no fair figure for 2.

Where the 21 s go at 0 (`-Ztime-passes`): code generation 14.7, borrow checking 2.3, type checking 1.7, the link 1.0. The link of the
tests is no part of the trouble. At 2 the passes were not split out; what differs between the two sides is the optimizing alone.

| suite, processor s, by turns | at 2 | at 0 |
|---|---|---|
| its own, 9 runs each | mean 10.4 (4.3 to 15.8) | mean 11.4 (5.0 to 16.6) |
| `l7r_guard`'s, the one crate built on it, 6 each | mean 4.5 | mean 5.4 |

`make how-sure` on the first pair: CANNOT TELL (about 34 runs a side would show 5 s). The scratch clone's place fails seven tests of the
first suite and one of the second at both levels; `l7r_guard`'s two `idle_check` tests were left out. In a pool tree the first suite is green at 0.

## How often it is compiled from nothing

`steps.py`, the event logs of 2026-12-23 to 2026-12-25, steps of one crate alone:

| crate | builds that compiled | of 40 s or more | test steps | build min | test min |
|---|---|---|---|---|---|
| `command_rules` | 128 | 100 | 338 | 384 | 79 |
| the guard's other seven | 302 | 215 | 1,474 | 713 | 224 |

A build of 40 s or more is read as one from nothing, a GUESS: an edit's rebuild took 15 s at most. That is one to 3.4 test steps, where the
trial of 2026-12-23 kept the guard at 2 unless it was over one to five to nine suite runs.

Expected (GUESS): 100 such builds at about 110 s less each are 61 minutes a day, less some 3 for the two suites. Level 1 was not timed.

## The trial of 2026-12-23, all eight guard crates, declined then

Moved here from `docs/process/audits/declined-rust-compile-levers.md`; the change it tried stands on a kept ref, never landed.

(rust/Cargo.toml keeps the eight at 2; the change stands at 3420751df6, `refs/l7r/keep/guard-profile`). In processor seconds, one run at 2
(load 30-50) against two at 0 (load 48-102): the test build from nothing 899 against 171 and 203; after a line in `shared/base` 50 against
40; after a line in `run_state` 18 against 27; the eight suites 190 against 278 and 346. A tree keeps its build, so the usual round is an
edit and the suites, where 0 costs about 80 to 145 s more; a build from nothing saves about 700 s. What would reopen it: guard crates built
from nothing more often than about once in five to nine full suite runs.
