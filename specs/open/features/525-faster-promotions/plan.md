# Implementation Plan: a promotion loses little time to a failure that no change caused

**Branch**: none (each builder's own tree) | **Date**: 2026-12-25 | **Spec**: `spec.md` of 2026-12-25

**Input**: `spec.md` and `request.md`. Each task is filed as a file of its own in `tasks/`.

## Summary

A failed test is run again by the program that ran it. The runner puts its quick checks first and reads their order in its own log. A batch that fails only where `develop` fails is promoted. `develop` is asked in a second tree while the batch's run goes on.
The time after failures is measured, and fixes are filed from the result.

Paths are under `rust/gate/crates/`. Every design choice here is ours, not the GM's words.

## What stands today

Read in the code on 2026-12-25, beside the spec's "What stands".

| what | where | what is left to do |
|---|---|---|
| A crate's built programs are run several crates at a time, each stopping at its first program that fails | `rustc/src/rustc/side.rs`, `run_built` | the rerun goes there |
| A run told to use no kept result goes through `cargo test` instead | `rustc/src/rustc/run.rs`, `tested` | `develop` is asked so: it needs the rerun too |
| A run's output reaches the runner's file only when the whole run ends | `rustc/src/rustc.rs`, `finished` | one line written at once |
| The runner waits blind for each check | `lane_tier/src/snapshot.rs`, `make` | it must read while it waits |
| Every check runs though one failed, `builder-steps` last | `snapshot.rs`, `run`; `lane_runner/src/runner/check.rs`, `knobs` | the order and the early end |

## Rules Check

Historical grounding, the GM's setting, placed right and never repaired: N/A - nothing here touches a map or the setting.

## Decisions

<!-- plan-archive: T01 to T05 moved to plan-done.md, 2026-12-28 (feature 375 FR-044) -->
### D10 The rules, with their history and tests

Each task writes, in its own commit, the rule on the card, an entry in the ident's `history.md` (with the spec's three figures and what
reopens it), `ident.json` where a tool or test is new, and the `PROCESS:` line on the code and the test.

| task | rule | tests |
|---|---|---|
| T01 | new `RED_CHARGED_TO_ITS_CAUSE.failed_test_run_again_alone` | `rustc/tests/again.rs`: a program that fails once, twice, in part, with no name, under another goal; check-4003's test. `snapshot/tests/again.rs`: filed, joined, first in the queue, unfilable; a program's failed tests of which only some have an open task |
| T02 | new `GATE_PREFLIGHT_FIRST.promotion_cheap_first`; `BUILDER_STEP_WEIGHED`'s history says the place moved | `snapshot/tests/order.rs`: medians, a new check, one that can compile; `attribute/alike/tests.rs`; check-3925's `builder-steps`: both rows written before the first compile, and the run goes on |
| T03 | the same `promotion_cheap_first` | `rustc/tests/side.rs`: a standing crate's failure is told before the first build ends |
| T04 | changed `RED_CHARGED_TO_ITS_CAUSE.develop_asked_first` | `snapshot/tests/develop.rs`: check-3925 and check-4000 replayed; one failure of the batch's own beside; a failure charged before to a change that could not be reverted |
| T05 | new `RED_CHARGED_TO_ITS_CAUSE.asked_again_after_develop`; `develop_asked_first` says when | `snapshot/tests/beside.rs`: the answer before the run's end; check-4001 replayed, alone and beside a failure `develop` shares; a test `develop` lacks |
| T06 | none | the script's own sum |

A replay is the real batch's output, cut to its failures and kept beside the test, with a stand-in `make`.

## Which task carries which requirement, and what each is filed by

T01 and T02 are first and wait on nothing. They meet in `snapshot.rs`, `run`, alone: T01 adds a call at its end, T02 changes
its start and its loop. Whoever is second merges a few lines. T03 has a result of its own, and T01's files.

| task | requirements | title | KIND, TYPE, SORT | waits on |
|---|---|---|---|---|
| T01 | FR-001 to FR-006 | a batch is no longer held for a test that passes when run again: promotion runs a failed test again at once, alone, and the runner files the case (D1 to D3) | mechanism/tooling; Lane; changed | - |
| T02 | FR-007, FR-008 | a failed `builder-steps` is told within a minute and before anything compiles: promotion's quick checks go first, in an order read from its log (D4) | mechanism/tooling; Lane; changed | - |
| T03 | FR-009 | a wrong table is told while the compiling still goes on: tests that stand built start before the first build (D5) | mechanism/tooling; Lane; changed | T01 |
| T04 | FR-010 | a batch whose every failure `develop` has too is promoted and no longer waits for `develop`'s repair (D6) | mechanism/tooling; Lane; changed | T02 |
| T05 | FR-011, FR-012 | `develop`'s answer comes within ten minutes of a failed test, and a failure whose cause is gone by then charges nobody: a second tree, and one more run on the batch (D7, D8) | mechanism/tooling; Lane; changed | T01, T04 |
| T06 | FR-013 to FR-015 | the minutes after each failed promotion since 2026-12-22 are accounted for, the 24-minute gap first, and fixes are filed from the result (D9) | docs/tooling; Measurement; one figure | - |

| task | files | what it changes, and what should take the time |
|---|---|---|
| T01 | `rustc/src/rustc/` `again.rs` (new), `side.rs`, `run.rs`, `failed.rs`, `rustc.rs`; `lane_tier/src/snapshot/again.rs` (new), `snapshot.rs`; `task_add/src/task_add.rs` | two pieces; the time is the tests of the filing |
| T02 | `lane_tier/src/snapshot/order.rs` (new), `snapshot.rs`, `red/bisect.rs`; `lane_runner/src/runner/check.rs`; `lane_base/src/attribute/alike.rs` (new) | the loop of `run`; the time is the scenario tests that count on today's order |
| T03 | `rustc/src/rustc/side.rs`, `once.rs` | one step before a loop; the time is a replay that shows what the asks cost |
| T04 | `lane_tier/src/snapshot/red.rs`, `red/bisect/placed.rs`, `red/bisect/base.rs`; `alike.rs` | `red`'s first steps and one new way out; the time is the replays |
| T05 | `task_tree/src/builder_tree/check.rs`, `layout.rs`; `tool-source.sh`; `Makefile`; `rustc/src/rustc/only.rs`, `again.rs`; `lane_tier/src/snapshot.rs`, `snapshot/beside.rs` (new), `red.rs` | the largest: a second tree, a runner that reads while it waits, and measuring the ten minutes |
| T06 | the new folder under `F525/measurements/`; `docs/process/process-decisions.md` | nothing compiled; the time is making the parts add up |

T05's builder reads SC-007 over the first 20 failures asked, none left out.
