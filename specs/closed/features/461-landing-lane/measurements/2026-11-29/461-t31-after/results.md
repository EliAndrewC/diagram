# 461 T31: the after-measurement, the first window under the three tiers (plan D12, D13; FR-006, FR-007, FR-010)

Load this file when: you need feature 461's after figures beside the night's, or you are rerunning them over a later window.

Measured 2026-11-29 by the 461 T31 builder in diagram-backlog-t269 (at 13dddd689f), from the clone's sources under
`/diagram/.clones/diagram-backlog/.git`. The after window's `make task-time` was rerun at 5f7e5e9f5f (batch lane-23's fix-up r46),
which holds 461 T100 (918f1ff639), so the landings' side books the lane's batch runs: `task-time-0846-1646.txt`,
`output-figures-0846-1646.txt` and `after-0846-1646.json` are that rerun's. Only the landings' side moved (103.5 to 206.9 min, the
lane's runs 103.4 of it) and the machine minutes with it (1,449.7 to 1,553.0); the tasks' side, the cross-blocking, the GM's rows and
the token tables read the same (observed 2026-11-29, method: `diff` of each output against the first run's). Nothing in the engine or the tooling changed. The before figures are the night's, 2026-11-27
04:30Z to 14:29Z, from `dev/measurements/2026-11-27/461-t01-night-tokens/results.md` (461 T01 and T02).

**The window.** 2026-11-29T08:46:00Z to 16:46:00Z, 8.00 h. The route became the three tiers at 08:46Z, when 464's switch moved
`start-base` from origin to develop, with hand-ins going to staging. Main has moved only by develop-to-main batches since, lane-13
onward.

**The verdict: NOT LIKE.** D12's likeness test fails on trees held. The window held 1.51 builder trees, time-weighted, against the
night's 3.19, and the band is 0.5. Its median load was 12.1, inside the load band of 10.6 to 17.6. There is no other window to choose:
the switch was 8.0 h before the window's end, so no 8 h window after it starts later. Every figure below therefore carries both
windows' concurrency, as D12 asks of a window that is not like. Filed as **T198**: rerun over the first like window, or the GM
restates the band.

## What was run

From the tree's root, with `R=dev/measurements/2026-11-29/461-t31-after`, `N=dev/measurements/2026-11-27/461-t01-night-tokens`,
`W="2026-11-29T08:46:00Z 2026-11-29T16:46:00Z"`:

    make task-time SINCE=2026-11-29T08:46:00Z UNTIL=2026-11-29T16:46:00Z > $R/task-time-0846-1646.txt   # cut before the per-task sections; rerun at 5f7e5e9f5f (461 T100 in it)
    make task-time SINCE=2026-11-27T04:30:00Z UNTIL=2026-11-27T14:29:00Z BACK=72h > $R/task-time-night-0430-1429-rerun.txt   # cut likewise
    make tier-counts SINCE=2026-11-29T08:46:00Z UNTIL=2026-11-29T16:46:00Z > $R/tier-counts-0846-1646.txt
    make tier-findings > $R/tier-findings.txt
    make sampler-report SINCE=2026-11-29T08:46:00Z UNTIL=2026-11-29T16:46:00Z > $R/sampler-0846-1646.txt
    make sampler-report SINCE=2026-11-27T04:30:00Z UNTIL=2026-11-27T14:29:00Z > $R/sampler-night-0430-1429.txt
    python3 -I $R/after-figures.py figures $W $R/task-time-0846-1646.txt --json $R/after-0846-1646.json > $R/output-figures-0846-1646.txt
    python3 -I $R/after-figures.py like $N/ref-0430-1429.json $W > $R/output-like.txt; python3 -I $R/after-figures.py like $N/ref-0430-1429.json 2026-11-29T08:46:00Z >> $R/output-like.txt
    python3 -I $R/pieces.py $R/after-figures.py > $R/output-pieces.txt
    python3 -I $R/after-tokens.py $W $R/task-time-0846-1646.txt $R/calls-0846-1646.tsv > $R/output-tokens-main-0846-1646.txt; gzip -9 $R/calls-0846-1646.tsv
    LANDED_EXTRA=$R/handed-in-0846-1646.txt python3 -I $R/after-tokens.py $W $R/task-time-0846-1646.txt > $R/output-tokens-develop-0846-1646.txt
    python3 -I $R/after-lane.py $W $R/after-figures.py > $R/output-lane-0846-1646.txt
    python3 -I $R/after-figures.py extract $W $R/kept    # plus kept/lane.jsonl.gz, the lane log's window rows

### The scripts

`after-figures.py` and `after-tokens.py` are copies of D12's two scripts. Each copy's docstring says what changed:

- **The correctness tier's tree, left out of trees held.** The replay counted the tier's reserved holder `check` (461 T135) as a
  builder's tree. That tree has been held since 03:06:47Z by a `make` row, so the replay read 2.51 trees held where the sampler's
  `held` read 1.51. The copy leaves `check` out as it leaves out the lane's tree, and the two then agree at 1.51. The night had no
  check tree, so the night's figures do not move. Fixed here, in the copy.
- **The tier route's names.** The tokens copy reads the names the tier route writes. A T512 row can name `<f>:T<n>` with a
  `(bundle ...)` note. A marker can name `main r<n>` or a batch's `<f>:T<n>` list. A `KIND=fixup` builder, or a fix whose pool
  brief row carries `repair`, is counted as a repair builder.
- **The develop reading.** `LANDED_EXTRA` swaps in a second list of tasks to divide by: the hand-ins to develop.

Two new scripts:

- `after-lane.py` summarizes the lane log and sets it beside D12's event-log rows.
- `pieces.py` reads the concurrency over parts of the window.

Re-derive the token totals from the extract alone:
`zcat calls-0846-1646.tsv.gz | awk -F'\t' 'NR>1 {o[$3]+=$8; r[$3]+=$10; n[$3]++} END {for (a in o) print a, n[a], o[a], r[a]}'`.
This reproduces every actor's calls, output and cache read below (observed 2026-11-29). The `kept/` extracts reproduce
`output-figures-0846-1646.txt` apart from its source line (observed 2026-11-29, method: `diff`).

## The concurrency (FR-010), read beside every figure

| | the night, 04:30Z-14:29Z | after, 08:46Z-16:46Z |
|---|---|---|
| wall hours | 9.98 | 8.00 |
| builder trees held, time-weighted | 3.19 (sampler 3.18) | 1.51 (sampler 1.51) |
| tree-hours held | 31.80 | 12.08 |
| median load on 22 cores | 14.1 (0.64x) | 12.1 (0.55x) |

The after window's concurrency, by part (observed 2026-11-29, method: `output-pieces.txt`):

| part | wall h | trees held | median load |
|---|---|---|---|
| 08:46Z-12:08Z | 3.37 | 1.69 | 14.0 |
| 12:08Z-14:10Z, no builder tree held | 2.03 | 0.00 | 0.4 |
| 14:10Z-16:46Z | 2.60 | 2.46 | 25.9 |
| the window less the gap | 5.97 | 2.02 | 19.5 |
| from 16:00Z | 0.77 | 1.90 | 13.2 |

- **The gap.** From 12:08Z to 14:10Z no builder tree was held. `make task-time` books 110.8 min of the window to "the GM away". All
  through the gap, the scheduling pick was 461 T157, which edits `~/.claude/settings.json` and so waits on the GM's approval.
- **From 16:00Z.** The brief says the session cut to two builders after a memguard kill. The pool log's `builders` field still
  reads 4, but the trees held from 16:00Z read 1.90.
- **The load.** The window's high load came from fewer trees: 14:10Z to 16:46Z ran at 25.9 on 2.46 trees. The sampler's rows by
  trees held give a median of 29.2 at three trees, where the night's gave 13.7 at three (`sampler-*.txt`). The correctness tier
  and the lane's batch gates run beside the builders now, and the sampler counts neither as a tree held.

## D12's table, the night beside the after window

In every row, the night ran 3.19 trees at load 14.1 and the after window 1.51 trees at load 12.1.

| figure | the night | after | source |
|---|---|---|---|
| tasks landed on main | 120 | 41 | the task-time header |
| tasks handed in to develop | (no develop) | 56 tasks in 38 hand-ins, plus 3 repair hand-ins | the pool log's `done` rows (tier-counts: 40, median 2.0 min) |
| landed per tree-hour held | 3.77 | 3.39 on main; 4.64 handed in | the rows above over tree-hours |
| landed per wall hour | 12.0 | 5.1 on main; 7.0 handed in | the same over wall hours |
| cross-blocking (a task waited on a landing), same tool | 178.6 min of 254.1 tasks' side blocking (17.9 min a wall hour) | 89.5 of 1,055.3 (11.2 min a wall hour) | the task-time headers, both run 2026-11-29 |
| cross-blocking, the before figure as T02 read it | 53.7 min (at eb205722a4, three builder places) | - | `$N/ref-0430-1429.json` |
| landings' side blocking | 522.4 of 599.8 min | 0.2 of 206.9 min (the lane's batch runs 103.4, the correctness tier 80.6) | the task-time headers (the after window's rerun at 5f7e5e9f5f, with 461 T100) |
| landing attempts | 39 `make land` attempts | 16 develop-to-main batch runs over 10 batches; 10 of them reached `make land` | the event log; the lane log (`output-lane-0846-1646.txt`) |
| landed | 11 attempts, 120 tasks | 4 batches, 35 changes, 41 tasks | the same |
| refused before a gate (US2) | 17 of 39 (44%) | 4 of 16 runs (25%) | the same |
| gate red | 8 | 8 runs: coverage, lint, a test, with review findings in 4 | the same |
| green, refused after the gate | 3 | 0 | the same |
| the correctness tier, staging to develop | - | 55 runs, 3 red, median 0.9 min, total 103.2 min; 3 changes ejected (repairs r35, r36, r42) | the lane log |
| the tier review's findings | - | 27 over 10 batch reviews: edge 16, prose 6, scope 4, interface 1; 1 needed a dependent to change | `tier-findings.txt` |

- **The cross-blocking rows.** The before figure moved because the tool moved. 461 T33 clips an open free span at the window's end.
  461 T167 and T189 count four builder places, a second at a time. So the night reads 178.6 min today against T02's 53.7. Only the
  same-tool row compares.
- **An upper bound, in both windows.** The row takes every free tree during a landing to have had work waiting.
- **The refusals before a gate.** In the after window, each of the four refusals stopped the runner for the coordinator. Two were
  464's tasks-done id T25 being taken (lane-13). One was the plan gate's CLEAR review (lane-15). One was a push check's unfilled
  placeholder (lane-16). These are the "row naming no change of the batch" stops.
- **The reconciliation T02 asked for.** Each of the event log's 10 `make land` attempts matches one lane run, one to one. The
  other six lane runs were reds at the batch's own gate, before `make land` was called (`output-lane-0846-1646.txt`,
  reconciliation section). So the lane log is the after window's count, and the event log alone would miss six reds.
- **Holds.** The lane was held by hand for 50.3 min (09:49Z-10:40Z), on the arbiter's ruling to end lane-13 while the night's
  coverage debt was paid through staging. It was held for 10.3 min more (11:06Z-11:16Z) until 464 T20 was on develop.
  `make tier-counts` books no minute of main waiting behind a hold, because main had nothing waiting then.

### What "landed" means in each window

**On main.** The 41 tasks on main are what `make task-time` counts as landed. Thirty of them came in one batch, lane-17 at 12:14Z.
Lane-17 carried the 464 T05-T36 bundle, which was built from 03:00Z to 08:13Z, before the window, under the staged hand-in base.

**On develop.** The 56 tasks handed in to develop are the window's own builder work. Seventeen of them were still open at the
window's end, on develop but not yet on main (tier-counts: "17 open"), and lane-22 had just formed with 16 changes.

So "on main" credits the window with work built before it, and "on develop" credits it with work main does not hold yet. The
records give both readings, and neither is the night's exact sense: at the night, landing and reaching main were one event.

## Tokens per landed task, by actor and kind (FR-006)

The window totals by actor are read from every transcript of the coordinator's session: 3,227 calls in 76 transcripts. No other
main session had a call in the window. The advisor's tokens are given apart, as at the night.

Each cell below is window total / tasks. The night divides by its 120 tasks. The after window divides by 41 (on main) and by 56
(handed in).

| actor | the night: output / cache read per task | after, on main | after, handed in | after, window totals: output / fresh / cache read / cache write |
|---|---|---|---|---|
| builders | 33.6k / 7.08M | 31.1k / 6.63M | 22.8k / 4.86M | 1.28M / 0.00M / 271.95M / 6.76M (43 transcripts, 2,145 calls) |
| repair builders | 0 / 0 (the night's repairs were the coordinator's turns) | 4.0k / 0.87M | 2.9k / 0.64M | 0.16M / 0.00M / 35.63M / 1.10M (9: 5 fix-ups, 4 repairs) |
| review agents | 7.2k / 0.18M | 5.3k / 0.55M | 3.9k / 0.40M | 0.22M / 0.00M / 22.53M / 1.35M (22) |
| other agents | - | 0.6k / 0.10M | 0.4k / 0.07M | 0.02M / 0.00M / 4.16M / 0.11M (1) |
| the coordinator | 3.6k / 3.95M | 4.4k / 5.43M | 3.2k / 3.97M | 0.18M / 0.00M / 222.51M / 1.54M (403 calls) |
| all | 44.5k / 11.21M | 45.3k / 13.58M | 33.2k / 9.94M | 1.86M / 0.01M / 556.77M / 10.87M |

Observed 2026-11-29, method: `output-tokens-main-0846-1646.txt` and `output-tokens-develop-0846-1646.txt`, both reconciled.

- **Cache write per task.** The night spent 172k a task. The after window spent 265k on main and 194k handed in.
- **Advisor.** The night's advisor spent 1.43M out / 13.83M in. The after window's spent 0.12M / 0.84M, all of it the review agents'.
  Builders are told to make no advisor call now.
- **The coordinator's share.** In the after window the coordinator had 40.0% of the window's cache read and 9.7% of its output.
  At the night it had 35.2% and 8.2%. Everything it spent books to no task (451 T513), in both windows.
- **The night's repairs.** They were inside the coordinator's row (T01). The after window's sit in their own row: 6.4% of its
  cache read.
- **Per hour.** At the night, a wall hour spent 0.53M output and 134.8M cache read, and a tree-hour 42.3M cache read. In the after
  window, a wall hour spent 0.23M and 69.6M, and a tree-hour 46.1M.

## Per landed task, as booked, beside task size (FR-007)

This is the on-main reading, from `output-tokens-main-0846-1646.txt`. Its per-unit table names each unit's lines.

- **Booking units.** The tokens book to 25 units, against the night's 82. A bundle books whole, as one unit: a batch's fix-ups book
  to the batch's whole list. The other 16 of the 41 tasks book nothing, because they are a bundle's other tasks.
- **Tokens per booked unit.** Output median 30.8k (the night 56.6k). Cache read median 5.51M (the night 10.20M). Cache write median
  155.1k (the night 220.6k).
- **The develop reading.** 38 units of 56 tasks: output median 32.5k, cache read median 6.58M. The hand-in list has no line
  counts, so this reading has no size beside it.
- **Task size, from T512.** Lines are added plus deleted, and a shared commit is counted whole under each task it names.
  - Over all 41 rows: test lines median 7 (the night 97), non-test median 14 (the night 155).
  - Over the 23 rows with any lines: test median 89, non-test median 49. Totals are 4,760 test and 2,984 non-test lines.
  - The sizes are low partly because of a defect, filed as **T196**: T512 gives 0 lines and no tokens to 13 of the 41 rows.
    These are another feature's tasks landed in a 464 batch (`464-develop-to-main-tier 462:T581`, `461:T163`, `461:T189` ...), whose
    commits stand on main (`da71703768`, `9ab7cc7921`, `a4d531f51b`).
- **The T512 cross-check.** T512's own per-task booking sums to 8.18M output and 1,545.45M cache read over its 41 rows. That is
  more than the window's total. It counts each bundle's whole tokens under every task of the bundle, and it counts builders' calls
  from before the window.

## D13's waits, reported apart

- **The handout refusal.** `make builder-tree` refuses a handout while the clone's HEAD holds commits main lacks. It fired 3 times,
  at 08:48:24Z, 11:55:30Z and 16:36:52Z, and the next handout came 29 s, 45 s and 93 s later: 2.8 min in all (observed 2026-11-29,
  method: the coordinator's transcript's `make builder-tree`/`builder-brief` results beside the pool log's next `take`).
- **Queue entries that waited on another task's landing: none dispatched.** Four queue lines carry `waits=T<n>` on another task:
  451 T297 (T313), 451 T401 (T313, GM), 451 T394 (T401) and 462 T374 (T301). `make queue` reads every one of them, and every task
  they wait on, as landed. No queue file changed in the window (observed 2026-11-29, method: `make queue F=451`, `F=462`,
  `git log` over `specs/*/queue.txt`).
- **The window ran off the queue.** 35 of the window's 53 briefs departed from the policy's pick on `SCHED_OK`. From 14:16Z that
  was all but 461 T189 and 464 T50, because the pick (461 T162, then T159) could not be briefed. So the queue's own `waits=` held no
  builder back (observed 2026-11-29, method: the pool log's `brief` rows).
- **What did wait on another task.** Two waits, both at the lane rather than in the queue. The lane's hold at 11:06Z-11:16Z (10.3
  min) waited for 464 T20 to be on develop before the next snapshot formed. And at 10:38Z the coordinator checked by hand that
  464 T43 was not yet on develop.
- **Not D13 waits.** The 4 `builds-on` handouts built on their own task's done commit (D14: 461 T167, 464 T44 twice, 461
  T97,T183). The 4 hand-in conflicts (464 T43, 461 T128,T80, 461 T123,T116, 461 T174) were resolved in their trees.

## Limits

- **Not like.** The window fails D12's likeness test. Its comparison holds only with the concurrency read beside it. Filed as T198.
- **What "landed" credits.** On main, the window is credited with work built before it, and on develop with work not yet on main.
  The two readings bracket it.
- **Task size.** T512's size misses 13 rows (T196). FR-007's medians are given over all rows and over the rows with lines.
- **Classification.** A repair builder is now matched by its brief's `KIND=fixup`, a `main r<n>` marker, or the pool's `repair`
  field. This is a change from T01's description-only rule. Applied to the night, it finds nothing new: the night had no such brief.
- **Models.** Builders used Opus 5.5 for 2,083 calls and Sonnet 5.5 for 62. The coordinator used Opus for all 403. Tokens are not
  normalized across models.

## Where the open parts live

The batch's landing ticks T31 with the rest of its hand-ins: the record is T31's work, done over the one 8 h window the switch
allows. What a tick cannot close is carried by open tasks:

- **The like window.** This window is NOT LIKE (above). The rerun over the first like window, or the GM's restated band, is
  **461 T198**, open.
- **Task size.** T512's 13 rows with no lines are **461 T196**, open.
