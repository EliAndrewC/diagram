## The cheap checks: before the gate, or inside it; and a tree check (2026-10-10, 375 FR-004, plan D14)

- **Weighed**: the cheap checks left to the session before it runs the gate, against a phase inside `make done` that runs them
  first and stops there, from 372's wave 106, whose gate went red about six times on causes a cheap check finds.
- **Taken**: the phase inside the gate, `cheap_first`, and the tree check, `tree_still`, for the reasons why.md gives (375 T23,
  commit 598a79e663); the files the gate writes itself measured on a gate run and excluded by name.
- **Weighed**: keeping the record build in the phase, 43 of its 51 s at load 7.4 (`m:preflight-cost`), against dropping it.
- **Taken**: keeping it (plan amendment 2): every other step took seconds, and the phase cost about a tenth of a gate.
- **Taken**: the changed engine lines' coverage judged on the changed lines, stopping only on a line off the hamlet path, which
  only a rolled map may reach (amendment 2); `PREFLIGHT_OK` the escape, its case not stated.
- **Reopens**: a slower step kept in the phase, which plan D14 puts to an exception check.

## Every change in the tree check, or only the changes the gate reads (2026-10-21, 405 T41, plan D15)

- **Weighed**: failing the gate on any tracked change while it runs, against passing a change no phase of the gate reads.
- **Rejected**: any change: the gate could not run beside the claims round, whose records it does not read (405 T41's line).
- **Taken**: `unseen_changes`, asked by the gate-write guard too (commit b9663cb511), a docstring-only `.py` edit passing too
  until 449 T247 deleted the last `.py` file; the active feature's `noted.jsonl` added
  by 451 T229, the review ledger's month files by 484 T04, the rolled-over parts of its `tasks.md` by 477 T330.
- **Reopens**: a gate voided by a record it does not read, or a change it reads passed.

## The coverage step: in every gate, or on demand (2026-10-21, 405 T47, plan D25)

- **Weighed**: the changed lines' coverage in every gate's preflight, against only in `make preflight`.
- **Rejected**: every gate: it was 98 s of T19's 5-minute gate, the gate's own run measured coverage again, and the quick tests
  ran twice (13 s); it earned its time only when it refused a gap in seconds (405 T47's line).
- **Taken**: on demand, `make done` passing `--no-coverage` (commit 177098da7c); 449 T071's plan kept the step a Python door
  for `make preflight` and put it in phase 4 with pytest, and the Rust preflight holds no coverage step.
- **Reopens**: a gap the gate's floor finds that the step would have found in seconds, often enough to pay for it.

## The preflight on a verified tree: run first, or stand aside (2026-11-10, 449 T070)

- **Weighed**: the preflight ahead of the reuse path, as plan D14 of 375 set it since a stale derived file is invisible to
  the reuse key, against standing aside on a tree the gate has verified.
- **Taken**: `verified_skips` (commit 919438218b), so an unchanged tree's `make done` starts no test (449 SC-002's second
  half, `m:done-unchanged-after`); 451 T198's `derived_in_quick` later held the derived files at `make quick`.
- **Reopens**: a stale derived file landed through the reuse path.

## The derived files: at the gate alone, or at `make quick` too (2026-11-23, 451 T198)

- **Weighed**: the derived files checked only by the gate's preflight, against checked at `make quick` and the closing checks
  too (the GM's 2026-11-23 request in 451 T198's line to look for gaps like it).
- **Taken**: `derived_in_quick`, pinned by `derived_quick.rs` (commit 22eb592bad).
- **Reopens**: a derived file the preflight regenerates that `make quick` does not check.

## `make quick`'s order: as written, or the engine build last (2026-12-12, 477 T409)

- **Weighed**: `make quick`'s lines in their old order, the engine build before the text and ident checks, against the cheap
  checks first and `mode-a` last, from the GM's four cuts of 2026-12-12 (483 request.md, in 477 T409's line).
- **Rejected**: the old order: a builder's `make quick` went red on a cheap text check after about 100 s, twice in 483 T33's
  conversion and once in its fix round 1.
- **Taken**: `quick_engine_last`, every check kept and only the order changed, pinned by `derived_quick.rs` (commit
  dffda5ccbe).
- **Reopens**: a cheap check placed after an engine line.

## One rule, or a rule a behavior (2026-12-13, 483 T59)

- **Weighed**: the one guard-table row 481 T10 moved here, its rule "THE PREFLIGHT AND THE TREE CHECK", against a named rule
  for each behavior the code and its tests hold.
- **Rejected**: the row: it still named the changed engine lines' coverage, gone from the gate since 405 T47, and ran the
  preflight ahead of the reuse path, which 449 T070 reversed.
- **Taken**: `cheap_first`, `verified_skips`, `derived_in_quick`, `quick_engine_last`, `tree_still` and `unseen_changes`;
  the self-assessment the gate's run records and its escape log.
- **Reopens**: the tree check or a `PREFLIGHT_OK` escape in the span of more than 10% of the last 50 landed tasks, or the
  preflight above 25% of the green gates' time in a month of runs; the share, the window and the 25% a GUESS.
- **Measurements**:
  - `measurements/results/2026-12-13T10-59-29Z/` - `make done`'s run records and escapes: 3,068 gates recorded, 22 failed by
    the tree check, the last 2026-11-27; none of the 21 gates in the span of the last 50 landed tasks; December's 200 green
    gates spent a median 17 s (90th percentile 63 s) in the preflight, 11.9% of their time; no `PREFLIGHT_OK` since
    2026-10-01.
