# Which process decisions stand past an escape trigger (S1719, 2026-12-25)

Asked: of the live decisions whose only triggers are events, which `make process-owed` never lists as due, which stand past a line
that names an escape. All 36 of them were read. **Eight stand past their line now**, `NO_POLLING` among them; seven more passed theirs
at some time in the seven days and are back within it.

Counts: `counts.txt`, made by `make guard-log SINCE=2026-12-11 > log.txt; python3 -I count.py log.txt`.

## What is counted

- **An escape**: one row of the guard log, 2026-12-18T22:00Z to 2026-12-25T22:00Z, whose event is `escaped` and whose rule is one the
  decision's trigger names. A refusal is counted only where the trigger counts refusals and gives a share.
- **A landed task**: a task id opening the subject of a commit on `develop` with a colon, at its first such commit. 1,510 in the seven
  days; the builder pool's log, read apart, holds 1,509 distinct tasks handed in, repairs left out.
- **The share is a bound from above**: the guard log names no task, so each escape is taken as a task of its own.
- **Past now**: over the newest window of the trigger's own size (the newest 50 tasks took 2 h 17 min). **Windows past**: how many
  of the week's windows, laid end to end, were over the line.

## Past the line now

| decision | escapes, 7 days | a hundred landed tasks | its line | newest window | windows past |
|---|---|---|---|---|---|
| `COORDINATOR_ONLY_ORCHESTRATES` | 590 | 39.1 | over 5 of 50 | 91 | 20 of 30 |
| `BUILDER_TREES_FROM_POOL` | 805 | 53.3 | over 5 of 50 | 8 | 16 of 30 |
| `NO_POLLING` (its run is made, S1646) | 1,955 | 129.5 | over 5 of 50 | 12 | 21 of 30 |
| `BUILDER_BRIEF_FROM_TOOLING` | 308 | 20.4 | any use | - | - |
| `SESSION_WRITES_IN_OWN_TREE` | 23 | 1.5 | any use for a write outside the mirror | - | - |
| `SHELL_COMMAND_CHECKED_FIRST` | 6 | 0.4 | any use | - | - |
| `CHECK_PASS_OWES_LEDGER_ROW` | 1 | 0.1 | any use | - | - |
| `GM_ASSISTANT_TREE_UNWRITTEN` | 0 | 0 | any use, or a refusal of a command that writes nothing there | - | - |

Two of these were settled by reading, not by the count:

- `SESSION_WRITES_IN_OWN_TREE`: the reasons were read. Most of the writes were to the records in the common git directory, a
  scratch folder or a builder's own tree, all outside the mirror; about six were to the mirror itself, three of them the GM's asks.
- `GM_ASSISTANT_TREE_UNWRITTEN`: one of its two refusals (2026-12-23T20:24:26Z) was of a command that only read there and wrote to
  `/tmp`. The other held a `touch -c`, a write.

What the largest were, by their reasons: 167 of `BUILDER_BRIEF_FROM_TOOLING`'s 308 are the close-out's fix round, a dispatch the tooling
itself orders and briefs by no block. `COORDINATOR_ONLY_ORCHESTRATES`'s on 2026-12-25 are mostly the session reading the lane's logs and
filing tasks. 582 of `BUILDER_TREES_FROM_POOL`'s 805 fell on 2026-12-23, among them the landing of finished research.

## Past it in the week, within it now

| decision | escapes, 7 days | its line | largest window | windows past |
|---|---|---|---|---|
| `ROUND_ARBITER_RULES_AT_TRIPWIRE` | 184 | any of 50 | 99 | 9 of 30 |
| `CHECKS_DECIDE_THEN_FREEZE` | 108 | over 5 of 100 | 87 | 3 of 15 |
| `COORDINATOR_KEPT_AWAKE` | 188 | over 5 of 50 | 127 | 2 of 30 |
| `PLAN_LINTED_BEFORE_REVIEW` | 93 | over 10 of 50 | 14 | 1 of 30 |
| `PLAN_REVIEWED_BEFORE_TICK` | 22 | over 5 of 50 | 8 | 1 of 30 |
| `RECORD_CHECKS_OWED_BY_WORDS` | 11 | over 5 of 50 | 8 | 1 of 30 |
| `WHO_MAY_WRITE_WHERE` | 36 | over 5 of 50 | 24 | 1 of 30 |

`PLAN_LINTED_BEFORE_REVIEW` stands at 10 in its newest window, exactly at its line.

## Within it all week

Eighteen: the rest of `counts.txt`, no window past. Twelve of them logged no escape at all. Three more give no line an escape count can
pass: `ONE_AGENT_PER_JOB` names a fault that happened with no escape, and `GUARD_ESCAPE_STATES_REASON` and `GUARD_FIRINGS_LOGGED` name
faults of the log itself.

## What was not counted

- The halves of a trigger that are no escape: a defect the GM finds, a guard's false refusal (but for the one read above), the
  preflight's share of the gate's time, the tripwires of `ROUND_ARBITER_RULES_AT_TRIPWIRE`. So "within" means within its escape line alone.
- The four decisions with a date trigger beside the event, and the one with a landings trigger, which `make process-owed` does list.

## Checked

Two figures of S1646's measurer, got apart from this script, come out the same from the same log: 1,754 `poll-ok` escapes in the seven
days to 2026-12-25T21:17Z, and 10 no-poll escapes from 18:34:52Z to 21:17Z that day.
