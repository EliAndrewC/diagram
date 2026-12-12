## Q1
answer: main_session_alone - a subagent is who the work goes to; the hook tells the main session by the payload's missing agent_id, and a session the lane's runner started is the lane's agent, not the GM's coordinator. The gate's own carry cannot tell main session from subagent, which is why `carries` lives in the hook and not in the carry beside LAND_HERE_OK. pool_required - a session with no builders has nobody to hand the work to, so the rule would only block it.
from: ident/why.md

## Q2
answer: Partly. Current ruling: the guard sees git writes of held files, in all git forms or none (a guard that sees some git writes and not others reads as one that sees them all), judged by the paths the command names, as an Edit's. Still unseen: a write a program makes inside itself whose paths no word of the command names (make and its recipes, a script run by name, a patch on stdin, a formatter, a whole-tree sync); seeing it would mean running the program's logic in the hook on every call. The first-build ruling, what it was and why it was reopened, cannot be told from these files.
from: ident/why.md, ident/CLAUDE.md

## Q3
answer: Partly. A doc tweak sent as a builder task costs a brief, a builder, its checks and a hand-in, and the escape counts against the guard's falsifier. Only the Edit tool states its old and new text, so only an Edit can be judged small. Limits: a held .md doc, at most SMALL_LINES lines and SMALL_BYTES bytes a side, no quotation changed, not a generated file, a pool map's notes (the engine reads them) or a test fixture; the edit is filed straight onto staging. The actual numbers and why they were set there cannot be told.
from: ident/why.md, ident/CLAUDE.md

## Q4
answer: cannot tell. The files say only that the current bar is "no quotation changed"; they do not give the first ruling, the review finding or what was built instead.
from: ident/CLAUDE.md

## Q5
answer: Partly. The session's own files are few and stable, so code_writes and other_writes list what it keeps, not what it may not write; every other file goes to a builder, and the refusal names the task that automates each hand fix it used to make. Shell writes took the same list since a heredoc into docs/process/audits/ had passed where the Edit tool was refused. log_scripts: a script over the event, pool or lane logs (interpreter, loop, a third command; line drawn at ONE_LINE_COMMANDS) is a measurement and goes to an agent whose context it spends; a one-line read stays the session's. The events that prompted the widening beyond the first build cannot be told.
from: ident/why.md

## Q6
answer: No. git_discards lets it through: a discard puts the committed text back and writes nothing new; the session's discards were housekeeping after a make target's stray rewrite of a file it does not keep. Only other_writes lets it through; a discard of a spec or code file is still held by spec_and_plan_writes or code_writes.
from: ident/why.md, ident/CLAUDE.md

## Q7
answer: Partly. An amendment's draft, review and apply loop was run by the session round by round, spending its turns; the spec-cycle agent now runs it to FAITHFUL and returns one line (a new feature's first spec and each Review history line are the agent's too). Why the first agent only drafted cannot be told beyond that.
from: ident/why.md

## Q8
answer: unbriefed_edits holds the coordinator's tree: a subagent's edit of the held files with no BUILDER-BRIEF line is refused. A builder dispatched through `make builder-brief` carries the BUILDER-BRIEF line and works in a pool tree, so it passes; BUILDER_BRIEF_OK in the dispatch is the escape. The earlier STOP POINT rule mostly missed hand-briefed builders. Which options were weighed cannot be told.
from: ident/why.md, ident/CLAUDE.md

## Q9
answer: Partly. edit_permit: the Edit and Write tools carry no command, so the reason stated in any Bash command opens a permit for PERMIT_SECONDS rather than a token in the edited text, which would stand in the file. escapes_separate: the repairs after a carry are writes, a different act from the carry, so each escape counts its own; a token with no reason is refused, never read as the other's. What was weighed for repairing a conflict cannot be told.
from: ident/why.md

## Q10
answer: Partly. A file the Read tool read is re-attached whole after every compaction; a cat through Bash is not, so the rule refuses the Read tool, not the reading. A subagent's Read passes because it ends at its report. Why only the session's own scratchpad cannot be told.
from: ident/why.md

## Q11
answer: Partly. Trigger: a guard citing it misfires, or its escape is used, as make guard-log shows. Why the thresholds are not counts per day or week cannot be told. The later (2026-12-09) guard-log count, since 2026-11-28: 663 firings, 187 blocked (logs 115, spec 28, other 16, carry 14, code 9, scratch 5) and 476 escaped (coordinator-edit-ok 253, carry-here-ok 181, coordinator-permit 29, scratch-permit 8, scratch-read-ok 5), 0 rewrote, 0 reminded. What it was ruled to show cannot be told.
from: ident/ident.json, ident/measurements/results/2026-12-09T15-33-17Z/counts.tsv

## Q12
answer: cannot tell
from: none of the files

## Q13
answer: cannot tell
from: none of the files

## Q14
answer: cannot tell
from: none of the files
