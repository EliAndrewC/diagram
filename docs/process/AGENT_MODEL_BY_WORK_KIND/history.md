# AGENT_MODEL_BY_WORK_KIND: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T08 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/03-guard-table.md` at cb60627bad, its relative links rewritten for this directory: the row opening "**AN AD-HOC AGENT NAMES ITS MODEL, OR IS REFUSED** (GM 2026-" (line 1). Cited by `rust/guard/src/guards/agent_model_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 14 of `docs/guidance/process/guards/10-old-claude-md.md`; line 16 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-14: cited; 10-16: sorted: workflow_hooks.rs cites no ident; the row's model rule and its check-wave rule.

| guard | what it does | escape |
|---|---|---|
| `agent_model_hooks.rs` | an ad-hoc agent dispatch (no file under `.claude/agents/`) is refused unless it names `sonnet` or `haiku` (reading work) or names no model and carries a prompt line `SESSION_MODEL: <what it judges or builds>` (the session's model, 451 T216) - the line only on a type measured to inherit, `general-purpose`, `Plan` or `claude` (451 T217); a named `opus`, `fable` or any other model is refused | none - name `sonnet`, or dispatch `general-purpose` with no model and the line |
| `workflow_hooks.rs` | a `Workflow` whose `agent(` names no `agentType` (the default subagent writes ~35k at its first request), or an ad-hoc one neither `model: 'sonnet'` (or `'haiku'`) nor, with no model, `SESSION_MODEL: <reason>` in the call (451 T216), the marker only where the call names `general-purpose`, `Plan` or `claude` - an untyped stage may only read (451 T217); a defined agent outside `check-wave`; a `check-wave` run whose job is not authorized or any of whose units - or their declared verify steps - an Agent guard refuses (each unit is put through every Agent hook, since none fires inside a workflow; feature 383 amendment 7) | `GP_OK` |
