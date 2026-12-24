sources:
- /diagram/.git/l7r-decision-quiz/COORDINATOR_ONLY_ORCHESTRATES/writer/bundle.md
- /diagram/.git/l7r-decision-quiz/COORDINATOR_ONLY_ORCHESTRATES/writer/refs.json
- rust/guard/session/src/guards/coordinator_hooks.rs
- rust/guard/session/src/guards/coordinator_hooks/doc.rs
- rust/guard/session/src/guards/coordinator_hooks/archive_merge.rs
- rust/guard/session/src/guards/coordinator_hooks/logs.rs
- rust/guard/session/src/guards/coordinator_hooks/scratch.rs
- rust/guard/session/src/guards/coordinator_hooks/unbriefed.rs
- rust/guard/shared/paths/src/coordinator.rs
- rust/guard/shared/tree_walk/src/tree/written.rs
- rust/guard/shared/lane/src/lane_wake/agent.rs
- rust/gate/crates/land_filing/src/file_staged.rs
- rust/gate/crates/land_filing/src/file_staged/archive_stop.rs
- .claude/agents/spec-cycle.md
- docs/process/audits/coordinator-guard.md
- specs/477-lane-builder-followups/archive/tasks-done/083-T273-T273.md
- specs/477-lane-builder-followups/archive/tasks-done/273-T451-T451.md
- specs/477-lane-builder-followups/archive/tasks-done/074-T272-T272.md
- specs/477-lane-builder-followups/archive/tasks-done/132-T306-T306.md
- specs/477-lane-builder-followups/archive/tasks-done/141-T334-T334.md
- specs/477-lane-builder-followups/archive/tasks-done/120-T329-T329.md
- specs/477-lane-builder-followups/archive/tasks-done/124-T238-T238.md
- specs/477-lane-builder-followups/archive/tasks-done/139-T324-T324.md
- specs/481-guard-process-idents/archive/tasks-done/004-T20-T20.md
- specs/481-guard-process-idents/archive/tasks-done/007-T10-T10.md
- specs/483-process-ident-format/archive/tasks-done/001-T01-T11.md
- specs/483-process-ident-format/archive/tasks-done/010-T25-T25.md
- specs/483-process-ident-format/archive/tasks-done/044-T57-T57.md
- specs/483-process-ident-format/archive/tasks-done/046-T58-T58.md
- specs/483-process-ident-format/tasks.md
- specs/485-task-procedures-by-kind/archive/tasks-done/026-T46-T46.md
- specs/485-task-procedures-by-kind/archive/tasks-done/030-T48-T48.md
- specs/485-task-procedures-by-kind/tasks.md
- specs/483-process-ident-format/request.md
- specs/483-process-ident-format/request/01-the-question-2026-12-07.md
- specs/483-process-ident-format/request/03-the-gm-s-second-review-of-the-pilot-2026.md
- specs/477-lane-builder-followups/arbiter.jsonl
- specs/483-process-ident-format/arbiter.jsonl
- specs/485-task-procedures-by-kind/arbiter.jsonl
- specs/461-landing-lane/archive/tasks-done/002-T60-T152.md
- specs/461-landing-lane/archive/tasks-done/035-T148-T148.md
- specs/461-landing-lane/archive/tasks-done/100-T203-T203.md
- specs/461-landing-lane/archive/tasks-done/115-T254-T254.md
- specs/461-landing-lane/archive/tasks-done/111-T255-T255.md
- specs/461-landing-lane/archive/tasks-done/122-T260-T260.md
- specs/461-landing-lane/archive/tasks-done/123-T265-T265.md
- specs/464-develop-to-main-tier/archive/tasks-done/003-T44-T125.md
- specs/464-develop-to-main-tier/archive/tasks-done/037-T130-T130.md
- specs/468-landing-lane-pipeline/archive/tasks-done/004-T77-T90.md
- specs/470-builder-throughput/tasks-done.md
- specs/479-process-idents/tasks-done.md
- rust/guard/session/src/guards/coordinator_hooks/tests.rs
- specs/461-landing-lane/archive/plan-done/011-T101-T147.md
- specs/470-builder-throughput/plan-done.md

## Q1
kind: scenario
question: The coordinating (main) session, in a clone with a builder pool, is partway through a `git merge` in its own tree (MERGE_HEAD is set) that conflicted on `specs/477-lane-builder-followups/archive/tasks-done/083-T273-T273.md`. A minute ago it ran `COORDINATOR_EDIT_OK="repair merge conflict" true`, so an edit permit is live. It now uses the Edit tool on that archive file to resolve the conflict markers. What does the guard do, and what should the session do instead?
answer: The Edit is refused. A write under `specs/<feature>/archive/` while a merge is in progress in the coordinator's tree is refused ahead of every escape: the small-doc pass and the live COORDINATOR_EDIT_OK permit do not open it (no escape passes it). The route is `git merge --abort`, then `make archive-split F=477`, which writes the archive's parts and index.json whole; the archive is never merged by hand. (Why: on 2026-12-12 the session's hand merges of 477's archive renumbered parts, left an index.json that was not JSON in a merge base, and with a fast-forward filing stopped the correctness runner twice.)
source: rust/guard/session/src/guards/coordinator_hooks.rs line 394 (archive_merge::refusal checked before the doc pass at 403 and the permit after it) and rust/guard/session/src/guards/coordinator_hooks/archive_merge.rs line 24 (the MERGE_HEAD test); task 477 T451 (specs/477-lane-builder-followups/archive/tasks-done/273-T451-T451.md)

## Q2
kind: scenario
question: The main session of a clone with a builder pool wants to fix a two-word typo in `specs/483-process-ident-format/plan/decisions-01-d1-to-d10.md` (a rolled-over part of the plan). It uses the Edit tool, a two-line change with no quotation, no permit live. Does the small-doc-edit pass let it through? If not, what route does the refusal name?
answer: No. A plan's rolled-over part under `specs/<feature>/plan/*.md` is held as plan.md is, by the spec_and_plan_writes rule (477 T329), and the small doc edit is never tried for that rule: spec.md and plan.md are the feature's contract, judged by spec-fidelity. The Edit is refused, naming the ONE background dispatch of the `spec-cycle` agent (TREE=, FEATURE=, WHAT=, HEADING=), which runs spec-amend and spec-fidelity to FAITHFUL. The only other way through is the COORDINATOR_EDIT_OK permit, a reason of two words or more, whose stated case is repairing a conflict the session's own CARRY_HERE_OK carry left.
source: rust/guard/session/src/guards/coordinator_hooks.rs line 135 (a plan/ part held as Rule::Spec) and line 400 (the doc pass only where rule != Rule::Spec), the refusal's Spec arm in `refusal`; rust/guard/session/src/guards/coordinator_hooks/doc.rs header ("A spec's spec.md and plan.md stay rule spec_and_plan_writes's"); tasks 477 T329, 464 T84 (.claude/agents/spec-cycle.md)

## Q3
kind: scenario
question: In the coordinator's clone (pool present) the main session runs `COORDINATOR_EDIT_OK="sync the branch" git merge origin/main` in Bash. The reason has two words or more. Does the edit escape let the merge through?
answer: No. A `git merge <rev>` (or `git cherry-pick <rev>`) in the clone is a hand carry, held by the carries rule, and the two escapes do not cover each other: a COORDINATOR_EDIT_OK reason or permit passes no carry. The edit token opens its permit, then the carry check refuses the command. A carry is a builder's hand-in (`make builder-done`) or the landing lane's; a sync with main is `scripts/sync-with-main.sh sync-in`. Only where neither can, `CARRY_HERE_OK="<why, two words or more>"` in the command passes it, recorded. A `git merge --abort` or `--continue` names no revision and is no carry.
source: rust/guard/session/src/guards/coordinator_hooks.rs line 466 (escape_or_refuse on CARRY_TOKEN, after the edit token's match; the refusal text at line 483), carry_of for merge and cherry-pick; tasks 461 T129 (specs/461-landing-lane/archive/tasks-done/002-T60-T152.md) and 461 T148 (specs/461-landing-lane/archive/tasks-done/035-T148-T148.md)

## Q4
kind: scenario
question: A make target stray-rewrote two files in the coordinator's clone (pool present). The main session runs `git checkout -- docs/records/guard-messages.tsv` and then, separately, `git checkout -- rust/gate/crates/task_brief/src/builder_brief.rs`, no escape in either. What does the guard do with each?
answer: The first passes: it only DISCARDS a file the other_writes rule holds, putting the committed text back (checkout with no revision or HEAD, restore from no source or HEAD), which brings no text the session wrote (git_discards, 461 T260). The second is refused: a discard frees a file only from other_writes, while the code rule (and the spec rule) still hold a discard of a file under rust/ or scripts/ or of spec.md or plan.md, so it is refused naming `make builder-brief`. A checkout of another revision's text (`git checkout staging -- <path>`) or a conflict side is no discard and is judged as a write.
source: rust/guard/session/src/guards/coordinator_hooks.rs lines 182-193 (held_shell: the spec and code rules checked first over every written path, then line 189 `put_back = discards(...)` and line 192 excluding discards only before held_edit); rust/guard/shared/tree_walk/src/tree/written.rs line 360 (discards) and its test a_git_discard_is_told_from_a_git_write_of_other_text; task 461 T260 (specs/461-landing-lane/archive/tasks-done/122-T260-T260.md)
## Q5
kind: scenario
question: The main session (clone with a pool, no permit) wants to reword three lines of `docs/guide/intro.md`, a plain hand-written doc with no quotations. It uses the Write tool to write the whole file with the new text. What happens, and what cheap route does the refusal name?
answer: Refused: a whole-file Write is not a small doc edit, because only the Edit tool states its old and new text for the guard to judge. The refusal names the small edit's route first: the Edit tool, at most 6 lines and 1200 bytes a side, no quotation changed or added, then `make file-staged MSG="<subject>" FILES="docs/guide/intro.md"`, which files it onto staging with no builder or brief; then a builder brief, then the COORDINATOR_EDIT_OK permit. The same small change made with the Edit tool passes, with a notice naming that filing.
source: rust/guard/session/src/guards/coordinator_hooks/doc.rs line 165 (large: a Write is "a whole-file Write") and the Bar::Write arm of `refusal`; rust/guard/session/src/guards/coordinator_hooks.rs line 403 (a small Edit passes with doc::filed); task 477 T273 (specs/477-lane-builder-followups/archive/tasks-done/083-T273-T273.md)
## Q6
kind: scenario
question: The main session of a clone with a pool uses the Read tool on a handover file in a Claude scratchpad (`/tmp/claude-<uid>/<project>/<session>/scratchpad/handover.md`) with an offset and a limit. A builder subagent then reads its brief file in a scratchpad with the Read tool. What does the guard do with each, and what is the main session told?
answer: The main session's Read is refused: a file the Read tool read is re-attached whole after every compaction (2026-12-04: four stale scratchpad files, 20,886 bytes, came back), while a Bash read is a tool result that is not. It is told the Bash read that does the same, here `sed -n '<a>,<b>p' <file>` for the offset and limit (`cat` for a whole file, `grep -n` for a search). Only where the Read tool is needed (an image), `SCRATCH_READ_OK="<two words or more>" true` opens a ten-minute permit kept apart from COORDINATOR_EDIT_OK's. The builder's Read passes: a subagent is not held, since a builder reads its brief with Read by design and ends at its report rather than living through compactions.
source: rust/guard/session/src/guards/coordinator_hooks.rs line 386 (return scratch::read for a main-session Read under a scratchpad) and rust/guard/session/src/guards/coordinator_hooks/scratch.rs line 69 (read: the permit, else the refusal at line 82); task 470 T102 (specs/470-builder-throughput/tasks-done.md)

## Q7
kind: history
question: Why is the carries rule (make carry, git merge or cherry-pick in the clone) enforced in a hook rather than in the gate's carry, and why does a clone with no builder pool pass every rule?
answer: Only a hook's payload says whether a call is the main session's (a missing agent_id, as the pool-idle and context-cap guards tell a subagent); the gate's carry cannot tell, so the rule is the hook's, as make land outside the lane needs LAND_HERE_OK. A clone with no pool (or a tree that does not resolve) passes because a session with no builders has nobody to hand the work to; the coordinator's own registry entry is not counted as a pool, while the lane's and correctness tier's trees are. A session started by the lane's runner (468 T81) is not the coordinator either. The GM asked on 2026-12-11 why this "main session alone" behavior had no rule ident; it became main_session_alone and pool_required.
source: rust/guard/session/src/guards/coordinator_hooks.rs header (carries' WHY, WHO IS THE COORDINATOR) and lines 340-381 (main_session_alone and pool_required exits); task 461 T129 (specs/461-landing-lane/archive/tasks-done/002-T60-T152.md), 468 T81 (specs/468-landing-lane-pipeline/archive/tasks-done/004-T77-T90.md); the GM, 2026-12-11, specs/483-process-ident-format/request/03-the-gm-s-second-review-of-the-pilot-2026.md
## Q8
kind: history
question: The two escapes, COORDINATOR_EDIT_OK and CARRY_HERE_OK, do not cover each other, so a session repairing a conflict left by its own escaped carry must state two reasons. Was one reason covering both weighed, and why was it turned down?
answer: Yes. Replaying 2026-11-28, all 10 plan.md refusals and 2 code refusals were repairs of a conflict after a carry in the clone, for which an agent or builder is the wrong route; so the write refusals' escape line names that case instead. One reason for both was weighed and left: those 12 repairs were shell writes (a Python program stripping the markers), which the Edit tool's permit does not cover, so a shared reason would have needed a second permit store. The permit exists at all because the Edit and Write tools carry no command to hold a token, so a reason in any Bash command opens a 600-second (GUESS) permit.
source: rust/guard/session/src/guards/coordinator_hooks.rs, the doc comment of `refusal` (WHAT EACH NAMES, from 461 T129's plan section) and PERMIT_SECONDS; make plan-section F=461 T=T129 item (a)

## Q9
kind: history
question: After 461 T148 made the guard read git's writes, a later task raised reading the rest: `git pull`, `reset`, `revert`, `clean`, a whole-tree checkout, a patch on stdin. Why are those still not read, and what would reopen it?
answer: T148 was to see git's writes of a held file "all or none" (1 miss in 817 replayed calls, a git apply of a plan.md). 461 T203 then counted the remaining forms in the main session's 506 Bash calls after T148 landed (2026-11-30): none wrote a held file, so none is read until one does. It reopens when one of those forms is measured writing a held file.
source: tasks 461 T148 (specs/461-landing-lane/archive/tasks-done/035-T148-T148.md) and 461 T203 (specs/461-landing-lane/archive/tasks-done/100-T203-T203.md); NOT SEEN in the header of rust/guard/session/src/guards/coordinator_hooks.rs
## Q10
kind: history
question: The small doc edit bars changing or adding a quotation. How was that bar first too loose, then too tight, and where does it stand now?
answer: 477 T273 meant to refuse "a quotation of the GM's or a source's words". 477 T306 (tier review finding f427) found the bar read old_string and new_string line by line, so a fragment of a `>` line without its `>`, a fragment inside a quoted span without its marks, or a span wrapped over two lines passed, letting the GM's blockquoted words be rewritten with no builder or review. T306 now matches old_string against the file and finds spans across a paragraph's lines. 477 T334 then found the bar counted quotes inside a fenced code block (a quoted shell command, a JSON string) as quotations, refusing ordinary wording edits against the GM's ask that doc wording tweaks need no task. Now fenced code blocks and inline code spans are not quotations (nor is a straight-quoted value after `=`), while `>` lines and quoted prose spans, wrapped or not, are still refused.
source: tasks 477 T306 (specs/477-lane-builder-followups/archive/tasks-done/132-T306-T306.md) and 477 T334 (specs/477-lane-builder-followups/archive/tasks-done/141-T334-T334.md); rust/guard/session/src/guards/coordinator_hooks/doc.rs header and its quotations comment

## Q11
kind: history
question: Why is a builder briefed by hand (an ad-hoc subagent) caught at its first Edit of the coordinator's tree, rather than by reading its dispatch prompt?
answer: A prompt-reading rule (builder_brief_hooks' STOP POINT line) cannot see a builder that names nothing: of the week's 357 ad-hoc dispatches that wrote source naming no pool tree, it refused 23 and missed 334, and since 2026-12-01 a brief kept in a file hides its STOP POINT line from the prompt. What such a builder does is visible: its Edit, Write or NotebookEdit of a file the other_writes rule holds, refused where its dispatch carries no BUILDER-BRIEF line. Judging the edit, not the dispatch, means a reader is never refused. The escapes are a BUILDER_BRIEF_OK line in the dispatch or a live COORDINATOR_EDIT_OK permit.
source: task 470 T13 (specs/470-builder-throughput/tasks-done.md); rust/guard/session/src/guards/coordinator_hooks/unbriefed.rs header
## Q12
kind: history
question: What would reopen the decision by its own falsifier, and what does the measurement since 2026-11-28 say about it?
answer: The falsifier: escapes (make guard-log GUARD=coordinator) above 10% of the last 50 landed tasks, each escape counted as a task, or over a quarter of the agent's last 20 amendments taking more than five review rounds, each figure a GUESS. These shares replaced the first thresholds (three escapes in a day; a median above five rounds an amendment over a week) under 483 T15, on the GM's ruling of 2026-12-11 that such a threshold is a share of tasks, not of hours or days. 477 T273 cites the escape count as the reason a small doc edit needed its own route rather than COORDINATOR_EDIT_OK. 483 T10 records the 2026-12-09 run: 476 escapes since 2026-11-28 (253 coordinator-edit-ok, 181 carry-here-ok), indexed but unweighed, to be weighed (the threshold, the escapes' causes including the 2026-11-28 bypass's carries, or the rule) at the guard's next audit.
source: docs/process/audits/coordinator-guard.md (the first falsifier and threshold); task 483 T15 (specs/483-process-ident-format/archive/tasks-done/006-T15-T15.md, the shares); task 483 T10 (specs/483-process-ident-format/tasks.md); task 477 T273 (specs/477-lane-builder-followups/archive/tasks-done/083-T273-T273.md); the GM, 2026-12-11, specs/483-process-ident-format/request/03-the-gm-s-second-review-of-the-pilot-2026.md
