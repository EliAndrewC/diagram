# 468 T264: `measure fixup-builders` - every lane fix-up builder's minutes by make target, 2026-12-06 00:00-06:20Z

Measured 2026-12-06 at 06:20Z by 468 T264's builder. This is the tool 468 T252 filed after reading r273 and r270 by hand
(`dev/measurements/2026-12-06/468-t252-partial-rerun/builder-split.txt`). The full output is `fixup-builders.txt` beside this
file. It was made by `make fixup-builders SINCE=2026-12-06T00:00:00Z`; the window ran to 06:20:55Z.

## Verdict: the tool reproduces T252's hand reading. Over 4 finished fix-up builders, clippy's `lint --fix` was 61% of their minutes.

- **The check against T252** (r273 and r270, by make target, in minutes):

  | builder | figure | T252 by hand | `measure fixup-builders` |
  |---|---|---|---|
  | r273 | whole (dispatch to fixed) | 81.6 (81.5 in its batch table) | 81.5 |
  | r273 | `make lint-fix` | 41.1 over 5 runs | 41.1 (5) |
  | r273 | `make crate-checks` | 32.1 over 3 runs | 32.1 (3) |
  | r273 | `make builder-done` | 1.3 | 1.3 (3) |
  | r273 | outside any make | 7.1 | 6.9 |
  | r273 | killed | g, at 10:00 | run 9, 600 s, `background, killed` |
  | r273 | run h repeats g | yes | `10 (= 9)`, 1 after a kill |
  | r270 | whole | 18.0 | 18.0 |
  | r270 | `make crate-checks` | 13.75 | 13.8 (1) |
  | r270 | `make lint-fix` | 2.5 | 2.5 (1) |
  | r270 | `make builder-done` | 0.5 | 0.5 (3) |
  | r270 | outside any make | 1.3 | 1.2 |

  - The steps match too. r273's crate-checks runs f, g and h had lint --fix 7.4, 6.4 and 6.9 min, and the tool gives 7.4, 6.4 and
    6.9. Their per-crate figures match to 0.05 min (measure 2.0 / shared 5.4, 3.4 / 3.1, 3.6 / 3.3). r273's lint-fix runs a to e
    match T252's crate table (land 4.3 / measure 5.2 in a, and so on). r270's crate-checks had lint --fix 5.1 and cover 4.4 + 0.4
    (T252: 5.1 and 4.9).
  - **The two differences are what was measured, not errors.** "Outside any make" is 6.9 against 7.1. T252 took whole minus the
    sum of runs over 81.6 min. The tool takes dispatch to fixed (81.5) minus the union of the runs' spans. r273's killed run g
    shows cover-build 1.7 min: that is its one `cover-build` Phase line's span (05:23:29-05:25:13). T252 counted 2.8 min, to the
    kill.
- **The window: 5 fix-up builders dispatched by the lane.** These are r267, r268, r270, r273 and r274; r274 was still at work at
  06:20Z, with no fixed line. The 4 finished took 142.5 min from dispatch to fixed: 20.7, 22.3, 18.0 and 81.5.
  - By make target: `lint-fix` 52.2 min (9 runs), `crate-checks` 53.9 (7), `lint-fix+crate-checks` in one call 9.1 (1),
    `rust-test` 4.5 (4), `builder-done` 5.0 (10), `guard-edit` 0.9 (3), `task-add` 0.0 (1).
  - The model's rest: 17.6 min (7.0, 2.4, 1.2 and 6.9).
  - **`lint --fix` steps: 86.5 of 142.5 min (61%).** Of that, 48.6 is in `make lint-fix` runs and 37.9 in `make crate-checks`'
    lint step. Six runs went past the harness's 600 s and were moved to the background (r267 1, r268 2, r270 1, r273 2).
  - Killed: 1 (r273's run 9). Runs with an earlier run's targets and crates: 14 in the 4 finished builders, 1 of them after a kill.
    The count does not tell a fix iterated from work thrown away. That needs the edits between the runs (filed as T266).

## Levers priced and filed

- **T262** (filed by T252: `lint --fix` stops re-linting a crate whose strict lint already stands green) is the lever the window
  points at. 61% of the fix-up builders' minutes went to lint --fix. In r267 (run 7 after run 4, shared) and r273 (runs 8-10
  after run 7), crate-checks' lint step re-linted crates the builder's own `make lint-fix` had just left clean. Whether each was
  unchanged needs the edits between the runs. The tool does not read those yet, so the saving is not priced again here.
- **T263** (filed by T252: refuse a builder's background make) is unchanged: 1 kill in the window, r273's, already counted by T252.
- **T266, filed by this task:** `measure fixup-builders` marks each lint --fix crate unchanged since its last clean lint in the same
  builder, from the transcript's edits. This turns T252's hand reading of "UNCHANGED" crates (14.4 min in r273) into the tool's,
  so T262 can be priced over any window. **GUESS:** about 60 lines in `fixup_builders/transcript.rs`.
- Not filed: the 6 runs moved to the background at 600 s cost nothing by themselves. Each ran to its end, as T252 found.

## Method (commands, units)

- `make fixup-builders SINCE=2026-12-06T00:00:00Z`. This is `l7r-gate measure fixup-builders --common <git common dir>`, whose
  header (`rust/gate/crates/measure/src/measure/fixup_builders.rs`) holds the method:
  - **A fix-up builder** is a `move` `dispatch` line of `l7r-lane/lane.jsonl` whose repair a `fixup` line names. Its briefed time
    is the pool log's last `brief` line for the repair. Its fixed time is the batch's first `fixed` line with code 0.
  - **Its transcript** is the `*.jsonl` in the tree's `~/.claude/projects` directory first stamped within 5 minutes after the
    dispatch. All 4 were found 2.1 to 5.4 s after theirs.
  - **A run** is a Bash call that runs a make target (`l7r_shared::make::invoked`). It lasts from the call to its result, or, for
    a background run, to its task notification, whose `<status>` says killed. A call a hook blocked is counted apart.
  - **Its steps** come from the `Phase` lines of `l7r-events/*.jsonl` with the transcript's session id and its own make target.
    lint --fix runs from the first `slot-small` to the first build, test or cover step; each crate from its first `slot-small` to
    the next crate's. The other steps are the union of their lines' spans.
  - **The rest** is dispatch to fixed less the union of the runs.
- Units: minutes to one place (wall), seconds whole in the run rows; times UTC.
- Window lint share: the `lint --fix` figures of the run rows of r267, r268, r270 and r273, added up (r274 left out, unfinished).
