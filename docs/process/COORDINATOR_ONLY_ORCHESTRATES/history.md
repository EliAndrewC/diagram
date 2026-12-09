# COORDINATOR_ONLY_ORCHESTRATES: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T10 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/process/guards/05-guard-table.md` at cdf0f71b88, its relative links rewritten for this directory: the row opening "THE THIN COORDINATOR, HELD BY A GUARD (feature 461 T129; t" (line 14). Cited by `rust/guard/src/guards/coordinator_hooks.rs`.

## 2026-12-08

Restyled to the new layout by feature 483 T03 (spec US1, FR-001 to FR-005; plan D7): decision.md split into `CLAUDE.md` (the rule
card, opening with ident.json's new `summary`) and `why.md` (the reasons), and removed; the citation in
`rust/guard/src/guards/coordinator_hooks.rs` rewritten by `make process-cite` to carry the summary. The rulings and feature history
that sat in decision.md's one table cell move here, each under its original date, oldest first. Where each block went:
`specs/483-process-ident-format/pilot.md`.

### 2026-11-28

461 T129 built `coordinator-hooks`, the thin coordinator held by a guard, on the GM's ruling of that evening (his words:
`specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (evening): the thin coordinator is to be enforced by tools, not
remembered"): rules (a) spec and plan writes, (b) `rust/` and `scripts/` writes (461 plan D13), (c) carries; the escapes
`COORDINATOR_EDIT_OK` (its ten-minute permit, `PERMIT_SECONDS`, a GUESS) and `CARRY_HERE_OK`. Replayed before landing on the day's
817 main-session calls: 110 refused (49 spec or plan, 37 code, 24 carries).

### 2026-11-29

461 T148 (with T92, the two conditional tasks read: T92 NOT ARISEN, T148 ARISEN): a git write's files are judged as an Edit's ("see
them all or none"), and `git merge <rev>` and `git cherry-pick <rev>` join (c), after 4 single-file git writes and 37 merges writing
431 held paths since T129 (`measurements/2026-11-29/461-t92-t148/results.md`). 464 T84: rule (a)'s refusal names the one
`spec-cycle` dispatch.

### 2026-11-30

461 T255, on the GM's word of that day (`specs/461-landing-lane/request.md`, "The GM, 2026-11-29 (evening): the builder count is
found by measurement, raised until a limit shows"): rule (d), every other file but the coordinator's kept ones, naming the tasks
that automate its hand fixes (464 T118/T133, T130, 461 T254); rule (e), a script over the logs longer than a one-line read
(`ONE_LINE_COMMANDS`, 2, a GUESS). 461 T260: the shell's writes take (d)'s list, a git discard left free, and the one-line log read
is free wherever it sits in a compound command.

### 2026-12-02

470 T13: rule (f), a hand-briefed subagent's edit of the coordinator's tree. Not in the old decision.md; added with this move from
the guard's code (`coordinator_hooks/unbriefed.rs`).

### 2026-12-04

470 T102: rule (g), the main session's Read of a scratchpad file, and its escape `SCRATCH_READ_OK`.

### 2026-12-06 and 2026-12-07

479 T02 (2026-12-06) and 479 T18 (2026-12-07): the coverage ledger (`docs/process/coverage.jsonl`) and its coverage-check rulings
(`docs/process/coverage-rulings.jsonl`) join (d)'s kept files.

## 2026-12-09

477 T273, on the GM's words of that day (`specs/477-lane-builder-followups/request.md`, "The GM, 2026-12-09 ~11:0Z (after a
three-line CLAUDE.md note was filed as its own builder task, 477 T272)"), label `RULED`: rule (h), the small doc edit - the main
session's small Edit of a `.md` doc that (b) or (d) held passes, filed by `make file-staged MSG= FILES=<the doc>`; the knobs
`SMALL_LINES` (6) and `SMALL_BYTES` (1,200), both GUESS; a refused doc's message names that route first
(`coordinator_hooks/doc.rs`). Why and what it leaves refused: `why.md`, "The third ruling (2026-12-09): rule (h)".
