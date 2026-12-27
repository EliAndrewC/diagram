## 2026-10-10: a log the hooks write (375 T01)

- **Weighed**: where the table of a feature's time comes from: a transcript read afterwards, or lines that hooks write as events happen
  (`specs/375-enforced-wave-process/request.md`, FR-008, plan D7 and D8).
- **Taken**: the hooks' lines, `event_a_line` and `line_fields`, by a hook that is `never_refuses`; and `report_reads_log`, which
  converts a transcript for features worked before the log. The GM asked for the table to come from hooks that save the timestamps
  (375 request.md). The hook took 59.3 ms a call beside guards of 37.7 and 74.8 ms (`event-hook-cost`).
- **Rejected**: the transcript as the first source, which compaction, a change of session and Claude Code's pruning of old ones can
  take away.
- **Reopens**: the harness keeping its own record of when each tool ran.

## 2026-10-20: a failed call has a line of its own (406 T02)

- **Weighed**: how the log tells a call that failed from one that succeeded: `PostToolUse` fires only on success, so the log's 6,442
  make lines carried no outcome (406 T02's plan section).
- **Taken**: `event_a_line` covers `PostToolUseFailure` too, so a failed call's line carries that event with its tool, id and make
  target.
- **Rejected**: a failure read only from a `PreToolUse` with no `PostToolUse`, since a call still running looks the same; it is kept
  for the lines written before this.
- **Reopens**: the harness firing `PostToolUse` for a failed call too, with its outcome.

## 2026-11-19: a payload naming no event writes nothing (449 T207)

- **Weighed**: whether the idle time that `make where-time` showed was real; 367 blank lines from a test's empty payload had been
  read as a second session, 379 minutes of it idle.
- **Taken**: `event_a_line` writes no line for a payload that names no event.
- **Rejected**: a watchdog on idle time, since the time was not idle.
- **Reopens**: an event of the harness that comes with no name.

## 2026-11-20: one table of categories, and a task on every line (451 T03)

- **Weighed**: a call's category read by each report, or written once by the hook from one table; 210 of a window's tool minutes stood
  as "other tool" (451 T03's plan section and 451 research R1).
- **Taken**: `line_fields`, the category from the shared table and the task wherever it is known.
- **Rejected**: the narrower categories, which left those minutes unnamed.
- **Reopens**: over the last 20 landed tasks, more than 1 in 10 with time booked to a make target the table does not know (a GUESS).

## 2026-11-20: lines that no hook event made (451 T04)

- **Weighed**: how the log shows a background run's end and a gate tool's steps, which no hook event marks; and in which feature's log a
  run's end stands, since its notice names no task (451 T04's plan section).
- **Taken**: `other_lines_kept`: a `BgEnd` line from the completion notice, filed beside its launch, `Phase` lines from the gate's tools,
  and both set aside by the reader. A workflow's and a Monitor's notice write an end too, since a session can wait on each.
- **Rejected**: the two kinds left in the stream of events, where a `Phase` line inside a make call would book the rest of the call as
  thinking; and an end for every notice that names its launch, since 3,801 of 3,986 agent notices do, so the id alone would
  write an end for every agent (the same section).
- **Reopens**: a hook event of the harness for the end of a background run.

## 2026-11-20: a line is filed by its own words (451 T26)

- **Weighed**: `feature.json`'s feature for every line, or the feature of the task the line carries; and whether any number in a brief
  names a feature.
- **Taken**: `own_task_filed`, the line's own words before the start log and `feature.json`, and the mark on a line only the last
  filed. 50 lines of 451's tasks had been filed in 449's log (451 T26's plan section). Answers RN-144 with `own_task_filed`.
- **Rejected**: any number as a feature, which moved 2,707 lines, 545 of them to feature 008 for the words "FR-008" (the
  same section).
- **Reopens**: a session that works one feature alone in each tree.

## 2026-11-20: a line carries what its agent cost (451 T07, T59)

- **Weighed**: whether an agent's tokens stand on its stop's line; and, once they did, how long the stop waits for a reply not yet on
  disk, which left the cost short on 16 of the 17 stops that carried one.
- **Taken**: `line_fields` gains the tokens and the last context, each model call counted once, and the wait of `REPLY_WAIT`.
- **Rejected**: no wait, which leaves the cost one call short.
- **Reopens**: a stop's payload that carries the agent's cost itself.

## 2026-11-21: a start with no brief yet, and a stale start (451 T53)

- **Weighed**: which dispatch an agent's first line belongs to before its brief can be read; how old a task start may be and still
  name a feature; whether an `F=` with no `T=` or the brief is asked first; and whether an `F=` or `T=` in a heredoc is read.
- **Taken**: in `own_task_filed`, the session's dispatches of `WINDOW_S` before it, where they agree; and `STALE_START_S`, sized from
  571 briefs (`measurements.jsonl`). A brief in 451 that named only T47 had been filed by another feature's T47 start of a month
  before (451 T53's plan section). The brief comes before a bare `F=`, and heredocs are stripped before the words are read.
- **Rejected**: `F=` first, as 451 T26 had it, because the time served the brief's task (the same section); a heredoc's words, since a
  test file that quoted a make command had filed its builder's lines by them (the same section); and pairing dispatches and starts in
  order, since 11 pairs of one type started out of order (the same section).
- **Reopens**: a line filed under a feature by a start under 72 h old that was not its own.

## 2026-11-21: the log of the session's tree (451 T74)

- **Weighed**: the tree a call ran in, or the session's; and whether a session with no claim is found by its name.
- **Taken**: `session_tree_log`, the claim alone, a deviation the builder chose from how the context cap's guard finds the
  tree, which the task line had asked for (451 T74's plan section). 364 lines of 451's log had gone to another checkout's. A call
  outside any tree still files nothing. Answers RN-144 with `session_tree_log`.
- **Rejected**: the name, for its cost a call: finding a session by it reads its whole transcript, 142.7 ms a call on one of
  122 MB, against 1.8 before the change; the claim alone takes 1.7. The sessions it would have found wrote 17 of that checkout's
  5,296 unassigned lines (the same section).
- **Reopens**: a session's name that can be read without its transcript.

## 2026-11-21: a Bash call's line names the files it wrote (451 T93)

- **Weighed**: the files named at the call's start or at its end; and a directory counted as its files or left out.
- **Taken**: `writes_named`, at the end, for its reason in `why.md`. Edit lines had named 127 of the 796 files a night's landings had
  changed. It cost 3.89 ms a call's end and 1.56% more log, and named 18 more of 837 files over 15 landings.
- **Rejected**: the start, at which 8,370 calls stood against 8,224 ends, so a refused call would have claimed its file (451
  T93's plan section); and a directory, which would claim every file in it (the same section).
- **Reopens**: a file set apart as another task's that its line did not write.

## 2026-11-21: a Python program's files are named (451 T96)

- **Weighed**: which way to lean where a program's words do not settle whether a file was written.
- **Taken**: `program_writes_named`, leaning toward too few names in what the log takes from the reader the make-only guard already
  had: a file on disk, and no literal only read or joined onto a computed base. The reader itself went on counting a literal bound to a
  name, whatever its use, as the guard needs (the header of `program.rs` in the same commit); T96's plan section does not weigh what
  that costs the log. It named 220 of the 883 files of 18 landings against 195 before.
- **Rejected**: every literal a program holds, which would name files it only read.
- **Reopens**: a landing or closing check misled by a name the reader gave.

## 2026-11-21: a path a program joins onto its own root (451 T110)

- **Weighed**: whether a literal handed to a program's own function, or joined to a root it spells out, is placed at the join.
- **Taken**: yes, in `program_writes_named`. Three files of one builder had been named by no line, so a landing left them out.
- **Rejected**: a root the program computes, which cannot be placed.
- **Reopens**: as the entry above.

## 2026-11-21: a literal read, run or tested is no write (451 T118)

- **Weighed**: three shapes that the reader took for writes: a path joined and read whole, a list of words that is only run, and a
  literal that is only tested.
- **Taken**: in `program_writes_named` none of them names a file. The correct uses were let through over the 11,241 rows of T93's corpus,
  T33's fixtures and T51's script stand-ins and probes, and none was refused anew. For the guards, `computed_write_counted` keeps the
  tested literal and the directory where the program computes the path it writes (451 T118's plan section).
- **Rejected**: leaving them, which refused correct work in the guards that share the reader; a directory never counted by gate-write,
  which let two true writes through on the first replay; and a writer the reader does not read passed over, which left a
  `shutil.copy` into a named directory unseen (the same section).
- **Reopens**: as the entry above.

## 2026-11-21: a builder given another number (451 T106)

- **Weighed**: which sign of a correction to trust, the coordinator's message or the builder's own closing step; and whether the lines
  already written are filed again.
- **Taken**: `correction_followed`, the message first and the builder's step second. T101's builder, briefed as T100, had written all
  its files before any step of its own named T101.
- **Rejected**: any message naming another task, since 40 did and one was a correction (451 T106's plan section); and rewriting the
  earlier lines, which would lose some under a log being appended to (the same section).
- **Reopens**: a correction worded otherwise whose builder's edits were taken for another task's.

## 2026-11-22: an agent's line never takes the last started task (451 T161, T167)

- **Weighed**: whether the last task started in the tree answers for an agent's line, or a page session's, that names none.
- **Taken**: no, in `own_task_filed`: an agent's line goes by its brief, else by that of the builder that sent it, and a page
  session's by its brief, known by its session id whatever its environment says. A landing had been refused on four files that
  another builder was half way through.
- **Rejected**: the environment as a page session's only sign, as T161 had it: the guard that booked the sessions observed was
  built before it read that sign, while the session id is in every payload (451 T167's plan section).
- **Reopens**: a line of an agent that carries no task and that a report needed.

## 2026-11-25: a call may say what waits on it (451 T243)

- **Weighed**: whether what a call blocks is guessed by the report alone, or can also be said where the call is made.
- **Taken**: `line_fields` gains `blocks`, from a brief's `Blocks:` line or a command's `L7R_BLOCKS=`. The report guesses only where
  neither stands.
- **Rejected**: the guess alone: blocking is booked by what waited on the work, which the call's own clue says and a default can only
  assume.
- **Reopens**: the report no longer dividing time by what it blocks.

## 2026-11-26: a held tree's line goes to its holder (451 T332, T344, T529)

- **Weighed**: a start written when a tree is handed out, or the pool's registry read when the line is written.
- **Taken**: the registry, in `own_task_filed`, for the task (T332, T344) and then for the feature too (T529). 179 lines of one
  builder's checks had carried a task from five handouts earlier, and 647 of another tree's had been filed under no feature. A start
  the builder makes after the handout stands.
- **Rejected**: a start row, which the landing, the stall check and the time breakdown would read as someone beginning the task, and
  whose undoing would erase the builder's own starts (the plan section of 451 T332 and T344).
- **Reopens**: a tree of the pool held for two features at once.

## 2026-11-27: the session's calls name their tasks (451 T513)

- **Weighed**: how a session that directs many builders has its calls booked, when its last started task says nothing of them.
- **Taken**: `line_fields` gains `names`, on the main session's lines alone. Calls booked to no task fell from 2,682 to 919, part of
  the fall from counting only the window's own (451 T513's plan section, D5 and D7).
- **Rejected**: widening the line's task, which would move its filing, the re-numbering, the static-run count and the closing
  split (the same section, D2).
- **Reopens**: a session's call that names a task it does no work for.

## 2026-12-01: a name or a loop's variable only read is a read (467 T17, 470 T23)

- **Weighed**: whether a literal bound to a name, or iterated by a `for`, still counts where every use of it is a read.
- **Taken**: no, in `program_writes_named`: the reader follows the name (467 T17) and the loop's variable (470 T23, 2026-12-02).
- **Rejected**: counting it whatever its use, as 451 T96 had left it, which took a directory or file only read for one written.
- **Reopens**: as 451 T96's entry.

## 2026-12-02: the soft cap's stop is a line (471 T15)

- **Weighed**: how the hours between the soft cap's stop and its raise are booked: as ordinary waiting, or apart. The cap had stopped
  every dispatch from about 12:22Z to 13:12Z on 2026-12-01.
- **Taken**: `other_lines_kept` covers the cap's stop and its raise, so that the window between them can be booked as waiting on the cap.
- **Rejected**: the wait left in ordinary blocking, which charged the cap's hour to the tasks that waited through it.
- **Reopens**: the cap's own hook writing a log.

## 2026-12-01: the registry before the claim (463 T002, plan D3)

- **Weighed**: which record names the session's tree once the trees moved off one checkout: the claim map, or the builder pool's
  registry with the coordinator's tree as a holder of its own.
- **Taken**: `session_tree_log` asks the registry first and the claim only where the registry names no such tree, so that a session
  needs no particular name (463's `plan.md`, D3).
- **Rejected**: the claim first; no source gives a reason against it beyond that one.
- **Reopens**: the registry naming a coordinator's tree that a session's lines do not belong to.

## 2026-12-06: one log for every tree (476 T79)

- **Weighed**: whether the report still searches each tree's own git directory for a log, once the trees share one.
- **Taken**: `report_reads_log` reads the log of the shared directory alone, where each tree's lines already stand.
- **Rejected**: the search, which had nothing left to find.
- **Reopens**: a second repository's sessions working on one feature.

## 2026-12-07: a failing verdict is read over a pass (477 T93, T98)

- **Weighed**: which verdict word of a reply is its verdict, where a reply passes one unit and fails another.
- **Taken**: in `line_fields`, a failing `VERDICT:` line (T93), then a FAIL after a unit's key or a `FIDELITY` or `BREVITY` label
  (T98), wherever it stands in the reply. A reply had been read as the pass that stood before its `VERDICT: FAIL`, and another as the
  pass of its first unit. Of the 205 replies 477 T96 had read, the 3 misread changed and no other (the commit of 477 T98,
  `052bc25c41`; its task line counts 210 ledger rows, and no source says how the two differ).
- **Rejected**: the first verdict word for those shapes, which gave both; it stands for every other reply.
- **Reopens**: a check whose reply quotes a failure that is not its own.

## 2026-12-20: a builder's lines carry its tree (492 T02)

- **Weighed**: how the status line sees a builder that runs inside the session and so has no process in its tree.
- **Taken**: `line_fields` gains the tree the builder's brief named. One builder, b1, could read as idle for up to 900 s.
- **Rejected**: the builder's runs of make as the only sign, which miss it while it reads or thinks between them.
- **Reopens**: builders that each run as a process of their own.

## 2026-12-24: the layout (522 T64)

- **Weighed**: what the old table row held that is another decision's: how the make-only and gate-write guards read a program.
- **Taken**: kept here, in `computed_write_counted`, beside the reader that all three share. What each guard refuses stays in its own
  decision.
- **Rejected**: leaving the readings to the guards' own decisions, none of which states them, so that they would have been lost.
- **Reopens**: a change to the reader that moves what the log names.
- **Measurements**: one day's lines, and the guard's firings since 2026-11-23.
  - `2026-12-24T09-45-00Z`: 173,379 hook lines of 2026-12-23, every event of the card among them, 90,657 (52%) marked `fallback`,
    `writes` on no line but a Bash call's end; no firing of the guard.

## 2026-12-25: a deleted target no longer corrects a builder's task (503 T105)

- **Taken**: `correction_followed` reads a builder's own `make decide` and `make task-start`; `make closing-checks` is deleted, its script last run on 2026-11-30.
- **Rejected**: keeping the name in the lists: no call can bear it.
- **Reopens**: another target whose `T=` names the task that the builder itself works on.
