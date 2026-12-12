## Q1
answer: main_session_alone - a subagent is who the work goes to; the hook tells the main session by the payload's missing agent_id (as pool-idle and context-cap guards do), and a session the lane's runner started is the lane's agent, not the GM's coordinator. pool_required - a session with no builders has nobody to hand the work to, so the rule would only block it (pool-idle's guard draws the same line; the alternative of holding every main session was rejected). carries in the hook - refusing inside make carry was rejected because only a hook's payload tells the main session from a subagent; the gate cannot know which session runs it (reopens if the gate learns that).
from: ident/why.md; ident/history.md

## Q2
answer: First build (461 T129, 2026-11-28): no git write was seen, since their paths lie in git's objects or a patch and seeing them means running git in the hook; T148 was left to revisit if escapes were gone around. Reopened at 461 T148 (2026-11-29): a measurement of the main session's 893 Bash calls found 90 git writes, of which 4 single-file writes of a held file and 37 merges writing 431 held paths passed with no escape and no log row, so the guard was blind to git. Ruling: all git writes (`git_writes`), judged as an Edit of the paths the command names, and git merge / cherry-pick joined `carries`. Weighed: none, the two forms alone (apply <file>, checkout <rev> -- <path>; rejected because a guard seeing some git writes reads as seeing all), or all. Still unseen: a write a program makes inside itself whose paths no word of the command names (make and its recipes, a script run by name, a patch on stdin, a formatter, a whole-tree sync), because seeing it means running the program's logic in the hook on every call.
from: ident/history.md; ident/why.md

## Q3
answer: Weighed a builder task per doc tweak (rejected: 477 T272 sent a three-line note through a brief, a builder, its checks and a hand-in), the escape (rejected: it counts against the guard's falsifier), or letting a small Edit of a .md doc through, filed onto staging by make file-staged (taken), where it meets the checks a builder's would. The ask: a doc wording tweak should need no task. Limits: only the Edit tool, because only an Edit states its old and new text so only an Edit can be judged small (Write or shell write rejected). Size SMALL_LINES = 6 lines and SMALL_BYTES = 1,200 bytes a side, both GUESS: the live case was four lines, six leaves room for a rewrapped sentence, 1,200 bytes is about six lines of the docs' wrap. Also no quotation changed or added, and not a generated file, a pool map's notes (the engine reads them) or a fixture.
from: ident/history.md; ident/why.md; ident/CLAUDE.md

## Q4
answer: Yes - as built at 477 T273 the bar judged a changed quotation from the Edit's two strings line by line, and an added quotation was let through. That ruling was withdrawn (477 T306/T334) along with the line-by-line bar, since a fragment of a `>` line without its `>`, a fragment of a quoted span without its marks, and a span wrapped over two lines all passed. The review finding (tier-review f427) proposed refusing wherever old_string overlaps a quotation. Built instead: compare the whole file's quotations before and after the replacement (marks re-paired, pairing only within a paragraph). The overlap was rejected because it would also refuse an edit that leaves every quotation's words whole, such as one taking a closing mark into its span; the whole-file compare caught every f427 case red first (5 of 5 and 3 of 3). T334 later dropped counting quotes in fenced code or inline code (a doc with a quoted shell command or JSON was refused).
from: ident/history.md; ident/why.md

## Q5
answer: Widening the refused list file by file was rejected: the session wrote docs/process/audits/lane-end-carry-tries.md itself on 2026-11-30, a file no refused list named, while spec_and_plan_writes and code_writes stood. So the guard lists what the session KEEPS (its own files are few and stable: tasks.md, request.md, reviewer notes, ledgers) and refuses every other file (other_writes), the refusal naming the task that automates the hand fix. log_scripts: the session computed task-time and lint figures by hand over the logs that morning, a measurement spent in its own context; a one-line read stays free, a script past ONE_LINE_COMMANDS (2, a GUESS) goes to a measurement agent. Shell writes (461 T260): judging the shell only for the held paths of the spec/plan and code rules was rejected because a heredoc or redirect into docs/process/audits/ passed where the Edit tool was refused; so the shell is judged under the same list.
from: ident/history.md; ident/why.md

## Q6
answer: No - a git discard of a file outside the kept list is let through (git_discards). It puts the committed text back and writes nothing new; the replay's discards (dev/guard-messages.tsv, arbiter.jsonl) were housekeeping after a make target's stray rewrite, and refusing them would only teach the escape. Only other_writes lets it through: a discard of a spec or code file is still a git write that spec_and_plan_writes or code_writes holds.
from: ident/history.md; ident/why.md

## Q7
answer: At 461 T129 the amendment agent only drafted because, as built, a subagent could not dispatch; so the main session dispatched spec-fidelity and sent each verdict back to the agent to apply - the session drove every review round (six of its turns a review). Replaced (464 T84) by one spec-cycle dispatch that runs the amendment from draft to FAITHFUL, spending the agent's context and returning the session one line.
from: ident/history.md; ident/why.md

## Q8
answer: Taken: the coordinator's tree's held files are refused to a subagent whose dispatch carried no BUILDER-BRIEF line, judged at the edit (unbriefed_edits). Weighed: holding it at the dispatch (rejected - a rule reading the dispatch cannot see a builder whose prompt names nothing; of 357 hand dispatches the STOP POINT rule refused 23 and missed 334), refusing the clone's edits to any subagent without a brief marker (taken), or recording why not. What passes: a builder dispatched through make builder-brief carries the BUILDER-BRIEF line (and works in a pool tree); BUILDER_BRIEF_OK in the dispatch is the escape; a reader that makes no edit is never refused.
from: ident/history.md; ident/why.md; ident/CLAUDE.md

## Q9
answer: edit_permit: the Edit and Write tools carry no command to hold a token, and a marker inside the edited text was rejected because it would stand in the spec or file written; so the escape is COORDINATOR_EDIT_OK stated in any Bash command, opening the tools for PERMIT_SECONDS (600, a GUESS), a time, not one call. escapes_separate: repairs after a carry are writes, a different act from the carry, so each escape counts its own (CARRY_HERE_OK for carries, COORDINATOR_EDIT_OK for the rest; a token with no reason opens nothing). 12 of the replay's 110 refusals were such conflict repairs (10 plan.md, 2 code), which were shell writes (a script stripping conflict markers) that the Edit permit does not cover; one escape for both was weighed and rejected because it would need a second permit store read on every shell write.
from: ident/history.md; ident/why.md; ident/CLAUDE.md

## Q10
answer: The harness re-attaches whole, after every compaction, what the Read tool read (not what a cat printed); on 2026-12-04 four stale scratchpad files, 20,886 bytes, came back into context a day after being read. So the Read tool is refused and the main session reads scratchpad files through Bash. It covers any Claude scratchpad, not only the session's own, because a handover the session reads is often an earlier session's. A subagent's Read passes: a builder reads its brief with the Read tool by design and ends at its report, never living through a compaction. SCRATCH_READ_OK is a ten-minute permit for an image.
from: ident/why.md; ident/history.md

## Q11
answer: Reopens: the escapes used as routine - escapes (by make guard-log GUARD=coordinator) above 10% of the last 50 landed tasks (tasks by main's tick commits), or a held file found written unseen; also the agent's amendments taking more review rounds than the session's own (over a quarter of its last 20 amendments taking more than five rounds); each N and share a GUESS. Thresholds are shares of tasks, not counts per day or week, because the guard's 476 escapes of 2026-11-28 to 12-09 average over 40 a day, thirteen times the first three-a-day line, which reads the pace of work and not a misuse. The 2026-12-09 count showed 663 firings since 2026-11-28: 187 refusals and 476 escapes (253 coordinator-edit-ok, 181 carry-here-ok, 29 coordinator-permit, 8 scratch-permit, 5 scratch-read-ok); by case blocked: logs 115, spec 28, other 16, carry 14, code 9, scratch 5 - not yet weighed against the entry's Reopens at that time (483 T10), then led to the share-based thresholds (483 T15).
from: ident/history.md; ident/ident.json; ident/measurements/results/2026-12-09T15-33-17Z/counts.tsv

## Q12
answer: No - the session does not write and land it; code_writes holds even against an arbiter's ruling, and the fix goes to a builder. The coordinator's tree has no hand-in route for code, so the escape lets the session write a fix but not land it (ruling ask:lane-ejects-develop-ticks). The case: round-arbiter ruling ask:pre-review-switch-blocks-old-ticks told the session to make the fix itself so it would not wait in a blocked queue; but the fix spanned the task and plan crates with new code owing its tests, and main repair r430 blocked every develop-based handout anyway. So it was filed to one builder, 477 T309, settled with ARBITER_FIX. Reopens if an arbiter fix cannot wait for a pool tree to free.
from: ident/history.md

## Q13
answer: Chosen: make file-staged commits only the session's own files and the paths FILES names, another agent's draft left in the tree and named. Refusing while an agent's edits stand was rejected: it would hold the session's filings, and every builder handout behind them, for the whole of a spec-amend run (462 T626, after a spec-amend's half-written draft of 346's spec was swept into a filing commit and fast-forwarded to main). The kept list is one shared list (l7r_shared::coordinator) read by both other_writes and make file-staged, so what the session may write and what it commits cannot drift apart.
from: ident/history.md; ident/why.md

## Q14
answer: Both: the guard's row was folded into WHO_MAY_WRITE_WHERE (481 T10, cited in coordinator_hooks.rs) and this ident was kept beside it as the narrower decision, since the 481 spec's FR-003 lets one guard serve two decisions. Three idents alone was rejected (481 T20, tier-review finding f354: the count recorded no reason for departing from the GM-approved single who-may-write-where grouping). Reopens if the three guards are found not to be one decision, brought to the coordinating session as an exception for spec-fidelity.
from: ident/history.md

## Q15
answer: The one-word Edit to specs/477-lane-builder-followups/plan.md: refused by spec_and_plan_writes (a spec or plan is the spec-cycle agent's, from draft to FAITHFUL), so the session should dispatch spec-cycle instead (stated for spec.md/plan.md writes; whether the size-limited small doc edit could still pass plan.md is not stated, but the rule refuses "write of a spec.md or plan.md"). The rolled-over part plan/08-t21-to-t29.md: cannot tell - the bundle names only spec.md and plan.md for that rule, and does not say whether a plan part counts or falls to other_writes/small_doc_edits.
from: ident/CLAUDE.md; ident/why.md

## Q16
answer: The guard lets it through as a small doc edit (small_doc_edits): an Edit of a held .md, 3 lines and ~300 bytes a side is under SMALL_LINES 6 and SMALL_BYTES 1,200, no quotation changed or added. docs/process/worktrees.md is a regular .md, not generated/pool notes/fixture. The edit is then filed straight onto staging with make file-staged (the session files it; no task or builder).
from: ident/CLAUDE.md; ident/why.md; ident/history.md

## Q17
answer: (a) Write of the whole file: refused - only an Edit states old and new text, so only an Edit can be judged small. (c) an 8-line new text: refused, over SMALL_LINES (6). (d) sed -i or a heredoc append via Bash: refused - the shell is judged under the same list as the Edit tool (other_writes), and a shell write is not an Edit. (b) replace_all of one word: cannot tell (the bundle does not mention replace_all). What the refusal tells it to do: cannot tell its exact text; the bundle says it names the task that automates the hand fix, and that the escape COORDINATOR_EDIT_OK with a reason, or a builder, are the alternatives.
from: ident/history.md; ident/why.md; ident/CLAUDE.md

## Q18
answer: Not small edits (refused as small edits): docs/generated/process-idents.md (a generated file), pool/<map>.notes.md (pool notes, the engine reads them), and the .md under tests/.../fixtures/ (a fixture) - for these the small edit is not offered and the refusal names the file's own route. For the archived tasks-done file and the "DO NOT EDIT" .md: cannot tell from the bundle.
from: ident/history.md; ident/CLAUDE.md

## Q19
answer: (a) adding a new sentence with a double-quoted phrase: not a small doc edit (an added quotation is barred since the whole-file quotation compare). (c) a line inside a fenced code block: still small (a quote in code is a command, not anyone's words; T334 dropped counting it). (e) editing a word inside a `>` block-quote line: not small (a quotation's words changed). (d) KEY="value" in prose: not small - a quoted span in prose, not code (inferred; the bundle excludes only fenced code and inline code). (b) rewrap so a quoted span goes over two lines: probably still small since the words are unchanged and the compare is on the whole file (a wrapped span is "still seen" but the overlap rule refusing unchanged-word edits was rejected), but the bundle does not state it outright - lower confidence.
from: ident/history.md; ident/why.md

## Q20
answer: The carry in the coordinator's tree is refused: COORDINATOR_EDIT_OK and CARRY_HERE_OK do not cover each other (escapes_separate), so the permit for the Edit and Write tools does not release a carry; a carry needs CARRY_HERE_OK with a reason. The -C and cd-into-a-pool-tree variants, and the "right route" (beyond CARRY_HERE_OK for a carry): cannot tell from the bundle.
from: ident/CLAUDE.md; ident/why.md; ident/history.md

## Q21
answer: Refused as carries (named: carries, the CARRY_HERE_OK escape): (a) git merge --no-edit staging and (c) git cherry-pick --continue (git merge and git cherry-pick are treated as make carry). (e) git merge in a pool tree: not refused (the rules hold in the coordinator's tree; a tree with no pool or other tree is not judged). (b) git merge --abort: cannot tell. (d) git merge-base: cannot tell, though it is not a merge or write.
from: ident/CLAUDE.md; ident/why.md

## Q22
answer: COORDINATOR_EDIT_OK=1 (no reason): opens nothing, so the sed -i of plan.md is refused (a token with no reason opens nothing). COORDINATOR_EDIT_OK="the lane is down" true opens the Edit/Write permit for PERMIT_SECONDS (600 s = 10 minutes): the Edit to rust/guard/src/lib.rs at 5 minutes is inside the permit and passes (COORDINATOR_EDIT_OK covers the rest, including code_writes). The spec.md Edit at exactly 10 minutes: cannot tell (boundary of the 600 s permit not stated). Whether grep -rn COORDINATOR_EDIT_OK docs/ counts as an escape: cannot tell.
from: ident/CLAUDE.md; ident/why.md; ident/history.md

## Q23
answer: (a) git checkout HEAD -- specs/477-x/spec.md: refused - a discard of a spec or code file is a git write that spec_and_plan_writes (or code_writes) still holds; git_discards lets through only files other_writes holds. (d) git restore docs/process/foo.md: passes (a discard of a file outside the kept list: puts the committed text back). (b) checkout --theirs and (c) restore --source=abc123: cannot tell - the bundle says a discard puts back the committed text but does not say whether taking another side or source revision counts as a discard.
from: ident/CLAUDE.md; ident/why.md; ident/history.md

## Q24
answer: cannot tell for most. Bundle facts: git_writes is judged by the paths the command names; a write whose paths no word of the command names (a patch on stdin, a whole-tree sync, a program's own logic) is not seen. So (d) git apply p, which names no held path, is likely unseen by the paths rule, and (a) git stash pop names no path (so likely unseen), but the bundle does not say how stash, apply --check, restore --staged, or a patch file's +++ line are treated, nor whether a named patch file is read. Not confident enough to rule on (b), (c), (e).
from: ident/why.md; ident/history.md

## Q25
answer: Rule: a one-line read of a log is the session's; a script over the event, pool or lane logs past ONE_LINE_COMMANDS (2) commands (an interpreter, a loop, a third command) is refused and goes to a measurement agent whose context it spends. So (d) the for loop and (e) python3 over .git/l7r-events are refused, and the instead is a measurement agent / measurement brief or read agent. (c) two commands (tail then wc) is at the count of 2, so it passes. (a), (b), (f): cannot tell - the bundle does not say how pipes, the `;` chain, or a make command mentioning a log path in a quoted argument are counted.
from: ident/CLAUDE.md; ident/why.md; ident/history.md

## Q26
answer: The Makefile Edit: refused - the session keeps only tasks.md, request.md, the reviewer notes and the ledgers; every other file goes to a builder (other_writes), and the small-edit let-through is for a held .md only. The root CLAUDE.md wording Edit: passes as a small doc edit (small_doc_edits: a held .md, a few lines, no quotation), filed onto staging with make file-staged. The difference: small_doc_edits covers only .md docs; a Makefile is not a doc.
from: ident/CLAUDE.md; ident/why.md; ident/history.md

## Q27
answer: unbriefed_edits holds the coordinator's tree against a subagent whose dispatch carried no BUILDER-BRIEF line, judged at the edit: the Edit of the audit entry (a held file) is refused; the sed -i of the script is a write of a held file too and is likely refused (the bundle says edits, and shell writes come under the same list, but does not state sed for subagents explicitly). The subagent should stop and report back (not use an escape). Legitimate routes: dispatch a builder through make builder-brief (it carries the BUILDER-BRIEF line and works in a pool tree), or put BUILDER_BRIEF_OK in the dispatch. A reader making no edit is never refused.
from: ident/CLAUDE.md; ident/why.md; ident/history.md

## Q28
answer: The ad-hoc subagent's edit of specs/483-x/tasks.md passes (tasks.md is one of the session's kept files, not held). The others - spec-amend editing spec.md, a report written under .git/, and an unreadable-transcript subagent editing rust/x.rs: cannot tell from the bundle (it does not say whether spec-amend is exempt, whether a path under .git/ is "the coordinator's tree", or how an unreadable transcript is judged).
from: ident/CLAUDE.md; ident/why.md

## Q29
answer: Read of another session's scratchpad handover with offset/limit: refused - scratchpad_reads refuses the Read tool on any Claude scratchpad, not only the session's own (a handover is often an earlier session's); the offset and limit do not matter. The PNG in its own scratchpad: also refused by default, and COORDINATOR_EDIT_OK does not cover it (escapes are separate; SCRATCH_READ_OK is the escape for scratchpad_reads, a ten-minute permit meant for an image). Instead: read the handover through Bash (cat/sed -n), since the harness re-attaches only what the Read tool read; and for the PNG, state SCRATCH_READ_OK with a reason in a Bash command and then Read the image.
from: ident/CLAUDE.md; ident/why.md; ident/history.md
