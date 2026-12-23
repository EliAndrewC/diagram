# RECORD_CHECKS_OWED_BY_WORDS: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T12 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/process/guards/06-guard-table.md` at 4a1c5b85e1, its relative links rewritten for this directory: the row opening "**a modal whose research section moved underneath it does no" (line 11). Cited by `rust/gate/crates/owed/src/record/owed.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 13 of `docs/process/guards/11-old-claude-md.md`. How each came here (part-line: why): 11-13: sorted: check_bundle_hooks.rs cites no ident; its owed-only rule, its decide-first and no-resend rules and its third round to the arbiter.

| guard | what it does | escape |
|---|---|---|
| `check_bundle_hooks.rs` (T043, T86) | a record check (`quote-check`, `record-format`, `source-applicability`, `source-reader`, `entry-drift`, `intro-check`, ...) dispatched into the repository instead of at a bundle is refused, with the `make check-bundle` command; and one its bundle's MANIFEST does not owe (feature 311: a check runs only where the words it reads changed, `make record-owed`) ; feature 375: none before the active task's decisions carry a verdict (`make decide`), none re-sent into a round still running, a record check's third round on a subject to the round arbiter | `CHECK_BUNDLE_OK`, `CHECK_NOT_OWED_OK`, `DECIDE_OK`, `FREEZE_OK`, `ARBITER_OK` |

## 2026-12-23: the listing reads each page once a run (502 T88)

No rule changed: the units owed and their fingerprints are the same. One run had listed, read and parsed the same pages again for each pop-up, each tagged item and each new page. On one page tree of 4,144 units, three runs of each build in turn at a load of 57 to 67, it went from 55-67 s to 20-33 s, and its processor time from 34-45 s to 14-15 s (measured 2026-12-23, `time`; `specs/502-lane-builder-followups-9/plan.md`, T88).

DECLINED, a store of what a tree has not changed since its last run: it would spare the parse of the notes and one `git log`, 131 of the 1,033 samples of the profile taken after the change and 0.4 s of 4.4 s of git calls (measured 2026-12-23, a sampling profiler at 100 Hz and a `git` shim logging each call). What would reopen it: a working day's median still past ten seconds (GUESS: our reading of "in seconds") with those two the larger part of a run.
