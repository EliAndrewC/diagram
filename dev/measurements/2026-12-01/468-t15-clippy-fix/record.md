# 468 T15: how many of a batch's lint reds does `cargo clippy --fix` mend alone?

observed 2026-12-01, method: replay. Each batch's candidate (the `snapshot` of its `batch` line in
`<common>/l7r-lane/lane.jsonl`, `<common>` = `/diagram/.clones/diagram-backlog/.git`) exported with `git archive` (rust/, .cargo/,
clippy.toml; files touched on extraction so no earlier batch's check units stand), then for each crate its attempt-1 `run` line names
red in `lint`: the gate's three passes (`--all-targets`, `--all-targets --all-features`, and `--lib` for a crate that names itself in
its dev-dependencies; `rustc/lint.rs`) with `-D warnings` and JSON diagnostics; then `cargo clippy --fix --allow-dirty --allow-no-vcs`
on the same passes (clippy 0.1.87, the repository's 1.87.0 toolchain; `--fix` applies MachineApplicable suggestions only); then the
three passes again. A lint error is counted once by (lint, file, line), whatever crates and passes repeat it.

Rerun: `SCR=<scratch dir> ./replay.sh <batch> <snapshot> <red crate dirs...>` per batch, then `python3 -I count.py $SCR`
(`counts.txt` is its output for the five batches below).

## The figures

| batch | crates red in lint (attempt 1) | lint errors before | mended by --fix | left | lint-clean after --fix |
|---|---|---:|---:|---:|---|
| lane-54 | gate, land, lane | 3 | 0 | 3 | no |
| lane-64 | gate, checks, land, lane | 3 | 0 | 3 | no |
| lane-65 | gate, land, lane, task | 1 | 0 | 1 | no |
| lane-69 | gate, cohort, lane | 3 | 1 | 2 | no |
| lane-70 | gate, cohort, lane | 4 | 1 | 3 | no |
| **all five** | | **14** | **2 (14%)** | **12** | **0 of 5** |

Distinct across batches (lane-70 carries lane-69's three changes, so three of its four are lane-69's): 11 errors, 1 mended.
lane-57, named in the brief, had no lint red (attempt 1 red in `cover-run` and three review findings; no attempt of it red in lint).

The one lint `--fix` mends is `manual_repeat_n` (`repeat(x).take(n)` to `repeat_n(x, n)`, `lane-69-fix.diff`); every other is a lint
whose suggestion clippy 1.87 does not mark MachineApplicable: `format_collect` (3; none), `similar_names` (3; none), `needless_range_loop`
(2; HasPlaceholders), `format_push_string` (1; none), `needless_pass_by_value` (1; Unspecified in the diagnostic, MaybeIncorrect on the lint
list), `case_sensitive_file_extension_comparisons` (1; MaybeIncorrect). `--fix` turned no other file and broke no format check
(`cargo fmt --check` exit 0 after every batch's fix).

The day's attempt logs agree in kind: over the 70 lane attempt logs of 2026-12-01 the lints named are format_push_string 39,
needless_range_loop 24, format_collect 22, similar_names 16, semicolon_if_nothing_returned 14, manual_repeat_n 12,
case_sensitive_file_extension_comparisons 10, too_many_lines 7, needless_pass_by_value 4 (rendered-diagnostic links, repeats across
crates, passes and attempts included) - only semicolon_if_nothing_returned and manual_repeat_n MachineApplicable (26 of 148 links), as
464 T145 found for the builders' own reds on 2026-11-30 (5 of 20 cleared, `../../2026-11-30/464-t145-builder-lint/record.md`).

Cost of the step had it been built (wall seconds per batch, a cold scratch target under load average 35-42, so an upper bound):
--fix 98-137 s, the re-lint 97-128 s.

## The decision

`clippy --fix` mends few: no batch of the five would have been lint-clean, so every one would still have owed its fix-up builder,
and the step would add its --fix and re-lint (and, per the task line, the crate's tests) to each red batch before that owing - the
fix-up later, not sooner, with T18 owing it at the first red. The lane step is not built (the brief: "If it mends few, hand in the
measurement and say so"). What would reopen it: a window in which MachineApplicable lints are most of the batches' lint errors, by this
replay (e.g. a toolchain whose clippy marks `format_collect`/`format_push_string` MachineApplicable).
