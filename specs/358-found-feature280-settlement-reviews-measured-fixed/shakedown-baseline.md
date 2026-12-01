# Landing pipeline baseline while feature 465 was worked

Window W = 2026-12-01 05:00Z to 08:50Z (3.83 h). Column 12h = 2026-11-30T20:49Z to 2026-12-01T08:49Z.
All times UTC. Read-only measurement; clone /diagram/.clones/diagram-backlog (logs under its .git).

## 1. Minutes per task

Builder wall = `brief` to `done` events of `.git/builder-pool.log` for the same detail (task). Hand-in = the `done` event's utc.
Main landing = first push in `git reflog show --date=iso-strict origin/main` whose commit contains the done commit (git merge-base --is-ancestor).
Tasks counted by hand-in time in the window. Excluded from hand-in-to-main: fix-ups (r88, r92, r94: carried onto staging, no own landing) and 465 T04's first hand-in at 04:57Z (ejected, landed again as the 05:47Z redo).

| figure | W | 12h |
|---|---|---|
| hand-ins (builder runs, any kind) | 28 (20 plain fixes/repairs, 6 fix-ups, 2 build/closing halves) | 47 |
| builder wall, median | 7.5 min | 9.6 min |
| builder wall, max | 17.6 min (main r93) | 31.2 min (464 T169,T170 redo r85) |
| hand-in to main, median | 32.2 min (n=24) | 27.3 min (n=40) |
| hand-in to main, max | 56.5 min (465 T10) | 68.3 min (464 T169,T170 r85) |
| hand-in to main, mean | 30.5 min | 27.3 min |

Plain 465 builds only (kind `fix`, W): builder median 7.6, max 17.6; hand-in to main median 34.6, max 56.5 (n=20). Fix-ups (W): builder median 8.2, max 12.2; hand-in to main median 4.3 (n=3 that landed on their own).
Landing pushes (reflog, W): 05:53:38 lane-50, 06:52:33 lane-53, 07:06:25 hand `make land` of T17, 08:00:58 lane-56, 08:22:02 lane-57, 08:48:21 lane-59.
A task waits for the next batch: median wait is about twice the median batch (hand-in lands only with the batch that carries it).
`make task-time SINCE=12h` (window 20:50Z-08:50Z): 74 tasks landed; 2518 machine minutes, 1069 blocking minutes, 362.8 of those waiting on the GM (33.9%); plan-review agents 793 min (47.8% of the tasks' side, 6 blocking); tasks waited on a landing 113.9 min.
Sources: .git/builder-pool.log; git reflog origin/main; make task-time SINCE=12h. Per-hand-in rows in scratchpad/res.json.

## 2. Batch cadence

Source: .git/l7r-lane/lane.jsonl events `batch` (formed), `run` (attempts), `fixup`, `eject`, `landed` (ended); minutes = landed minus batch time. "landed N" = commits the batch pushed.

| batch | formed | ended | min | changes | runs | fix-up | eject | outcome |
|---|---|---|---|---|---|---|---|---|
| lane-44 | 02:51 | 03:02 | 10.6 | 1 | 0 | no | no | landed 1 |
| lane-45 | 03:28 | 04:01 | 32.8 | 1 | 2 | r84 | no | landed 1 |
| lane-46 | 04:07 | 04:07 | 0.1 | 0 (2 filings) | 0 | no | no | mirror only |
| lane-47 | 04:10 | 04:14 | 3.9 | 1 | 2 | no | r85 (red) | landed 0 |
| lane-48 | 04:18 | 04:42 | 23.3 | 1 | 1 | r86 | no | ended superseded (change already on main), landed 0 |
| lane-49 | 04:52 | 05:10 | 17.4 | 1 | 4 | no | bisection reverts | landed 0 (change rode lane-50) |
| lane-50 | 05:14 | 05:54 | 39.8 | 4 | 5 | r88 | r89 (T04, red) | landed 3 |
| lane-51 | 06:00 | 06:00 | 0.0 | 1 | 0 | no | no | landed 0 (no run) |
| lane-52 | 06:03 | 06:37 | 33.5 | 1 | 4 | r92 | no | landed 0 (change rode lane-53) |
| lane-53 | 06:39 | 06:53 | 12.9 | 5 | 2 | no | no | landed 5 |
| lane-54 | 07:13 | 07:30 | 16.8 | 2 | 2 | r94 | r95 (T18, red) | landed 0 |
| lane-55 | 07:33 | 07:36 | 3.2 | 1 | 3 | no | r96 (revert) | landed 0 |
| lane-56 | 07:39 | 08:01 | 22.0 | 1 | 2 | r97 | no | landed 1 |
| lane-57 | 08:04 | 08:22 | 17.1 | 2 | 2 | r98 | no | landed 2 |
| lane-58 | 08:26 | 08:26 | 0.0 | 0 (7 filings) | 0 | no | no | mirror only |
| lane-59 | 08:32 | 08:48 | 16.4 | 1 | 2 | r99 | no | landed 1 |

| figure | W (lane-50..59) | 12h (lane-44..59) |
|---|---|---|
| batches formed | 10 (2.6 per hour) | 16 (1.3 per hour) |
| batches that landed commits | 5 (1.3 per hour): 50, 53, 56, 57, 59 | 7 |
| median formed-to-ended, all batches | 16.6 min | 16.6 min |
| median formed-to-landed, batches that landed commits | 17.1 min (range 12.9-39.8) | 17.1 min (range 10.6-39.8) |
| batches needing a fix-up | 6 of 10 (50, 52, 54, 56, 57, 59) | 8 of 16 (adds 45, 48) |
| batches with an eject | 3 of 10 (50, 54, 55) | 4 of 16 (adds 47) |
| ended without landing a commit, with work | 3 (52, 54, 55; 51 formed and ended with no run) | 6 (adds 47, 48, 49) |
| attempts (runs) | 22 | 31 |

Note: lane-43 ended 00:56Z by `make lane-end` after a 12 h stuck fix-up (not counted above; formed before the window).

## 3. Review findings (follow-up defects)

Sources: .git/l7r-lane/findings.jsonl (`finding`, `reviewed`, by batch) and l7r-lane/reviews/lane-*.reply.md (`STOPS:` line exists only in fix-up replies; tier-review replies carry per-finding lines, `stops` flag only on f86 and f98 = no).

| batch | findings | classes | STOPS |
|---|---|---|---|
| lane-50 | f85 (scope), f86 (edge, from fix-up) | scope, edge | no |
| lane-52 | f87 | edge | no (fix-up reply) |
| lane-53 | f88 (redo), f89, f90 (edge) | | none flagged |
| lane-54 | f91 | edge | YES (lane-54-fixup.reply.md, STOPS: yes) |
| lane-55 | none (CLEAR) | | |
| lane-56 | f92 (edge), f93 (prose) | | no |
| lane-57 | f94 (scope), f95, f96 (prose) | | no |
| lane-59 | f97 (edge), f98 (edge, from fix-up) | | no |
| lane-51, 58 | none run | | |

W: 14 findings (f85-f98) over 7 reviewed batches with findings, 2 per batch average; 1 stopped a batch (f91). 12h adds f78-f84 (lane-45: 5, lane-48: 2): 21 findings, still 1 stop.

## 4. Hand interventions by the coordinating session

Sources: lane.jsonl events `direct`, `carry`, `landed.ended.by`; `git log origin/main` subjects; `.git/tool-usage.jsonl` counts of make targets (invocations, includes refused ones, so an upper bound).

| intervention | W | 12h |
|---|---|---|
| lane `direct` route pushes (check-360, -365, -383; lane-written) | 0 | 3 (02:58, 03:14, 04:43) |
| hand `make land` pushes to main | 1 gated push (465 T17, 07:06:25Z); 3 other `make land` tick commits (T18, T19+T20, T22) rode lane pushes | 18 `make land` invocations incl. refusals |
| hand ticks (subject "ticked", not "the lane, on main by another route") | 5: f2d3f96d8b (T71,T130,T09), 12af4f846e (T08), 30fd93e2a7 (T14 with 461/464 close), fe0f79dd97 (T17), be7e7488c7 (T16) | 7 (adds b64944160f ten ticks, 414f2aa5b4, 837e367048) |
| lane-written ticks (another-route steps) | 4 (3b95504aa0, 55ca467426, a6ef5b2010, d5824a4b3a) | 7 |
| hand carries of a fix-up/repair onto staging | 3 commits: bfca05514c (r88), 16f2798152 (r96), c60cd94ed9 (r98); `carry` tool invocations 2 | n/a |
| `make lane-end` | 0 | 1 landed event (lane-43 at 00:56Z); 3 tool invocations |
| `make lane-start` | 3 | 5 |
| `make file-staged` filings | 29 invocations | 53 |
| main push commits authored by someone other than the lane | 1 (T17) of 7 pushes | n/a |

GUESS: "hand ticks" in W are mostly 465 bookkeeping the lane could not tick (T08 f85 answered, T14 report written, T16/T17 ticked after a different route). Counting a `file-staged` as a hand intervention is a judgement (it files onto staging, never main); I list it separately.
