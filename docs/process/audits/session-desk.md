---
kind: adopted
title: what would wake the coordinating session goes to a helper that does it and reports once
for: a screen that moves for what the GM asked or needs to know
measured: 2026-12-27
measurement: before - 21.5 turns an hour that the GM did not start, 2026-12-25; 4 of 29 of the watchdog's needed the session; after - 1.1 an hour from the watchdog and the hooks, 2026-12-27
command: make session-turns
falsifier: turns an hour by neither the GM nor news past the line, or news that a helper kept to itself
threshold: over 2 an hour, right and needless wakes together (the GM, 2026-12-26; it goes down and never up) on a day of three, or one piece of news kept
cost: one Opus session a finding, in place of a turn of the coordinating session's whole context; not yet timed
last-audited: 2026-12-27
cadence-days: 3
covers: .claude/agents/desk-read.md
covers: .claude/agents/session-desk.md
covers: BOUND_S
covers: STANDING_S
---

`COORDINATOR_KEPT_AWAKE.desk_answers_first` (S1844).

Before S1925: 4.1 turns an hour, 15 in all, from 2026-12-26T09:41Z to 13:20Z (`make screen-turns SINCE=2026-12-26T09:41:00Z UNTIL=2026-12-26T13:20:00Z`).

At each look: the table's `an hour` by day, with its causes; and every `desk` line of `l7r-lane/watchdog.jsonl`, whose `asks` and `report` stand side by
side. What each shortfall changes:

- Too many turns: the largest cause in the table. For `watchdog`, the lines that went back unanswered say why no helper took them.
- News kept: the words of `.claude/agents/session-desk.md` on what is news.
- A wrong act of a helper's: the same file, or a guard where words did not hold; deletions have one (`desk_deletes_nothing`, S1925), its refusals `desk-deletes` in
  the guard log.
- An ask that waited its 10 minutes and woke the session: the helpers at work then, and what held each.

## The look of 2026-12-27, 8 AM to 8 PM ET (S1929)

`make screen-turns SINCE=2026-12-27T13:00:00Z UNTIL=2026-12-28T01:00:00Z`: 39 turns in 12.0 hours, 3.2 an hour. Each was read in the session's
transcript, and the 28 `desk` lines of `watchdog.jsonl` by the opening of each report. No news was seen to be kept back there.

| cause | turns | an hour |
|---|---|---|
| a command or agent of the session's own ended, at work the GM had asked for that day | 26 | 2.2 |
| a wake by the watchdog or a hook, right | 8 | 0.7 |
| a wake by the watchdog or a hook, needless | 5 | 0.4 |

- **What the desk answers for is the last two rows**: 13 turns, 1.1 an hour, under the 2. 17 of the 28 asks woke nobody.
- **The tool counts 6 too many**: the turns of 16:50, 17:12, 17:25, 18:30, 19:01 and 23:46:58Z each told the GM news under `CHANGED:`, which it is meant
  to leave out. Without them, 33 turns and 2.8 an hour. Cause: `turns/screen.rs` misses the hook's words where they come as a list (S2205).
- **The session's own work**: 16 of the 26 fell from 14:18 to 15:41Z, when it built feature 531 by hand with the scheduler off. Five
  were commands that failed, four of them one builder's start, refused again and again within half a minute.
- **Right, by the fault behind each**: feature 530, five (16:41, 16:50, 17:12, 17:25 and 18:30Z, a piece of news from a builder's report each) and
  17:05Z, whether to tell the GM that its trial rule was not kept. The session called that one not needed, and 85 minutes later the same matter
  came back as news it called needed. Then 16:32Z, a restart only the session may allow, and 17:53Z, a helper's own scratch trees, which
  a guard would not let it remove (S2207).
- **Needless**: the memory limit, three (19:01Z, its return at the set hour; 23:46:30 and 23:46:58Z, the GM's own switch told by two notices, S2206);
  16:29Z, a measurement due that S2146 held already; 19:29Z, a research task offered while the settings moved to TOML.
- **One job done twice**: at 18:30Z two helpers had each run 530 T26's coverage check, asked in the words of two builders' ends (T21's and T26's).
  It woke nobody and cost a second pair of agents. Seen once.
- **What the day cannot say**: it was no usual one. The watchdog was off until 14:38Z and from 15:00 to 15:32Z, the machine slept from 19:40 to
  20:27Z, and only a named set of tasks ran, near the weekly cap. Over the 9.0 hours watched, the 13 are 1.4 an hour. A day with the whole
  queue at work may well stand higher.

## Its bounds (S2255)

`BOUND_S`, 1800 s: a helper that takes longer is ended and the session woken with its asks. `STANDING_S`, 1800 s: how often the half-hourly check is laid
on the desk. Both are GUESSES (`watchdog/desk.rs`). The first is too short where helpers are ended at work that needed the time, the second where
its asks bring nothing at look after look.
