# l7r_records split along its module graph into three crates (499 T97, 2026-12-21)

The question: the first of the four tool crates 499 T91 left over 20k lines, in 497 T93's ranking (`../497-t93-queue-split/rank.txt`),
is `l7r_records` (40.9k lines, 27 commits in the week, 66 crates built on it). Which cut of its module graph gives crates of about
10-20k, and what does it do to what a commit recompiles? The task: `specs/499-lane-builder-followups-7/tasks.md`, T97 (one hand-in a
crate, in the ranked order).

## Method

- The module graph: each top module of `rust/guard/shared/records/src/`, its lines (tests counted) and the other top modules it names
  by `crate::`, read at staging's tip `cd23371eed` by `grep` (the figures below).
- `replay.py` (499 T91's, its paths changed) lays develop's commits to the crate since 2026-12-14 over the crates as built, before
  (`cd23371eed`'s `rust/`, extracted to a scratch directory) and after (this tree). Each crate's dependents are read from the
  manifests' `[dependencies]`; lines are each crate's `.rs` lines, tests counted (`replay.txt`).

## The graph

| module | lines | names |
|---|---|---|
| `tree` | 14.3k | nothing outside itself |
| `features` | 11.4k | `ledger` once; `checks` once, in one test |
| `checks` | 11.1k | `features` (11 sites), `ledger` (5), `tree` (1) |
| `ledger` | 1.2k | nothing |
| `attempts` | 1.1k | `consulted` |
| `consulted` | 0.7k | nothing |
| `parked` | 0.5k | `tree` alone |
| `procedure` | 0.5k | `features` |
| `records` | 0.1k | nothing |

## The cut

- `l7r_tree_walk` (`rust/guard/shared/tree_walk/`, 14.8k): `tree`, which names nothing else, and `parked`, which names `tree` alone. With
  `parked` moved, `l7r_records` builds on neither new crate.
- `l7r_check_rounds` (`rust/guard/shared/check_rounds/`, 11.2k): `checks`, which builds on `features` and `ledger` and once on `tree`.
  The one test of `features` that called the arbiter moved into the arbiter's tests.
- `l7r_records` keeps `features`, `ledger`, `attempts`, `consulted`, `procedure` and `records` (14.9k).

## What each commit recompiles

| mean lines a commit (27 commits) | before | after |
|---|---|---|
| the crates it edits | 40.9k | 18.1k |
| the largest crate it edits | 40.9k | 14.2k |
| with every crate built on them | 747.0k | 728.8k |

Commits touching each after: `l7r_records` 16, `l7r_check_rounds` 13, `l7r_tree_walk` 7.

The dependents barely move: `l7r_hooks` builds on the walk and `l7r_lane` on the checks' rounds, and nearly every tool crate builds on
those two, so each of the three crates still has 65 to 67 crates built on it. 497 T93's ranking estimated 1.52M lines saved over the
week, 0.82M of them in the dependents. The replay gives 18.2k lines a commit saved in all, 0.49M over the 27: the edited crates
recompile 22.8k fewer, and what is built on them 4.6k more, since a commit to the walk now also rebuilds `l7r_check_rounds` as a
dependent. What the split buys is about half of the crate's own rebuild.

## Limits

- Compile memory and wall seconds were NOT measured; the figures are lines alone.
- The replay counts no dev-dependency, so a test build's reach is not in the figures.
