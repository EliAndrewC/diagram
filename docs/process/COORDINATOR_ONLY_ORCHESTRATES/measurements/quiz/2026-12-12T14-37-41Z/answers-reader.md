## Q1
answer: main_session_alone - a subagent is who the work goes to (the hook tells the main session by the payload's missing agent_id, as the pool-idle and context-cap guards do), and a session the lane's runner started is the lane's agent, not the GM's coordinator. pool_required - a session with no builders has nobody to hand the work to, so the rule would only block it (pool-idle's guard draws the same line); the alternative of holding every main session was rejected. carries in the hook - refusing inside make carry (the gate's carry beside LAND_HERE_OK) was rejected because only a hook's payload tells the main session from a subagent; it reopens if the gate learns which session runs it.
from: why.md, history.md

## Q2
answer: First build (461 T129): no git write read at all, because their paths lie in git's objects or a patch, so seeing them means running git in the hook; T148 was left to see them if the escapes were found gone around. Reopened at 461 T148: a measurement over 893 Bash calls found 90 git writes, with 4 single-file writes of a held file and 37 merges writing 431 held paths passing with no escape and no log row, so the guard was blind to git. Ruling now: all git writes seen (git_writes, judged as an Edit of the paths named: checkout <rev> -- paths and restore by path, directories as held where a held file can lie under them, apply by the patch's ---/+++ paths, stash pop/apply as a write of the whole tree held by code_writes), with git merge and git cherry-pick joining carries. Rejected: seeing only the two forms (apply <file>, checkout <rev> -- <path>), because a guard that sees some git writes reads as one that sees them all; and none. Still unseen: a write a program makes inside itself whose paths no word of the command names (make and its recipes, a script run by name, a patch on stdin, a formatter, a whole-tree sync); seeing it means running the program's logic in the hook on every call. Reopens if a git form is found writing a held file unseen, or the hook's cost per call rises past what a carry saves.
from: history.md, why.md

## Q3
answer: Weighed: a builder task per doc tweak, the escape, or letting a small Edit of a .md through, filed onto staging by make file-staged. Builder task rejected (477 T272 sent a three-line note through a brief, a builder, its checks and a hand-in); the escape rejected because it counts against the guard's falsifier. Taken: the small Edit, which filed straight onto staging meets the checks a builder's would. Limits: only an Edit, because only an Edit states its old and new text, so only an Edit can be judged small (a Write or shell write rejected); SMALL_LINES 6 lines and SMALL_BYTES 1,200 bytes a side, both GUESS - the live case was four lines, six leaves room for a sentence rewrapped, and 1,200 bytes is six lines of the docs' wrap. Also never a spec or plan, no changed quotation, and not a generated file, pool map notes (the engine reads them) or a fixture. The GM asked that a doc wording tweak need no task.
from: history.md, why.md

## Q4
answer: When built (477 T273) the bar judged a changed quotation from the Edit's two strings line by line, and an edit that ADDS a quotation was let through. That bar was rejected and the added-quotation allowance was withdrawn with it: a fragment of a > line without its >, a fragment of a quoted span without its marks, and a span wrapped over two lines all passed. Tier-review finding f427 proposed refusing wherever old_string overlaps a quotation; that was rejected because it would also refuse an edit that leaves every quotation's words whole (such as one taking a closing mark into its span). Built instead (477 T306, T334): compare the whole file's quotations before and after the replacement (a quoted span pairs only within its paragraph); it caught every f427 case red first (5 of 5 and 3 of 3). T334 then dropped counting quotes in fenced code or inline code (and KEY="value"), because a doc holding a quoted shell command or JSON was refused, against the GM's ask that a doc wording tweak need no task.
from: history.md, why.md

## Q5
answer: other_writes: widening the refused list file by file was rejected because the session wrote docs/process/audits/lane-end-carry-tries.md itself on 2026-11-30, a file no refused list named, while spec_and_plan_writes and code_writes stood; so the allow-list: the session's own files are few and stable, every other file goes to a builder, and the refusal names the task that automates each hand fix. log_scripts: the session had computed task-time and lint figures by hand over the logs that morning, a measurement spent in its own context; a one-line read stays free, a script past ONE_LINE_COMMANDS (2) commands goes to a measurement agent. Shell writes (461 T260): judging the shell only for the held paths of the spec/plan and code rules was rejected because a heredoc or redirect into docs/process/audits/ passed where the Edit tool was refused; so the shell's writes were put under the same list (a git discard left free).
from: history.md, why.md

## Q6
answer: No. A git discard (checkout [HEAD] -- paths, a sole checkout <path>, restore from no source or HEAD) of a file other_writes holds is let through (git_discards), because it brings no text the session wrote; the replay's discards were housekeeping after a make target's stray rewrite of a file the session does not keep, and refusing them would only teach the escape. (A discard of a spec or code file is still a git write that spec_and_plan_writes or code_writes holds.)
from: history.md, why.md

## Q7
answer: At 461 T129 the amendment agent only drafted because, as built, a subagent could not dispatch, so the session itself dispatched spec-fidelity and sent each verdict back to the agent to apply - six of the session's turns a review. Replaced (464 T84) by one spec-cycle dispatch that runs the amendment from draft to FAITHFUL, the session getting back one line.
from: history.md, why.md

## Q8
answer: unbriefed_edits: the coordinator's tree's files are refused to a subagent's Edit or Write whose dispatch carried no BUILDER-BRIEF line, with BUILDER_BRIEF_OK as the dispatch escape. Weighed: holding it at the dispatch (rejected: a rule reading the dispatch cannot see a builder whose prompt names nothing; 334 of 357 hand dispatches missed), refusing the clone's edits to any subagent without a brief marker (taken), or recording why not. What passes: a builder dispatched through make builder-brief (carries the BUILDER-BRIEF line, works in a pool tree), a defined agent (spec-amend), a subagent whose dispatch cannot be read, and a reader (no edit). Limit: only Edit, Write and NotebookEdit are judged, not a subagent's shell writes.
from: history.md, why.md

## Q9
answer: edit_permit: the Edit and Write tools carry no command to hold a token, so their escape is stated in a Bash command and holds for PERMIT_SECONDS (600, a GUESS), not one call; a marker inside the edited text (as other guards take) was rejected because it would stand in the spec or file written. The token must be used, not mentioned. escapes_separate: the repairs after a carry are writes, a different act from the carry, so each escape counts its own. Weighed one escape for both versus two; one was rejected: 12 of the replay's 110 refusals were such repairs (10 plan.md, 2 code), and they were shell writes (a script stripping conflict markers) which the Edit tool's permit does not cover, so one escape would need a second permit store read on every shell write. A token with no reason is refused.
from: history.md, why.md, CLAUDE.md

## Q10
answer: The Read tool re-attaches what it read, whole, after every compaction (on 2026-12-04 four stale scratchpad files, 20,886 bytes, came back a day after they were read); a Bash cat is not re-attached, so the main session reads scratchpad files through Bash. It covers any Claude scratchpad, not only its own, because a handover the session reads is often an earlier session's. A subagent's Read passes because a builder reads its brief with the Read tool by design and ends at its report, never living through a compaction. SCRATCH_READ_OK is a ten-minute permit for an image.
from: why.md, history.md

## Q11
answer: Reopens when its escapes (make guard-log GUARD=coordinator) exceed 10% of the last 50 landed tasks, or a held file is found written unseen; the history also names the agent's amendments taking more review rounds than the session's own (over a quarter of its last 20 amendments taking more than five rounds). Thresholds are shares of tasks, not counts per day or week, because the GM ruled on 2026-12-11 (reviewing the pilot, 483 T15) that such a threshold is a share of tasks, not of hours or days; the first set (three escapes in a day, weekly median above five rounds) was calendar-time. The 2026-12-09 count: 663 firings since 2026-11-28, 187 refusals and 476 escapes (253 coordinator-edit-ok, 181 carry-here-ok); it was indexed (483 T06/T07) but not yet weighed against the Reopens thresholds (483 T10 weighs it), so what it shows against them cannot be told.
from: ident.json, history.md, measurements/results/2026-12-09T15-33-17Z/counts.tsv

## Q12
answer: No - a builder's. code_writes holds even against an arbiter's ruling. Case: 477 T309: when round-arbiter ruling ask:pre-review-switch-blocks-old-ticks told the session to make the fix itself so it would not wait in a blocked queue, it did not write it; the code fix went to a builder task (477 T309, settled with ARBITER_FIX). Reasons: the coordinator's tree has no hand-in route for code, so the escape lets it write the fix but not land it (ruling ask:lane-ejects-develop-ticks); the fix spanned the task and plan crates with new code owing its tests; and main repair r430 blocked every develop-based handout anyway. Reopens if an arbiter fix cannot wait for a pool tree to free.
from: history.md

## Q13
answer: Chosen: commit only the session's own files plus the paths FILES names, another agent's draft left and named. Refusing while an agent's edits stand was rejected because it would hold the session's filings, and every builder handout behind them, for the whole of a spec-amend run. The kept-files list is one shared list (l7r_shared::coordinator) that make file-staged reads too, so what the session may write and what it commits cannot drift apart.
from: history.md, why.md

## Q14
answer: Both: the guard's row is folded into WHO_MAY_WRITE_WHERE (481 T10, cited in coordinator_hooks.rs), and this ident stands beside it as the narrower decision, since FR-003 lets one guard serve two decisions. Three idents alone was rejected (no recorded reason for departing from the GM-approved grouping, 481 T20 finding f354). Reopens if the three guards are found not to be one decision, brought to the session as an exception for spec-fidelity.
from: history.md

## Q15
answer: Both are refused: spec_and_plan_writes holds a spec.md, a plan.md and a part under plan/ (a spec or plan is never a small_doc_edit - it is the feature's contract, judged by spec-fidelity). The session should hand it to the spec-cycle agent (one dispatch, draft to FAITHFUL) rather than edit it. (COORDINATOR_EDIT_OK would pass it but counts against the guard's falsifier.)
from: CLAUDE.md, why.md, history.md

## Q16
answer: The guard lets it through: a .md doc, an Edit (not Write), 3 lines and ~300 bytes a side (under 6 lines / 1,200 bytes), no quotation changed or added, not a spec/plan, generated file, pool notes or fixture. The edit is then filed straight onto staging with make file-staged, where it meets the checks a builder's would.
from: CLAUDE.md, why.md, history.md

## Q17
answer: (a) Write tool: refused - only an Edit states old and new text, so only an Edit can be judged small; a Write is a write of a held file (other_writes). (c) 8 lines is over SMALL_LINES (6) a side: refused. (d) sed -i or a heredoc through Bash: shell writes are judged under the same list and a shell write cannot be judged small, so refused. (b) replace_all of one word: cannot tell (the bundle does not say how replace_all is judged). What the refusal tells it to do: the exact text is not in these files; they say the refusal names the task that automates the hand fix / the file's own route, with the escape COORDINATOR_EDIT_OK and a builder task as the alternatives.
from: why.md, history.md, CLAUDE.md

## Q18
answer: Refused (not small): docs/generated/process-idents.md (generated file), pool/<map>.notes.md (the engine reads pool notes), and the .md under tests/.../fixtures/ (a fixture). The refusal names the file's own route rather than offering the small edit. cannot tell for the specs/<f>/archive/tasks-done/...md and the DO NOT EDIT-headed .md (neither is named in these files as excluded; the DO NOT EDIT one may count as generated but that is not stated). The text of the refusal is not given beyond "names the file's own route".
from: history.md, CLAUDE.md

## Q19
answer: (a) adds a quotation: not a small doc edit (added quotation is barred now). (c) a line with make file-staged MSG="fix wording" inside a fenced code block: still small (a code span's or fenced block's quotes are no quotation). (d) KEY="value" in prose: still small (a straight-quoted value after = is no quotation). (e) editing a word inside a > block-quote line: not small (a quotation changed). (b) rewrap so a quoted span goes over two lines: cannot tell (the whole-file comparison sees a wrapped span, but the files do not state whether a rewrap with unchanged words passes).
from: why.md, history.md

## Q20
answer: make carry in its own tree is refused by carries: COORDINATOR_EDIT_OK and CARRY_HERE_OK do not cover each other (escapes_separate), so the earlier COORDINATOR_EDIT_OK permit does not help; the carry's escape is CARRY_HERE_OK (with a reason). Whether the make -C <coordinator tree> carry from a pool tree, or cd <pool tree> && make carry, is refused: cannot tell (the files say only carries are refused in the coordinator's tree). The right route per the files: the session does not carry by hand; carries go to agents/the lane, with CARRY_HERE_OK with a stated reason as the escape.
from: CLAUDE.md, why.md, history.md

## Q21
answer: Refused: (a) git merge --no-edit staging (git merge of a revision is a carry, treated as make carry; escape CARRY_HERE_OK). Pass: (b) git merge --abort and (c) git cherry-pick --continue (--abort, --continue, --quit, --skip name no revision). (d) git merge-base is not git merge or cherry-pick, so by the stated rule not a carry - cannot tell beyond that, as the files do not mention it. (e) in a pool tree: the rule is stated for the coordinator's tree, so by that wording not refused, but the files do not state it directly; cannot tell.
from: CLAUDE.md, why.md

## Q22
answer: COORDINATOR_EDIT_OK=1 (no reason) is refused (a token with no reason is refused), and the sed -i on a plan.md is a held spec/plan write anyway. COORDINATOR_EDIT_OK="the lane is down" true opens the Edit and Write permit for PERMIT_SECONDS (600 s = 10 minutes): the Edit to rust/guard/src/lib.rs at 5 minutes passes (code_writes escaped). The spec.md Edit at exactly 10 minutes: cannot tell (boundary not stated). grep -rn COORDINATOR_EDIT_OK docs/ is not an escape: the token must be used, not mentioned; one inside a search pattern opens nothing.
from: CLAUDE.md, why.md, history.md

## Q23
answer: (a) git checkout HEAD -- specs/477-x/spec.md: refused - a discard of a spec file is a git write that spec_and_plan_writes still holds (git_discards lets through only files other_writes holds). (b) git checkout --theirs -- docs/process/foo.md: refused - a conflict side brings text the session chose, so it is a write. (c) git restore --source=abc123 ...: refused - another revision's text is a write. (d) git restore docs/process/foo.md: passes - a discard of a file other_writes holds.
from: why.md, CLAUDE.md

## Q24
answer: Refused: (a) git stash pop (judged as a write of the whole tree, held by code_writes) and (e) git apply p.patch with a +++ line naming specs/477-x/plan.md (apply judged by the patch's ---/+++ paths; a plan.md is held). cannot tell for (b) git apply --check, (c) git restore --staged, and (d) (tasks.md is a file the coordinator keeps so would pass if the patch paths are seen, but whether the guard can read a patch created in the same command is not stated).
from: why.md, CLAUDE.md, history.md

## Q25
answer: Refused: (b) grep|sort|uniq -c (three commands, past ONE_LINE_COMMANDS 2), (c) two pipelines reading the logs (refused however short), (d) a loop over the logs, (e) an interpreter over a log. Pass: (a) the heartbeat (one pipeline reading the lane log, git fetch/log read no log, and a width cut like cut -c is not counted) and (f) (a log only named, not read by a path, is no read; the python3 is inside a quoted title). Instead it should send a script or measurement to an agent (a measurement brief or a read agent) whose context it spends, keeping only one-line reads itself.
from: why.md, history.md

## Q26
answer: Makefile: refused - it is not a .md, so it is under other_writes (the session writes only tasks.md, request.md, reviewer notes and ledgers); small_doc_edits covers only a held .md; goes to a builder. Root CLAUDE.md: passes as a small doc edit (a held .md, one line, no quotation) and is filed onto staging. The difference is that the small edit is only for a .md doc.
from: CLAUDE.md, why.md

## Q27
answer: The Edit of docs/process/audits/x.md is refused by unbriefed_edits (a held file in the coordinator's tree, subagent with no BUILDER-BRIEF line). The sed -i of the script is not seen: a subagent's shell writes are not judged, only Edit, Write and NotebookEdit. The subagent should stop (the refusal's own text is not given). The session can legitimately send a non-builder by dispatching a builder through make builder-brief (the BUILDER-BRIEF line, working in a pool tree), or by putting BUILDER_BRIEF_OK in the dispatch.
from: CLAUDE.md, why.md, history.md

## Q28
answer: spec-amend editing spec.md: passes (a defined agent passes). Ad-hoc subagent editing tasks.md: not refused (tasks.md is one of the session's kept files, not a held file). Ad-hoc subagent writing a report under .git/: cannot tell (not a file of the coordinator's tree per the bundle, not stated). The subagent whose transcript cannot be read editing rust/x.rs: passes (a guard that cannot see the brief does not guess). So the bundle shows none of the four certainly refused.
from: why.md, CLAUDE.md

## Q29
answer: The Read tool on another session's scratchpad handover.md is refused by scratchpad_reads (any Claude scratchpad; the offset and limit do not matter); the COORDINATOR_EDIT_OK permit does not cover it (separate escape). It should read the file through Bash (cat/sed), which is not re-attached after compaction. The Read of a PNG in its own scratchpad: also refused by the Read rule, but SCRATCH_READ_OK (a ten-minute permit for an image) is its escape.
from: why.md, history.md, CLAUDE.md
