A post-mortem of where a feature's time went was written from memory, or from hours of reading a transcript that a compaction or a
clean-up may already have cut. A hook sees each event as it happens and saves its time, so the table can be counted.

`event_a_line`: a line for every tool and not only for the interesting ones, because the gap from one call's end to the next call's
start is the model's own time, and a call left out would be counted as thinking. A payload that names no event writes nothing: it is
a test's, and such lines were once read as a second session's idle hours. A call made outside any tree (`/`, `/tmp`) writes nothing
either, since no tree there says whose it is.

`never_refuses`: the hook runs on every call, so a fault in it that refused would stop all work, and a word printed would be read on
every call. A log that cannot be written, or a payload that does not parse, is passed over in silence. There is nothing to do instead,
because nothing is ever held.

`line_fields`: a line holds what the reports book time by, so none of them has to open a transcript.

- An Edit's two strings are kept as digests: enough to see one put back what another replaced, without a copy of the text.
- The verdict is a failing one wherever any unit of the reply failed, whatever its first line says.
- An agent's cost waits up to 1 s (`REPLY_WAIT`) for its last reply, which is often not on disk when the agent stops. The latest seen
  landed after 89.2 ms, and the wait is some ten times that; past it, what is on disk is counted.
- The main session's own calls carry `names`, the tasks they name, since one session directs many builders. A builder's carry none: it
  reads other tasks' sections for its own.
- A builder's lines carry the tree its brief named, by which the status line sees one that has no process of its own.

`session_tree_log`: a builder's shell can be reset to another tree, and its lines filed there would be missed by a report made in the
session's. The claim alone is read because finding a session by its name reads its whole transcript, 142.7 ms a call against 1.8 on
one of 122 MB. So a session with no claim is filed by where its call ran, even where its name would have told.

`own_task_filed`: `make task-start` rewrites `feature.json` to the feature started last, so with two features worked in one tree every
line would land in one log and both reports would be wrong. The line's own words are asked first: a make command's `F=` and `T=`, the
brief its agent was sent, the page session's brief. The start log comes next, then the tree's holder in the builder pool, and only
then `feature.json`. It stops at these bounds:

- A number in a brief names a feature only before a task id, or where this repository has started a task of that feature, because most
  numbers in a brief are counts and ids.
- An agent's first line comes before the file holding its brief is written, so it is filed by the dispatches of the 300 s before it
  (`WINDOW_S`, a GUESS), and only where they agree. No window from 2 to 300 s named a wrong feature over 4,527 starts, and the longest
  left the fewest unnamed.
- An agent's or a page session's line that names no task carries none. The last task started says nothing of whose it is, and an edit
  booked to it would be held against another task's landing.
- `STALE_START_S` stands between the oldest start that was right, 34.1 h, and the first that was wrong, 313 h, among 571 briefs that
  named a task alone. Past it the line falls through to the next source.
- A `T=` or `F=` inside a heredoc is text being written to a file, and names nothing.

`correction_followed`: only `T<new>, not T<old>` counts, with `T<old>` the task the agent is filed under now, because of 40 messages
naming another task one alone was a correction. The builder's own closing step catches a correction worded otherwise, but late in its
run. The feature stays the brief's, and lines already written stay as filed: a log is being appended to while it would be rewritten.
A brief of two tasks is not corrected by a step naming its second.

`writes_named`: a file written by a redirect or `sed -i` was nobody's, so the checks could not tell another task's from the caller's.

- It stands on the call's end, failed or not, because a call that started may have been refused, while one that failed may have written
  first.
- Each is a full path to a file. A directory is left out, since it would claim everything under it, and so is a target that cannot be
  placed. What a make target or a generator writes is not in the command's words, so it is not seen.

`program_writes_named`: a Python program is otherwise known only by the directory it runs in.

- Where the reading is unsure it names nothing. A name too many sets the caller's own file apart and lets it pass unjudged; a name too
  few only costs a saving.
- A literal that is only read, run as a command or tested names nothing, nor does one joined onto a base the program computes. One
  joined onto a root that the program itself spells out is named at that join, in a function's call or on its own.
- A file must stand on disk because most literals (`'w'`, `'utf-8'`) are no path. So a file that a background program has yet to write
  is missed.
- The guards that refuse a program's write use the same reader, and lean the other way where they must; what they refuse is theirs
  (`docs/process/EVERYTHING_RUNS_THROUGH_MAKE/` for the make-only guard).

`report_reads_log`: a feature is worked in many trees and sessions, and one of them alone would show a part of its time. They share one
git directory, so one log holds the lines of all. The transcript is for work done where the hooks did not run; it is converted to the
same events, and only when named.
