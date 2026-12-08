# AGENT_WAVE_THROUGH_WORKFLOW: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T08 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/03-guard-table.md` at cb60627bad, its relative links rewritten for this directory: the row opening "**A BLOCK EVERY DISPATCH SHARES GOES IN THE AGENT FILE; A WA" (line 2). Cited by `rust/guard/src/guards/agent_prefix_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 16 of `docs/guidance/process/guards/10-old-claude-md.md`; line 18 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-16: sorted: workflow_hooks.rs cites no ident; the row's model rule and its check-wave rule; 10-18: cited, both: the row states both.

| guard | what it does | escape |
|---|---|---|
| `workflow_hooks.rs` | a `Workflow` whose `agent(` names no `agentType` (the default subagent writes ~35k at its first request), or an ad-hoc one neither `model: 'sonnet'` (or `'haiku'`) nor, with no model, `SESSION_MODEL: <reason>` in the call (451 T216), the marker only where the call names `general-purpose`, `Plan` or `claude` - an untyped stage may only read (451 T217); a defined agent outside `check-wave`; a `check-wave` run whose job is not authorized or any of whose units - or their declared verify steps - an Agent guard refuses (each unit is put through every Agent hook, since none fires inside a workflow; feature 383 amendment 7) | `GP_OK` |
| `agent_prefix_hooks.rs` | an Agent prompt repeating 2,000+ characters of an earlier dispatch of its type and model is refused wherever the block sits - only the agent file is reused across launches, so move it there; a 4th launch of a type within ten seconds is sent to the `check-wave` workflow (feature 383 amendments 6, 7) | `AGENT_PREFIX_OK`, `WAVE_OK` |

## 2026-12-07: the knob table's row(s) moved here (481 T15)

Moved by feature 481 T15 (spec FR-011, FR-005; plan D13, D16, D18) verbatim from `docs/guidance/process/guards/13-knob-table.md` at 5657917e50 into `decision.md`'s `## Its knobs`, the label kept: the knob row `WAVE_WAIT_S` (line 19). Cited now by `rust/guard/shared/src/checks/rounds.rs` `WAVE_WAIT_S`, in each knob constant's doc comment (`PROCESS:`). `values` entries added to `ident.json`: `WAVE_WAIT_S` 6 (at `rust/guard/shared/src/checks/rounds.rs:WAVE_WAIT_S#1`). No knob's value moved.
