# 489 T70: what test selection inside a changed crate would save, and the reds it would miss

Measured 2026-12-18 by 489 T70 over 2026-12-17 21:00Z to 2026-12-18 15:16Z (18.3 h), builders' trees only. No source was changed and
no test was run for it. Seconds are summed over crates and builders that ran side by side, so they are not wall time.

## The short answer

- `make builder-checks` spent 5,769 s on whole-crate test runs. Of the 5,702 s a commit was found for, 4,193 s were changed crates.
  The other 1,509 s were crates the change did not touch, run whole because the dependents' step could not name a changed line.
- The rule as T70's line words it (the whole crate where a test helper changed) would have saved 302 s: 7 minutes a day, against the
  60 the line guessed.
- The selector gives up too easily. 143 of 275 replayed changes held a line it cannot name, most of them the middle of a `use` of
  several lines, or an attribute above a `use` or a field. With those named, 8 do.
- With that mended and a changed helper followed to the tests that call it, selection saves 1,219 s in the changed crates (27 minutes
  a day) and 315 s in the untouched ones (7 minutes a day).
- It missed no real red: the four builder reds it would not have run are tests already filed as intermittent.

Filed: T79 (name those lines), then T80 (selection in the changed crate, after T79).

## The saving by rule

| rule | changed crates, s saved of 4,193 | untouched crates, s saved of 1,509 | minutes a day, both |
|---|---|---|---|
| T70's line, today's selector (`RULE`) | 301 | 1 | 7 |
| a changed helper followed, today's selector (`CLOSED`) | 802 | 1 | 18 |
| T70's line, the lines named (`NAMED RULE`) | 502 | 315 | 18 |
| a changed helper followed, the lines named (`NAMED`) | 1,219 | 315 | 34 |

By crate under `NAMED`: lane 393 of 1,622 s (24%), shared 420 of 969 (43%), task 154 of 750 (21%), guard 165 of 444 (37%), land 63
of 259 (24%). The saving is far from whole because a change often reaches most of its crate: 1,276 of `shared`'s 1,339 tests for one.

Grouped by runs that started together, the wall falls from 4,436 s to 3,434 s under `NAMED`. That grouping is loose: one call's
crates do not all start at the same instant, so a call can count as several.

## The reds

- BUILDERS: 45 red whole-crate runs since 2026-12-14. The failing tests of 29 were found, 38 in all. Under `NAMED`, 17 are reached,
  2 are declared readers, 11 fall in a run still whole, 4 lie in no crate the change touched, and 4 would not run:
  - `the_builder_launch_carries_the_prompt_cache_s_flags`, twice (477 T745, 486 T21): filed as flaky in T756, a process not yet gone.
  - `a_member_that_ignores_term_is_killed_with_the_cohort` and `a_member_the_first_term_missed_is_ended_with_the_cohort` (485 T176):
    filed as flaky in T178, green on the immediate rerun.
- TIERS: of 79 failing tests of ejected changes, 48 lie in no crate the change touched, 16 are reached, 3 fall in a whole run and 12
  would not run. Those 12 reached the tier with whole-crate runs in place, so selection does not lose them. They do show the
  selector's blind side: tests that read the tree, or time something. Two of the 12 (`file_scale`, `regex_scans`) are declared
  readers now, which always run.

## The larger cost beside it

The dependents' step's filtered runs took 7,013 s in 1,524 runs, more than the changed crates did. 173 runs given over 500 test
names took 4,677 s of it (67%). Not priced here: a narrower reach would need calls resolved by type, not by name.

## Method

- `phases.py` (`phases.txt`): the `test` Phase lines of `/diagram/.git/l7r-events/*.jsonl`.
- `reds.py` (`reds.tsv`): the builder reds, their test names from the kept outputs or the builders' transcripts, matched by tree and
  time (the first result within 30 minutes). A match by time can be wrong: four land in a crate the test is not in.
- `pairs.py` (`runs.tsv`, `reds-changes.tsv`): each run or red with its task's commit. 67 s of runs had none.
- `harness.py` copies the engine's own selector to a scratch directory and changes it only as its comments list; `replay.py` runs it
  over each commit's tree. 275 pairs of commit and crates, twice (today's selector, then `NAMED=1`).
- `analyze.py` (`analysis.txt`) applies each rule. `weights.tsv` holds the per-test seconds the test runner kept from seven real runs
  past 30 s, one a crate.

From the tree's root, with S a scratch directory: `harness.py S`; rustc over `S/src/main.rs` to `S/replay`, with `fancy_regex` from the
tree's target directory; `reds.py > reds.tsv`; `pairs.py S`; `replay.py S S/todo.tsv`, again under `NAMED=1`; `analyze.py S`.

## Limits

- The seconds are MODELED: a run's wall times the selected share, the share being the longer of the slowest selected test and the
  selected seconds over 22 cores. No selected run was timed against it.
- A run is judged by its task's commit, not the tree as it stood. An earlier run of the same task usually held less, so it reaches
  fewer tests than counted here.
- Crates with no kept times (639 of the 5,769 s, 11%) are counted by number of tests.
- 16 red runs' tests were not found, so "no real red missed" covers 29 of 45.
- Only test seconds are counted. Selection saves no compiling, which costs builders far more: 36,251 s in the same window.
