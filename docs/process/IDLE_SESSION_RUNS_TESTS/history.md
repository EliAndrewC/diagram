# IDLE_SESSION_RUNS_TESTS: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T09 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/04-guard-table.md` at 36af3c77ed, its relative links rewritten for this directory: the row opening "an IDLE session runs the expensive tests unattended (GM 2026" (line 7). Cited by `rust/guard/src/guards/idle_tests_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 7 of `docs/guidance/process/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-7: cited.

| guard | what it does | escape |
|---|---|---|
| `idle_tests_hooks.rs` | an idle session runs `make idle-tests` | - |
