# The hand-edit checklist - v1 (2026-12-24)
<!-- PROCESS: NONE -->

Load this file when: fixing something by hand, on the expedited route, with no builder and no plan section. A hand edit meets none of
`approach-checklist.md`'s questions, which a task answers in its plan; these stand in their place. The GM asked for it on 2026-12-24
(RN-260). Answer each in a line before the first edit; the fix is not filed without the answers.

1. **What should this take?** The bare work timed alone, or its operations counted. Say how far above that it stands today. More than
   ten times above when the fix is done is not done: say so, and say what is left (RN-258).
2. **What is the cause, and how is it known?** A measurement or the line of code. A suspect is named a suspect.
3. **Does it hide the fault?** A limit raised, a check that goes on unanswered, a retry, a message silenced: stop, and look for why the
   thing is slow or failing. What cannot be answered in its time stops with an error (RN-257).
<!-- PROCESS: WORK_COMPARED_WITH_DEVELOP.base_from_helper -->
4. **Which standing rules does this code break already?** At the least: work is compared with develop or staging, never with main; a tool
   is compiled in one place, for develop, and everyone runs that copy; nothing waits on main or on a quiet machine.
5. **Where else is the same thing done?** Search for every other place before the first edit, and list them. Each is mended in this fix or
   filed as a task in the same turn; none is left for somebody to find.
6. **Does an exception to a rule stay, or come in?** Written in a comment is not agreed. Either the exception goes, or the GM is told of
   it, with the reason and what it costs, before the fix is filed (RN-259).
7. **Is it still a hand edit?** One cause, small, its covering tests named. What every session runs through (the hooks' launcher, the
   dispatcher, the gate's launcher) has its whole suite run.
8. **Does it move a branch another process is working from?** Pause that process first. On 2026-12-24 develop was moved by hand while a
   batch was in test, and the batch, green, was thrown away.
9. **How will it be seen working?** The figure or the record looked at once it is live, and when. "Filed" is not "fixed": the early
   conflict check was called live for 13 hours in which it gave up on 131 of its asks.
