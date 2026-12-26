# Conversion trial 1: REVIEWER_CALIBRATION (490 T01), 2026-12-18

The builder's report: `/diagram/.git/l7r-reports/490-T01.md`.

## Conversion trial 1 figures: feature 490 T01, ident REVIEWER_CALIBRATION (UTC, 2026-12-18)

Read-only measurement. Tokens: `make spent TRANSCRIPT=<file>` (assistant records folded by message id).
"in" = fresh (input + cache creation), "cached" = cache read, "out" = output. Subagents dir =
/home/agent/.claude/projects/-diagram/dee7e504-e8dc-424a-812b-0370fcfbf1fd/subagents/.
Agent wall = first to last record timestamp in its transcript.

### Summary table (agents' tokens only; main-session tokens not in it, see notes)

| Phase | Active wall min | in | cached | out | total | share |
|---|---|---|---|---|---|---|
| A. pre-brief format runs (3 format, 5 verdict-apply, 1 arbiter) | 20.7 (window rule) / 6.3 (agent-busy sum) | 220,321 | 394,806 | 32,849 | 647,976 | 12.2% |
| B. builder (agent-a0a2f1a7, 25df1389b2) | 4.6 agent; 11.2 brief-to-hand-in | 136,021 | 3,870,649 | 22,155 | 4,028,825 | 76.0% |
| C. close-out (3 workflow launches, 15 agents + 1 arbiter) | 13.1 active (+56.5 waiting on tooling) | 226,125 | 371,265 | 29,218 | 626,608 | 11.8% |
| Total | 44.9 active (window rule) | 582,467 | 4,636,720 | 84,222 | 5,303,409 | 100% |

Total active = 20.7 + 11.2 + 13.1 = 45.0 (rounding). Excluded as waits: 09:12-13:00 (227.8 min on the GM),
13:28:00-14:24:30 (56.5 min on tooling fixes 490 T54/T51), per the prompt.

### A. By agent (wall s; in / cached / out; total)

| Agent | Transcript | Window | wall | in | cached | out | total |
|---|---|---|---|---|---|---|---|
| process-format run 1 | af7774f7 | 08:57:09-08:58:26 | 77s | 44,593 | 7,868 | 8,559 | 61,020 |
| verdict-apply round 1 (ok, 8 applied, 8ee37c93ec) | a51d2125 | 08:58:56-08:59:39 | 43s | 24,000 | 86,437 | 3,283 | 113,720 |
| process-format run 2 | ab584161 | 08:59:49-09:01:00 | 71s | 40,405 | 12,489 | 8,034 | 60,928 |
| verdict-apply round 2 STOPPED (safeguards) | a3721276 | 09:01:33-09:01:45 | 12s | 6,803 | 13,715 | 442 | 20,960 |
| verdict-apply round 2 STOPPED (safeguards) | ae6a8942 | 09:03:36-09:03:43 | 7s | 6,752 | 13,664 | 449 | 20,865 |
| verdict-apply round 2 reframed, ok (5 applied, a50a1b6ada) | ad47d5f4 | 13:02:41-13:04:01 | 80s | 25,763 | 112,825 | 3,189 | 141,777 |
| process-format run 3 | a7b2c10d | 13:04:17-13:04:55 | 38s | 29,502 | 7,171 | 4,328 | 41,001 |
| verdict-apply round 3 (3 applied, 9880ed3916) | a9c79e49 | 13:05:10-13:05:33 | 23s | 15,415 | 81,110 | 1,987 | 98,512 |
| round-arbiter ask:REVIEWER_CALIBRATION-format | a9011ca3 | 13:15:57-13:16:22 | 25s | 27,088 | 59,527 | 2,578 | 89,193 |

By type: process-format x3 = 77+71+38 = 186s, 114,500 in / 27,528 cached / 20,921 out = 162,949 total.
verdict-apply x5 = 215s, 78,733 / 307,751 / 9,350 = 395,834 total (the two stopped ones 19s, 41,825 total; ok ones 354,009).
round-arbiter x1 = 25s, 89,193.
Active wall for A: 08:54:32-~09:05 (10.5 min, ending where the prompt puts the stopped-dispatch exclusion) + 13:00:00-13:10:13
(10.2 min) = 20.7 min. Agent-busy sum for A = 376s = 6.3 min (the rest is session time between agents).

### B. Builder

agent-a0a2f1a7f4f9d2448: 13:16:51-13:21:25 = 4.6 min agent wall, 42 calls, 136,021 in / 3,870,649 cached / 22,155 out = 4,028,825.
Commit 25df1389b2 time 08:21:07-05:00 = 13:21:07Z (git log). Brief 13:10:13 to hand-in transcript end 13:21:25 = 11.2 min
(about 6.6 of them the session briefing by hand and the format arbiter 13:15:57-13:16:22 before the builder started).
`make task-time F=490 SINCE=2026-12-18T08:00:00Z UNTIL=2026-12-18T15:00:00Z` T01 row: 5.9 min whole, own path 4.6 min,
0.2 min blocking, landed 14:31; its tokens table: builders 42 calls 4028.8k (63.7%), session 13 calls 2296.0k (36.3%),
total 6325k (task-time's own session figure, see notes).

### C. Close-out

Workflow wf_c117bd39-9b2: 15 agents, per-agent `make spent` (transcripts under subagents/workflows/wf_c117bd39-9b2/):

| type | n | wall s | in | cached | out | total |
|---|---|---|---|---|---|---|
| runner (take, 4 bundle, 2 verdict, 2 record, drift record, record) | 10 | not summed (see note) | 75,553 | 152,065 | 7,720 | 235,338 |
| process-format (format1 13:21:52-13:25:59 = 247s; format2 13:27:06-13:27:28 = 22s, 0 findings) | 2 | 269 | 77,937 | 68,667 | 14,346 | 160,950 |
| verdict-apply apply1 (13:26:09-13:27:02) | 1 | 53 | 22,481 | 61,314 | 2,515 | 86,310 |
| claims-triage triage1 (13:27:39-13:27:53; replied NO BUNDLE) | 1 | 14 | 10,919 | 28,188 | 1,198 | 40,305 |
| process-drift drift1 (14:24:49-14:24:57; "no bundle named") | 1 | 8 | 8,502 | 0 | 821 | 9,323 |
| workflow subtotal | 15 | | 195,392 | 310,234 | 26,600 | 532,226 |
| round-arbiter ask:490-T01-close-scope (a6c48a02, 14:28:58-14:29:27) | 1 | 29 | 30,733 | 61,031 | 2,618 | 94,382 |
| C total | 16 | | 226,125 | 371,265 | 29,218 | 626,608 |

Note on runner wall: not summed; runner steps in launch 1 ran 13:21:32-13:21:52 and 13:25:59-13:28:00 gaps are
between-agent steps. Launch 1 span 13:21:32-13:28:00 = 6.5 min. Resumed launch (agents stamped 14:24:30) span
14:24:30-14:25:16 = 0.8 min (agent starts are the replayed request; real work 14:24:49-14:25:16).
Waits: 13:28:00-14:24:30 = 56.5 min waiting on tooling (T54 landed 13:49:48; resumed ~14:25). The triage1
agent said NO BUNDLE and the record step refused ("procedure-close: refused - T01 ... evidence missing"), the reason for the fix wait.
Active C = 13:21:25-13:28:00 (6.6) + 14:24:30-14:31:00 (6.5; arbiter 14:28:58-14:29:27; landing 14:31 per task-time) = 13.1 min.

### Where the cost went (3 lines)
1. The builder is 76.0% of all tokens (4.03M, 96% of it cache reads over 42 calls) in 4.6 min of agent time; the review/format agents are small.
2. The format phase and the close-out are each about 12% (648k and 627k); in A the five verdict-apply dispatches are 61% of A's tokens (396k) though only 215s,
   because each re-reads the docs (cache read); two stopped dispatches wasted 41.8k.
3. Wall time was dominated by waits, not work: 227.8 min on the GM and 56.5 min on tooling fixes vs about 45 active; the close-out's first launch hit a tooling bug (triage NO BUNDLE), costing a resumed launch (its 4 agents, 104k tokens: drift bundle, drift, drift record, record).

### Could not measure
- Main (coordinator) session tokens: no main transcript was named; task-time attributes 2296.0k (13 calls) to the session for T01 but over its own window rule; left out of the table.
- Third stopped verdict-apply dispatch: only 2 transcripts hold the safeguard error (a3721276 at 09:01:33, ae6a8942 at 09:03:36); no third found, and none in the ~09:05-09:12 span. Excluded wall used the prompt's bounds.
- Launch 2 vs 3 of the workflow: the journal has no timestamps and one "launched" record; only the 13:21:32-13:28:00 and 14:24:30-14:25:16 spans are in transcripts. The 3 launches' per-launch tokens cannot be separated (a resumed agent's transcript replaces the earlier one; earlier runs' tokens, if any, are not in the files).
- Per-runner wall seconds: not tabulated; only the launch spans are given.
- task-time's per-task T01 row covers the builder (and 0.2 min review) only: 5.9 min, no start recorded (read back from 2026-12-16T08:00Z).
