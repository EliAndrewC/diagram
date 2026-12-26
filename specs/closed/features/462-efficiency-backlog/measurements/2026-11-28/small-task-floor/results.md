# Where a small builder task's minutes go (measured 2026-11-28, from the record, no new build)

The question: the GM's, `gm-overhead.txt` beside this file (`specs/462-efficiency-backlog/request.md`, "The GM, 2026-11-28 (evening): twenty minutes as the floor of a tiny change is unacceptable - pause and fix it"). Sources: `tt.txt` (`make task-time SINCE=6h`, 34 landed tasks) and each builder's own
transcript under `/home/agent/.claude/projects/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/subagents/`. Scripts, beside this file
in `floor/`: `analyze.py` (walks a transcript, books every second of the builder's clock once), `bounds.json` (the step boundaries,
set by hand from `analyze.py rows <task>`), `tables.py` (the tables), `tables.md` (every per-task table, whole), `walk.py` (the first
walker, superseded). Nothing was built, tested or run with `make`.

## What every figure here is a figure OF

- **Minutes on the builder's own clock**: wall time from the brief's arrival to the final report in ONE builder's transcript, each
  second booked once. These are blocking minutes for that task. They are NOT machine minutes, and a review agent's own minutes are
  not added: a review counts only as the seconds the builder sat waiting for it.
- It reconciles with `tt.txt`: transcript wall = its `builder minutes` + its `stopped minutes` for all six (17.1 = 16.1 + 1.0; 17.6 =
  16.3 + 1.3; 18.2 = 17.4 + 0.8; 17.8 = 15.2 + 2.6; 24.7 against 21.2 + 3.4; 21.4 = 21.0 + 0.4). Its "builder thinking" = my `model`
  + `advisor` (+ a slow agent dispatch) within 0.3 min a task.
- **The second tier is not in these figures**: the landing's gate after the hand-in (1.2 to 16.5 gate minutes for these six's batches)
  blocks no builder.
- **Kinds**: `model` = seconds between a tool result and the model's next block (deciding plus generating, including per-turn
  latency); `advisor` = the builder's call to the harness's advisor tool, to its reply; `fg make` / `fg shell` = a foreground command
  the model waited on; `waiting` = the turn had ended and a background run or the review agent was awaited.
- **Step boundaries are a judgment** (mine, one reader, from the rows); a second reader would move a boundary by tens of seconds, not
  minutes. A turn that does two steps in one command is booked to one.

## The sample, and what it cannot show

Six one-builder tasks, all `KIND=fix` process bugfixes: 461 T110 (47 non-test lines, 117 test), 462 T567 (89, 5), 461 T124 (96, 125),
461 T108 (0, 33), 461 T147 (175, 339), 461 T149 (304, 246).

- **There is no "few lines" task in the window.** The smallest real change is T108 (33 test lines) and T110 (47 + 117). Both were
  bugs that had to be understood first; T108 and T567 spent 6.7 and 7.1 minutes REPRODUCING a hang and a flake.
- **The six were picked partly BY their minutes** (the shortest tasks of the window), so they are the floor's best case, not a
  typical small change. Picked by size alone, the window's small tasks include 462 T547 (72 lines, 2 builders, 41.2 builder minutes)
  and 462 T559 (74 lines, 29.4), which this record does not time. T147 and T149 are at or above the window's median size (175).
- Six tasks, one evening, one machine with up to six trees compiling. Every median below is of six.

## The step table (minutes on the builder's clock)

| step | T110 | T567 | T124 | T108 | T147 | T149 | median | range | share of the six's sum | scales or fixed |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 brief, task line, code read | 4.9 | 1.5 | 3.3 | 3.5 | 4.2 | 8.1 | 3.9 | 1.5-8.1 | 22% | scales with the bug, not the diff; holds two fixed pieces (below) |
| 2 red-first / reproduction | 1.7 | 7.1 | 1.4 | 6.7 | 0.4 | 0.6 | 1.6 | 0.4-7.1 | 15% | scales with the bug (T567 + T108 = 77% of this row) |
| 3 code and its tests | 4.4 | 1.8 | 0.8 | 0.7 | 8.5 | 4.2 | 3.0 | 0.7-8.5 | 17% | scales with the change (T147 = 42% of the row: a second code round) |
| 4 first-tier checks and re-runs | 0.9 | 1.2 | 8.0 | 0.6 | 4.1 | 3.3 | 2.2 | 0.6-8.0 | 16% | one green run is fixed (25-125 s); the rest is reds (T124 = 44% of the row) |
| 5 plan section written | 0.4 | 1.1 | 1.1 | 1.6 | 1.8 | 2.4 | 1.4 | 0.4-2.4 | 7% | fixed per task (grows slowly with the change) |
| 6 `make decide` + plan review | 1.8 | 2.5 | 1.3 | 1.8 | 3.8 | 1.5 | 1.8 | 1.3-3.8 | 11% | fixed per task |
| 7 `make claims-triage` | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 | 0.0 | 0.0 | 0.0-0.1 | 0% | fixed, free (1-2 s; "no claim is owed") |
| 8 `make builder-done` | 2.7 | 2.2 | 2.1 | 2.7 | 1.4 | 0.9 | 2.2 | 0.9-2.7 | 10% | fixed per task |
| 9 final report | 0.3 | 0.3 | 0.2 | 0.3 | 0.4 | 0.3 | 0.3 | 0.2-0.4 | 1% | fixed |
| all | 17.1 | 17.6 | 18.2 | 17.8 | 24.7 | 21.4 | 18.0 | 17.1-24.7 | 116.8 min | |

Turns, make runs and output tokens a step, per task: `floor/tables.md` (its make runs are counted from the transcript's
commands - 24, 17, 15, 9, 21, 16 - and differ from `tt.txt`'s below; T108's background runs are undercounted there). Totals a task: model turns 63, 36, 29, 51, 49, 54; make runs
(from `tt.txt`'s target tables) 21, 16, 12, 14, 21, 15; output tokens 34k, 26k, 23k, 39k, 52k, 54k; context re-read each turn, median
108k to 173k tokens.

**No step is the floor.** The largest row is 22% of the sum; the five fixed steps (5 to 9) are 4.7 to 7.4 minutes a task, median 5.6
- a third of an 18-minute task, and flat across a diff of 33 lines and one of 550.

### The same clock by what it was doing

| kind | T110 | T567 | T124 | T108 | T147 | T149 | median | range | share of sum |
|---|---|---|---|---|---|---|---|---|---|
| model (deciding, generating, turn latency) | 7.7 | 4.6 | 3.6 | 7.0 | 8.4 | 9.4 | 7.4 | 3.6-9.4 | 35% |
| advisor call | 0.9 | 1.1 | 0.7 | 2.6 | 4.5 | 2.3 | 1.7 | 0.7-4.5 | 10% (T147 = 37% of the row) |
| foreground make | 6.6 | 9.2 | 12.1 | 4.0 | 7.3 | 6.6 | 6.9 | 4.0-12.1 | 39% |
| foreground shell, edits, agent dispatch | 1.0 | 1.4 | 1.0 | 1.6 | 1.0 | 2.7 | 1.2 | 1.0-2.7 | 7% |
| waiting, turn ended (background run or review) | 1.0 | 1.3 | 0.8 | 2.6 | 3.4 | 0.4 | 1.1 | 0.4-3.4 | 8% |

## What "builder thinking" (40-59% in `tt.txt`) is made of

It is three different things, and waiting on a foreground command is NOT one of them (`tt.txt` books that to tests, compile and
make targets already):

1. **The advisor tool**: every builder called it once (T147 twice): 55, 64, 43, 157, 113 + 159, 138 seconds. That is 10% to 35% of
   each task's "thinking". It is no step of the process; it comes with the harness. Its replies are encrypted in the transcript, so
   what it bought cannot be read. The order in T147, no cause claimed: review CLEAR, a `make plan-delta` listing 12 changed blocks
   of other tasks, a `make task-add` (T149 filed), its second advisor call, then a second code round (3.5 minutes plus a third
   check run). Either the plan-delta output or the advisor could have prompted that round.
2. **Turn latency times turn count**: turns under 8 seconds are 21 to 50 a task and hold 21% to 57% of model minutes (1.3 to 4.4
   min); the median turn is 4.0 to 6.3 s with over 100k tokens of context re-read each time. Of each task's turns, 10 to 30 are
   read-only (a `sed -n`, a `grep`, a `Read`: 10 of 27 to 30 of 60), in runs of up to 10 in a row; those turns hold 0.8 to 4.2
   model minutes a task (median 2.0). That is an UPPER bound on what batching reads could save: the model still has to decide what
   to read next, and some reads depend on the last.
3. **Actual writing**: turns over 30 s are 0 to 6 a task, 0 to 3.8 min (the test file, the plan section, the report).

## What each fixed step bought in these six

- **Plan review (6 of 6 CLEAR in round one, no BLOCKED round).** Every verdict: all decisions "within" (T149: one narrowing, ruled
  legitimate). None changed code or prose. On the builder's clock it cost the wait after the turn ended: 3, 50, 48, 33, 206, 24 s
  (T110 and T149 ran checks beside it), plus one 62 s agent dispatch (T567, unexplained). The reviewer agents' own minutes
  (`tt.txt`: 0.4 to 3.4 a task) overlap that wait and are not added. Six CLEARs do not show the review never finds anything: the
  same window holds 461 T126 with 70 review-agent turns and 45.8 review minutes.
- **`make decide` (5 of 6 refused on the first run: 5, 2, 9, 1 and 6 findings, 23 in all).** Every finding is one family: a figure or
  a count in the section's PROSE with no `measured <date> (<method>)` label in its sentence. None concerns code. Each refusal cost
  6 to 55 s to fix and re-run (median about 12 s): cheap, but it is 23 edits to prose no reader had asked about.
- **The plan section**: 101 to 174 prose lines a task (T110: +17 -15), 3.6k to 5.6k output tokens, 0.4 to 2.4 min, plus the follow-up
  tasks it files (`make task-add`: 39 s in T147, 69 s in T149).
- **First-tier checks.** Runs a task: 2, 1, 3, 2, 3, 3. Reds: T124 run 1 FORMAT only (166 s), run 2 lint (a 102-line function, an
  `assert_eq!` on a literal bool; 170 s, 60+ s of it waiting on a build slot); T149 run 1 FORMAT only (117 s; re-run 29 s); T108
  run 1 FORMAT only (in the background, about 21 s of waiting); T147 run 1 lint (dead code, real). So 3 of 6 tasks paid a
  format-only red. What one costs is the RE-RUN it forces, not the red run (a run that passes format goes on to its other
  checks): T124 one whole extra run (125 to 170 s, 60 s of that a slot wait), T149 its 29 s re-run (passed results stood), T108
  about 21 s of waiting - about 2.1 to 2.8, 0.5 and 0.3 min. (T124's first run may have hidden the lint red
  behind the format red; the log's tail does not say.)
- **`make builder-done`**: 55 + 17, 132, 121, 157, 83, 39 s in the foreground. T110's first run was REFUSED by a check the first
  tier does not run (a test file past its line cap, 1,037 lines): split, re-format, re-check, re-run = about 1.8 of its 2.7 min (a first run that passed would have been its 55 s). For the
  rest, `tt.txt` counts no cargo build, test or lint line under it, so the 39 to 157 s is not the Rust checks run again; what it is
  (the fetch, the apply onto `origin/main`, the landing's first pass) is not in the record. T110's 17 s re-run is the only sight of
  how short it can be.
- **Two fixed pieces inside step 1**: the first `make plan-section` call (a template printed) held the builder 57, 12, 58, 31, 0 and
  34 s (cause not in the record: it is the tree's first gate call); and the advisor call above.
- **Build-slot waits** (T110 and T124, a minute each inside a check run) are other trees' contention, not the floor.

## What the smallest real task implies, and what it does not

- **Implied (composed, not measured)**: the pieces that did not vary with the change - steps 5 to 9 (median 5.6 min, 4.7-7.4), one
  green check run (25-125 s, median 70), the advisor (1.7 min, 0.7-4.5), the first plan-section call (0.5 min) - sum to about 9
  minutes (5.8 if every piece hit its minimum at once, 15.0 at every maximum) before one line is read or changed. (T108's first
  plan-section call, 31 s, sits in its step 5 and is counted in both pieces.)
- **Not implied**: that a three-line change takes 20 minutes. Steps 1 to 3 were 5.5 to 13.1 minutes here because these were bugs to
  find and reproduce; a change the brief fully specifies would spend less there, and nothing in the window measures how much. A
  fair reading: about 9 fixed minutes plus the work, so 11 to 13 for a trivial change - an estimate, labeled so.
- **Also not implied**: that the fixed steps explain the window's long tasks. They are 5 to 7 minutes of a task whether it takes 17
  or 110.

## Bundling, from the record

- Tonight's 34 landed rows hold 5 bundles (T95+T96, T82+T94, T77+T79, T146+T144, T301+T374 with T550) over 10 rows; 24 singles.
- Four of the five were multi-builder (2 to 4 builders, 62.6 to 83.9 builder minutes); their counts are the bundle's whole and say nothing
  about a small change's cost.
- The one small, one-builder bundle: **T146 + T144, two bugfixes each with its own code and its own plan section (`plan-done.md`'s `### T144`: `hand_in.rs`'s `fix_of`), 27.1 builder minutes = 13.6 a change**, against the six
  singles' 18.0 median (15.2 to 21.2 by the same `builder minutes` column: 16.1, 16.3, 17.4, 15.2, 21.2, 21.0; median 16.9). So
  about 3 to 4 minutes saved a change, **n = 1**.
- What the step table predicts for each change added to a bundle: it skips its own hand-in (2.2), report (0.3), review dispatch
  and wait (about 1), advisor (1.7), template and brief read (about 1) and its own green check run (1.2): 5 to 7 minutes. The one
  measured case is below that.
- What a bundle gives up: one red ejects every change in it; the plan section and its review
  cover more decisions at once.

## The ranked cuts (minutes off ONE small task's builder clock; they overlap - do not add 1 and 2)

| # | cut | saves a small task | gives up | whose call | measured after by |
|---|---|---|---|---|---|
| 1 | **Bundle small changes** into one task | 3-4 min a change measured (n = 1; that bundle still wrote two plan sections), 5-7 predicted from steps | a red ejects the whole bundle; a wider section under review | scheduling - the GM already asks for it | `make task-time`: builder minutes / changes, bundles of 2+ against singles of like size |
| 2 | **A light route under a size** (no plan section, `make decide` or plan review of its own; landing-tier checks only) - PRICED, not advocated | steps 5 + 6: median 3.4 min (2.2-5.6), 3.6k-5.6k output tokens, the review agent's whole run | the decision record; a review that in these six returned 6 CLEARs and changed nothing (and elsewhere in the window did block) | **the GM's word** (changes what is reviewed) | the same step table on light-route tasks; defects found at landing or after, light against full |
| 3 | **`make builder-done`'s 39-157 s** | up to about 1.5 min (2.2 median now; 17 s seen once) - only after its phases are timed | nothing known | tooling | time its phases (fetch, apply, first pass) in its own log; then `tt.txt`'s minutes a run |
| 4 | **The advisor call in builders** | 1.7 min median (0.7-4.5) | a second opinion whose yield the record cannot show (its replies are encrypted) | **the GM's word** (a check removed) | builder minutes and landing reds, with and without, on like tasks |
| 5 | **Format before the first check; the hand-in's file-cap check moved into the first tier** | 0.3, 0.5 and 2.1-2.8 min in 3 of 6 (format: the re-run each forced), 1.8 min in 1 of 6 (cap); nothing in the others | nothing (the same checks, earlier) | tooling | format-only reds and hand-in refusals a task in `tt.txt`'s re-run rows |
| 6 | **Fewer turns: reads batched, the first plan-section call's 12-58 s** | at most 0.8-4.2 min of read turns (expect half) + 0.5 | nothing | tooling and the brief | builder turns a task and model minutes a task in `tt.txt`'s size table |

If 3, 5 and 6 all delivered and nothing else changed: about 3 to 4 minutes off 18. With 2 or 4 as well: 5 to 9 off. None of these
takes these six below about 9 minutes, because half of each was the work itself (reading, reproducing, coding: 5.5 to 13.1 min,
advisor included).

## Not established here

- What `make builder-done` and the first `make plan-section` spend their seconds on.
- What the advisor's replies said (encrypted), so what it prevented.
- Whether a change of a few lines with a fully specifying brief spends 2 minutes or 6 in steps 1 to 3: no such task landed tonight.
- Whether the six generalize: they are the window's fastest, on one evening.
