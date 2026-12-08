# NO_POLLING: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "no polling. no-poll refuses a busy-wait and" (line 57) moved verbatim from `docs/guidance/process/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `CONVENTION`; cited by `rust/guard/src/guards/no_poll_hooks.rs`.

Extended by feature 481 T08 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/guidance/process/guards/03-guard-table.md` at cb60627bad, its relative links rewritten for this directory: the row opening "**FEATURE 295's FIXES TO FOUR GUARDS AND THE RUNNER** (2026-" (line 10), and a paragraph of its decision. Its part of the row is carried by `rust/guard/src/guards/no_poll_hooks.rs` through `shared::wait`, which cites it already.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 4 of `docs/guidance/process/guards/11-old-claude-md.md`. How each came here (part-line: why): 11-4: cited, both: the row states both.

| guard | what it does | escape |
|---|---|---|
| the no-poll guard (`rust/guard/src/guards/no_poll_hooks.rs`) | no busy-wait; refuses a make or cargo run the harness cannot track - one detached by a lone `&` no `wait` covers, or under `nohup`, `setsid` or `disown` (451 T15, FR-008; the Bash call's run_in_background is the route; escape `DETACH_OK="<reason>"`); corrects a self-matching `pgrep`, and scopes a wait on a make run to this tree (`l7r-gate own-make`); refuses a pattern that matches its own command (launch-and-wait); a file-watching loop is backgrounded and given a proof of life; every wait loop gets a 90-minute ceiling (WAIT TIMED OUT, exit 4); a backgrounded periodic report is refused with its exact `CronCreate` call | `POLL_OK`, `CRON_OK`, `DETACH_OK`, `SLOW_POLL_OK` (a main-session wait loop checking less often than every `POLL_CHECK_S`, 451 T16) |

## 2026-12-07: the knob table's row(s) moved here (481 T15)

Moved by feature 481 T15 (spec FR-011, FR-005; plan D13, D16, D18) verbatim from `docs/guidance/process/guards/13-knob-table.md` at 5657917e50 into `decision.md`'s `## Its knobs`, the label kept: the knob row `POLL_CHECK_S` (line 15). Cited now by `rust/guard/src/guards/no_poll_hooks/pace.rs` `POLL_CHECK_S`, in each knob constant's doc comment (`PROCESS:`). `values` entries added to `ident.json`: `POLL_CHECK_S` 60 (at `rust/guard/src/guards/no_poll_hooks/pace.rs:POLL_CHECK_S`). No knob's value moved.
