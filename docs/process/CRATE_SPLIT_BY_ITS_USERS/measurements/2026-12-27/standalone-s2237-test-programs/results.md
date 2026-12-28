# Which crate's own test program costs builders most, and what a cut of it spares (S2237)

2026-12-27. **Answer**: for all changes, the lane's: 171 of the 2,442 minutes such programs took in 54 hours, 127 of them after an edit of flow
cases alone. The flow test, half of that crate, is now a crate of its own, which spares 70 minutes by the model, 1.02% of the builders' compile
minutes, and about 51, 0.75%, by the trial. For changes of 1 to 10 code lines the worst two are `l7r_gate_plan` and `l7r_gate_rustc`, which no cut helps.

Minutes are of single compiles, 2026-12-25 22:00Z to 12-28 04:00Z, builders' trees alone. They overlap, so a builder waited less.

## By crate

`by_crate.txt` has the small changes, `cuts.txt` all of them with the best cut in two. "Spared" is modeled.

| crate | all changes | changes of 1-10 lines | largest knot, of its lines | spared, all | spared, small |
|---|---|---|---|---|---|
| `l7r_gate_lane` | 171 | 3.4 | 11.9k of 24.8k (the flow test) | 64 to 70 | 1.4 to 1.7 |
| `l7r_gate_plan` | 151 | 13.9 | 30.2k of 33.6k | 13 | 1.1 |
| `l7r_gate_rustc` | 100 | 12.5 | 39.8k of 41.3k | 3 | 0.4 |
| `l7r_guard_run_state` | 88 | 2.3 | 6.8k of 18.9k | 38 | 1.6 |
| `l7r_guard_command_rules` | 87 | 7.5 | 3.6k of 21.0k | 34 | 4.1 |

- The two figures for the lane are the flow test taken as the upper piece or as the lower one; `moved.txt` settles it at 70.
- `l7r_guard_command_rules` is cut there between whole guards: `gate_hooks`, `guard_file_hooks`, `make_only_hooks` and `shell_check_hooks` from the
  rest. In small changes it is the cut that spares most. But one crate uses all of it, where the rule leaves a crate whole: S2263.
  `l7r_guard_run_state` is S2264.

## Why the flow test

- It alone used 12 of the crates that the lane's tests were built with, so an edit of any of them compiled the lane's own tests as well. That
  saving is not in the 70 minutes.
- Of 411 commits to the crate since 2026-12-18, 305 changed flow cases alone, 53 the crate's code and no case, 50 both, 3 other tests.
- Given up: those 53 now meet the flow cases at validation, not at the builder's.

## On the moved tree

`moved.txt`: after an edit of flow cases alone 126.9 minutes become 62.7; of the lane's own files alone 15.6 become 8.3; of both 28.8 become 30.5.

## Timed

`trial.sh`, `trial.txt`: one line added to a file of tests, in one scratch clone, with a compiler place taken. Middle of 9 runs before and 6 after;
the word is `make how-sure`'s, for a difference of 10% that would matter.

| the edit | processor seconds before | after | the difference, 19 times in 20 | |
|---|---|---|---|---|
| a flow case | 7.2 | 4.5 | -3.8 to -2.1 | BETTER |
| the lane's own tests | 6.8 | 4.7 | -3.1 to -1.4 | BETTER |

- The gain is 38% and 31%, where the model by lines had 51% and 47%. Laid over the same compiles that is about 51 minutes spared, not 70.
- The seconds waited fell too, but the runs after the cut met a lighter machine (a load of 38 to 102 against 49 to 111), so no figure is given.
- Two earlier tries of the second half gave nothing, by faults of the script's copy; `trial.txt` says which lines are left out.


## Limits

- The spared minutes are modeled by lines, 1 second a compile taken as fixed (a GUESS). The best cut is chosen on the same hours it is priced on.
- `cuts.py` reads references from the text, and leaves out what tests alone name; a real cut can be worse than the one it prints.
- `cuts.txt` was made on the tree before the cut, `7c4b4e52b6`; run on a later tree it reads other lines.
