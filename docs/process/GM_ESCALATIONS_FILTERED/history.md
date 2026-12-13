# GM_ESCALATIONS_FILTERED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T07 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/process/guards/02-guard-table.md` at a0ef067578, its relative links rewritten for this directory: the row opening "**FINDINGS DO NOT REACH THE GM UNFILTERED** (GM 2026-09-12)."; the row opening "**A QUESTION TO THE GM IS FILTERED, REVIEW OR NO REVIEW** (f". Cited by `rust/guard/src/guards/escalation_hooks.rs`.

Extended by feature 481 T10 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/process/guards/05-guard-table.md` at cdf0f71b88, its relative links rewritten for this directory: the row opening "THE ESCALATION FILTER IS OWED ONLY FOR OPEN FINDINGS (feat" (line 4), and a paragraph of its decision. Its guard already cites it.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 10 of `docs/process/guards/11-old-claude-md.md`; line 11 of `docs/process/guards/11-old-claude-md.md`. How each came here (part-line: why): 11-10: cited; 11-11: sorted: escalation_hooks/promise.rs and owed.rs cite no ident; escalation_hooks.rs cites GM_ESCALATIONS_FILTERED and the promise goes through escalation-check.

| guard | what it does | escape |
|---|---|---|
| `escalation_hooks.rs` | a review dispatch arms, an `escalation-check` dispatch disarms, before the turn ends - or the review's own ledger rows show every finding disposed (feature 375) | `ESCALATION_OK` |
| `escalation_hooks/promise.rs`, `owed.rs` (461 T143; the GM 2026-11-28: "any time that you say that you will do something in the future, then we ask whether or not that deserves a tooling change") | a Stop reads the whole turn for a DEFERRED ONE-OFF (`I'll file X once it lands`, a `Still to do:` list's `- File ...`), held until `make owe NOTE= WHEN=` has written an item for each such line this turn - or, for a filing, until a `make task-add`, `make claim` or `make trial` later in the same turn did it; an owed item is named only once DUE - its `WHEN` opens with a date (`YYYY-MM-DD`, optionally `THH:MM`) at or past now; an event `WHEN` is never named, only listed by `make owed` (468 T106) - a due item holding a Stop once an hour (`HOLD_MINUTES`, a GUESS) and named at each prompt, which otherwise carries one short count (`owed: N open, none due`), holding nothing (`make owed`, `make owed-done ID=`); and for a STANDING CHANGE in how the session works (`from now on`, `What I'll change`), held across turns until `escalation-check` (`MODE: PROMISE`) is dispatched and `make promise-ruled` records its ruling - a Stop passing while the check is out, for ten minutes (`WAIT_MINUTES`, a GUESS) - a NOT ENFORCED ruling owing the words "an intention and no guarantee". The next step of the work in hand is not read. Proof and its misses: `specs/461-landing-lane/plan.md`, T143 | `OWED_OK`, `PROMISE_OK` (a line of the final message) |

## 2026-12-13

Extended by feature 477 T502, its label kept: a required fix is never put to the GM (his words of 2026-12-13, answering 477#3, quoted in `decision.md`). The filter cuts an item whose only choice is whether to carry out an arbiter's `process-fault` or `continue` ruling or to fix a red the lane needs fixed, and the session carries it out. Why: on 2026-12-13 the filter KEPT 477#3 and landing stayed frozen about 2 hours waiting on him. The rubric is in `.claude/agents/escalation-check.md`.
