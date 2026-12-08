# RESEARCH_WAITS_ON_SWITCH: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "research waits while the GM defers it" (line 46) moved verbatim from `docs/guidance/process/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `RULED`; cited by `rust/guard/src/guards/research_switch_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 10 of `docs/guidance/process/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-10: cited.

| guard | what it does | escape |
|---|---|---|
| `research_switch_hooks.rs` | while `docs/settings/switches.json`'s `research` is `deferred` (`make research-deferred`, 451 T244), a `research-pass` dispatch and a `make page-session` are refused, naming the switch; silent while `open` | `RESEARCH_OK="<reason>"` in the prompt or the command, recorded; `make research-open REASON=` reopens |
