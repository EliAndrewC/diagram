# Your review, round 4: the question lists

For the GM (500 T63, 2026-12-22). **You signed all of it off on 2026-12-22** (495 T43), with one rename: "When work resists" is now
"Repeated failure to achieve a goal". The rest of this page is as you read it that day, before you signed.

**What we ask of you:** read [the ten questions for a Changeover](../../../docs/process/question-lists/changeover.md) and say whether they are the right ones. That list is
the only new thing in this round. The questions you have not answered yet are at the end, with our suggestions.

# What changed, and why

| You said | What we did |
|---|---|
| The four shapes are right. | Overhaul, Changeover, Target and Research request are marked approved in [shapes.md](../../../docs/process/question-lists/shapes.md). |
| Write the questions for Changeover. | Drafted: ten questions in the same form as the overhaul's. |

# The new list: Changeover

A changeover replaces the way something works with a new way, while work goes on. The danger is in between: work lost in the move, or
two ways acting at once. Each question comes from something that went wrong, or nearly did, in one of our seven changeovers.

| The question | Where it comes from |
|---|---|
| **Settle the new way** | |
| 1. Does everything the old way does have a place in the new one? | Ten rules about the research record were checked only by the old Python tests. When those were deleted, nothing checked them for more than five weeks, and nobody noticed. |
| 2. Who still reads or writes the old one? | The check that asks for a review of a changed drawing did not know about the new Rust code, so it asked for none. |
| 3. What happens to work already under way? | Builders' work could have been refused or lost when they moved to branches of their own. Found about three hours before the switch. |
| 4. Can both act at once, and if so, which one decides? | Work was put on main by hand while the new landing lane also ran. The lane did not know, and undid 90 files of other work. |
| **Build it** | |
| 5. Has an ordinary day's work been done the new way before the move? | Minutes after the move to the develop branch, the session could no longer file anything. |
| 6. What must be true before the move, who makes it, and how long does work stop? | That move went well, with ten conditions checked and an 8-minute stop. But it was nearly handed to builders, and it was the session's to make. |
| 7. How is the move undone, and until when can it be? | The undo command still printed instructions for an older order of the steps. Caught in time. |
| **Move over** | |
| 8. Did everything arrive, and has real work gone through? | One setting went on pointing at the old copy for about 11 hours, and builds were slow until someone found it. |
| **Delete the old** | |
| 9. What shows that nothing uses the old one? | A folder of 46 entries was deleted after only 44 had been compared with their copies. |
| 10. Is the old one gone, in the code and in what people read? | The develop branch was called done on 6 December. The last of its clean-up still has 26 open tasks. |

**We tried it on standalone tasks (498)**, whose move is still ahead. Seven of the ten could be answered from what that feature already
has. It showed gaps in three others, and a small one in question 10:

- **Trying it first (5).** Each step has a test, but nobody will do a day's work on a copy that has been moved.
- **The day of the move (6).** It is to happen "at a quiet moment", but nothing says what that is, or how long work will stop.
- **Undoing it (7).** Nothing says how, or what would happen to tasks filed after the move.
- **The guidance (10).** New tasks will be filed the new way for a while before the guidance says so.

We have not filed tasks for these. All four can still be settled before the move, and we suggest doing so (question 2 below).

**What it does not prove.** The questions were written from the old mistakes, so they are bound to catch those.

# The four shapes, approved

| Shape | What it is | A real one | Has questions? |
|---|---|---|---|
| **Overhaul** | one change made many times over, too costly to redo | rewriting about 100 process decisions in the new format | [ten](../../../docs/process/question-lists/overhaul.md), a draft |
| **Changeover** | the way something works is replaced by a new way, while work goes on | standalone tasks (498) | [ten](../../../docs/process/question-lists/changeover.md), a draft |
| **Target** | a figure is to be brought to where we want it | fast tests (491) | no, a label only |
| **Research request** | a set of questions about the world, answered for the record | what horses, swords and street food cost (488) | no, its steps are already written down |

A task inherits its feature's shape. The shape's questions are answered once, for the feature, and a task gets at most one or two more
from it. A standalone task has types and no shape.

# How much care an answer gets

Unchanged since round 2, and waiting for your answer.

You named the two ways this goes wrong: every item ticked without a thought, or one item setting off a costly review whose answer
was plain from the start. The two lines are meant to steer between them.

**Your own two examples, as they now stand** for a hook:

| The question | Settled by | Deeper when |
|---|---|---|
| Is it needed at all? | The live decision it enforces, and one line from a quick look at its code saying it does that. | No live decision names it, something else watches for the same thing, or the task is to make it faster. Then read its history and its last 30 days, and stop there. |
| Is a hook the best way? | The decision's own reason for a hook, and whether you agree. | It gives no reason, you do not agree, or a program could do it. Then write down each other way and why not. |

**The rules for whoever answers:**

1. Do the cheap look first. Write one or two sentences naming what you saw. If that settles it, stop.
2. Go deeper only for a reason the question gives, and only as far as it says. Write down which reason it was.
3. If the cheap look does not settle it and none of the reasons fits, write "not settled" and what is missing. The reviewer
   decides.
4. Start no other agent unless the question says so. Three of the 29 questions for hooks, measurements and overhauls do, each in one
   narrow case: a hook that protects work from being lost, a comparison that would be costly to undo, and a figure someone is about to
   act on where a mistake would be costly.

**What keeps it from being ticked through.** An answer has to name something that can be looked up: a decision, a test, a line in
a log. A tool can see that something is named. The plan's reviewer already reads the answers, and would open what one or two of
them name and check that it says what the answer claims. That costs little, and nobody knows beforehand which two.

**What we do not know** is whether this is the right amount of care. The bars marked GUESS, such as "more than ten times a day",
are only that. So we would try it before relying on it:

- For the first twenty tasks (GUESS), note beside each answer whether the cheap look settled it, whether it changed what was done,
  and what the whole list cost.
- Then look. A question always settled the same way that never changes anything is dropped, or made into a tool's check. One that
  often goes deeper and finds nothing gets a stricter line.

Your concern is also in the notes for the process reviewer, for the long run (RN-231).

**Do the cheap looks still catch the old mistakes?** On paper, each list still catches the same four of its five. One hook case
and two measurement cases need the deeper line. That is weak proof, since the lines were written with those cases known.

# How a list would reach a task

Unchanged since round 1, and still not built:

1. When a task is filed, a tool suggests its types from the files, commands and words its line names. The feature's shape and
   phase come along.
2. The questions go into the task, and the builder answers them as above.
3. A tool checks that every question is answered. The reviewer of the task's plan judges the answers.

A **procedure** is something else: the steps of work we already know how to do. A task follows one at most.

After your sign-off we would build this and try it on the two lists, then add the other types one at a time. The 134 questions
behind them are in [questions-1.md](../../../docs/process/question-lists/questions-1.md) and [questions-2.md](../../../docs/process/question-lists/questions-2.md); you need not read those.

# The checklists in use now

Unchanged since round 1, and still waiting for your ruling. Counts are from 2026-12-01 to 2026-12-19. **We have hardly any record
of what these checklists catch**, as nothing writes down that a question changed someone's mind.

| Checklist | Answered since 1 December | Known to have caught | We suggest |
|---|---|---|---|
| [Approach](checklists-in-use.md#approach) | 690 tasks | nothing recorded this month | keep, but cut it for tooling work |
| [Repeated failure to achieve a goal](checklists-in-use.md#repeated-failure-to-achieve-a-goal) | 0 | nothing this month; useful in October | keep for map work |
| [Performance](checklists-in-use.md#performance) | 11 tasks | nothing recorded | merge into the Speed-up list |
| [Filing](checklists-in-use.md#filing) | 19 tasks | leftover work filed in 7 of the 19 | merge for measurements, keep for the rest |
| [Phase](checklists-in-use.md#phase-and-budget) | 0 | nothing this month | keep, asleep until map work resumes |
| [Budget](checklists-in-use.md#phase-and-budget) | 0 | nothing this month | keep, asleep with it |
| [Trial](checklists-in-use.md#trial) | 0 | nothing this month | drop, and close the three left open |
| [New building plan](checklists-in-use.md#new-building-plan) | 0: no new plan was drawn | no record is kept | keep, asleep until map work resumes |
| [Plan template's rules check](checklists-in-use.md#plan-templates-rules-check) | 10 features | nothing recorded | cut it down |
| [Converting a process decision](checklists-in-use.md#converting-a-process-decision) | 20 decisions | many faults, by its closing checks | keep |
| [Applying a format verdict](checklists-in-use.md#applying-a-format-verdict) | not counted | not its job: it makes corrections | keep |

# What we need from you

**New in this round**

1. Are [the ten questions for a Changeover](../../../docs/process/question-lists/changeover.md) the right ones? Is one missing, or not worth asking?
2. Should we settle the four gaps in standalone tasks before its move? We suggest yes.

**Still open from round 2**

3. Are the two lines, and the four rules for answering, the right amount of care? Please look at a few in [hooks.md](../../../docs/process/question-lists/hooks.md).
4. Is anything wrong or missing in [the overhaul's ten questions](../../../docs/process/question-lists/overhaul.md)?

**Still open from round 1**

5. Are the eleven types right, or would you join some? Research and Map are used least.
6. Should procedures go by how far a change reaches, as they do now, and question lists by type?
7. For a hook, should we add a tenth question, "Does it leave correct work alone?" We suggest yes.
8. May a small change to a hook answer only question 1 and the ones it touches?
9. When a session tells you a figure, should it also check that the name still says what was counted? We suggest yes.
10. Should a new or changed measuring tool be run on a small case whose answer we know? We suggest yes, for tools only.
11. May a quick count answer only questions 1, 3, 4 and 10 of the measurement list?
12. Do you agree with the last column of the table above? The largest change is cutting the approach checklist for tooling work.

Round 1 also asked whether to record when a question changes what someone does. The trial of twenty tasks above would do that, so
a yes to question 3 covers it.
