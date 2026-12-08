# 472 T01 - the close of 451: SC-001, SC-002, SC-005, D14, CONTEXT_CAP_TOKENS, T55's after-measurement

Measured 2026-12-01 by 472 T01's measurement builder, in tree `diagram-backlog-t269`. Every figure below comes from a command
or a script in this directory. Raw outputs are in `out/`. Scripts run as `python3 -I <script> ...` from this directory, with
`E=/diagram/.clones/diagram-backlog/.git/l7r-events`. A label is GUESS only where it says so.

**The day.** The task line asks for "the first full day of work after 451 T02-T21 land". The last of those to land was 451 T11,
at 2026-11-21T07:58Z (`git log --grep` for each id). So the day is **2026-11-22T00:00Z to 2026-11-23T00:00Z (UTC)**. On that
day only features 449 and 451 had events: 36,505 lines in 449's log, 17,842 in 451's, and 502 unassigned
(`grep -c '"t":"2026-11-22'` over `$E/*.jsonl`). The first builder's suggested stand-in, the report's week 2026-11-20 to 11-27,
was not needed, because the day itself is in the logs.

**Already done before this task (not re-measured):**
- `make feature-report F=451 WRITE=1`: `specs/451-time-retro-and-efficiency/report.md`, line 3 ("Written by `make
  feature-report F=451` from 136990 events ..., 529 commits"). This covers SC-003. 462 T555 split it under `report/`
  (commit 815ac15102).
- The plan template's `Performance work?` placeholder names FR-013's measurement clause:
  `rust/gate/crates/plan/src/plan/template.rs:37-43` (451 T410).

## (a) SC-001 - unexplained waiting under a tenth: MET

Commands: `make where-time F=451 SINCE=2026-11-22T00:00:00Z UNTIL=2026-11-23T00:00:00Z` (41 s wall) and the same with `F=449`
(`out/where-451.txt`, `out/where-449.txt`). "Unexplained" is the `waiting on work` bucket. That is the bucket in which the spec's
baseline booked 678 of 845 minutes (research.md R1).

| feature | critical path (min) | waiting on work (min) | share | share without `another feature` |
|---|---|---|---|---|
| 451 | 1521 | 77 | 5.1% | 9.0% (77 of 854) |
| 449 | 1967 | 64 | 3.3% | 5.0% (64 of 1291) |
| baseline, 449, 2026-11-19 (spec SC-001) | 845 | 678 | 80% | - |

Both features are under the tenth by either reading. The waits between turns in 451's output give the same 77 minutes under
"none", against a background shell 179 min and an agent 295 min. In 449's output: none 64, a background shell 136, an agent 434.

## (b) SC-002 - the per-task table against a hand join of the transcripts: MET on totals, 55 of 65 task rows

Script: `handjoin.py 2026-11-22T00:00:00Z 2026-11-23T00:00:00Z out/where-451.txt out/where-449.txt` (`out/handjoin.txt`).

- **The log side** is where-time's per-agent table: task, agent, minutes, tokens.
- **The hand side** uses only the transcripts:
  - Its scope is every subagent transcript with a row on the day.
  - The task comes from the agent's own `meta.json` description (the dispatch's words, not the log's mark).
  - Minutes are the span of its rows less each gap from a turn that ended with no tool call to the next user row. During such a
    gap the agent had stopped and was waiting on a notification.
  - Tokens are the last `message` iteration of each distinct message id.
- **What it covers.** The joinable buckets are the retrospective's agent columns: agents, agent minutes, k tokens in and
  k tokens out. The critical-path buckets of the first table (model, tests, gate and the like) were NOT hand-joined. Rebuilding
  the critical path by hand would mean re-implementing the command.

| reading | log | hand | difference |
|---|---|---|---|
| agents joined | 883 | 883 | 0 |
| agent minutes | 4020.0 | 4070.1 | +1.2% |
| k tokens in | 2,432,467 | 2,402,466 | -1.2% |
| k tokens out | 11,681 | 11,283 | -3.4% |

- **Per task.** 55 of the 65 task rows have all four buckets within a tenth. By bucket: agents 62, minutes 61, tokens in 59,
  tokens out 57.
- **The ten misses.**
  - Attribution (449 T292, T303 and T320): 4 agents' briefs name another task than the log's mark. The log books 17 agents to
    T292 where the briefs name 14.
  - Token-out readings (the other seven rows): the log reads a message's first row, and the hand join reads its last `message`
    iteration.
- **Per agent.** Minutes are within a tenth on 883 of 883 agents, tokens in on 758 and tokens out on 794.
- **Log only.** 35 agents are in the log only: impl-drift checks of 449 T247, whose transcripts are not under `subagents/`.
  They are probably the check-wave workflow's agents.
- **Transcripts only.** None: every transcript naming 451 or 449 is in the log.
- **A first reading** took an agent's whole span and counted a stopped builder's wait for its notification as agent time. It came
  out +33% on minutes. The log's spans are right: a stopped agent runs no model.

## (c) SC-005 - static runs per task, builders' largest contexts, every escape: static MET, contexts NOT met to the letter

**Static runs.** Script: `eventlog.py $E 2026-11-21T05:33:54Z 2026-11-23T00:00:00Z 2026-11-22T00:00:00Z 2026-11-23T00:00:00Z`
(`out/after.txt`, first section). It counts every `make static` and `make closing-checks` call that ran, that is, a PreToolUse
with its PostToolUse.

- 451: 19 tasks, 48 runs, median 2 a task. 9 tasks ran more than two.
- 449: 32 tasks, 87 runs, median 2. 14 tasks ran more than two.
- **Every run past two is a recorded escape.** The guard log's 45 `escaped/static-ok` firings of the day, joined by session and
  second (`noticejoin.py $E 2026-11-22T00:00:00Z 2026-11-23T00:00:00Z`, `out/notice-day.txt`), equal each task's runs less two,
  task by task: 449 T292 7 runs and 5 escapes, T243, T250, T247, T265 and T259 5 runs and 3 escapes each, ..., 451 T89 and T158
  5 runs and 3 escapes each, T87 4 and 2. The full list, each escape with its command, is in `out/notice-day.txt`.
- **The escape rate is high.** 23 of 51 tasks needed STATIC_OK. 35 third runs were refused (`blocked/third-static`).
- **This has since stopped mattering.** Under the two tiers, builders run no `make static`. Escapes per day fell from 45 (11-22)
  and 49 (11-25) to 1 on 11-30 and 1 on 12-01 (`guardlog.py`, `out/guardlog.txt`). So no lever is filed for
  `STATIC_RUNS_A_TASK`.

**Contexts.** Script: `contexts.py $E 2026-11-22T00:00:00Z 2026-11-23T00:00:00Z` (`out/contexts.txt`). It covers 98 builders
(general-purpose or claude SubagentStarts in 449's and 451's logs) and reads every transcript. The context is the last
`message` iteration's input, cache read and cache creation, as the cap reads it (451 T68).

| reading | builders | median | p90 | max | past 300k | past 340k |
|---|---|---|---|---|---|---|
| context at first edit | 78 | 113k | 197k | 305k | 5 | 0 |
| peak context | 98 | 251k | 310k | 325k | 33 | 0 |

- **Escapes.** The day's guard log has 36 `blocked/past-cap`, 44 `passed/handoff` and 9 `passed/resume-no-meta`, and no
  `escaped/context-ok`.
- **33 builders passed 300k with no escape**, so SC-005's letter ("no builder's context passes the threshold but for a recorded
  escape") is missed. Every such builder stopped by 325k. The overshoot is the cap's own mechanism: a call is judged on the
  context before it, and the refused calls and the handoff write add to it. The cap held, and nothing ran on past it.
- **Against the window before the cap** (2026-11-19 to 451 T13's landing, 2026-11-20T11:38:31Z; `out/contexts-precap.txt`):
  the median at first edit went from 162k to 113k. The p90 of the peak went from 413k to 310k, the max from 937k to 325k, and
  builders past 340k from 17 of 62 to 0 of 98.

## (d) D14 - `docs/guards.md`'s knob table: NOT complete

Script: `knobs.py`, run from the tree root (`out/knobs.txt`). It lists every module-level `const` of `rust/guard` and `rust/gate`
whose doc comment says GUESS (166 of them, 37 naming feature 451) and checks whether `docs/guards.md` names it.

- **No knob table exists.** D14 (451 plan) and `data-model.md` ("Knobs ... labeled at its constant and in `docs/guards.md`'s knob
  table") call for a table: knob, value, label, and the data that retunes it. `docs/guards.md` has none (`grep -i "knob table"`:
  0 lines). Its knobs are named inline in the escape column, and none of those entries names the data that retunes it.
- **The four knobs of 451's data model:**
  - `CONTEXT_CAP_TOKENS` is named (line 245).
  - `STATIC_RUNS_A_TASK` is named (line 247).
  - `POLL_CHECK_S` is named.
  - `SHARD_BAR_S` (20 s a hook-suite shard) is absent from `docs/guards.md` and `docs/efficiency-tooling.md`. The value lives
    only in 451's spec, plan (D17) and data model, and in a plan fixture (`grep -rn`). `tests/hooks/hookrun.sh`'s header gives
    the shard form's measurements but not the bar.
- **The 37 GUESS constants naming 451.** `docs/guards.md` names 6 of them, by their own name or the name it uses:
  - `CAP_TOKENS` as CONTEXT_CAP_TOKENS
  - `CEILING_TOKENS` as WRAP_UP_CEILING_TOKENS
  - `POLL_CHECK_S`
  - `BUILDERS` as L7R_BUILDERS
  - `SNAPSHOT_DAYS` as SCRATCH_SWEEP_SNAPSHOT_DAYS
  - `MEASURES_MAX` as `MEASURES`

  Three more (`KEEP`, `CAP`, `STALE`) match only as common words.
- **Guard thresholds with no mention**, among others:
  - `set_down_hooks/idle.rs` `IDLE_SECS` 300
  - `scratch_sweep_hooks/disk.rs` `IDLE_HOURS` 12, `STALE_HOURS` 48, `FREE_PCT` 20
  - `event_log_hooks/filed.rs` `STALE_START_S` 72 h
  - `checks/rounds.rs` `WAVE_WAIT_S` 6 h
  - `suite_tools/messages.rs` `NOTICE_BUDGET` 900

Filed as a task (below).

## (e) CONTEXT_CAP_TOKENS retuned on per-call speed by context: KEPT at 300,000, the label to change

Script: `contexts.py` as in (c). A CALL is an `api-request` row and the assistant message after it: its seconds run from the
request to that message's last row, and its context is read as the cap reads it. Calls longer than 30 minutes or with no
request row were dropped.

| context band | 2026-11-22 calls | median s a call | median ms an output token (200+ out) | pre-cap 11-19/20 calls | median s a call | median ms an output token |
|---|---|---|---|---|---|---|
| 0-50k | 264 | 3.1 | 14 | 166 | 2.3 | 10 |
| 50-100k | 2730 | 4.2 | 12 | 811 | 3.3 | 10 |
| 100-150k | 3143 | 4.6 | 12 | 1195 | 4.8 | 10 |
| 150-200k | 2787 | 4.7 | 12 | 1475 | 5.1 | 10 |
| 200-250k | 2394 | 4.7 | 12 | 1180 | 5.5 | 10 |
| 250-300k | 1846 | 4.7 | 12 | 832 | 5.3 | 10 |
| 300-350k | 176 | 9.8 | 10 | 656 | 5.3 | 10 |
| 350-400k | - | - | - | 352 | 5.0 | 10 |
| 400-450k | - | - | - | 180 | 5.9 | 10 |
| 450k+ | - | - | - | 881 | 5.8 | 11 |

- **Speed does not depend on context.** Per-call speed is flat from 50k to 450k and beyond: 10 to 12 ms an output token, and
  5-6 s a call above 100k. The 300-350k band of 11-22 is the cap's handoff writes, with a median of 896 output tokens a call,
  so it is no slowdown. Per-call speed therefore gives no reason to lower the cap, and on its own it would allow a higher one.
- **The cap stays at 300,000.** The 2026-11-25 decision (`docs/process/process-decisions.md`, "The builders' context cap stays at 300k,
  builders stay, and briefs are sized", pre-approved by the GM) measured time as a wash from 300k to 800k and tokens favoring
  the handoff (`docs/process/BUILDER_CONTEXT_CAP/measurements/2026-11-25/ctxcap/`). Raising the cap to 600k is its declined entry. Today's speed reading
  agrees with "time a wash" and adds no new cost on either side.
- **What changes is the label.** It should move from GUESS to the data, per the plan's item 10: "a knob retuned names its data
  and its old and new value in `docs/guards.md`". `docs/guards.md:245` still reads "(GUESS, 300,000)". The measurement changes
  no source, so this is filed as a task (below).

## (f) T55's after-measurement: foreground check time gone, idle on its own checks about the same, the notice followed 43%

Scripts: `eventlog.py` (`out/after.txt` and `out/before.txt`), `noticejoin.py $E 2026-11-21T05:33:54Z 2026-11-23T00:00:00Z`
(`out/notice-after.txt`) and `guardlog.py` (`out/guardlog.txt`). T55 landed at 2026-11-21T05:33:54Z (451 T64's section).

**The tail.** For each builder, the tail is everything after its last code edit (T55's reading: an Edit, Write or NotebookEdit
outside `specs/`, `.git/` and Markdown). Idle comes from the builder's own transcript: each gap from a turn ending with no tool
call to the background-task notification that woke it. The before reading comes from the same script over 2026-11-20T00:00Z to
T55's landing. It reproduces T55's own before-figures, 63 min foreground and 101 min idle over 39 builders, at 59.1 and
105.3 min over 64.

| reading | before T55 (64 builders) | after T55, to 11-23 (131 builders) |
|---|---|---|
| closing checks in the foreground, calls / min | 128 / 59.1 | 17 / 2.2 |
| closing checks in the background, calls | 39 | 138 |
| idle on its own checks, min (waits) | 26.8 (27) | 82.7 (50) |
| idle, all waits, min (waits) | 105.3 (49) | 574.6 (240) |
| foreground check + idle on checks, min a builder | 1.34 | 0.65 |
| builders deciding before their first check | 27 | 24 |

- **The idle split after T55:**
  - agents (reviews): 105.5 min
  - other background runs (crate tests, decide, format): 223.9 min
  - unmatched (a notification naming no tool call of its own, mostly Monitor events): 162.6 min
- **The order notice** (`noticed/decide-before-closing-checks`) fired 83 times from T55's landing to 11-23, and 81 joined to their
  decide:
  - followed: 35 (43%). The caller started a check before its next decide or code edit.
  - another decide first: 30
  - a code edit first: 7
  - the caller ended with no check: 9

  By day it fell from 47 (11-21), 36 and 29 to 3-6 a day from 11-24, and 0-1 from 11-28.
- **The foreground refusal** (`blocked/closing-check-foreground`) fired 28 times from 11-22 to 12-01 and was escaped 11 times
  (`escaped/foreground-ok`: 1 on 11-26, 8 on 11-29, 2 on 11-30). In the window joined to the event logs (to 11-23) it fired 3
  times with 0 escapes. One run was relaunched in the background within 10 minutes. The other two were not relaunched within 10
  minutes.

## Levers filed

- **472 T18, the CONTEXT_CAP_TOKENS label.** `docs/guards.md:245` should name its data instead of GUESS, and stay at 300,000.
- **472 T19, D14's knob table.** It is missing from `docs/guards.md`, and `SHARD_BAR_S` is absent.

Priced and not filed:
- Raising the cap: declined 2026-11-25.
- `STATIC_RUNS_A_TASK`: the count is moot under the two tiers.
- The 43% notice follow rate: the notice now fires 0-1 times a day.
