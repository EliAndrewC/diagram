# LARGE_FILE_EDITED_BY_TOOL: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T13 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/07-guard-table.md` at 9446630e5e, its relative links rewritten for this directory: the row opening "**the research claims sheet is never opened by hand** (GM 20" (line 8). Cited by `rust/guard/src/guards/claims_file_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 35 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-35: cited.

| guard | what it does | escape |
|---|---|---|
| `claims_file_hooks.rs` | a Read, Edit, Write or shell command acting on the research claims sheet; `make research-claim` / `research-claims` is the way in (feature 376) | none - the tool does everything |
