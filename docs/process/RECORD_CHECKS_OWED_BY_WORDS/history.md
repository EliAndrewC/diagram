# RECORD_CHECKS_OWED_BY_WORDS: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T12 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/06-guard-table.md` at 4a1c5b85e1, its relative links rewritten for this directory: the row opening "**a modal whose research section moved underneath it does no" (line 11). Cited by `rust/gate/crates/owed/src/record/owed.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 13 of `docs/guidance/process/guards/11-old-claude-md.md`. How each came here (part-line: why): 11-13: sorted: check_bundle_hooks.rs cites no ident; its owed-only rule, its decide-first and no-resend rules and its third round to the arbiter.

| guard | what it does | escape |
|---|---|---|
| `check_bundle_hooks.rs` (T043, T86) | a record check (`quote-check`, `record-format`, `source-applicability`, `source-reader`, `entry-drift`, `intro-check`, ...) dispatched into the repository instead of at a bundle is refused, with the `make check-bundle` command; and one its bundle's MANIFEST does not owe (feature 311: a check runs only where the words it reads changed, `make record-owed`) ; feature 375: none before the active task's decisions carry a verdict (`make decide`), none re-sent into a round still running, a record check's third round on a subject to the round arbiter | `CHECK_BUNDLE_OK`, `CHECK_NOT_OWED_OK`, `DECIDE_OK`, `FREEZE_OK`, `ARBITER_OK` |
