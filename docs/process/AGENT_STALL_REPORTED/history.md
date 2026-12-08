# AGENT_STALL_REPORTED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T07 (spec FR-001 to FR-003; plan D13, D14), label `CONVENTION`. Moved verbatim from `docs/guidance/process/guards/02-guard-table.md` at a0ef067578, its relative links rewritten for this directory: the row opening "a background agent that stalls (transcript ends on a tool_re". Cited by `scripts/hooks/agent-stall-hooks.sh`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 4 of `docs/guidance/process/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-4: cited by agent-stall-hooks.sh.

| guard | what it does | escape |
|---|---|---|
| `agent_stall_hooks.rs` | a stalled background agent is reported | - |
