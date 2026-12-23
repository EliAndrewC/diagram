# Measurements sorted: 1 to 16 December

Every unit of `docs/records/measurements/2026-12-01` to `2026-12-16`, 2026-12-22 (503 T38, FR-022): 80 units, a line each. A unit is
one folder or one loose file, and moves or goes whole. T48 took its 20 on
2026-12-23, 12 moved and 8 deleted; 60 wait for T68.

- **Cited by**: what sends a reader to it today. `index only` means the dated list in `docs/process/process-decisions/part-7.md` and
  `part-8.md`, one line for each unit saved, and finished specs: neither counts. `decision entry` is a section of its own in
  `docs/process/process-decisions/`. A comment is named by its file, or the files counted where there are several.
- **Goes to**: a decision's name, for `docs/process/<IDENT>/measurements/<date>/<unit>/`; a feature's number, for
  `specs/<feature>/measurements/<date>/<unit>/`; or `deleted`. The date stays in the path, since two units are both `citation-trials`.
- **Named in code**: a string that holds the path, a make target's help included; a comment is not one. The `refs.json` files name units
  too, and are written again by `make process-refs`.
- **Refused kinds**: files the hand-in of a documentation tree turns back (`rust/gate/crates/core/src/comment_form/only.rs`).
- **By**: T48 where a documentation tree can take it; T68 where the unit goes to a feature, is named in code or holds a refused kind.

56 go to a feature, 12 to a decision and 12 are deleted; 20 are T48's and 60 are T68's.

- Features:
  - 468: `specs/468-landing-lane-pipeline/`, 9
  - 470: `specs/470-builder-throughput/`, 14
  - 472: `specs/472-measurement-trials-perf/`, 9
  - 473: `specs/473-disk-scratch-hygiene/`, 1
  - 477: `specs/477-lane-builder-followups/`, 17
  - 481: `specs/481-guard-process-idents/`, 1
  - 483: `specs/483-process-ident-format/`, 1
  - 484: `specs/484-docs-dev-cleanup/`, 1
  - 485: `specs/485-task-procedures-by-kind/`, 3
- Decisions: `BUILDER_BRIEF_FROM_TOOLING` (1), `POOL_TREES_KEPT_BUSY` (3), `COORDINATOR_KEPT_AWAKE` (2), `POOL_TREE_PREWARMED` (2), `BUILDER_PRE_REVIEW` (1), `LATER_ROUND_READS_DIFF` (2), `RUST_FORMATTED_ON_COMMIT` (1).

A unit went to a decision only where that decision's own text, or the code under its name, is what was measured, or where it stays
beside a unit that did. The build slots, the builder count and the partial re-run have no decision by name yet, so theirs went to their features.

## 2026-12-01

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `462-t607-coverage` | whether ten crates' uncovered lines were reached yet; all were | index only | deleted: checked once, nothing left to close | no | none | T48 |
| `468-t01-t04-check-first` | whether two filed tasks were already built | index only | deleted: both settled | no | none | T48 |
| `468-t15-clippy-fix` | how many of a batch's lint errors `clippy --fix` mends alone: 2 of 14 | index only | deleted: it argued against a step the lane has since taken (468 T73, `lane_batch/src/run/fixup/head/step.rs`) | no | .diff | T68 |
| `469-t05-stray-land-run.md` | who left 29 test directories in `/tmp`: a builder's run by hand | index only | deleted: cause found, nothing changed | no | none | T48 |
| `470-t01-t03-check-first` | whether builders still disturb each other's files: no, since pool trees | index only | deleted: both tasks overtaken | no | none | T48 |
| `470-t04-t05-check-first` | the same of staged and uncommitted changes | index only | deleted: both tasks overtaken | no | none | T48 |
| `470-t10-brief-sizing-week` | 906 briefs read for two more sizing rules; neither taken | comment (`builder_brief.rs`, why no such rule) | `BUILDER_BRIEF_FROM_TOOLING` | no | none | T48 |
| `472-t05-plan-reads` | plan bytes builders read once `make plan-section` stood: down 89% | comments (3), `builder-brief.md` | 472 | Makefile (`reads` help) | none | T68 |
| `472-t06-hand-on` | whether keeping the bytes a hook streams pays: no | index only | 472; `check_rounds/src/checks/scan.rs` still streams and drops them, and this is why | no | none | T68 |
| `472-t07-cover-binary-hits` | how often the kept coverage binary spares a run across batches: 0 of 102 | index only | 472; the key is still in the code (`rustc/kept/run_key.rs`) | no | none | T68 |
| `472-t20-callgrind-task-time` | what 472 T10 saved in `make task-time`: 5.06% of instructions | index only | deleted: one finished change's saving; goes with 2026-12-02's `callgrind-472-t10-task-time` | no | none | T48 |
| `473-t08-hooks-tmpfs` | memory the hook suites use with their scratch on a tmpfs: 193 MB at the peak | comment (`tests/hooks/hookrun.sh`) | 473 | no | .samples | T68 |
| `slot-lane-day` | a day's waits for a build slot, before and after the small lane | audit `build-slot` | 472 | no | none | T68 |
| `t02-link-heal` | whether a broken build cache heals itself: yes, in 73 s | comment (`rustc/stale.rs`) | 472 | no | .err, .jsonl | T68 |
| `t04-tmpdir` | whether four guard tests fail under a long scratch path: no more | index only | deleted: not reproduced | no | none | T48 |

## 2026-12-02

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `463-t135-d4-cold-trees` | build time and disk expected of eleven new trees | index, finished migration page | deleted: the trees were made the same day | no | .out | T68 |
| `463-t136-step7-warm` | the same eleven trees as made: minutes and disk | index, finished migration page | deleted: the migration is over | no | .out | T68 |
| `470-t21-page-session-tree` | what a page session needs in a pool tree: nothing a builder lacks | `page-session-rules.md` | 470; and feature 455 | no | none | T68 |
| `470-t40-mem-peaks` | the memory peaks behind the builder count's memory line | decision entry, audit `builder-count-auto`, comments (3) | 470 | no | none | T68 |
| `470-t45-holder-peaks` | each kind of build's memory peak against a slot's 2.0 GiB | decision entry, audit `build-slot`, comments (4) | 470; its script is also run by `470-t51-cover-jobs` | Makefile (`holder-peaks` help) | none | T68 |
| `470-t51-cover-jobs` | the coverage build's time at 10 jobs: no slower | decision entry, audit `cover-builds-definition`, comments (2) | 470 | no | none | T68 |
| `470-t65-slot-line` | the slot-wait line that steps the builder count down, priced: 3.0 to 6.0 | decision entry | 470 | no | .out | T68 |
| `470-t66-held-vs-count` | what holds more trees than the count allows | decision entry, comments (2) | 470 | Makefile (`pool-count` help) | .out | T68 |
| `470-t69-refuse-frac` | the share of the memory cap the line stands at: 0.7 | decision entry, audit `builder-count-auto`, comment (`memuse.rs`) | 470; its script is also run by `470-t82-refuse-frac-reread` | no | none | T68 |
| `callgrind-472-t10-task-time` | the profiles behind `472-t20-callgrind-task-time` | index only | deleted: with that unit | no | .gz | T68 |
| `callgrind-472-t26-task-time` | `make task-time` before and after its lane lines were indexed: -27.3% | decision entry, comment (`book/tier.rs`) | 472 | no | .gz | T68 |
| `callgrind-472-t29-task-time` | the same before and after two more indexes: -14.9% | decision entry | 472 | no | .gz | T68 |

## 2026-12-03

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `468-t115-hook-cost-after` | hook text the coordinating session is shown, before and after 468 T107 | index; its script is run by `468-t134-pool-idle-after-t130` | `POOL_TREES_KEPT_BUSY`; goes where that unit goes | no | none | T48 |
| `468-t116-owed-after` | the bytes of the owed reminders, before and after: 78,758 to 890 | decision entry, comment (`hook_output.rs`) | 468 | Makefile (`hook-output` help) | .jsonl | T68 |
| `468-t129-wake-bytes` | wakes and bytes saved by lines that owe nothing | decision entry | `COORDINATOR_KEPT_AWAKE` | no | none | T48 |
| `470-t76-one-wide-slot` | whether the coverage build fits one wide slot: yes | decision entry, audit `cover-one-wide-slot`, comment (`cover.rs`) | 470; its script is also run by `470-t82-refuse-frac-reread` | no | none | T68 |
| `470-t82-refuse-frac-reread` | the 0.7 of `470-t69-refuse-frac` read again: it holds | decision entry | 470 | no | none | T68 |
| `472-t15-lane-width` | whether the small lane needs a second place: no | audit `build-slot`, comment (Makefile) | 472 | no | none | T68 |
| `472-t25-cover-family-builds` | whether the coverage step waits or compiles: it compiles | decision entry, comment (`cover.rs`) | 472 | no | none | T68 |

## 2026-12-04

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `468-t134-pool-idle-after-t130` | the coordinating session's held stops after 468 T130 | comment (`pool_hold.rs`) | `POOL_TREES_KEPT_BUSY` | no | none | T48 |
| `470-t100-slot-bypass` | which compiles run outside the build slots: none | decision entry | 470 | no | none | T68 |
| `470-t105-prompt-cache-order` | what a headless launch puts before its cached text | comment (`lane_dispatch/src/dispatch.rs`) | 470 | no | none | T68 |
| `470-t118-host-io-line` | whether the host's disk load slows builders: no | decision entry, audit `builder-count-auto`, comments (3) | 470 | `docs/settings/switches.json` (a reason) | none | T68 |

## 2026-12-05

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `468-t205-partial-rerun` | the partial re-run after a fix-up, first four batches: too few | decision entry, audit `land-tier-checks` | 468; with t223 and t252, one series | no | none | T68 |
| `468-t213-one-compile-lint-cover` | the GM's question, lint and coverage in one compile: dearer than two | index only | 468; the two still run apart, and this is why | no | none | T68 |
| `468-t220-fixup-time` | where 27 fix-up builders' time went: coverage, not lint | comments (3) | 468 | no | none | T68 |
| `468-t235-fixup-cover-prewarm` | whether a fix-up's coverage build was warmed ahead: no | comments (3) | `POOL_TREE_PREWARMED`; its scripts are also run by `468-t257-cover-prewarm` | no | none | T48 |
| `470-t134-rebuilds` | how long the runners' tool rebuilds took that day | index only | deleted: the lane's log has carried each rebuild's seconds since | no | none | T48 |

## 2026-12-06

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `468-t223-partial-rerun` | the partial re-run, four batches more | decision entry, comments (2) | 468 | no | none | T68 |
| `468-t231-lint-width` | validation's lint run wide against the small lane: no faster | decision entry, comment (`lint/wide.rs`) | 468 | no | none | T68 |
| `468-t252-partial-rerun` | the partial re-run, six batches, and a fix-up builder's minutes | decision entry, reviewer note RN-108 (`coverage-sources/`), comments (3) | 468 | `docs/process/coverage.jsonl` (a source) | none | T68 |
| `468-t257-cover-prewarm` | the coverage pre-warm after its fix: it works | comments (3) | `POOL_TREE_PREWARMED` | no | none | T48 |
| `468-t264-fixup-builders` | the tool that replaced t252's reading by hand: it agrees | decision entry | 468 | no | none | T68 |
| `468-t266-fixup-lint-unchanged` | what skipping an unchanged crate's lint saves: 7% to 17% | decision entry, comment (`lint/fix.rs`) | 468 | no | none | T68 |
| `470-t154-builder-next` | `make builder-next` before and after its logs were parsed in parts | audit `log-parse-split` | 470 | no | none | T68 |
| `callgrind-470-t154-builder-next` | the profiles behind it | audit `log-parse-split` | 470 | no | .gz | T68 |

## 2026-12-07

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `477-t102-md-reads` | which `.md` files are read most and at what cost | comment (`reads/rank.rs`) | 477 | no | none | T68 |
| `477-t117-claude-md-keys` | what an edit of a crate's CLAUDE.md costs in tests | audit `check-tier-checks`, comment (`rustc/changed.rs`) | 477 | no | none | T68 |
| `477-t120-binary-key` | why a kept test result fell to a CLAUDE.md edit | audit `check-tier-checks`, comments (2) | 477 | no | none | T68 |
| `481-t02-count` | the process decisions behind the guard table, counted before any was written: 99 | decision entry | 481 | no | .jsonl | T68 |

## 2026-12-08

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `484-t01-inventory` | every path of `docs/` and `dev/`, before the two were joined | audit `484-inventory`, comment (`measure/spent.rs`) | 484 | no | .header | T68 |

## 2026-12-09

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `477-t01-handover-cost` | a coordinator's cost per task before and after a handover: too few to say | audit `coordinator-handover` | 477 | no | none | T68 |
| `477-t289-builder-pre-review-baseline` | the review figures before builders' own plan reviews began | the decision's `measurements.jsonl`, audit `review-tier`, comment (`pre_review.rs`) | `BUILDER_PRE_REVIEW` | no | none | T48 |

## 2026-12-10

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `477-t339-pool-idle-miss` | why the idle-pool check ranks its tasks afresh; two finer keys declined | decision entry, audit `declined-pool-idle-ranking-parts` | `POOL_TREES_KEPT_BUSY` | no | none | T48 |

## 2026-12-12

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `477-t390-spec-amend-rounds` | a spec amendment's minutes before its rounds were resumed | audit `review-cycle-agents` | `LATER_ROUND_READS_DIFF` | no | none | T48 |
| `477-t391-frozen-spec-cycles` | three spec reviews with the GM's request frozen at their start | the decision's `history.md` and `measurements.jsonl`, audit `review-cycle-agents`, comment (`cycle_tests.rs`) | `LATER_ROUND_READS_DIFF` | no | none | T48 |
| `483-t31` | what each round of a format review still found | `process-format.md` (its stopping rule), audit `process-format` | 483 | no | none | T68 |

## 2026-12-13

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `477-t421-run-dispatch-wakes` | the session's wakes once the runner started builders, first reading | audit `run-dispatch` | 477; its script is also run by `477-t459-run-list-wakes` and `477-t486-owed-wakes` | no | none | T68 |
| `477-t459-run-list-wakes` | the same over a whole run list: 1.5 wakes a task | audit `run-dispatch`, comments (3) | 477 | no | none | T68 |
| `477-t486-owed-wakes` | which of a wait's lines need no wake: 13 of 71 | audit `run-dispatch`, feature 492's task list | `COORDINATOR_KEPT_AWAKE`; and `477-t459-run-list-wakes`'s audit entry | no | none | T48 |

## 2026-12-15

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `477-t577-merge-stops` | what caused the day's merge conflicts, ranked | audit `merge-stops`, comments (2) | 477 | no | none | T68 |
| `485-t59-comment-cost` | what a comment-only change costs a builder | audit `builder-checks-comment-skip` | 485 | no | none | T68 |
| `citation-trials` | minutes, tokens and misses of ten trial conversions, a file each | audit `citation-trials`, the conversion procedure | 485; and the ten decisions its files are named for | `coordinator.rs`, its tests in `records.rs`, `test-coordinator-hooks.sh` | none | T68 |

## 2026-12-16

| Unit | What it measured | Cited by | Goes to | Named in code | Refused kinds | By |
|---|---|---|---|---|---|---|
| `477-t616-bookkeeping-commits` | whether staging's filing commits slow the promotion: no | audits `declined-staging-commit-fold` and `measurement-report-bounds`, comment (`check_changes.rs`) | 477 | Makefile (`check-changes` help) | none | T68 |
| `477-t621-compile-memory` | why builders let in under the memory line still filled it | audits `build-slot` and `builder-count-auto`, comments (8) | 477 | no | none | T68 |
| `477-t628-jobs` | what 2 or 3 jobs cost a cold build: 2.2 to 2.4 times as long | audit `build-slot`, comment (`slot/hung.rs`), feature 493's task list | 477 | no | .err | T68 |
| `477-t631-memory-gate` | hand-ins, refusals and kills before the memory line was retired | audit `builder-count-auto`, feature 494's task list | 477 | no | none | T68 |
| `477-t651-map-split` | which code and checks serve the maps alone | audit `map-work-switch`, comment (`map_work.rs`) | 477 | no | none | T68 |
| `477-t658-format-reds` | how many failures were formatting's alone: none in a week | the decision's `history.md`, audit `format-check-kept` | `RUST_FORMATTED_ON_COMMIT` | no | none | T48 |
| `477-t664-crate-peak-rss` | each crate's peak memory while it compiles | audit `declined-rust-compile-levers` | 477; read by two later units | no | none | T68 |
| `477-t672-first-attempt-reds` | why 35 of 87 batches failed their first try | decision entry, audit `first-attempt-lint-cover-reds`, comments (4) | 477 | no | none | T68 |
| `citation-trials` | the same trials' second round, one file | audit `citation-trials` | 485; beside the first round | no | none | T68 |
| `rust-compile-time` | four ways to compile faster, priced | audit `declined-rust-compile-levers`, comment (`rust/Cargo.toml`) | 477; read by a later unit | no | none | T68 |
| `rust-opt-level-0` | the workspace unoptimized: compile time against test time | audit `declined-rust-compile-levers`, comment (`rust/Cargo.toml`), feature 494's task list | 477; read by a later unit | no | none | T68 |
| `test-speed` | every Rust test's own time | decision entry | 477; read by a later unit | `builder_queue/policy/tests/held.rs` (a test's sample line) | none | T68 |

## For T48 and T68

- **A deleted unit's line in the index goes with it**: eleven in `process-decisions/part-7.md` (three of them share one entry) and
  `470-t134-rebuilds` in `part-8.md`. No other document in force names one. No deleted unit holds words of the GM's.
- **Units that stay together**, since one runs another's script or reads its figures by path: `470-t45` with `t51`; `470-t69` and `470-t76`
  with `t82`; `468-t115` with `t134`; `468-t235` with `t257`; `477-t421` with `t459`. `477-t486` reads `477-t421` and goes elsewhere, so its
  two relative paths are written out.
- **Old paths inside the units**: many still say `dev/measurements/`, the folder's name before feature 484. A script or a command that is to
  run again needs the new path; a sentence about the past does not.
- **`citation-trials` is still being written**: the close-out (`.claude/workflows/close-out.js`, `docs/process/conversion-figures.md`) puts
  each new conversion's figures in `docs/records/measurements/<date>/citation-trials/`, and `coordinator.rs` lets the session write there.
  The folder grows back unless those change in the same landing as the move.
- **`make callgrind` writes its profiles under `docs/records/measurements/`** (its help says so), so its target changes too.
- **`make docs-audit` walks the folder** and says what no live file names 
  (`rust/gate/crates/measure/src/measure/docs_audit.rs`): it needs the new homes, or loses that rule.
- **Open tasks name four units** by path: 492's list (`477-t486`), 493's (`477-t628`) and 494's (`477-t631`, `rust-opt-level-0`).
