---
kind: adopted
title: a builder's slow check asked again on the same code prints its last output (489 T86)
for: a builder that piped a slow check through a filter and wants another detail of it reads the kept output, not a second run
measured: 2026-12-18
measurement: 28 no-edit reruns (2026-12-17T21:00Z to 12-18T15:16Z, 13,179 s) read one by one - 2 were a second look at output the pipe dropped (412 s), 13 the full checks after a filtered run, 6 after a killed run, 4 after an edit the reading missed, 3 of another crate or filter; over the seven days to 12-18T20:40Z, 19 same-command reruns after a finished run read only through a pipe (224 s) and 31 after one whose output was in a log (5,965 s, some after a write the reading does not see)
command: python3 docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2026-12-18/489-t86-no-edit-reruns/week.py; make guard-log GUARD=last-run
falsifier: a builder answered from a last run whose code or environment had changed, so a red or a green it was shown was not its code's; or LAST_RUN_OK taken for anything but a flaky test
threshold: one wrong answer, or more than one in five answers escaped in thirty days (GUESS)
cost: on a builder's builder-checks, crate-checks or rust-test alone, the key's git reads and hashes before and after the run and around each rewrite of the checks' own, and up to 20 kept outputs (GUESS) in the tree's git directory
last-audited: 2026-12-18
cadence-days: 30
covers: rust/guard/builders/src/guards/last_run_hooks.rs
covers: scripts/gates/last-run.sh
covers: rust/gate/crates/rustc/src/rustc/own_writes.rs
covers: rust/gate/crates/lane_dispatch/src/dispatch/run/resume/last_check.rs
---

The GM, 2026-12-18 (489's `request.md`, "coverage in builders, the no-edit reruns"), asked for it, with a guess that the reruns were a
second `grep` over output not kept. The transcripts bear that out for 2 of the 28 (`docs/process/EXPENSIVE_RUN_NOT_REPEATED/measurements/2026-12-18/489-t86-no-edit-reruns/results.md`).
So `last-run-hooks` runs a pool builder's `builder-checks`, `crate-checks` and `rust-test` through `scripts/gates/last-run.sh`, which keeps a
finished run's whole output and prints it for the same words on the same code; `LAST_RUN_OK` runs it again. The lane and the tiers
always run. A killed run is never replayed: it has no finished output.

489 T68 (with T97) took those reruns, the larger cause: the harness stops a call 10 minutes after it moves it to the background, so the
check now runs in a session of its own and the same command follows it to its end (`last-run.sh`'s header). Its falsifier: a run no call
follows still working over code since moved, past two of its looks (30 s each, GUESS), or a same-command rerun after a stopped call
that starts the check from its beginning, the code unmoved.

494 T95 (the GM, `F494/request/03-2026-12-17-a-hook-never-compiles-the.md`, "2026-12-19: the builds that timed out and were rerun
(494 T95)") took out of that code what the check does not read: a plan section written beside a running check had stopped it.
`specs/`, `docs/` but `docs/settings/`, the crates' own notes and the crates it does not build stop no run; a followed green is then
asked once more, for what reads them. Its falsifier: a check started over within a day with nothing it reads changed, or an old
answer given for changed code. This goes with 489 T61's amendment in `docs/process/process-decisions/part-2.md`, whose kept greens
spare the work a rerun does.

494 T72: the falsifier fired once, on 2026-12-19 - 494 T40's repair r638 was given an old red for code it had mended while `crate-checks`
waited on a build slot. The fix pass had said that edit was its own rewrite. Now a pass takes its slot before the code is read, and
vouches for its own crate's sources alone (`own_writes.rs`'s header).

497 T14 runs the hand-in, `make builder-done`, the same way: 495 T29's built its tree's tools cold, was cut at 170 s and again after
about 20 minutes, and ended at its third run (2026-12-19). It moves the tree itself, so no edit stops it and no output of it is
kept; an end no call read is told to the next ask, once, the tree released or not. Its falsifier: a hand-in started again after a
cut call while the first still ran, or a builder told of a hand-in that was not its own.

497 T55: the hand-in's own apply can lay another version of the script in the tree. On 2026-12-20 three cut hand-ins (497 T09's about
04:53Z, T31's 05:21Z, T41's 05:28Z) asked again in the same words were refused as asked in other words, because 497 T38 had taken names
out of the key they were looked up by. A hand-in is now found by the words its run wrote down, the checks' knobs dropped from both
sides, whichever version began it. Its falsifier: the same words refused as other words, or other words taken for the same.

497 T38: the same check in other words ran whole - 494 T63's second builder was green over five crates and its third ran them again in
another order, 17:32Z to 19:42Z on 2026-12-19. The key now sorts the crates `CRATE=` names and leaves out what the launcher exports of
its own binary, and a builder the runner briefs again in its held tree is told the last check the tree keeps, with "hand in next" where
it is green and the code stands (`dispatch/run/resume/last_check.rs`). Its falsifier: a resumed builder that runs a check whole where
the tree keeps its green for the same code, or one told to hand in over code the green did not read.

497 T66: the second half of that falsifier had a neighbor. On 2026-12-20 494 T74's second builder was told "hand in next" over code the
green had read, while the first's final message said its stop point was not met and named a handoff with a call site, a flow case and the
plan section owed. The line now says to finish that work first wherever the final message or the report says so, or a handoff is all
that was left. Its falsifier: a builder told "hand in next" whose predecessor had said its stop point was not met.

497 T15 (2026-12-20) took two more false moves out of it: a git call that failed, which read as code that moved, and the merge base
with develop, which moves when develop takes in the commit a tree stands on. Two checks had been ended so on 2026-12-19, one about an
hour in and one about 15 minutes in, their files unchanged. A run is now ended only on a key read and different, and a moved base is
treated as a moved plan section is. The falsifier above stands for both.

500 T89 (2026-12-22): three builders' hand-ins (498 T06, 500 T58, T59) were killed with their calls because each was run from a script file,
whose words the guard did not read. The hand-in's recipe now puts itself under `last-run.sh` however it is asked, the guard reads the
script a call runs, and `process-refs` is wrapped too: six of 57 calls of it alone, 2026-12-19 to 22, took 165 s or more, nearly all of
it the tree's tool building. Its falsifier: a hand-in killed with its call, or a wrapped check run from a script file that starts again
after a cut call with its code unmoved.

502 T47 (2026-12-23) measured whether a check cut while it waits for a compile place loses its wait: almost never. Over two days 658 of 773
such cuts were followed by a call that joined the same run, and at most 26 can have lost one, so nothing was changed
(`docs/process/CHECK_OUTLIVES_ITS_CALL/measurements/2026-12-23/502-t47-cut-waits/results.md`). It reopens where that `cuts.py` finds more
than one waiting cut in twenty going to another run with the code unmoved (GUESS).

511 T84 (2026-12-23) took out one more false move: the length git shortens an object's name to. It hangs on how many objects the packs
hold, so while a repack in any tree has written the new pack and not yet dropped the old one, every `index` line of `git diff` is a digit
longer, and the key was made from those lines. Two builder-checks of 501 T45 were ended so, at 12:23Z and 12:26Z: the transcripts of that
hour show 10-digit names to 12:20:59Z, 11 at 12:25:01Z and 12:25:27Z, and 10 again from 12:30:11Z. The key now reads whole names. Its
falsifier: a run ended as moved code whose files did not move.
