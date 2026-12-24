## 2026-10-10: a log the hooks write (375 T01)

- **Weighed**: where the table of a feature's time comes from: a transcript read afterwards, or lines that hooks write as events happen
  (`specs/375-enforced-wave-process/request.md`, FR-008, plan D7 and D8).
- **Taken**: the hooks' lines, `event_a_line` and `line_fields`, by a hook that is `never_refuses`; and `report_reads_log`, which
  converts a transcript for features worked before the log. The GM asked for the table to come from hooks that save the timestamps
  (375 request.md). The hook took 59.3 ms a call beside guards of 37.7 and 74.8 ms (`event-hook-cost`).
- **Rejected**: the transcript as the first source, which compaction, a change of session and Claude Code's pruning of old ones can
  take away.
- **Reopens**: the harness keeping its own record of when each tool ran.

## 2026-11-19: a payload naming no event writes nothing (449 T207)

- **Weighed**: whether the idle time that `make where-time` showed was real; 367 blank lines from a test's empty payload had been
  read as a second session, 379 minutes of it idle.
- **Taken**: `event_a_line` writes no line for a payload that names no event.
- **Rejected**: a watchdog on idle time, since the time was not idle.
- **Reopens**: an event of the harness that comes with no name.

## 2026-11-20: one table of categories, and a task on every line (451 T03)

- **Weighed**: a call's category read by each report, or written once by the hook from one table; 210 of a window's tool minutes stood
  as "other tool".
- **Taken**: `line_fields`, the category from the shared table and the task wherever it is known.
- **Rejected**: the narrower categories, which left those minutes unnamed.
- **Reopens**: a make target that the table does not know taking a real share of the time.

## 2026-11-20: a line is filed by its own words (451 T26)

- **Weighed**: `feature.json`'s feature for every line, or the feature of the task the line carries; and whether any number in a brief
  names a feature.
- **Taken**: `own_task_filed`, the line's own words before the start log and `feature.json`, and the mark on a line only the last
  filed. 50 lines of 451's tasks had been filed in 449's log.
- **Rejected**: any number as a feature, which moved 2,707 lines, 545 of them to feature 008 for the words "FR-008".
- **Reopens**: a session that works one feature alone in each tree.

## 2026-11-20: a line carries what its agent cost (451 T07, T59)

- **Weighed**: whether an agent's tokens stand on its stop's line; and, once they did, how long the stop waits for a reply not yet on
  disk, which left the last call out of 62 of 85 stops.
- **Taken**: `line_fields` gains the tokens and the last context, each model call counted once, and the wait of `REPLY_WAIT`.
- **Rejected**: no wait, which leaves the cost one call short.
- **Reopens**: a stop's payload that carries the agent's cost itself.

## 2026-11-21: a start with no brief yet, and a stale start (451 T53)

- **Weighed**: which dispatch an agent's first line belongs to before its brief can be read; and how old a task start may be and still
  name a feature.
- **Taken**: in `own_task_filed`, the session's dispatches of `WINDOW_S` before it, where they agree; and `STALE_START_S`, sized from
  571 briefs (`measurements.jsonl`). A brief in 451 that named only T47 had been filed by another feature's T47 start of a month
  before.
- **Rejected**: pairing dispatches and starts in order, since 11 pairs of one type started out of order.
- **Reopens**: a line filed under a feature by a start under 72 h old that was not its own.

## 2026-11-21: the log of the session's tree (451 T74)

- **Weighed**: the tree a call ran in, or the session's; and whether a session with no claim is found by its name.
- **Taken**: `session_tree_log`, the claim alone, a deviation the builder chose from how other guards find the tree. 364 lines of
  451's log had gone to another checkout's. A call outside any tree still files nothing.
- **Rejected**: the name, for its cost a call. The sessions it would have found wrote 17 of that checkout's 5,296 unassigned lines.
- **Reopens**: a session's name that can be read without its transcript.

## 2026-11-21: a Bash call's line names the files it wrote (451 T93)

- **Weighed**: the files named at the call's start or at its end; and a directory counted as its files or left out.
- **Taken**: `writes_named`, at the end. The closing checks could not set another task's shell-written files aside: Edit lines named
  127 of the 796 files a night's landings had changed. It cost 3.89 ms a call's end and 1.56% more log, and named 18 more of 837
  files over 15 landings.
- **Rejected**: the start, at which 8,370 calls stood against 8,224 ends, so a refused call would have claimed its file; and a
  directory, which would claim every file in it.
- **Reopens**: a file set apart as another task's that its line did not write.

## 2026-11-21: a Python program's files are named (451 T96)

- **Weighed**: which way to lean where a program's words do not settle whether a file was written.
- **Taken**: `program_writes_named`, leaning toward too few names, by the reader the make-only guard already had. It named 220 of the
  883 files of 18 landings against 195 before.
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
- **Taken**: in `program_writes_named` none of them names a file. Over the corpora replayed 14 lines lost a name, none a real write,
  and none gained one.
- **Rejected**: leaving them, which refused correct work in the guards that share the reader.
- **Reopens**: as the entry above.

## 2026-11-21: a builder given another number (451 T106)

- **Weighed**: which sign of a correction to trust, the coordinator's message or the builder's own closing step; and whether the lines
  already written are filed again.
- **Taken**: `correction_followed`, the message first and the builder's step second. T101's builder, briefed as T100, had written all
  its files before any step of its own named T101.
- **Rejected**: any message naming another task, since 40 did and one was a correction; and rewriting the earlier lines, which would
  lose some under a log being appended to.
- **Reopens**: a correction worded otherwise whose builder's edits were taken for another task's.

## 2026-11-22: an agent's line never takes the last started task (451 T161, T167)

- **Weighed**: whether the last task started in the tree answers for an agent's line, or a page session's, that names none.
- **Taken**: no, in `own_task_filed`: an agent's line goes by its brief, else by that of the builder that sent it, and a page
  session's by its brief, known by its session id whatever its environment says. A landing had been refused on four files that
  another builder was half way through.
- **Rejected**: the environment as a page session's only sign: sessions running an older guard were missed by it.
- **Reopens**: a line of an agent that carries no task and that a report needed.

## 2026-11-25: a call may say what waits on it (451 T243)

- **Weighed**: whether what a call blocks is guessed by the report alone, or can also be said where the call is made.
- **Taken**: `line_fields` gains `blocks`, from a brief's `Blocks:` line or a command's `L7R_BLOCKS=`. The report guesses only where
  neither stands.
- **Rejected**: the guess alone, since each of the report's defaults is a GUESS.
- **Reopens**: the report no longer dividing time by what it blocks.

## 2026-11-26: a held tree's line goes to its holder (451 T332, T344, T529)

- **Weighed**: a start written when a tree is handed out, or the pool's registry read when the line is written.
- **Taken**: the registry, in `own_task_filed`, for the task (T332, T344) and then for the feature too (T529). 179 lines of one
  builder's checks had carried a task from five handouts earlier, and 648 of another tree's had been filed under no feature. A start
  the builder makes after the handout stands.
- **Rejected**: a start row, which the landing, the stall check and the time breakdown would read as someone beginning the task, and
  whose undoing would erase the builder's own starts.
- **Reopens**: a tree of the pool held for two features at once.

## 2026-11-27: the session's calls name their tasks (451 T513)

- **Weighed**: how a session that directs many builders has its calls booked, when its last started task says nothing of them.
- **Taken**: `line_fields` gains `names`, on the main session's lines alone. Calls booked to no task fell from 2,682 to 919, part of
  the fall from counting only the window's own.
- **Rejected**: widening the line's task, which would move its filing and every count that reads it.
- **Reopens**: a session's call that names a task it does no work for.

## 2026-12-06: one log for every tree (476 T79)

- **Weighed**: whether the report still searches each tree's own git directory for a log, once the trees share one.
- **Taken**: `report_reads_log` reads the log of the shared directory alone, where each tree's lines already stand.
- **Rejected**: the search, which had nothing left to find.
- **Reopens**: a second repository's sessions working on one feature.

## 2026-12-07: a failing verdict is read over a pass (477 T93, T98)

- **Weighed**: which verdict word of a reply is its verdict, where a reply passes one unit and fails another.
- **Taken**: in `line_fields`, a failure anywhere is the reply's verdict. A reply had been read as the pass that stood before its
  `VERDICT: FAIL`, and another as the pass of its first unit.
- **Rejected**: the first verdict word, which gave both.
- **Reopens**: a check whose reply quotes a failure that is not its own.

## 2026-12-20: a builder's lines carry its tree (492 T02)

- **Weighed**: how the status line sees a builder that runs inside the session and so has no process in its tree.
- **Taken**: `line_fields` gains the tree the builder's brief named. The line had read 2 builders of 5 at work.
- **Rejected**: the builder's runs of make as the only sign, which miss it while it reads or thinks between them.
- **Reopens**: builders that each run as a process of their own.

## 2026-12-24: the layout (522 T64)

- **Weighed**: what the old table row held that is another decision's: how the make-only and gate-write guards read a program.
- **Taken**: the card holds what the log does with that reading, and `why.md` points to the guards for theirs.
- **Rejected**: their readings here, a second copy of what their own decisions keep.
- **Reopens**: a change to the reader that moves what the log names.
- **Measurements**: one day's lines, and the guard's firings since 2026-11-23.
  - `2026-12-24T09-45-00Z`: 173,379 hook lines of 2026-12-23, every event of the card among them, 90,657 (52%) marked `fallback`,
    `writes` on no line but a Bash call's end; no firing of the guard.
