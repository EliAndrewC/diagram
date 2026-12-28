# How a question list is answered

Load this file when: you are about to answer a question list, or you judge someone's answers to one.

The GM signed these rules off on 2026-12-22 (495 T43). They hold for every list in this folder. Each question of a list has two lines:
**SETTLED BY**, the cheap look that answers it in the common case, and **DEEPER WHEN**, what sends you further and how far. They steer
between two ways this goes wrong: every item ticked without a thought, or one item setting off a costly review whose answer was plain
from the start.

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.cheap_look_first -->
1. Do the cheap look first. Write one or two sentences naming what you saw. If that settles it, stop.
   <!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.deeper_for_a_listed_reason -->
2. Go deeper only for a reason the question gives, and only as far as it says. Write down which reason it was.
   <!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.unsettled_is_said -->
3. If the cheap look does not settle it and none of the reasons fits, write "not settled" and what is missing. The reviewer
   decides.
   <!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.agent_only_where_asked -->
4. Start no other agent unless the question says so. Three questions do, each in one narrow case: a hook that protects work from
   being lost ([hooks.md](hooks.md), 7), a comparison that would be costly to undo ([measurements.md](measurements.md), 6), and a
   figure someone is about to act on where a mistake would be costly ([measurements.md](measurements.md), 9).

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.answer_can_be_looked_up -->
An answer has to name something that can be looked up: a decision, a test, a line in a log. "Yes" or "no" alone is not an answer.

<!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.answers_checked -->
<!-- PROCESS: PROCESS_CHANGE_NAMES_ITS_RULE.past_cases_counted -->
In a task's file each question has a place for its answer, and `make plan-section` prints the two lines above under it; of a list nobody has begun
to answer it prints the name alone, the whole with `LISTS=1`. `make decide`
wants the answers due before the work, and the hand-in wants all of them; neither asks any of a change under ten
code lines (S1839), nor more than the three aims, in one paragraph, of one under 100 whose section says `**Small change.**` (S1912). A speed-up of any size is
asked for the sum of what its work should take, in one line where it answers no list (S2303). The
questions on a process change are asked at any size where the task names a rule (529 T05): six, and a seventh where it adds or changes one (S2302). Where a list marks a question `both`,
its second place says what the work showed. A list for a type the work turned out not to be is taken out by a line of its own:
`Questions taken out: Hook - <why>`, the reason naming what shows it, as an answer does.

Whether this is the right amount of care was read from the first tasks' notes on 2026-12-28 (S1092): `docs/process/QUESTIONS_ANSWERED_IN_PROPORTION/history.md`. The notes are asked no more, and a place for one in an older task stays empty.
