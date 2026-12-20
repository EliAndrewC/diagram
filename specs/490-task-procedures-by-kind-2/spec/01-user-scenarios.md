# 490 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar.

### User Story 1 - A kind of task and its procedure (Priority: P1)

A kind of task defines its own procedure of three parts: an opening check, a working checklist with the pitfall each step avoids,
and a close-out. A task of no named kind runs today's procedure. The GM's proposal of 2026-12-12 (485's request.md, its first
quotation, cited here as "the proposal"): each kind its own check at the beginning, "which by default is the plan review", and its
own close-out, "instead of the validation at the end, we have different categories of tasks having their own way of being closed
out".

**Acceptance Scenarios**:

1. Each kind's procedure is written in one place, one file a kind (485's choice; where is the plan's), in three parts: the opening
   check; the working checklist, its steps in order, each with the pitfall it avoids beside it; and the close-out, naming what
   runs and what result closes the task.
2. A task of no named kind, or of a kind with no procedure yet, runs the default, today's procedure unchanged: the plan section and
   its Approach block, `make decide`, the plan review, the tick's and the push's hold (`PLAN_REVIEWED_BEFORE_TICK`) and today's
   close, the claims triage among it.
3. A task carries its kind on its task line and its queue entry (485's choice; how is the plan's), and its builder's brief carries
   its kind's procedure in place of the default's opening steps.
4. EXCEPTION (485's, the session's design under the GM's approval, ruled legitimate by `spec-fidelity` in 485's round 1 of
   2026-12-12; carried here for `spec-fidelity` to rule on again): a kind replaces the default's opening - the plan section,
   `make decide` and the plan review (the GM: "I would be a little surprised if the task itself needs our normal planning and plan
   review and validation", the proposal) - only when its procedure names the close-out that replaces the plan review's judgment.
   Every gate that asks the plan review stops asking it for that kind's tasks, and each but the builder-stop hold asks the named
   close-out instead, recorded as the plan review's verdict is. The gates are found by every caller of `grep -rln
   "plan_verdict\|plan-verdict\|plan_review\|plan_reviewed\|plan decided\|plan_decided" rust scripts Makefile`; whether the
   builder-stop hold asks the close-out (a hold at the hand-in) or the close-out is held at the tick and the push alone is the
   plan's.
5. A kind's close-out replaces the default's close-out, its claims triage included; the lane's mechanical checks (`make quick`, the
   gate) stand for every kind (485's choice, ruled legitimate in 485's round 1).

### User Story 2 - The process-decision conversion kind and its close-out (Priority: P1)

A task rewriting one process decision's directory into the format `docs/process/process-format.md` sets is of the conversion kind
and runs its procedure (the GM, 2026-12-12: "Starting with the process decision conversion kind", 485's request.md, "Approval and
order (2026-12-12)").

**Acceptance Scenarios**:

1. **The opening check**: the task names exactly one decision, and the files it declares are that decision's directory and the
   comment lines citing it, or the check refuses and the task runs the default (485's choice); the builder reads
   `process-format.md` before its first edit. No plan section, `make decide` or plan review is asked.
2. **The working checklist** (its first two steps the session's design under the GM's approval of 2026-12-12, 477 T409 and T410):
   each source read once, with source notes for the fix rounds; the cheap checks (`check process-idents`, md-size) run before
   `make quick`; every reason taken from the source it names, never restated from memory (process-format.md's `reasons_sourced`);
   and the format review's top content rules as pitfalls (the GM, 2026-12-16 ~05:20Z, on the session's proposals, among them that
   one: "Okay sure let's try doing all of that", 485's request.md, "2026-12-16: the format review's rounds, measured; the changes
   and the next five").
3. **The close-out**: the `process-format` agent judges the decision's directory under process-format.md's stopping rule, its
   rulings carried forward between runs and its three-run cap kept (the same proposals, the same words); then the process claims
   triage, kept as 485's choice because the format review never checks that each `PROCESS:` citation in the code still matches
   the rewritten text, which the triage does. No decision quiz is asked: "So presumably we don't need the quiz going forward" (the
   GM, 2026-12-16, 485's request.md, "2026-12-16: the close-out's decision quiz (485 T130)").
4. A task whose change reaches past the decision's directory and its citing comments is not of the conversion kind: it runs the
   default, or is split into a conversion and a default task (485's choice).
5. Conversions run one at a time until the process is nailed down, as the GM judges: "should go 1 at a time until we have the
   process nailed down" (the GM, 2026-12-16 ~12:4xZ, 485's request.md, "2026-12-16: conversions one at a time until the process
   holds"). They are the conversion trials, at most ten, "one at a time with possible fixes in between": "instead of the five that
   we had set aside for this one, it will basically be extended to 10" (the GM, 2026-12-19 ~04:27Z, `request.md`, "2026-12-19: ten
   trials, not five, and two or three good ones in a row before a rollout", cited here as "the trials' words"). His bar: "we
   should achieve 2-3 conversions in a row where afterward there were no obvious problems or improvements afterwards" (~04:45Z,
   the trials' words); the session aims for three, its choice within his two or three. A trial's cost is read against its
   decision's own size, with no fixed bar: "some process decision conversions might be inherently more work" (the same). The
   trials end at that run or at the tenth; the session then presents their numbers to the GM, "in terms of, like, what it spent
   its time and tokens on and turns, and then I'll decide whether to proceed" (the GM, 2026-12-18, request.md, "2026-12-18: the
   conversion trials go first, and the rollout waits for his go"), and he looks at them before he gives or withholds the rollout's
   go-ahead: "I will look at the final thing before giving the go-ahead" (the same). The rollout waits for that: "I still want you
   to stop and wait for my go-ahead before running, like, a big rollout" (the same). Between trials the session may report but
   does not stop for him: "if you do see improvements, then go ahead and make the improvements and then do trial four and so on"
   (the same), his later word than the stop he asked for after the first (485 T138, now 490 T01). While the trials run, a
   conversion trial has the highest priority for a builder: "I want you to prioritize the trial", since "if you give them the
   highest priority, then that will make sure that the trial can proceed without really significantly impacting our other work"
   (the GM, 2026-12-18, the same section); how is the plan's. Trials 1 to 5 are 490's tasks and those from 6 on are filed in 495
   (US6); this scenario and FR-008 hold them all, whichever feature files them.

### User Story 3 - The kinds named, and how they relate to the categories a task carries (Priority: P2)

485's US3, carried: the GM asked whether the existing task categories map onto these procedures, and put working that out inside
the feature (485's request.md, "The GM on the existing task categories (2026-12-12)").

**Acceptance Scenarios**:

1. An initial list of kinds is written beside the procedures: process-decision conversion (US2), verdict-apply (US4), and research,
   implementation, tooling and documentation, the GM's examples ("one way for an implementation task, one way for a tooling task,
   one way for a documentation task, one way for a research task", the proposal), each without a procedure named with "runs the
   default until its amendment".
2. Beside it, a reading of how the kinds relate to the change kind a task line carries (`[kind: local/tooling]`) and the builder
   brief's KIND, with the case behind each answer. The GM's answer of 2026-12-12 on nesting (485's request.md, "The GM on nesting
   procedures under categories"): "I think that one should probably be a subset of the other".
3. The list and the reading go to the GM as a question, his answer filed in request.md; his final grouping is not a condition of
   this feature's close ("even if we don't have to nail down the final list or groupings right away", 485's request.md, "The GM on
   the existing task categories (2026-12-12)").

### User Story 4 - The verdict-apply kind (Priority: P2)

The format fix round's apply step - applying a `process-format` verdict's findings to the decision's directory - is a kind of its
own under US1 (485 T132, the session's filing; the GM, 2026-12-16 05:04Z, asking of it: "the format fix thing you're filing fits
into our general approach for different types of tasks getting different processes, right?", 485's request.md, "2026-12-16: the
format fix round as a task kind (485 T132)"). The kind's step is run by the `verdict-apply` agent, which the saved close-out
workflow dispatches on a format verdict, and nothing is filed or briefed (485 T132); the moved tasks that change it (485 T146 among
them) amend it.

**Acceptance Scenarios**:

1. The verdict-apply kind's procedure is written as US1 scenario 1 sets, in one file, three parts.
2. A conversion's format fix round is applied under this kind by the `verdict-apply` agent the close-out dispatches; no
   verdict-apply task is filed (485 T132).

### User Story 5 - The scripted close-out (Priority: P2)

The conversion's close-out sequence runs as a script, not as an agent's turns: the GM, answering the session's offer to script it
in place of the close-out-cycle agent, "scripting the close-out sequence since making things mechanical is almost always a win"
(2026-12-16, 485's request.md, "2026-12-16, the GM (on the close-out cost measurement)").

**Acceptance Scenarios**:

1. The script runs US2 scenario 3's close-out in its order, in place of the close-out-cycle agent's turns; the `process-format`
   agent still judges (US2 scenario 3).

### User Story 6 - 490 under the cap (Priority: P1)

490 receives 485's open tasks at 489's move, filled to at most 50 tasks (489 FR-011; 50 is 489's GUESS), the rest going to a
further successor 489's move claims, whose spec is drafted as this one is. 490 then files its own tasks until its 99th; its 100th
is refused as any feature's is (489 FR-001), and new work in its scope goes to 495, its successor. At its cap 490 is left open,
not closed. The GM, 2026-12-19, on the session's plan to close 490 at its cap and move its open tasks to 495: "When we reach a 100
task limit, I didn't think that we had to close the previous task. I thought that we just had to stop adding tasks to it and then
open a new task in order to file the overflow features there. But it sounds like we actually close out the existing task. That
seems unnecessarily complicated." and, of the close-out by hand of "one very large feature that had over 700 tasks in it",
"that was meant to be a one-time thing, not the general process going forward" (494's request.md, its part
`specs/494-lane-builder-followups-5/request/03-2026-12-17-a-hook-never-compiles-the.md`, "2026-12-19: a feature at its task cap
is left open, not closed", cited here as "the cap ruling"). Read by the session as (the cap ruling's own reading, which 494 T99
carried into `make task-add`'s cap refusal and 499 T18 into this spec): 490 takes no more tasks, 495 takes the new ones, 490
closes when its own tasks are done, those 489's move brought from 485 among them, and none of its tasks is moved. This sets aside
the route this story took before, the first and preferred of 489 FR-013's ("I think that we should close out the feature entirely
as a preference", the request), as the audit `docs/process/audits/feature-task-cap.md` sets aside 489 FR-013's preference. This
feature builds none of the move or the cap.

**Acceptance Scenarios**:

1. **Given** the move done, **When** a moved task is started, ticked or pushed by its old reference (`485 T<n>`), **Then** it acts
   on the task in 490 (489 FR-005).
2. **Given** 490 at its cap with tasks open, **When** a task in its scope is filed in 490, **Then** `make task-add` refuses it and
   names 495 (489 FR-001, 494 T99); 490 stays Open, its open tasks stay in it under their own ids, and it is closed once none is
   open (the cap ruling, as the session reads it).

### Edge Cases

- A moved task line citing 485's spec by id (485's T05: "spec US3, FR-007, SC-005"): the id names the same requirement here.
- A moved task waiting on one of 485's done tasks, or citing one by number in prose (485 T130): 489's to resolve (489's Edge Cases).
- A task filed with a kind that has no procedure yet runs the default (US1 scenario 2).
- A conversion whose `process-format` third run still finds old text goes to the round arbiter as the stopping rule says; the
  arbiter's ruling binds, and no plan review is asked in its place.
- 490 at 99 tasks with tasks still open: left Open, filing nothing more; its open tasks are done in 490, never moved (US6).
