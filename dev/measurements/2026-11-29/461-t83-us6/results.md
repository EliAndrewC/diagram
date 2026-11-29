# 461 T83: US6 (FR-011) measured, SC-007 - the handouts replayed under the scheduling policy

Load this file when: you need SC-007's figures, you are rerunning them over a like window (T202), or you are weighing a change
to the scheduling policy's ranking or its departure refusal.

Measured 2026-11-29 by the 461 T83 builder in diagram-backlog-t269 (at 3fbb0ff831), from the clone's logs under
`/diagram/.clones/diagram-backlog/.git` and its `origin/main` history. Nothing in the engine or the tooling changed.

**The verdict.**

- **Part 1: SC-007's replay holds on the policy's side.** The log of 2026-11-28 was replayed under the record plus `461 all`.
  At all 134 briefs, the reader's pick was performance work: 102 times 462's, 32 times 461's. It was never work of no class
  outside 461. With the classes struck, the pick was 461's at all 134. So wherever a 461 task stood ready, the policy named it,
  and only class work went ahead of it.
- **What was really handed out on 2026-11-28 departs from that pick 103 times of 134.** No departure was refused then: the
  refusal landed at 17:44Z, the record never had a 461 line, and the ranking of that day's code differed. Of those 103, 19 were
  462 tasks of no class given a builder while 461 work stood ready. That is the case US6 was filed on.
- **Part 2: over 2026-11-29 08:46Z-17:21Z, 42 of 59 free trees went to work the policy ranked below its pick.** 41 of them went
  on a recorded SCHED_OK and 1 went on none. Of the 41 escapes, 33 name 2 picks: 461 T162 (22) and 461 T157 (11). This window
  is NOT LIKE. It held 1.51 builder trees against the night's 3.19 (T31), so a rerun is filed as T202.

## The concurrency, beside every figure (FR-010)

| window | wall h | builder trees held, time-weighted | median load | likeness |
|---|---|---|---|---|
| 2026-11-28, the whole day (part 1's log) | 24.0 | 2.70 | - | a replay of the policy, not a throughput figure |
| 2026-11-29 08:46Z-16:46Z (T31's window) | 8.00 | 1.51 | 12.1 | NOT LIKE (the night: 3.19 trees, load 14.1, band 0.5) |
| 2026-11-29 16:46Z-17:21Z (past T31's window) | 0.59 | 1.75 | not read | NOT LIKE, too short to be a window |
| the night of 2026-11-27, 04:30Z-14:29Z (D12's reference) | 9.98 | 3.19 | 14.1 | the reference |

The trees held come from `held.py`, which reads the pool log's take, release and adopt rows and leaves out the lane's and the
tier's reserved trees. It reproduces T31's 1.51 for 08:46Z-16:46Z (observed 2026-11-29, method: `output-held.txt` beside T31's
`results.md`). The load figures are T31's own. From 12:08Z to 14:10Z no builder tree was held, while the pick was 461 T157 (T31).

## What was run

From the record's directory, `R=dev/measurements/2026-11-29/461-t83-us6`, with `ALL='461 all note=REPLAY ONLY (461 T83): SC-007 "a policy giving 461 every builder it can use"'`:

    python3 -I replay.py run 2026-11-28T00:00:00Z 2026-11-29T00:00:00Z <scratch>/replay-1128-461all.jsonl --policy-add "$ALL"
    python3 -I replay.py run 2026-11-28T00:00:00Z 2026-11-29T00:00:00Z <scratch>/replay-1128-noclass.jsonl --policy-file policy-noclass.txt
    python3 -I replay.py run 2026-11-29T08:46:00Z 2026-11-29T23:59:59Z <scratch>/replay-window-asrecorded.jsonl
    # each copied here and gzipped; gunzip -k before the next three
    python3 -I analyze.py replay-1128-461all.jsonl all --ready replay-1128-noclass.jsonl --json rows-1128.jsonl > output-part1.txt
    python3 -I analyze.py replay-window-asrecorded.jsonl share --json rows-window.jsonl > output-part2-verdicts.txt
    python3 -I escapes.py rows-window.jsonl 2026-11-29T08:46:00Z 2026-11-29T16:46:00Z sched-ok-escapes.jsonl > output-part2-escapes.txt
    python3 -I held.py <since> <until> >> output-held.txt      # the three windows above
    # output-part1-breakdown.txt: the picks in runs and the briefs by feature and class, read from rows-1128.jsonl

`sched-ok-escapes.jsonl` holds the guard log's `make` escapes of rule `sched-ok` from 2026-11-29T08:46Z, 68 rows. They come from
`~/.claude/guard-log/*.json` and match what `make guard-log SINCE=2026-11-29 EVENT=escaped` lists.

### The method: a world for each brief

The pool log of 2026-11-28 holds 134 `brief` rows. The window holds 59. For each brief, `replay.py` rebuilds the clone as it
stood the second before, in a scratch git repository:

- the checkout: every feature's `tasks.md`, `tasks-done.md`, `plan.md`, `spec.md`, `queue.txt` and `arbiter.jsonl`, the
  `Makefile`, and `rust/parked/src`, all from `origin/main`'s first-parent commit at that second;
- the pool registry, rebuilt from the log's take and release rows;
- the pool, lane, repair, task-start and set-down logs, each cut at that second;
- a done ref for each task handed in before then whose box is still open.

Today's `l7r-gate builder-next` is then asked there. It is the one reader every handout path shares
(`builder_queue::policy::ranked`). `analyze.py` gives each brief a verdict against the pick:

- **match**: the brief shares a task of the pick's feature;
- **departure**: a member of the brief ranks below the pick by class or form, as `departs_from` tests (steps 1 and 2);
- **tie-break**: the brief differs from the pick only in the tooling's own order (steps 3-5), which `departs_from` lets pass.

**Its fidelity, measured.** The pool log writes a brief's `sched_ok` only where the live tool found a departure. Over the
window, the replay's departure verdict agrees with the live tool on 58 of 59 briefs. All 41 rows that carry `sched_ok` are
departures in the replay, and 17 of the 18 without one are not. The one disagreement is 464's fix-up r34 at 09:12:37Z: the
replay ranks it below 461 T157, and the live brief passed it with no escape. Its cause is not traced (T202). The done-ref rule
was checked against the clone's live refs: it names all 35 live refs and 3 more (461 T177, 462 T570, 462 T600), so it errs
toward quieting a task. On 2026-11-28 there is no such check: no brief that day was asked under `461 all`, and that day's code
ranked differently (unlisted work joined the ranking with 461 T178, 03:59Z on 11-29). Part 1 is today's reader over that day's
state, which is what SC-007 asks.

**What "ready" means here.** It is the reader's own reading: an open box, not held, not done and uncarried, not held by a ruling
or a parked stage, and not waiting by its line's `after T<n>`, `lands before` or `(waits: ...)`. Under `all`, every unlisted
open 461 task the walk does not see waiting is ready. So "a 461 task stood ready" holds at 134 of 134. A wait the line does not
state, such as the GM's approval, is invisible to it. That gap is what part 2's escapes are mostly about.

## Part 1: 2026-11-28 under the record plus `461 all`

134 briefs: 95 of 461 and 39 of 462. The trees held that day averaged 2.70.

| | count |
|---|---|
| picks that were class work (all perf) | 134 (462: 102; 461: 32) |
| picks of no class outside 461 | 0 |
| picks with the classes struck (`policy-noclass.txt`) that were 461's | 134 of 134 |
| briefs that matched the pick | 7 |
| briefs that differed only by tie-break | 24 (462 perf 14, 461 perf 10) |
| briefs that departed (ranked below the pick) | 103 |
| - 461 of no class | 53 |
| - 461 bugfix, below a perf pick | 28 |
| - 462 of no class, below the pick AND below every ready 461 task: the filed case | 18 (19 with the one matching a repair's bundle) |
| - 462 bugfix or perf, below a perf pick | 4 |

**The picks stood for hours** (`output-part1-breakdown.txt`). 462 T377 stood first from 00:02Z to 04:14Z and again from 05:49Z
to 06:41Z, 45 briefs, and nobody briefed it. 462 T379, a lever "priced and DOMINATED by T371 and T372" that is perf only by its
plan's checklist heading, stood first for 35 briefs across 07:12Z-18:51Z. 462 T547 stood for 13 briefs. 461's own perf tasks
(T126, T130, T131, T132) were first only from 17:06Z. T379 and T547 are ticked now. This is the same pattern as part 2: a perf
pick nobody works holds the first place, and everything below it departs.

## Part 2: 2026-11-29 08:46Z-17:21Z under the record as it stood

The record as it stood was the classes perf then bugfix, with no feature line, the same from 05:49Z on 11-28. Each brief takes
one free tree. The window had 59 briefs: 461 26, 464 21, 462 11, main 1. The pick was 461 perf work at all 59.

| | T31's window, 08:46Z-16:46Z (1.51 trees, load 12.1, NOT LIKE) | 16:46Z-17:21Z (1.75 trees) |
|---|---|---|
| briefs (free trees given) | 53 | 6 |
| matched the pick | 2 | 0 |
| tie-break only | 15 | 0 |
| **given to work ranked below a ready one** | **36** | **6** |
| - on a recorded SCHED_OK | 35 | 6 |
| - on none | 1 (464 fix-up r34, 09:12:37Z; the live tool found no departure) | 0 |

**The escapes on those departures, with their grounds** (`output-part2-escapes.txt`):

| escapes | pick passed over | ground | span |
|---|---|---|---|
| 22 | 461 T162 | its own brief is refused by the sizing rule, too large a measurement for one brief | 14:16Z-16:23Z |
| 11 | 461 T157 | waits on the GM: it edits `~/.claude/settings.json`, his to approve | 09:51Z-12:05Z |
| 8 | 461 T159 | the GM's: it raises the builder count to five while memguard killed at the cap | 16:35Z-17:21Z (2 in T31's window, 6 after) |

They sum to 41: 22 + 11 + 2 = 35 in T31's window, and 6 after it.

**All 68 SCHED_OK escapes from 08:46Z**, the guard log's count:

- 41 on the departures above;
- 15 on briefs the replay and the live tool both call no departure, given where none was owed: 7 against 461 T157, 4 against
  461 T135, 2 against 461 T162, 2 against 462 T572;
- 12 with no brief row within 3 s, a refused or repeated brief: 461 T157 4, T162 3, T135 3, T159 1, and one escape naming no
  pick, a close-out's patch.

By pick: T162 27, T157 22, T159 9, T135 7, 462 T572 2, none named 1.

**Every ground but one is a reason the tool cannot see,** as FR-011 allows: the GM's word, or a task built and owed only its tick.
The exception is T162's, a tool-visible ground. `make builder-brief`'s own sizing refused the pick that `make builder-next`
named, for 2 h 07 min, and every brief in that span escaped it. That is a wrong outcome: the handout path names a command the
brief refuses. Filed as **T200** `[bugfix]`. T157's 22 escapes on one ground could have been one `make queue-add F=461 T=T157
WAITS=GM` line, which the reader honors. The departure refusal names only SCHED_OK. Filed as **T201**.

## Filed

- **T200** `[bugfix]`: the scheduling policy's pick can be a task whose own brief the sizing rule refuses (461 T162, 27 escapes
  14:16Z-16:23Z).
- **T201**: a departure's refusal names no queue `WAITS=` line for a pick that waits (461 T157, 22 escapes on one ground).
- **T202**: part 2 rerun over the first LIKE window, as T198 does for T31, and r34's one disagreement traced.

Not filed: 462 T379's "priced and DOMINATED" lever ranking first as perf work for 35 briefs on 11-28. It is ticked now, so it
has no open effect.

## Aside

T119 ("T104 must land before T83") has had its condition met since 15:22Z on 11-28 (c53d5856b6, 461 T104). Its box is still
open; the session's to tick.

## Where the open part lives

The batch's landing ticks T83 with the rest of its hand-ins. Part 1, the replay of 2026-11-28, is done as the line asks. Part 2
was read over a window this record calls NOT LIKE (1.51 builder trees against the night's 3.19), so the line's "first like window
after parts 1 and 2 land" is still owed: that rerun is **461 T202**, open, and it carries part 2's open reading past the tick.
