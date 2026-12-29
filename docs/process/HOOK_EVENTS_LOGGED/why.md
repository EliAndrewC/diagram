A post-mortem of where a feature's time went was written from memory. A hook sees each event as it happens and saves its time, so the
table can be counted.

`event_a_line`: a line for every tool and not only for the interesting ones, because the gap from one call's end to the next call's
start is the model's own time, and a call left out would be counted as thinking. A payload that names no event writes nothing: it is
a test's, and a line of it would read as a session of its own. A call made outside any tree (`/`, `/tmp`) writes nothing either,
since no tree there says whose it is. One file takes every session's lines:
`LOG_ENTRY_IN_ITS_OWN_FILE` is for records and leaves this log out. Why the list stops at these seven events, and takes no other of the
harness's, is unexplained.

`never_refuses`: the hook runs on every call, so a fault in it that refused would stop all work, and a word printed would be read on
every call. A log that cannot be written, or a payload that does not parse, is passed over in silence. There is nothing to do instead,
because nothing is ever held.

`line_fields`: a line holds what the reports book time by, so none of them has to open a transcript.

- An Edit's two strings are kept as digests: enough to see one put back what another replaced, without a copy of the text.
- The verdict is a failing one wherever a `VERDICT:` line fails, or a FAIL follows a unit's key or a `FIDELITY` or `BREVITY` label,
  whatever the reply's first line says. The line is drawn at those shapes because they are the ones a check's reply gives its units'
  verdicts in, and a refusal it only quotes, or a count in its prose, never takes one. Any other reply gives its first verdict, so one
  that records several units as `recorded <verdict>` can be logged as PASS though a later one needs work.
- An agent's cost waits up to 1 s (`REPLY_WAIT`) for its last reply, which is often not on disk when the agent stops. The latest seen
  landed after 89.2 ms, and the wait is some ten times that; past it, what is on disk is counted.
- The main session's own calls carry `names`, the tasks they name, since one session directs many builders. A builder's carry none: it
  reads other tasks' sections for its own.
- A line carries `blocks` where the brief has a `Blocks:` line or the command an `KARO_BLOCKS=`; where neither stands the report guesses.
- A builder's lines carry the tree its brief named, by which the status line sees one that has no process of its own.

`session_tree_log`: a builder's shell can be reset to another tree, and its lines filed there would be missed by a report made in the
session's. That tree is the coordinator's tree that the builder pool's registry names, else the session's claim. A session with
neither is filed by where its call ran, even where its name would have told.

`own_task_filed`: `make task-start` rewrites `feature.json` to the feature started last, so with two features worked in one tree every
line would land in one log and both reports would be wrong. The line's own words are asked first: a make command's `F=` and `T=`, the
brief its agent was sent, the page session's brief. An `F=` with no `T=` beside it yields to a brief that names a feature. For the
feature, the start log comes next, then the tree's holder in the builder pool, then the session's environment
(`KARO_FEATURE_DIRECTORY`, `SPECIFY_FEATURE`), and only then `feature.json`, whose lines are marked `fallback`. The environment's are
not: it declares the session's own feature, while `feature.json` names only the feature started last, a guess. It stops at these
bounds:

- The task of a main session's line that names none is the pool's holder's before the last start's, because a handout makes no start and
  the last one in the tree may be an earlier builder's. A start made since the handout is the holder's own later word, and names it.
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
- Where no source names a feature, `feature.json` included, the line goes to `_unassigned.jsonl` beside the features' logs, marked
  `fallback`. `make feature-report` reads the log of its own feature alone, so it does not read that one.

`correction_followed`: only `T<new>, not T<old>` counts, with `T<old>` the task the agent is filed under now: no ordinary mention of a
task takes that wording. Why the main session's `SendMessage` alone counts, and no other message, is unexplained. The builder's own
closing step catches a correction worded otherwise, but late in its run. The three commands of the card count because the `T=` of each
names the task its builder works on; why no other command with a `T=` does is unexplained. The feature stays the brief's, and lines
already written stay as filed. A brief of two tasks is not corrected by a step naming its second.

`writes_named`: a file written by a redirect or `sed -i` was nobody's, so the checks could not tell another task's from the caller's.

- It stands on the call's end, failed or not, because a call that failed may have written first.
- Each is a full path to a file. A directory is not named, nor is a target that cannot be placed. What a make
  target or a generator writes is not in the command's words, so it is not seen.

`program_writes_named`: a Python program is otherwise known only by the directory it runs in.

- The writes of a Python script run from a file, and of a program in another language, are not named. Why the line is drawn there is
  unexplained.
- The log leans to too few names: one too many sets the caller's own file apart and lets it pass unjudged, and one too few only costs a
  saving. So a literal that is only read, run as a command or tested names nothing, nor does a glob, nor one joined onto a base the
  program computes. One joined onto a root that the program itself spells out is named at that join, in a function's call or on its own.
- That holds through a name too, where the reader can follow each use: a name only opened to read, a list only run or tested, a `for`'s
  variable only read. Where it cannot, as with a name handed on to another function or a list grown, it counts the literal, since the
  guards that share it must not miss a write. So a file that a program only reads by such a use can still be logged as written.
- A file must stand on disk because most literals (`'w'`, `'utf-8'`) are no path. So a file that a background program has yet to write
  is missed.

`computed_write_counted`: the log leaves out a tested literal and a directory, but a name a guard misses lets a true write
pass. Where the program computes the path it writes, the text it tests may name where that write lands, and a directory it names may
hold it.

- With no such write in the program, a tested literal is text and a directory is only read, so both guards let them be.
- A writer that is not read - a copy, a move, a rename, an extraction, a link, a dotted `open` with a write mode - counts because its
  target may be a computed path. An `open` whose mode is itself computed does not count; why not is unexplained.
- gate-write and readme take a tested literal as text even beside such a write, as the log does. Why only make-only counts it is
  unexplained.
- readme counts no directory beside such a write: it takes only a path whose last name is a README's. Why it does not count the
  directory, as gate-write does, is unexplained.
- What each guard then refuses, its escape and what to do instead are its own: `docs/process/GUARD_EDIT_STATES_REASON/` for make-only,
  `docs/process/GATE_PREFLIGHT_FIRST/` for gate-write, `docs/process/README_WRITTEN_BY_GM/` for readme. The rule has no escape beside
  theirs.

`other_lines_kept`: a run in the background ends, a gate's step runs and the weekly soft cap stops a session with no hook event to say
so, and their time would be booked to whatever came next. They stand in the same log, so that one read gives the whole of a feature.

- `BgEnd` is written when the run's completion notice reaches the session, beside the launch it ends, and beside the notice where no log
  holds the launch. An agent's notice writes none: its `SubagentStop` is its end.
- A gate tool's `Phase` line is filed by the feature the tool names, else by its task, as a hook's line is. One that names no event writes
  nothing.
- The cap's hook stands outside this repository and writes no log, so the state it keeps is read at each `Stop` and `UserPromptSubmit` of
  a main session, and each stop and each cap set is written once.
- The reports keep both kinds out of the stream of events.
- Why the log takes these and no other event a tool could report is unexplained.

`report_reads_log`: a feature is worked in many trees and sessions, and one of them alone would show a part of its time. They share one
git directory, so one log holds the lines of all. The transcript is for work done where the hooks did not run; it is converted to the
same events, and only when named.
