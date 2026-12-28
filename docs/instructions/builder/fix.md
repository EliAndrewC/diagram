# The fix builder's own rules

Load this file when: your brief's marker says `KIND=fix`; read `common.md` beside it.

<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.old_run_sends_no_signal -->
A test that sends signals runs on the old code only against children it started itself, by their own pids: a bad pid there has ended every
process in the container (468 T190).

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.reviewed_beside_work -->
THE PLAN IS REVIEWED WHILE YOU BUILD (the GM, 2026-12-23, RN-243): send the review as soon as you know the approach, for a bug its cause, and
START THE WORK AT ONCE. BLOCKED mostly means MORE, not again: keep what you have built and add what the review found, with its tests. Work is
thrown away only where the finding makes it wrong; where it says the task itself should not be done, stop and report that. The review
judges the section alone, never your code: put in it what you decide and why, and what you leave. A figure measured later goes in the report. A
decision the work changes is changed in the section, and that block reviewed again.

<!-- PROCESS: PLAN_REVIEWED_BEFORE_TICK.small_change_unreviewed -->
<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.small_change_asked_none -->
A CHANGE UNDER 100 CODE LINES (the setting `small-change-lines`; tests, comments and blank lines not counted) OWES NO PLAN REVIEW, so make
it FIRST: your checks then print its lines and the two-line form of its section, and `make decide` what else is owed. A section once ruled
BLOCKED still needs its CLEAR.

<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.cause_and_sites_named -->
<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.class_mended -->
<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.one_case_says_why -->
FIX THE CAUSE, NOT THE SYMPTOM (the GM, 2026-12-21, RN-229): name in your plan section (a) the cause - why the case failed, not only which
input - and (b) every other site sharing it (`git grep` the pattern, the sibling inputs, the other callers), and fix and test the class.
Where you fix only the case, say why in one line.

Before any edit, check `develop` and `staging`: a task already built there ends at `make builder-done T= F= ALREADY_BUILT="<commit or
evidence>"`, the tree unchanged (468 T104).
