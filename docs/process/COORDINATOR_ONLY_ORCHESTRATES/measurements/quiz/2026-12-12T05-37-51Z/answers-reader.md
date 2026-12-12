## Q1
answer: `main_session_alone`: a subagent is who the work goes to, and the hook tells the main session by the payload's missing `agent_id` (as the pool-idle and context-cap guards do); a session the lane's runner started is the lane's agent, not the GM's coordinator. `pool_required`: a session with no builders has nobody to hand the work to, so the rule would only block it (pool-idle's guard draws the same line); rejected alternative was holding every main session, which reopens if a pool-less session is found doing builder work it could have handed off. `carries` in the hook: the gate's carry (beside `LAND_HERE_OK`) cannot tell the main session from a subagent - only a hook's payload can; reopens if the gate learns which session runs it.
from: ident/why.md, ident/history.md

## Q2
answer: First build (461 T129, 2026-11-28): no git write was seen, because the paths lie in git's objects or a patch so seeing them means running git in the hook, and a guard seeing some git writes reads as one seeing all; it left T148 to see them if the escapes were found gone around. Reopened (461 T148, 2026-11-29) on a measurement: of 90 git writes in the main session's 893 Bash calls, 4 single-file writes of a held file and 37 merges writing 431 held paths passed with no escape and no log row while 41 escapes were still logged, so the guard was blind to git. Ruling then: all git forms (a git write's files judged as an Edit's; `git merge` and `git cherry-pick` joined `carries`). Weighed: none, the two forms a command can spell (`apply <file>`, `checkout <rev> -- <path>`), or all. Still unseen: a write a program makes inside itself whose paths no word of the command names (`make` and its recipes, a script run by name, a patch on stdin, a formatter, a whole-tree sync); seeing it would mean running the program's logic in the hook on every call. Reopens if a git form is found writing a held file unseen or the hook's cost per call rises past what a carry saves.
from: ident/why.md, ident/history.md, ident/measurements/results/2026-11-29T17-29-52Z/counts.tsv

## Q3
answer: A doc tweak sent as a builder task costs a brief, a builder, its checks and a hand-in (477 T272 sent a three-line note that way), and using the escape counts against the guard's falsifier. So a small Edit of a held `.md` doc is let through, filed straight onto `staging` by `make file-staged`. Limits: only the Edit tool states its old and new text, so only an Edit can be judged small (a Write or shell write was rejected). Size: at most `SMALL_LINES` (6) lines and `SMALL_BYTES` (1,200) bytes a side, both GUESS - the live case was four lines, six leaves room for a sentence rewrapped, and 1,200 bytes is six lines of the docs' wrap. Also never a changed quotation, a generated file, a pool map's notes (the engine reads them) or a test fixture; a file refused for what it is names its own route, not the small edit (message-check failed the wording that offered it).
from: ident/why.md, ident/history.md, ident/CLAUDE.md

## Q4
answer: cannot tell. The files say only that the final rule is "no quotation changed" (a changed quotation is rejected from the small edit); they do not say whether an adding edit was allowed at first, what the review finding proposed, or what was built instead.
from: ident/CLAUDE.md, ident/history.md

## Q5
answer: The first build listed only what it refused (spec/plan writes, code, carries). The session then wrote `docs/process/audits/lane-end-carry-tries.md` itself on 2026-11-30 while those rules stood (461 T255), so widening the refused list file by file was dropped for an allow-list: the session's own files are few and stable, every other file goes to a builder, and the refusal names the task that automates each hand fix it used to make. Scripts over the logs: the session computed task-time and lint figures by hand that morning; a one-line read of a log is free, a script past `ONE_LINE_COMMANDS` (2) commands is a measurement for an agent whose context it spends (a GUESS, no figure). Shell writes (461 T260): a heredoc or redirect into `docs/process/audits/` passed where the Edit tool was refused, so the shell is judged under the same kept-files list.
from: ident/why.md, ident/history.md

## Q6
answer: No - a git discard is let through (`git_discards`) for a file `other_writes` holds. It puts the committed text back and writes nothing new; the session's discards were housekeeping after a make target's stray rewrite of a file it does not keep. It was left free at 461 T260 (2026-11-30), reopening if a discard is found used to write something new. A discard of a spec/plan or code file is still a git write that `spec_and_plan_writes` or `code_writes` holds.
from: ident/why.md, ident/history.md, ident/CLAUDE.md

## Q7
answer: Partly. The files say what replaced it: one `spec-cycle` agent dispatch that runs an amendment's draft, review and apply loop to FAITHFUL and returns one line (464 T84, 2026-11-30); before that the session still drove each review round, about six turns a review, and spent its turns round by round. A new feature's first spec and each Review history line became the agent's too. The files do not say why the first agent was limited to drafting - cannot tell on that part.
from: ident/why.md, ident/history.md

## Q8
answer: Options weighed (470 T13, 2026-12-02): hold it at the dispatch (judge its first Edit or Write by the dispatch record), refuse the coordinator's-tree edits of any subagent without a brief marker, or record why not. Taken: the coordinator's tree's files are refused to a subagent whose dispatch carried no `BUILDER-BRIEF` line. Reason: a rule reading the dispatch cannot see a builder whose prompt names nothing (the STOP POINT rule refused 23 and missed 334 of 357 hand dispatches), while every builder's edit of the tree is seen and a reader, judged by no edit, is never refused. What passes: a builder dispatched through `make builder-brief` (carries the `BUILDER-BRIEF` line, works in a pool tree); the escape is `BUILDER_BRIEF_OK` in the dispatch.
from: ident/history.md, ident/why.md, ident/CLAUDE.md

## Q9
answer: Edit permit: the Edit and Write tools carry no command, and a marker inside the edited text (as other guards take) would stand in the spec or file written, so a reason stated in any Bash command opens the tools for `PERMIT_SECONDS` (600, a GUESS with no figure). Separate escapes: the repairs after a carry are writes, a different act from the carry, so each escape counts its own; a token with no reason is refused, never read as the other's. Weighed: one escape for both carries and writes versus two; one escape was rejected because a carry's token would pass those repairs as the carry; 12 of the replay's 110 refusals were such repairs (10 plan.md, 2 code). Reopens if permits are used past their reason or repairs refused that one token would have passed.
from: ident/why.md, ident/history.md

## Q10
answer: A file the Read tool read is re-attached whole after every compaction, while a `cat` or `sed -n` through Bash is not; on 2026-12-04 four stale scratchpad files (20,886 bytes) came back into the session's context a day after they were read. The refusal is of the Read tool, not the reading, so Bash reads stay free. Subagents pass because a subagent's Read ends at its report. Why only the session's own scratchpad: cannot tell from these files (`SCRATCH_READ_OK` is a ten-minute permit for an image).
from: ident/why.md, ident/history.md

## Q11
answer: Reopens when the escapes are used as routine (escapes recorded over the last 50 landed tasks above 10% of those tasks) or when the agent's amendments take more review rounds than the session's own (over a quarter of its last 20 amendments taking more than five rounds); each N and share a GUESS; trigger also a refusal that misfires or an escape used per `make guard-log GUARD=coordinator`. Thresholds are not counts per day or week because the guard's 476 escapes of 2026-11-28 to 12-09 average over 40 a day, thirteen times the first three-a-day line, which on this guard reads its pace of work and not a misuse. The 2026-12-09 count (guard-log since 2026-11-28): 663 firings, 187 refusals (blocked), 476 escapes (253 `coordinator-edit-ok`, 181 `carry-here-ok`), 0 rewrote, 0 reminded; not yet weighed against the Reopens (483 T10).
from: ident/history.md, ident/measurements/results/2026-12-09T15-33-17Z/counts.tsv

## Q12
answer: cannot tell
from: none of the files covers it

## Q13
answer: cannot tell
from: none of the files covers it (nothing about make file-staged sweeping an agent's spec, or a shared kept-files list)

## Q14
answer: cannot tell. The files do not discuss folding it into a combined decision; refs.json only lists docs/process/WHO_MAY_WRITE_WHERE/decision.md as naming this one.
from: ident/refs.json
