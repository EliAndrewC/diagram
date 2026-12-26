# What the crates that name little of the lane read of it, moved below it (519 T36, 2026-12-24)

The question: `event_log`, `tree_rules`, `session`, `command_rules`, `tree` and `semantic` name a few items each of
`rust/guard/shared/lane`, and every commit to that crate recompiles them and what stands on them. What does moving those items to a
crate below it save? The task: `specs/519-lane-builder-followups-12/tasks/03-t30-to-t51.md`, T36.

## The answer

The items are in `rust/guard/shared/lane_facts` (`l7r_lane_facts`), and nine crates no longer stand above the lane.

| crates above, by cargo's manifests | before | after |
|---|---|---|
| `l7r_lane` | 66 | 57 |
| `l7r_lane_facts` | - | 67 |

Over the 771 commits to `rust/` since 2026-12-20, at `bfc0cfbec5`:

| an edit of a file that was split is charged to | crate builds saved | lines saved (M) | compile hours saved (modeled) |
|---|---|---|---|
| the lane | 288 | 4.65 | 2.43 |
| the new crate | 172 | 3.40 | 1.77 |

- The two rows are bounds: a past commit to `tiers.rs` or `lane_wake/agent.rs` edited what moved, what stayed, or both.
- They are 1.6% and 1.2% of the 282.09 M lines those commits recompile. The hours are modeled, nothing was compiled for them.
- The model gave 57 and 67 crates before the code was moved, and the manifests give the same after it.
- `command_rules` is still above the lane, through `l7r_queue` and `l7r_guard_run_state`.
- Not in `l7r_paths` (519 T28): 27 crates stand above that one, and an edit of a path file would then recompile 67.

## How it was measured

`replay.py` and `model.py` of `docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-23/519-t23-shared-crate-cuts/`, with the `cuts.py` here beside them, run
on the tree before the move (`replay.txt` is its whole output): `python3 replay.py <tree> <git> "2026-12-20 00:00" HEAD`. The crates
above are each crate's plain dependencies followed up, from `cargo metadata --no-deps`, before and after. `session_proc` moved too, since `agent`
calls it. The plan section's upper figure, 2.47, was the run without it.
