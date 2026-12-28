## A wait on a detached run: a rule to remember, or the guard adding the proof of life (2026-09-12, 227 FR-009)

- **Weighed**: telling the session to set its waits with a liveness check, or refusing a wait without one, against the guard
  adding the check to the wait itself, asked of the file the loop watches and not of a process pattern.
- **Rejected**: telling or refusing: the GM's ruling of 2026-09-12 (227 FR-009,
  `specs/227-homestead-envelope-first/spec.md` lines 112-118) holds a refusing hook the last resort and a reminder only
  another way of making the session remember; a 51-minute stall on a `make placement-stages` the OOM killer
  ended before it flushed its line was the case (227 R4, `specs/227-homestead-envelope-first/research.md` line 108; `oom_kill 36` in the container).
- **Taken**: `proof_of_life`, built as 227 T09 with the kernel's open-file table and the file's time (`writer_alive`), for
  the reasons why.md gives; a wait that already carried a liveness part, refused as a busy wait until then, permitted (the
  exact shape refused on 2026-09-12).
- **Reopens**: a live run read gone, or a reader or a name taken for a writer, past the share the 451 T61 entry gives.
- **Measurements**:
  - `measurements/results/2026-12-15T18-52-00Z/` - this decision's firings since 2026-11-28 over 454 landed tasks (485 T64):
    no-poll's `proof-of-life` 56, `backgrounded-file-wait` 88, `wait-ceiling` 1, `escaped-ceiling` 185 rewrites and 127
    `self-match-launch` refusals; finished-run's `waiter-on-a-dead-producer` 16 reports.

## A waiter on a dead producer: found by hand, held, or reported (2026-09-12, commit 0592142d3d)

- **Weighed**: the session's own census of its shells, against the Stop asking every process's command line and its file,
  and, for what it finds, holding the turn against reporting it.
- **Rejected**: the census by hand: three waiters re-grepping every 15 s for eight hours on logs of runs the OOM killer had
  ended, older than the proof of life, were missed by both of the session's attempts, by process age and by name.
- **Rejected**: holding the turn: the loop does no harm.
- **Taken**: `dead_waiter_reported`, its own ancestry set aside by pid, for the reasons why.md gives. Dated to the GM, who
  found the three in his status line; no feature, task or dated rulings file records his words, the commit's
  message its one record.
- **Reopens**: a dead producer's waiter left unreported, or a live one reported.

## A gone writer: ends the loop, or the whole command (2026-09-26, commit b0e7ad3d9f, feature 250)

- **Weighed**: the clause ending the loop alone, against ending the command with status 3.
- **Rejected**: the loop alone: `...; done; echo ticked` then printed a success for a wait that had not succeeded, read as a
  finished page when it was not.
- **Taken**: status 3 for the whole command, `proof_of_life` as the card gives it.
- **Reopens**: a wait whose step after the loop must run when its writer is gone.

## A dead waiter in another tree: named, or the session's tree's alone (2026-09-26, commit fa462eb384)

- **Weighed**: every waiter loop on the machine, as 0592142d3d named them, against the loops whose working directory's nearest
  enclosing `.git` is the session's tree, whatever file they watch.
- **Rejected**: every waiter: the remedy is the loop's pid, as why.md gives it. The same commit owned a make run by its
  nearest tree (`LIVE_RUN_NOT_ABANDONED`'s, `docs/process/LIVE_RUN_NOT_ABANDONED/`); it records no waiter of another tree
  named. A change in no feature or task, the commit's message its one record.
- **Taken**: `dead_waiter_reported`'s scope at the Stop, as the card gives it.
- **Reopens**: a dead waiter of the session's own left unnamed at the Stop because its shell ran from another tree.

## A wait that finds itself, and a wait with no end (2026-09-30, commit 535223b811)

- **Weighed**: the bracket form alone for a process pattern, against refusing a pattern that still matches its own command
  after every correction.
- **Rejected**: the bracket alone: a waiter launched `setsid nohup make map GEN=pool/...` and waited on `pgrep -f "[m]ake
  map GEN=pool/..."` in the same command; the pattern matched the launching shell, and the waiter sat four hours past a
  roll that had finished.
- **Taken**: `no_self_match`, with the PID and log forms in the refusal.
- **Weighed**: the stall checks at a turn's end, against a ceiling in every permitted wait's own condition.
- **Rejected**: the stall checks alone: they run only at a turn's end, which a session idle on the wait never reaches.
- **Taken**: `wait_ceiling`, 90 minutes, its size given by no source, a GUESS. The GM approved both that day in no feature,
  task or dated rulings file, the commit's message their record; the make-run scoping of the same commit is
  `NO_POLLING`'s.
- **Reopens**: a wait timed out whose producer was still working toward its line, or a refused pattern that could not have
  found its own shell.

## A clause added inside a quoted string: as written, or escaped for its quotes (2026-09-30, 295 FR-007)

- **Weighed**: the clause added in one form wherever the loop stands, against its form fitted to the quote open where it lands.
- **Rejected**: one form: in a `bash -c "..."` the clause's `"` closed the outer quote and the command failed with a syntax
  error (295 R6, `specs/295-hook-misfires-and-silent-stalls/research.md`); the proof of life had the same defect.
- **Taken**: `clause_escaped`, for both clauses, built as 295 T06.
- **Reopens**: a command that parsed before the guard's clause was added and does not after.

## The census's watched file: the first path in the command, or a path that is watched (2026-10-02, commit cd7dc8da3e)

- **Weighed**: the first existing path in a waiter's command line, against skipping the harness's shell snapshot and any
  executable.
- **Rejected**: the first path: the harness opens every Bash command with `source <shell snapshot>`, old and held by nobody,
  so every live waiter read as dead: 727 of the 728 reports since 2026-09-01, across 151 sessions.
- **Taken**: snapshots by their path and executables skipped, `dead_waiter_reported` as why.md gives it.
- **Reopens**: a waiter reported for a file it does not watch. Every existing path but these is asked, not the watched one
  alone, which can do so (485 T100, filed by 485 T64).

## The guard's own clause fed back: a busy wait, or still a file wait (2026-11-20, 451 T16)

- **Weighed**: the guard's file-wait rewrite, run again as its ceiling's message invites, read as any other command,
  against the condition's grammar dropping the guard's own clause as it drops the ceiling's.
- **Rejected**: read as any other command: the condition stopped being a file watch, so the guard refused its own rewrite as
  a busy wait (`NO_POLLING.busy_waits`), observed 2026-11-20 during 451 T16's work, whose task was the main session's
  pace check and which did not cause it (`specs/451-time-retro-and-efficiency/archive/plan-done/002-T12-T20.md` line 116; commit e595724855).
- **Taken**: the clause dropped from the condition read, and `proof_of_life` adding no second clause, as why.md gives it.
- **Reopens**: a command fed back from the guard refused, or given a second clause.

## A writer: any holder, the file's time, or the run that writes it (2026-11-21, 451 T61)

- **Weighed**: `fuser`'s any holder of the file and its time, against a descriptor open for writing and then the run's own
  process, found by pid, and parsing each language's writes.
- **Rejected**: any holder: the Monitor tool's `tail -f f | grep` held the file read-only, two hours unwritten, and a dead
  run's wait to its ceiling.
- **Rejected**: the file's time alone: a run appending between its steps left its summary quiet past the belt; T55's
  builder's `until grep -q ^total seq.times` ended at 55 s, exit 3, mid-run, and 8 of the 11 firings whose wait's output
  was still on disk were followed by a write to the file.
- **Rejected**: parsing each language's writes, so that a run writing through no shell redirection (a Python `open()`,
  `sort -o f`) reads alive once quiet: priced and not built, accepted by the builder on the measurement, 0 of the 8 measured
  false firings having that shape (T61's plan section, `specs/451-time-retro-and-efficiency/archive/plan-done/008-T59-T68.md`
  line 228).
- **Taken**: `writer_alive` as the card gives it, for the reasons why.md gives, the run's process read on its command line
  and in the text of the script it was started with, up to `SCRIPT_BYTES`, sized from the repository's largest script,
  measured that day at 48,086 bytes; 6 of the 8 false "gone"s replayed alive, the other 2 filed as 451 T71.
- **Reopens**: a live run read gone (outside why.md's stated limit), or a reader or a name read as a writer, in the span of
  more than 5% of the last 50 landed tasks (main's tick commits), a bound from above: each such wait taken as a task of its
  own; the share and the window a GUESS.

## A file an agent's own calls write: the agent's life, or a write through an assignment (2026-11-21, 451 T71)

- **Weighed**: reading what stands for the agent's life (its completion notice, its transcript) as the task line proposed,
  against reading a write through the assignment a command opens with.
- **Rejected**: the agent's life: the measurement of 2026-11-21 found the task line's premise wrong - the 2 waits it named
  (`specs/451-time-retro-and-efficiency/archive/tasks-done/001-T01-T88.md` line 225) each had a live producer, and no
  traced wait was on a file only its own session's calls write (T71's plan section,
  `specs/451-time-retro-and-efficiency/archive/plan-done/057-T36-T530.md` line 245; commit f33657c225's message); and
  reading those calls as life would answer alive over a killed run beside them.
- **Taken**: the assignment read, `writer_alive` as why.md gives it: 11 of 101 traced waits with a background writer (the
  same plan section and commit).
- **Reopens**: a wait on a file only the session's own calls write, ended as gone while the session still wrote it.

## A dead waiter in the idle check: the Stop's report alone, or named there too (2026-11-23, 451 T193)

- **Weighed**: the Stop's report alone, against the idle check reading the same census for the session's background shells.
- **Rejected**: the Stop alone: 451 T184's builder waited about an hour on a page session that had already ended, its watch
  never firing, while the idle check stayed silent because a tracked agent counted as running.
- **Taken**: as T193's line holds it (`specs/451-time-retro-and-efficiency/archive/tasks-done/003-T161-T240.md` line 94),
  an agent whose own background work has all ended and whose transcript has not moved past a bound is not counted as running,
  and the idle check names it with the wake command; the waiter on a dead producer named there with its stop command came
  with T193's commit 1d4ef72608, its message the record (`SESSION_SET_DOWN_CHECKED`'s check, this rule's census).
- **Reopens**: a dead waiter named by one and missed by the other.

## The ceiling's clock and place: bash's `$SECONDS` in the loop head, or POSIX shell where a test stands (2026-11-30, 464 T121; 2026-12-05, 467 T60)

- **Weighed**: the clause as first written, `[ "$SECONDS" -ge 5400 ]` in every loop head, against an elapsed count in POSIX
  shell and a `for` loop's ceiling in its body.
- **Rejected**: `$SECONDS`: under `sh -c` it is empty, so every test printed `Illegal number` and the ceiling never fired
  (464 T121).
- **Rejected**: the `for` header: a clause there is a syntax error, exit 2 (467 T60, a `make tiers` retry).
- **Taken**: `wait_ceiling` as the card gives it.
- **Reopens**: a shell in which the clause does not run.

## The guard's other waits: kept here, or `NO_POLLING`'s (2026-12-12, 483 T33; 2026-12-15, 485 T35)

- **Weighed**: this decision carrying the no-poll guard's whole row, as moved from the guard table (481 T06), against holding
  only how a permitted wait ends and pointing to `NO_POLLING` for which waits stand.
- **Rejected**: the whole row: since 483 T33's split `NO_POLLING` owns the busy wait, the file wait's form, the bracketing,
  the make-run scoping and the escape's corrections (`NO_POLLING.producer_elsewhere`), and a second home could drift
  from it (`docs/process/NO_POLLING/history.md` lines 134-136, 483 T33's split); 485 T35
  (`specs/485-task-procedures-by-kind/tasks/03-t56-to-t43.md` line 24) found this decision still recording those rules.
- **Taken**: this card's rules alone; the tooling waiters' ceilings beyond `wait_ceiling` (why.md), make wait-for's
  5400 s (477 T397) and make verify-wait's, are open in 485 T88 (`specs/485-task-procedures-by-kind/tasks.md`).
- **Reopens**: a change to the guard one of the two decisions cannot hold alone.

## 2026-12-22: 501 T77, `no_self_match` reads a quoted pattern of alternatives

- **Weighed**: what `no_self_match` reads, its words unchanged. A quoted `pgrep -f` or `pkill -f` pattern holding `|`, `;` or `&` was read as no pattern at all, so
  `pkill -f 'wages\?|paid|pay|fee|earn'` passed, matched its own shell and ended the lane's `make hooks-test` with it
  (lane-648, 05:23:29Z).
- **Taken**: a quoted pattern is read to its closing quote (`rust/guard/shared/base/src/wait.rs`, `PROCMATCH`).

## 2026-12-24: 522 T52, a dead waiter's line at a Stop reaches the model, once

- **Weighed**: the line printed at each Stop, against added context. Claude Code gives a Stop's printed text to no model (its hooks
  page, read 2026-12-24), so the session was never told by it.
- **Rejected**: the line at the next prompt instead: a session waiting on a dead loop may get none.
- **Taken**: added context at the Stop, in `dead_waiter_reported`. It keeps the turn going, so each loop is named once.
- **Reopens**: a dead waiter left running for hours after the one time it was named.

## 2026-12-24: the file a loop waits on, not every file it names (the GM's word that the session is too talkative; in no task, the commit that adds this entry)

- **Weighed**: every existing path of the command asked, against the files that end the loop.
- **Rejected**: every path. The notice was said 15 times on 2026-12-24, wrongly wherever its loop was found in the transcripts (two were not): over a
  log read after the loop, a list its body reads, a task's own output and the kernel's `memory.stat`.
- **Taken**: `dead_waiter_reported` as the card gives it.
- **Reopens**: a loop that spun on a dead producer and was not named.

## 2026-12-25: S5, `wait_ceiling` leaves a here-document's text alone

- **Weighed**: which here-document bodies are the command's loops. All were read, so a sentence opening with `while` or `until`, a
  `do` after it, took the clause into the file saved (`docs/process/FILING_STRAIGHT_TO_DEVELOP/why.md` as committed by 27bbe10eb6).
- **Rejected**: every body left out: a script given to `bash <<EOF` would wait with no ceiling.
- **Taken**: a body counts only where a shell runs it (`rust/guard/shared/base/src/shape/bodies.rs`). A script saved and run later in
  the same command gets none.
- **Reopens**: a wait with no ceiling, saved by a here-document and run in the same call, that never ended.

## The ceilings of `make wait-for` and `make verify-wait`, left open by 485 T35 (2026-12-25, S89)

- **Weighed**: this decision, `COORDINATOR_KEPT_AWAKE` or `LIVE_RUN_NOT_ABANDONED` for each.
- **Taken**: `make verify-wait`'s here, `verify_wait_ends`: it ends with its writer gone or at its ceiling, as the guard's waits do. `make
  wait-for`'s is `COORDINATOR_KEPT_AWAKE.wait_for_conditions`, which states it already. No behavior changed.
- **Rejected**: `LIVE_RUN_NOT_ABANDONED` for `make verify-wait`'s: it says that a session waits on a run, not when that wait ends.
- **Reopens**: a gate still running when the 90 minutes end the wait on it.

## 2026-12-26: S1397, `clause_escaped` counts the quotes round the loop

- **Weighed**: a further attempt after 295 T06, 467 T60, not enough because a plain bug: a clause escaped once for the one quote open where it stands, against once for each double-quoted string round it, or
  leaving a loop two quotes deep unchanged and refusing it.
- **Rejected**: once: two double quotes deep, or in double quotes inside single ones, the ceiling was a syntax error (exit 2 where the
  loop exits 7), and a loop directly after an inner `-c \"` got none.
- **Rejected**: the refusal: the levels can be counted, and a refused command only costs a rewrite by hand.
- **Taken**: `clause_escaped` as the card gives it, the watched path keeping the command's own escaping.
- **Reopens**: a command that parsed before the guard's clause was added and does not after.

## 2026-12-28: S2064, `clause_escaped` counts an unquoted here-document round the loop

- **Weighed**: a further attempt after 295 T06, 467 T60, S1397, not enough because a plain bug: S1397 counted double-quoted
  strings alone. In `bash <<E` the outer shell worked out the ceiling's elapsed time before the loop ran, a constant 0, so `wait_ceiling` never ended it.
- **Rejected**: the quotes escaped there as well: that shell takes no backslash off a `"`, and the clause would not parse.
- **Rejected**: the refusal of such a command: the levels can be counted, as for quotes.
- **Taken**: `clause_escaped` as the card gives it, each body read as the shell it is handed to reads it, among the quotes round it.
  Of no-poll's 1,748 clause rewrites from 2026-11-28 to 12-28, none was of a loop handed to a shell so (`make guard-log
  GUARD=no-poll FULL=1 SINCE=2026-11-28`, searched for `sh <<` and an unquoted word): the fault was found by reading, not by a stall.
- **Reopens**: a wait in a here-document that outlived its ceiling, or whose command parsed before the clause and not after.
