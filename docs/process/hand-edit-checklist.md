# The hand-edit checklist - v1 (2026-12-24)
<!-- PROCESS: HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit -->

<!-- PROCESS: EXPEDITE_BYPASSES_FULL_GATE.mends_what_stops_it -->
Load this file when: fixing something by hand, with no builder and no plan section; the fix is filed on `staging` and promoted as any other,
and being made by hand does not send it ahead of its turn. A fix of what stops promotion goes onto `develop` at once, by `make develop-fix`
(`docs/process/EXPEDITE_BYPASSES_FULL_GATE/`). A hand edit meets none of
the questions a task answers in its plan (`approach-checklist.md` for the maps, `tooling-checklist.md` for the tooling); these stand in
their place. The GM asked for it on 2026-12-24
(RN-260). Answer each in a line before the first edit; the fix is not filed without the answers.

<!-- PROCESS: HAND_EDIT_CHECKLIST_ANSWERED.judged_by_what_it_should_take, TIME_THE_GOAL_COUNT_THE_GATE.should_take_worked_out -->
1. **What should this take?** The bare work timed alone, or its operations counted, never the old figure. Say how far above that it stands today, and how
   much of that is the machine's load ([quiet-times.md](quiet-times.md)). Ten
   times or more above when the fix is done is not done: say so, and say what is left (RN-258).
<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.cause_and_sites_named -->
2. **What is the cause, and how is it known?** A measurement or the line of code. A suspect is named a suspect.
<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.limit_not_raised -->
3. **Does it hide the fault?** A limit raised, a check that goes on unanswered, a retry, a message silenced: stop, and look for why the
   thing is slow or failing. What cannot be answered in its time stops with an error (RN-257).
<!-- PROCESS: WORK_COMPARED_WITH_DEVELOP.base_from_helper -->
4. **Which standing rules does this code break already?** At the least: work is compared with develop or staging, never with main; a tool
   is compiled in one place, for develop, and everyone runs that copy; nothing waits on main or on a quiet machine.
<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.cause_and_sites_named -->
<!-- PROCESS: FAULT_FIXED_AT_ITS_CAUSE.class_mended -->
5. **Where else is the same thing done?** Search for every other place before the first edit, and list them. Each is mended in this fix or
   filed as a task in the same turn; none is left for somebody to find.
<!-- PROCESS: HAND_EDIT_CHECKLIST_ANSWERED.kept_exception_told_to_gm -->
6. **Does an exception to a rule stay, or come in?** Written in a comment is not agreed. Either the exception goes, or the GM is told of
   it, with the reason and what it costs, before the fix is filed (RN-259).
<!-- PROCESS: HAND_EDIT_CHECKLIST_ANSWERED.small_or_not_by_hand -->
7. **Is it still a hand edit?** One cause, small, its covering tests named. What every session runs through (the hooks' launcher, the
   dispatcher, the gate's launcher) has its whole suite run. Judge it by the lines it changes and the testing it needs, never by what it
   affects: that decides only how closely the next promotion is watched (RN-248).
<!-- PROCESS: HAND_EDIT_CHECKLIST_ANSWERED.branch_users_paused_first -->
8. **Does it move a branch another process is working from?** Pause that process first. On 2026-12-24 develop was moved by hand while a
   batch was in test, and the batch, green, was thrown away.
<!-- PROCESS: HAND_EDIT_CHECKLIST_ANSWERED.seen_working_live -->
9. **How will it be seen working?** The figure or the record looked at once it is live, and when. "Filed" is not "fixed": the early
   conflict check was called live for 13 hours in which it gave up on 131 of its asks.
   <!-- PROCESS: COORDINATOR_KEPT_AWAKE.mend_owed_till_passed -->
   A mend of a red promotion is owed besides, by `make promotion-mend`, until a batch that holds it has passed.
<!-- PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_asked_too -->
10. **Which rule does it serve, change or add, and what was tried before?** Answer the six questions on a process change of
    [tooling-checklist.md](tooling-checklist.md), a sentence each: the rule, the earlier attempts, why they were not enough and what mends that, the
    three figures, whether the first could look good while the trouble goes on, and which would mean damage that goes on. A fix that
    changes nothing of how our process behaves answers "no rule" and says why.

<!-- PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.hand_fix_answers_kept -->
**Kept**, once the fix is committed: `make hand-fix COMMIT=<commit> ANSWERS=<file>`. Each answer opens its line with its number, `1.` to
`9.`, then `10.1` to `10.6` for the six; `10.1` is written `serves`, `changes` or `adds` with `<IDENT>.<rule>`, or `no rule: <why>`, which
ends them. `make file-staged` stops on a fix with none kept. A reviewer judges the tenth about an hour after the fix has landed.
