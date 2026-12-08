# BUILDER_BRIEF_FROM_TOOLING: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T09 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/04-guard-table.md` at 36af3c77ed, its relative links rewritten for this directory: the row opening "a builder is dispatched with the block the tooling made (fea" (line 5). Cited by `rust/guard/src/guards/builder_brief_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 28 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-28: cited.

| guard | what it does | escape |
|---|---|---|
| `builder_brief_hooks.rs` | a builder's dispatch (an ad-hoc agent whose prompt names a pool tree) without the `BUILDER-BRIEF` line `make builder-brief` prints, with a marker the pool does not bear out, or a measurement that orders a source edit | a prompt line `BUILDER_BRIEF_OK: <reason>` |

## 2026-12-07: the knob table's row(s) moved here (481 T15)

Moved by feature 481 T15 (spec FR-011, FR-005; plan D13, D16, D18) verbatim from `docs/guidance/process/guards/13-knob-table.md` at 5657917e50 into `decision.md`'s `## Its knobs`, the label kept: the knob row `MEASURES_MAX` (line 27). Cited now by `rust/guard/shared/src/builder_brief.rs` `MEASURES_MAX`, in each knob constant's doc comment (`PROCESS:`). `values` entries added to `ident.json`: `MEASURES_MAX` 6 (at `rust/guard/shared/src/builder_brief.rs:MEASURES_MAX`). No knob's value moved.
