# HOOK_EVENTS_LOGGED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T09 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guards/04-guard-table.md` at 36af3c77ed, its relative links rewritten for this directory: the row opening "every hook event is a line of the feature's EVENT LOG (featu" (line 8). Cited by `rust/guard/shared/src/guards/event_log_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 8 of `docs/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-8: cited.

| guard | what it does | escape |
|---|---|---|
| the event-log guard (`rust/guard/shared/src/guards/event_log_hooks.rs`) | every hook event is a line of the feature's event log (`<git dir>/l7r-events/`); `make feature-report F=NNN` turns it into where the time and dispatches went (feature 375) | none - it never refuses |
