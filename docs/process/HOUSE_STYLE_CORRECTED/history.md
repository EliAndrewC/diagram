# HOUSE_STYLE_CORRECTED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "hyphens only; American spellings" (line 44) moved verbatim from `docs/guidance/process/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `CONVENTION`; cited by `rust/guard/shared/src/guards/house_style_hooks.rs`.

Extended by feature 481 T13 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/guidance/process/guards/07-guard-table.md` at 9446630e5e, its relative links rewritten for this directory: the row opening "**house style reaches the writes that do not go through `Edi" (line 4), and a paragraph of its decision. Cited by `rust/guard/shared/src/guards/house_style_hooks.rs`, already on its enforcement list.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 20 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-20: cited.

| guard | what it does | escape |
|---|---|---|
| `house_style_hooks.rs` + `l7r-gate check house-style-delta` | corrects dashes and spellings in Edit, Write and Bash payloads; `make quick` fails on one in the delta | - |
