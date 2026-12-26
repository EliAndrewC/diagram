# The fix builder's own rules

Load this file when: your brief's marker says `KIND=fix` (a batch gate's repair is briefed as a fix too); read `common.md` beside
it.

`fix` - its own plan section and review first, the work with its tests beside them (at review-tier `builder`; past it, the
`Decisions:` list of `common.md`'s REVIEW TIER in their place). It stops at the FIRST TIER's checks and hands itself in (`common-end.md`).
<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.unseen_fault_shown_first -->
A bug's fix holds a test that reproduces the bug, written and run with the fix. Where you have only read the fault in the
code, not seen it in a log, a transcript or a run, show that test failing on the old code first (`common.md`, Code; 494 T94).
Work that lands NO CODE (documents and records alone) takes a filing checklist in place of the plan review: `make task-add` asked its first three items of a docs task, and `make decide` prints it where the section has none (489 T89); or
the two lines of a small change, below (S2009).

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.reviewed_beside_work -->
THE PLAN IS REVIEWED WHILE YOU BUILD (the GM, 2026-12-23, RN-243): as soon as you know the approach - for a bug, its
cause - write the plan section, run `make decide`, dispatch the review and START THE WORK AT ONCE; do not wait for the reply. Read it
at your next pause (`make wait-reply FORM=plan-review`, which answers at once where the verdict is in). BLOCKED mostly
means MORE, not again: keep what you have built and add what the review found - a part of the line left out, a case or a place not
thought of, an exception with no bound - with its tests. Work is thrown away only where the finding makes it wrong, and where it says
the task itself should not be done, stop and report that. The review judges the section alone, never your code: put in it what you decide and why, and what
you leave; a figure measured later goes in the report, since a decision changed in the section owes its block another review. Where
the work does change a decision, change the section and have that block reviewed. The hand-in still asks for a CLEAR. Where your
brief's STOP POINT puts the section after the work, this order holds. WHY: of 67 reviews in 24 h, 61 were sent after the builder's
checks had run, so a wrong plan was found once it was built, and the builder then sat waiting for the verdict.

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed -->
<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none -->
<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.aims_answered_unreviewed -->
<!-- PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.block_asked, PROCESS_CHANGE_NAMES_ITS_RULE.judged_without_a_plan_review -->
<!-- PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.finished_change_recorded -->
A CHANGE UNDER 100 CODE LINES (the setting `small-change-lines`; tests, comments and blank lines not counted) OWES NO PLAN REVIEW (S1836). Make
it FIRST, since `make decide` counts the tree's diff, then write its section: two lines of their own, a blank line between, and nothing
more but what a process rule adds (below).
`**Small change.** <what changed and why>`
`**Aims.** (1) <is the complaint right> (2) <is the thing counted right, and why so much> (3) <what takes the cause away>`
The stub's Aim list holds the aims' questions, `aim.md` what settles each; the paragraph names what shows it (a log, a test, a path). Delete the
stub's Approach block and its question lists, all but `Questions: Process change`: neither they nor labels are asked (S1912). Run `make decide`;
send no plan review. At 100 lines the hand-in refuses: take the first line out, answer the rest and send the section. A section once ruled
BLOCKED still needs its CLEAR. Under ten lines the report is three lines (S1839).

A SMALL CHANGE TO OUR PROCESS, at any size (529 T05): where the task's field `rule` names a rule, keep `Questions: Process change` and
answer its six; with `none:` it goes too. Write with the change a `PROCESS: <IDENT>.<rule>` line where it is carried, that decision's
`history.md` entry, and its `looks` trigger in `ident.json`. `make decide` says what else is due, a review of the rule alone included. Its
verdict BLOCKED: answer every point at once, since the next round judges those answers alone.

<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.cause_and_sites_named -->
<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.class_mended -->
<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.one_case_says_why -->
FIX THE CAUSE, NOT THE SYMPTOM (the GM, 2026-12-21, RN-229): before the fix, name in your plan section (a) the
cause - why the case failed, not only which input - and (b) every other site sharing that cause (`git grep` the pattern, the sibling
inputs, the other callers), and fix and test the class, not the one case. Where you fix only the case, say why in one line. WHY: the
conversion trials met the same faults again after their fixes landed - procedure-close's scope refusal fixed one input at a time eight
times, a comment-only change compiled as code four times.

Before any edit, check develop: a task already built there ends at `make builder-done T= F= ALREADY_BUILT="<commit or
evidence>"`, the tree unchanged (`common-end.md`, A TASK FOUND ALREADY BUILT; 468 T104).

<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.old_run_sends_no_signal -->
A RUN ON THE OLD CODE THAT SENDS SIGNALS (468 T190; the kept case above) runs its case only with the pids of children its test spawned itself - never a computed,
out-of-range, 0 or 1 pid handed to the old code, which may have no guard: show that red without a send (the old target computation
pulled out as a pure function, its output asserted; or signal 0, which reaches no process), and test the guard on the new code.
WHY: on 2026-12-05 at 14:04:14Z and 14:08:04Z 468 T189's red-first handed the old pre-warm kill 4294967295, which procps-ng's
`/bin/kill` read as -1, and kill(-1, SIGKILL) ended every process in the container, twice. Every send since goes through
`l7r_os::signal` (a pid above 1 or its group, refused otherwise and said once).

A builder whose JOB is the coverage repair of a red batch gate runs `make crate-checks CRATE="<the crates its brief names>"` -
coverage is what it was sent to mend (`common.md`, TWO TIERS). Its hand-in confirms that green of the
crates (516 T01) and wants `make builder-checks` with no `CRATE=` once beside it.

A REPAIR OF A TICKED TASK (an integrate repair whose task's section is archived; 477 T342) writes its OWN section in the open plan,
headed `### T<n> repair r<m> (<why>)`, never an item in the archived one: `make decide` and `make plan-delta` read the open plan
alone, and the plan-round cap counts that heading's rounds from its own first, not the task's settled ones.

A CORRECTNESS-TIER REPAIR (staging -> develop; the REPAIR line names a `check-<n>` batch) mends small things beside its red in its
one commit as a fix-up does (468 T91, the GM 2026-12-03: "Should that also apply for the staging -> develop promotion too?"): a
lint, a format, a comment, a doc line or a small behavior fix the gate's output names in the repair's own files, with its test,
in one pass - filed (`make task-add`, its reason in the title) only where one pass cannot fix it.
