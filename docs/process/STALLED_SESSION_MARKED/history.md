# STALLED_SESSION_MARKED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T08 (spec FR-001 to FR-003; plan D13, D14), label `CONVENTION`. Moved verbatim from `docs/process/guards/03-guard-table.md` at cb60627bad, its relative links rewritten for this directory: the row opening "**A STALL IS SEEN FROM OUTSIDE EVERY SESSION** (feature 295 " (line 9). Cited by `rust/guard/src/guards/stall_watchdog_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 5 of `docs/process/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-5: cited.

| guard | what it does | escape |
|---|---|---|
| `stall_watchdog_hooks.rs` | one loop outside every session: a session silent an hour with unfinished work, not waiting on the GM, gets its tab marked and the bell, and a nudge typed when its own input line is empty (once per stall); a paneless one is marked on its host's tab, never nudged; a `make` running over 30 minutes in a session's clone, whatever the session is doing, is told to that session the same way, once per make (the GM 2026-11-09; `STALL_LONG_RUN`) | - |

## 2026-12-22: the lane's watchdog watched too (502 T36)

- **Weighed**: the loop marking sessions alone, against it also asking at each pass whether the lane's watchdog runs.
- **Rejected**: sessions alone: the lane's watchdog was down from 2026-12-21T13:35Z to 2026-12-22T18:25Z and nothing said so.
- **Taken**: the pass's `lane_watch.rs`: down over 10 minutes while a runner of the lane lives, the lane's log is told, once and
  then hourly, and a stand-in started, none over a stop that stands, which the line names. The rule is `COORDINATOR_KEPT_AWAKE`'s; this loop is where it runs,
  since it outlives every session.
