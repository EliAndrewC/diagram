## A run left going at the turn's end: reported after it, or the turn held (2026-09-12, commit 12755772c8)

- **Weighed**: the report of a finished run at the next prompt, which stood already, against a Stop that refuses a turn over a live
  make; and for finding the run, a process pattern against the working directory read from `/proc`.
- **Rejected**: the report alone: it comes at the next prompt, once the damage is done. A detached gate failed 58 s after a turn
  ended on its running and sat unread for 52 minutes.
- **Rejected**: a process pattern: `pgrep -f "[m]ake done"` finds the shell that searches.
- **Rejected**: a token escape: a Stop payload carries no command to hold one; it was tried, and a test caught it.
- **Taken**: `unwatched_refused`, `runs_by_tree` and the release by a second end of the turn (`once_per_root`), for the reasons why.md
  gives. The GM asked that day for a hook that holds the turn; no feature, task or `docs/gm-rulings.md` entry records his words, the
  commit's message their one record.
- **Reopens**: a run that failed unread after its session's turn had ended.
- **Measurements**:
  - `measurements/results/2026-12-19T19-44-12Z/` - the guard log of 2026-11-19 to 2026-12-19: 264 refusals, 4 of them in the span of
    the last 50 landed tasks, against 7,053 passes; 5 refusals were the main checkout's own `render-sync`, a misfire filed as
    495 T47.

## A run something waits for: refused too, let through, or asked about on a timer (2026-09-13, feature 246)

- **Weighed**: the refusal over every live make, against one that asks whether anything will wake the session; and a prompt every few
  minutes until the run ends (`specs/246-finished-run-sees-the-waiter/research.md` R1 to R4).
- **Rejected**: every live make: in the rule's first day 18 refusals on 13 runs, those of the session that measured it on runs already
  waited for; and the loop it prescribed was a second wake for one event.
- **Rejected**: the timer: polling with a period, a turn a tick, where the event's own wake exists twice and had not failed on any of
  the session's gates.
- **Rejected**: the mark on every live make's pid: a gate is four phases, each a new pid, and 5 of the 18 were repeats on a run
  refused already.
- **Taken**: `tracked_passes`, `watched_passes`, `wait_named` and the root make in `once_per_root`. The GM questioned the repeats and
  approved the change (246's `request.md`).
- **Reopens**: a tracked run whose notification was lost: a single long fallback wake was deferred until one is seen (R4).

## Whose run: the path's prefix, or the nearest tree (2026-09-26, commit fa462eb384)

- **Weighed**: a working directory under the session's path, against the nearest enclosing `.git`; and the marks compared whole,
  against a set.
- **Rejected**: the prefix: a session in the mirror owned every clone's makes and was refused over other sessions' gates.
- **Rejected**: the whole comparison: when one of two refused runs ended, the turn was refused again over the other.
- **Taken**: `runs_by_tree` and the set in `once_per_root`. A change in no feature or task, the commit's message its one record.
- **Reopens**: a session's own run left unnamed because it ran in another tree.

## What a waiter names: the log's path in its text, or the file it comes to (2026-09-30, feature 295; 2026-11-21, 451 T71)

- **Weighed**: the make's output searched for in the waiter's command line, against the loop's assignments filled in and the files
  of the whole chain compared (295 FR-001, FR-002).
- **Rejected**: the text search: a waiter on `$S/maps.log` never holds the joined path, and one on the last log of a two-make chain
  names no file of the first; feature 291's session was refused over both
  (`specs/295-hook-misfires-and-silent-stalls/research.md` R1).
- **Taken**: `watched_passes`, as why.md gives it. 451 T71 made the filling-in read an assignment behind a quote too, as the harness's
  `eval '...'` writes it: the task was filed on another cause, and its measurement found this one (commit f33657c225; its plan
  section, `specs/451-time-retro-and-efficiency/archive/plan-done/057-T36-T530.md`).
- **Reopens**: a run refused whose waiter named its file in a form not read.

## The wait on a verify gate: a loop on its log, or a command (2026-10-17, feature 385)

- **Weighed**: the prescribed loop on the gate's log, against a `make verify-wait` that resolves the run's own log and ends with it.
- **Rejected**: the loop: it matched a stale verdict line, in the log every run then shared (the round arbiter's
  `hour:385-approach-checklist@3`, `specs/385-approach-checklist/arbiter.jsonl`).
- **Taken**: `make verify-wait` in `wait_named` for a verify gate (commit 57691b588e).
- **Reopens**: a verify gate's end missed by `make verify-wait`.

## A run an agent started, and a harness under another name (2026-11-21, 451 T85)

- **Weighed**: every harness-held run as the session's, the harness known by its process name, against the run's starter read from
  the event log's launch line.
- **Rejected**: the name alone: a background session's harness is named by its version, so 10 of the 24 refusals of 2026-11-21
  00:00 to 08:00 were the session's own background calls (451 T85's plan section,
  `specs/451-time-retro-and-efficiency/archive/plan-done/012-T78-T85.md`, whose measurement restates the task line's 24 builders'
  runs as 14 and these 10).
- **Rejected**: the Stop payload's list of agents: each builder missing from a Stop's list there was waiting on its own work.
- **Taken**: the harness's first word in `tracked_passes`, and `starter_waits`: the other 14 of the 24 were runs of builders still
  running.
- **Reopens**: a turn closed over a run whose starter had stopped.

## Another's run, and a run that ends while it is read (2026-11-23, 451 T171)

- **Weighed**: the starter read for the session's own builders alone, against following a helper to its dispatcher and a launch line
  to another session; and, for a detached run, matching it to the builder that launched something shortly before.
- **Rejected**: the match by time: a guess, and a wrong one closes a turn over a run nothing watches (451 T171's
  plan section, D1, `specs/451-time-retro-and-efficiency/archive/plan-done/022-T155-T171.md`).
- **Taken**: both in `starter_waits`, and the run that has ended in `runs_by_tree`: on 2026-11-23 a `make quick` was refused 3 s after
  its Phase line ended (the same plan section's Measured table). The same task's one line for a refusal said again unchanged is a
  rule of the shared guard code, which no ident owns yet (490 T05).
- **Reopens**: a helper's run refused while the helper still ran.

## The refusal's words (2026-11-23, 451 T177)

- **Weighed**: the block as it stood, said 268 times in the coordinator's session, against one naming a run's output once, in its
  wait.
- **Rejected**: the old block: it repeated the output's path, and told a run with no output file to grep `(no file)`, a wait that
  never ends.
- **Taken**: `wait_named`, a run with no output file waited on by its pid. How a long list is cut is `GUARD_MESSAGE_TERSE.list_capped`'s.
- **Reopens**: a session that armed a wrong wait from the refusal's text.

## Where the marks are kept: the clone's git directory, or the tree's own (2026-11-27, 451 T441)

- **Weighed**: `live-run.told` joined onto the tree's `.git`, or one file for the clone, against the tree's own git directory.
- **Rejected**: the join: a pool tree's `.git` is a file, so the mark was never written and the same run was refused at every Stop.
- **Rejected**: one file for all: a Stop in one tree would clear or overwrite another's marks.
- **Taken**: the tree's own git directory (`once_per_root`).
- **Reopens**: a run refused at every Stop.

## A run's name: the first bare word, or its target (2026-12-02, 470 T29)

- **Weighed**: the first word that is no flag, against make's flags read with their values.
- **Rejected**: the first bare word: `make -C <clone> -s lane-wait` was named by its directory.
- **Taken**: the first target, in `runs_by_tree`'s reading, one parse shared with the stall watchdog.
- **Reopens**: a run named by something other than its target.

## A pass: one line of context, or silence (2026-12-03, 468 T131)

- **Weighed**: the line each passed run printed at the Stop, against recording the pass alone.
- **Rejected**: the line: about 250 bytes a run on each pool-idle refusal, though it asks nothing. The GM's words on the chatter stand
  in 468 T131's line.
- **Taken**: `pass_silent`.
- **Reopens**: a session that armed a second wait on a run the guard had passed in silence.

## An agent's last word: in the order written, or by its time (2026-12-09, 477 T299)

- **Weighed**: the transcript read in file order, against each notice read by its record's own time; and the task line's way,
  skipping a run whose ancestor is a live agent.
- **Rejected**: file order: a finish notice delivered after the agent was resumed read it as stopped, and the coordinator's Stop was
  refused over its `make wait-reply` runs (477 T299's plan section,
  `specs/477-lane-builder-followups/archive/plan-done/061-T299-T299.md`, which found this cause in place of the task line's).
- **Rejected**: the skip by ancestor: the run was already attributed to its agent rightly, and only the agent's life was misread
  (the same plan section's Decisions).
- **Taken**: the record's time, in `starter_waits`.
- **Reopens**: a running agent read as stopped.

## The lane runner's makes: the session's, or set aside (2026-12-13, 477 T461)

- **Weighed**: each make in the coordinator's tree as the session's, against setting aside those a lane runner started, or every make
  with no harness above it.
- **Rejected**: the session's: the runner's `make builder-brief` refused the coordinator's Stop at each brief.
- **Rejected**: every make with no harness: that is the detached run the rule exists for (T461's plan section).
- **Taken**: `runner_set_aside`, read up to the nearest harness.
- **Reopens**: other tooling's detached make refused as the session's; the main checkout's `render-sync` is one, open as 495 T47.

## The label: `CONVENTION`, or `RULED` (2026-12-19, 495 T46)

- **Weighed**: `CONVENTION`, given by 481 T08 because no record of the GM's words was found in a `request.md` or
  `docs/gm-rulings.md` (commit b1adb545a2: its message, and the `decision.md` it wrote here), against `RULED`.
- **Rejected**: `CONVENTION`: commit 12755772c8's message holds his words on the hook, and 246's `request.md` his approval of its
  second question.
- **Taken**: `RULED`.
- **Reopens**: a ruling of his that the turn need not be held.

## Where the code and the text disagreed at the close-out (495 T46, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `hold` in `finished_run_hooks.rs` (495 T48): line 387 overwrites the told set with only the roots unwatched now, so a told root that is watched when a new root is refused loses its mark. `judge` in `finished_run_hooks.rs` (495 T48): hold, which judge relies on to record passes, calls `woken` only when no root is unwatched. `files_named` in `runs.rs` (495 T49): line 586 keeps only tokens containing `/`, so a bare relative name is never resolved.
- **Taken**: the text stands and the code is to follow, filed as 495 T48, 495 T49.
- **Rejected**: the text brought to the code: it would accept what the faults do: if that root's waiter ends while it still runs, the turn is refused a second time over it; make guard-log undercounts what the guard let through; a turn whose run is watched by such a loop is refused once as unwatched.
- **Reopens**: a run whose failure went unread because it had been refused once already and the loop then watching it ended first
  (495 T48); a turn closed on a loop whose bare file name was another run's output (495 T49).

## A background call's shell under init (2026-12-20, 499 T64)

- **Weighed**: a make with no harness above it as detached, against reading the harness's background task by its shell's output
  (`<session>/tasks/<id>.output`) when the daemon has started that shell under init.
- **Rejected**: detached: the stand-in dispatcher's `make builder-brief`, run every 120 s under the session's own background call,
  refused the coordinator's Stop 17 times from 22:14Z to 00:54Z (the guard log), though the call's end wakes the session.
- **Taken**: the outermost ancestor writing a harness task's output stands for the harness's shell, in `tracked_passes`, its run
  asked of its starter (`starter_waits`).
- **Reopens**: a task shell under init whose end the session is not told of.

## Every live make held, or only one that ends in a verdict (2026-12-24, 526 T20)

- **Weighed**: the refusal over any unwatched make, against one over a named list of gate, test and check targets; and the list
  read the other way, the routine jobs named and everything else held.
- **Rejected**: any make: of the guard log's 104 refusals of 2026-11-29 to 2026-12-24, 36 named a `make builder-brief`, the most of
  any target, and 31 a `builder-checks`, `rust-test`, `done` or `crate-checks`. On 2026-12-24 six named a routine job, five
  `builder-brief` and one `task-add`, four of them within 12 minutes. The GM asked that day, at about 1:20 PM Eastern, whether a
  filing should have held the Stop; his words stand in the message of the commit that made this change, their one record.
- **Rejected**: the routine jobs named: each new one would hold a turn until somebody added it.
- **Rejected**: the gate's closing lines as every run's wait: `rust-test` and the other checks never print them, so the loop the
  refusal gave for them would not have ended.
- **Rejected**: `while kill -0 <pid>` as the wait by pid, the refusal's words since 451 T177: `no-poll` blocks that loop, tried on
  2026-12-24, and lets `tail --pid` through.
- **Taken**: `VERDICT_RUNS` in `unwatched_refused`, the pass over any other make in `pass_silent`, and the wait by pid in
  `wait_named`.
- **Reopens**: a gate, test or check run that ended red unread because its target was not on the list; a routine job whose failure
  sat unread.

## The gate's wait: a loop on its closing lines, or its process (2026-12-25, 527 T37)

- **Weighed**: the loop on `gate green|GATE NOT GREEN|GATE FAILED` kept for the gate's own targets, against a wait on the process for
  every run.
- **Rejected**: the loop: a gate killed before its last line prints none of the three, so the wait never ends. The message check of
  2026-12-24 failed five wordings of the refusal for it, and for saying "in the background" at each run.
- **Taken**: `tail --pid` for the gate too in `wait_named`, "Wait on it in the background" once over the runs, and that `tail` read as
  a waiter in `watched_passes`, as the loop it replaces was.
- **Reopens**: a wait on a pid that outlived its run, or a gate's verdict missed in the last 20 lines of its output.

## A quiet job's makes: the session's, or set aside (2026-12-25, 526 T20)

- **Weighed**: a make that `make quiet-job` runs held at the Stop like the session's own, against one set aside as the runner's are.
- **Rejected**: held: a failure, or a death, of the job already wakes the session (`COORDINATOR_KEPT_AWAKE.quiet_job`), so the Stop would ask
  for a second wait on it, whose end is the wake the job was made to spare.
- **Taken**: `runner_set_aside`, by the job's own mark on the process above the make.
- **Reopens**: a quiet job that failed or died with the session never woken.
