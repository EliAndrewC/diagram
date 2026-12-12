sources:
- specs/477-lane-builder-followups/archive/tasks-done/083-T273-T273.md
- specs/481-guard-process-idents/archive/tasks-done/004-T20-T20.md
- specs/483-process-ident-format/archive/tasks-done/001-T01-T11.md
- specs/483-process-ident-format/tasks.md
- specs/483-process-ident-format/request.md
- specs/483-process-ident-format/request/01-the-question-2026-12-07.md
- specs/483-process-ident-format/request/02-the-gm-s-review-of-the-pilot-2026-12-09.md
- specs/477-lane-builder-followups/arbiter.jsonl
- specs/483-process-ident-format/arbiter.jsonl
- specs/477-lane-builder-followups/request.md
- specs/477-lane-builder-followups/plan-review.json
- specs/477-lane-builder-followups/archive/plan-done/080-T306-T306.md
- specs/477-lane-builder-followups/archive/plan-done/089-T334-T334.md
- specs/477-lane-builder-followups/archive/plan-done/114-T362-T362.md
- specs/477-lane-builder-followups/archive/plan-done/120-T356-T356.md
- specs/477-lane-builder-followups/archive/plan-done/121-T363-T363.md
- specs/477-lane-builder-followups/archive/plan-done/122-T373-T373.md
- specs/477-lane-builder-followups/archive/plan-done/123-T352-T352.md
- specs/483-process-ident-format/plan.md
- specs/483-process-ident-format/pilot.md
- specs/483-process-ident-format/archive/plan-done/006-T15-T15.md
- specs/483-process-ident-format/archive/plan-done/008-T16-T16.md
- specs/483-process-ident-format/spec.md
- specs/449-rust-codebase/archive/tasks-done/003-T222-T288.md
- specs/461-landing-lane/archive/tasks-done/002-T60-T152.md
- specs/461-landing-lane/archive/tasks-done/035-T148-T148.md
- specs/461-landing-lane/archive/tasks-done/100-T203-T203.md
- specs/461-landing-lane/archive/tasks-done/115-T254-T254.md
- specs/461-landing-lane/archive/tasks-done/111-T255-T255.md
- specs/461-landing-lane/archive/tasks-done/122-T260-T260.md
- specs/461-landing-lane/archive/tasks-done/123-T265-T265.md
- specs/461-landing-lane/archive/plan-done/011-T101-T147.md
- specs/461-landing-lane/archive/plan-done/021-T128-T176.md
- specs/461-landing-lane/archive/plan-done/022-T177-T214.md
- specs/461-landing-lane/archive/plan-done/029-T255-T255.md
- specs/461-landing-lane/archive/plan-done/040-T260-T260.md
- specs/462-efficiency-backlog/tasks-done.md
- specs/463-develop-branch-layout/tasks-done.md
- specs/464-develop-to-main-tier/archive/tasks-done/003-T44-T125.md
- specs/464-develop-to-main-tier/archive/tasks-done/037-T130-T130.md
- specs/468-landing-lane-pipeline/archive/tasks-done/004-T77-T90.md
- specs/470-builder-throughput/tasks-done.md
- specs/470-builder-throughput/plan-done.md
- specs/476-step-11-shakedown/tasks-done.md
- specs/477-lane-builder-followups/archive/tasks-done/124-T238-T238.md
- specs/477-lane-builder-followups/archive/tasks-done/074-T272-T272.md
- specs/477-lane-builder-followups/archive/tasks-done/132-T306-T306.md
- specs/477-lane-builder-followups/archive/tasks-done/139-T324-T324.md
- specs/477-lane-builder-followups/archive/tasks-done/120-T329-T329.md
- specs/477-lane-builder-followups/archive/tasks-done/141-T334-T334.md
- specs/479-process-idents/tasks-done.md
- specs/481-guard-process-idents/archive/tasks-done/007-T10-T10.md
- specs/483-process-ident-format/archive/tasks-done/002-T11-T11.md
- specs/483-process-ident-format/archive/tasks-done/006-T15-T15.md
- specs/484-docs-dev-cleanup/archive/tasks-done/001-T01-T38.md
- git show -s 8d67030916 (461 T148's commit message: the git forms seen)
- git show -s 7dde64a441 (461 T203's commit message: the conditional part not built)
- git show -s b8b3f69a8d (461 T260's commit message: shell writes, git discards, the log rule)
- git show -s 6ce607987d (462 T626's commit message: file-staged commits only the coordinator's own files)
- git show -s b098f0c09b (470 T13's commit message: the unbriefed subagent's edit)
- git show -s 65eff3db3f (470 T102's commit message: the scratchpad Read)
- git show -s f6fd10bb69 (477 T273's commit message: the small doc edit route)
- docs/process/COORDINATOR_ONLY_ORCHESTRATES/CLAUDE.md (read only to word the questions with today's rule names)
- docs/process/COORDINATOR_ONLY_ORCHESTRATES/ident.json (read only to word the questions)

## Q1
question: The guard judges only the main session (`main_session_alone`), passes every rule in a tree with no builder pool (`pool_required`), and keeps the carry rule (`carries`) in the hook rather than in the gate's own carry beside `LAND_HERE_OK`. Why each of these three choices?
answer: (1) A subagent is who the work is handed to, so its calls pass; the hook tells the main session by the payload's missing `agent_id`, the same test the pool-idle and context-cap guards use (a session the lane's runner started passes too, 468 T81). (2) A session with no builders has nobody to hand the work to ("a one-turn edit is the session's own"); pool-idle draws the same line - a deviation the first build added to the task line. (3) Only a hook's payload can tell the main session from a subagent; the gate's carry cannot, so the carry rule had to live in the hook.
source: 461 T129's plan section, "DEVIATIONS from the task line" (specs/461-landing-lane/archive/plan-done/011-T101-T147.md); 461 T129's task line (specs/461-landing-lane/archive/tasks-done/002-T60-T152.md); 468 T81's task line

## Q2
question: Should the coordinator guard see a git write of a held file (git apply, checkout <rev> -- <path>, restore, cherry-pick, merge, stash pop, pull, reset and the like)? This was decided one way at the first build and then reopened - give both rulings, what was weighed, and what is still unseen.
answer: First build (461 T129): the git forms were NOT seen, the limit recorded plainly. The replay of 2026-11-28 missed 1 of 817 main-session calls (a git apply of 462's plan.md). Seeing only git apply and checkout <rev> -- <path> (whose paths are in the command or a patch file) was priced and turned down: cherry-pick, merge and stash pop name their paths only in git's objects, so git would have to run inside the hook on each call, and a reader that sees two git forms of six reads as one that sees them all. Reopened as 461 T148 ("see them all or none"), which chose to see them all, since the measured 37 merges and 4 single-file writes were the case. checkout, restore, apply's patch and stash pop are read by the files they name; merge or cherry-pick with a revision operand in the tree is a carry asking `CARRY_HERE_OK`; stash pop|apply is held as a write of the whole tree, because reading the stash's files would need git in the hook. 461 T203 built the remaining forms (pull, reset, revert, clean, whole-tree checkout, a patch on stdin) only IF one had written a held file: a replay of 506 Bash calls found none, so they stay unbuilt and documented. Separately, an arbiter-asked case (a same-call `git diff -- <files> > p; git apply p` of a free file) was made to pass, read by the diff's files, while the held-file shape stays refused. Still unseen: a write a program makes inside itself (make, a script run by name, a formatter, a patch on stdin).
source: 461 T129's plan section, "BASH WRITES SEEN" and "Found and left?" (specs/461-landing-lane/archive/plan-done/011-T101-T147.md); 461 T148 task line and commit 8d67030916; 461 T203 task line and commit 7dde64a441

## Q3
question: Why may the coordinating session make a small Edit of a .md doc itself, with no task or builder (`small_doc_edits`)? What was weighed, and why are the limits shaped as they are (which tool, how small)?
answer: The GM, 2026-12-09, after 477 T272 sent a three-line CLAUDE.md note through a whole builder task: that is a LOT of overhead; with so many markdown files, tweaking wording without a full task matters; "how do we enforce the correct behavior for this kind of small write". Weighed: a builder task per doc tweak (the overhead), the escape `COORDINATOR_EDIT_OK` (each use counts as the guard failing, and it was already running past twice a day), or letting a small Edit through. Taken: the small Edit, filed by `make file-staged MSG= FILES=` (the existing DIRECT route onto staging, nothing new in the gate). Only the Edit tool can pass, because only it states old and new text, so "small" can be judged; a Write or shell write of a doc is refused and told the Edit route first, then a builder. Small = `SMALL_LINES` 6 and `SMALL_BYTES` 1,200 a side, both GUESS knobs (the live case was 3 lines on an anchor, 4 lines; 1,200 bytes is about six wrapped lines, so a one-line paragraph is not small). replace_all is refused as a sweep. Not a quotation, not a generated file, not a pool map's notes (engine input) or a test fixture; a .md under rust/ or scripts/ counts as a doc; spec.md and plan.md stay with `spec_and_plan_writes`.
source: 477 T273's task line (specs/477-lane-builder-followups/archive/tasks-done/083-T273-T273.md); 477 request.md, "The GM, 2026-12-09 ~11:0Z"; commit f6fd10bb69's Decisions

## Q4
question: The small doc edit's quotation bar was changed after it first landed. When it was built, was an edit that ADDS a quotation allowed? What happened to that ruling, what fix did the review finding propose, and what was built instead, and why?
answer: 477 T273 first decided "Adding a quotation passes", and judged a quotation changed only from the Edit's two strings, line by line. The tier review's finding f427 (477 T306) showed three slip-throughs: a fragment of a `>` line without its `>`, a fragment of a quoted span without its marks, and a span wrapped over two lines. T306 WITHDREW "Adding a quotation passes". f427's proposed fix was to refuse wherever old_string overlaps a quotation; the plan took a different form: compare the whole file's quotations before and after the Edit's one replacement, refusing where one is missing ("changes a quotation") or new ("adds a quotation"). The reason: overlap would also refuse an edit that leaves every quotation's words whole (for example, one taking a closing mark into its span), which T273 lets pass; the before-and-after comparison catches every f427 case (5 of 5 and 3 of 3 red first), plus marks being re-paired. A quoted span pairs only within its paragraph, so a stray mark (5" of rain) cannot bar every edit for pages. Later, 477 T334 stopped counting quotes inside fenced code blocks and inline code as quotations: a doc holding quoted shell commands or JSON was refused, against the GM's ask. `>` blockquotes and the SOURCE/GM-NOTES markers stay refused.
source: 477 T306's task line and plan section (specs/477-lane-builder-followups/archive/plan-done/080-T306-T306.md) and its plan-review.json verdict; 477 T334's task line and plan section (archive/plan-done/089-T334-T334.md); commit f6fd10bb69

## Q5
question: The guard was first built to refuse only spec/plan writes, code under rust/ and scripts/, and carries. Why does it now refuse the main session's write of every file but its own few (`other_writes`), and scripts over the logs (`log_scripts`)? And how did shell writes come under the same list?
answer: The GM, 2026-11-30, still saw "lots and lots of activity and diffs" in a session meant only to orchestrate and talk to him. That morning the session had written dev/audits/lane-end-carry-tries.md itself and computed task-time and lint figures by hand. 461 T255 refused its Write/Edit of anything but specs/*/tasks.md, request.md, the reviewer notes and the ledger (a doc, source or audit entry goes to a builder). A Bash script over the event, pool or lane logs longer than a one-line read now points at a measurement brief or a sonnet read agent. Each of the session's hand fixes of tooling gaps names the task that automates it. 461 T260 then closed the gap that a heredoc or redirect passed where the Edit tool was refused: shell writes take the same allow-list (a replay of 9,090 Bash calls: 157 newly refused writes). A one-line log read is free wherever it sits: one pipeline of at most two commands, with no loop and no interpreter. That cut log-script refusals from 373 to 259. Later the kept list grew (479 T02/T17/T18: the coverage ledger and coverage-rulings.jsonl).
source: 461 T255's task line (specs/461-landing-lane/archive/tasks-done/111-T255-T255.md); 461 T260's task line and commit b8b3f69a8d; 479 T17 and T18 task lines (specs/479-process-idents/tasks-done.md)

## Q6
question: Should a git discard (for example `git checkout HEAD -- <file>`) by the main session of a file outside its kept list be refused like any other write of it?
answer: No - a discard of such a file stays free. It brings in no text the session wrote. The replay showed the discards (of guard-messages.tsv and arbiter.jsonl) were housekeeping after a make target's stray rewrite, and refusing them would only teach the escape. What IS refused: a revision's text, a conflict side (--ours/--theirs/-m) or a patch of such a file. Discards of spec and code files stay refused, as 461 T148 made them.
source: 461 T260's commit b8b3f69a8d, Decisions (task line: specs/461-landing-lane/archive/tasks-done/122-T260-T260.md)

## Q7
question: Why did the first spec-amendment agent only draft (the session running the review rounds), and what replaced that arrangement?
answer: At 461 T129 the agent (spec-amend) was the DRAFTER only, because a subagent cannot dispatch: the session dispatched spec-fidelity and sent each verdict back to the same agent, which applied it, and the task line was amended to say so. The GM, 2026-11-30, still saw a lot of chatter in the session about specs and agents waiting, and 464 T84 found that T129's guard refused the session's edits but not the loop's six turns per review. So an agent was built that runs an amendment from draft to FAITHFUL (spec-amend -> spec-fidelity -> apply -> spec-fidelity-verify -> the ledger rows, the task line aligned), and another runs a batch's tier review or fix-up check. Each returns one line, and the session dispatches each loop once.
source: 461 T129's task line and plan deviations (specs/461-landing-lane/archive/plan-done/011-T101-T147.md); 464 T84's task line (specs/464-develop-to-main-tier/archive/tasks-done/003-T44-T125.md)

## Q8
question: How is an ad-hoc subagent kept from building in the coordinator's tree without a builder brief (`unbriefed_edits`)? Which of the options weighed was taken, and what passes it?
answer: A builder briefed by hand, with no STOP POINT line and no pool tree, still wrote in the session's tree: of 357 ad-hoc dispatches over 2026-11-20..27 that wrote source naming no pool tree, the STOP POINT rule refused 23 and missed 334. Weighed (470 T13): an Agent dispatch judged at its first Edit/Write by context-cap's dispatch record, or the tree's own edits refused to a subagent with no marker. Taken: the second, built into the coordinator guard, where the tree's held files are already defined. The marker is the BUILDER-BRIEF line, read from the subagent's own transcript's first row. Only the Edit, Write and NotebookEdit tools are judged (not a subagent's shell writes; the gap is written down). Passed without judgment: a defined agent (spec-amend writes specs there by design), a subagent whose brief cannot be read ("a guard that cannot see does not guess"), a tree with no pool, and a session the lane's runner started. Escapes: `BUILDER_BRIEF_OK` in the dispatch, or a live `COORDINATOR_EDIT_OK` permit. The refusal tells the subagent to stop and report, since only the session can re-dispatch.
source: 470 T13's task line (specs/470-builder-throughput/tasks-done.md) and commit b098f0c09b's Decisions

## Q9
question: The Edit and Write tools' escape is a time-limited permit (`edit_permit`), and `COORDINATOR_EDIT_OK` and `CARRY_HERE_OK` do not cover each other (`escapes_separate`). Why each, and what was weighed for repairing a conflict left by a carry?
answer: The Edit and Write tools carry no command to put a token in (a token in the edited text would stay in the file). So the token stated in any Bash command (`COORDINATOR_EDIT_OK="<reason>" true`) opens a permit for `PERMIT_SECONDS` = 600, a GUESS knob (make phase-read's window), per tree and any held file; a mere mention of the token (quoted in a note, a search) opens nothing, because this escape outlives its command. On 2026-11-28 all 10 plan.md refusals and 2 code ones were repairs of a conflict after a carry. Weighed: one reason covering both escapes. Turned down: those repairs were shell writes (Python stripping markers), which the Edit tool's permit does not cover, so it would need a second permit store read on every shell write. Stating the second reason is the simpler sound form, and it is counted on its own in the guard log. The scratchpad-read permit (`SCRATCH_READ_OK`, 470 T102) likewise has its own store, so neither permit opens the other.
source: 461 T129's plan section, the escapes and "WHAT THE CLOSING HALF SETTLED" (a) (specs/461-landing-lane/archive/plan-done/011-T101-T147.md); 470 T102's commit 65eff3db3f

## Q10
question: Why is the coordinating session refused the Read tool on a scratchpad file (`scratchpad_reads`), and why does the rule not reach subagents or only the session's own scratchpad?
answer: A file read with the Read tool is re-attached whole after every compaction: on 2026-12-04 four stale scratchpad files (20,886 bytes: two morning-report drafts, the 12-03 handover, an old brief) came back into the coordinator's context a day after being read. cat, sed -n or grep through Bash is not re-attached, and the refusal names the exact command. It is rule (g) of the coordinator guard, reusing that guard's test of who the coordinator is. Subagents pass because builders read their brief files with Read by design and end at their report, never living through compactions. Any Claude scratchpad is covered, not only the session's own, because a handover is often an earlier session's. Escape: `SCRATCH_READ_OK`, a ten-minute permit.
source: 470 T102's task line (specs/470-builder-throughput/tasks-done.md) and commit 65eff3db3f

## Q11
question: What reopens this decision, why are its thresholds not counts per day or week, and what did the escape count of 2026-12-09 show?
answer: The thresholds were first the escapes used as routine (three a day, a GUESS from the guard's audit) and the amendment agent taking more review rounds than the session's own (a median above five a week); 477 T273's line also noted the escape counting as the guard failing past twice a day. The GM, 2026-12-11: "Surely this kind of threshold should be about the percentage of tasks rather than the number of hours or calendar days." Restated (483 T15, plan D12): the escapes recorded over the last 50 landed tasks above 10% of those tasks, or over a quarter of the agent's last 20 amendments taking more than five review rounds - each N and share a GUESS. The 2026-12-09 run counted 476 escapes since 2026-11-28 (253 coordinator-edit-ok, 181 carry-here-ok), about 40 a day against the old three. It was indexed but NOT weighed: 483 T10 is open to weigh it (the threshold, the escapes' causes - the 2026-11-28 bypass's carries among them - or the rule) at the guard's next audit.
source: 483 request.md, the GM 2026-12-11 (specs/483-process-ident-format/request.md); plan D12 (specs/483-process-ident-format/plan.md); pilot.md's note on the thresholds; 483 T10 (specs/483-process-ident-format/tasks.md); 477 T273's task line

## Q12
question: A tooling fix is needed in code, and a round-arbiter ruling tells the coordinating session to make it itself. Does the session write and land the code? Give the case where it was told to, and what it did.
answer: No: code goes to a builder. The ruling ask:lane-ejects-develop-ticks says why: the coordinator's tree has no hand-in route for code, and `COORDINATOR_EDIT_OK` would let the session write the code but not land it, so it is filed with make task-add, briefed to one builder (make builder-brief) and handed in with make builder-done. When ask:pre-review-switch-blocks-old-ticks (process-fault) did tell the session to make the fix itself, so the fix would not wait in a blocked queue, the session filed it instead as builder task 477 T309, settled with ARBITER_FIX and briefed first when a tree freed. Its reasons: the brief line records no tier; the fix spans the task and plan crates with new code owing its tests; every develop-based handout was blocked by main repair r430 in any case; and a builder briefed now works at review-tier builder, so its own tick is not held by the clause it fixes.
source: specs/477-lane-builder-followups/arbiter.jsonl, rulings ask:lane-ejects-develop-ticks and ask:pre-review-switch-blocks-old-ticks; 477 request.md, the session's note of 2026-12-09 ~15:0Z

## Q13
question: make file-staged once swept a dispatched agent's half-written spec into the coordinator's commit. What was chosen - commit only the coordinator's own files, or refuse while an agent's edits stand - and why? And why is the kept-files list held in one shared place?
answer: On 2026-12-01 a dispatched spec-amend's half-written draft of 346's spec was swept into 'shakedown baseline' and fast-forwarded to main. Taken (462 T626): file-staged commits only the coordinator's own files and the paths FILES names, and leaves another agent's draft alone and names it. Refusing while an agent's edits stand was turned down because it would hold the coordinator's filings, and every builder handout behind them, for the whole of a spec-amend's run. The kept list moved to one shared library list (l7r_shared::coordinator) that the guard (adding .git) and file-staged both read, so they cannot drift.
source: 462 T626's task line (specs/462-efficiency-backlog/tasks-done.md) and commit 6ce607987d's Decisions

## Q14
question: Should COORDINATOR_ONLY_ORCHESTRATES be folded into one "who may write where" decision with the make-only and builder-tree guards, or stand on its own?
answer: The grouping the GM approved (481 spec FR-003) says the coordinator-edit, make-only and builder-tree guards all serve "who may write where". The count first gave them three separate idents with no recorded reason, and tier-review finding f354 (481 T20) ruled that a departure: the three rows come to one "who may write where" ident (WHO_MAY_WRITE_WHERE; 481 T10 folded row 05:14 into it, cited in coordinator_hooks.rs). Each may also keep its narrower ident, as FR-003 allows ("one guard can serve two"), which is how COORDINATOR_ONLY_ORCHESTRATES stands beside it. A builder who finds the three are not one decision brings that to the coordinating session as an EXCEPTION for spec-fidelity, rather than recording it and going on.
source: 481 T20's task line (specs/481-guard-process-idents/archive/tasks-done/004-T20-T20.md); 481 T10's task line (archive/tasks-done/007-T10-T10.md)
