# Your review, round 3: the question lists

For the GM (500 T54, 2026-12-22). Nothing here is in force. It waits for your sign-off, in as many rounds as you want.

**What we ask of you:** say whether the new feature shapes make sense. That is all that changed. The questions you have not answered
yet are at the end, with our suggestions.

# What changed, and why

You said three of the four feature shapes did not belong, and that a feature like the standalone tasks surely deserves one. We agree on
both. The old list was thought up first and the features fitted to it. This time we went the other way: we placed all 101 features from
400 on, and kept a shape only where several features share it, where such work will still be a feature once standalone tasks exist, and
where knowing it changes what we would do.

| You said | What we did |
|---|---|
| Overhaul is fine. | Kept as it was, with its ten questions. |
| Sweeps will be replaced by standalone tasks. | Dropped. Follow-ups filled 22 of the 101 features. |
| Incidents would be standalone tasks too. | Dropped. |
| It is not clear that experiments will exist going forward. | Dropped. |
| The standalone tasks feature deserves a shape. | It has one: **Changeover**. It fits ten features. |
| A shape need not have a checklist. | Agreed. Only Overhaul has one so far. |

**One correction.** We told you experiments belonged to earlier months. In fact seven were filed from 27 October to 26 November, and
three of them were never closed. Your conclusion still holds: none has been filed since, and each was one question with one measurement,
which is a standalone task.

# The shape of a feature

The **type** says what a task is about, and a task can have several. The **shape** says how a whole feature runs, from start to end. A
feature has one, or none.

| Shape | What it is | A real one | How it runs | Has questions? |
|---|---|---|---|---|
| **Overhaul** | one change made many times over, too costly to redo | rewriting about 100 process decisions in the new format | design, reference change, trials one at a time, rollout | yes, [ten](overhaul.md) |
| **Changeover** | the way something works is replaced by a new way, while work goes on | standalone tasks (498) | settle the new way, build it, move over, delete the old | not yet |
| **Target** | a figure is to be brought to where we want it | fast tests (491) | measure, take the worst part, measure again, stop when it is enough | no, a label only |
| **Research request** | a set of questions about the world, answered for the record | what horses, swords and street food cost (488) | plan, search, write, check, reply | no, its steps are already written down |

**What each one changes:**

- **Overhaul**: a mistake in how it is done would be repeated a hundred times, so it is tried on a few first.
- **Changeover**: the danger is in between. What happens to work already under way? Can the old way and the new both act at once? When
  is the old one deleted?
- **Target**: we settle at the start what will count as enough. The next task is chosen by measuring, so the tasks cannot all be listed
  on the first day.
- **Research request**: every figure asked for gets a verdict, even "the sources are silent", and it ends with a reply to whoever asked.

**Where the 101 features fall:**

| | Features |
|---|---|
| Research request | 24 |
| Changeover | 10 |
| Overhaul | 7 |
| Target | 4 |
| No shape: one thing made or reworked once, such as the money tooltip (413) | 7 |
| Would be standalone tasks: 22 piles of follow-ups, 12 small changes or questions, 8 lists of separate fixes, 7 trials | 49 |

**Three choices you may want to look at:**

- **The port to Rust is now a Changeover.** Last time we counted it as an overhaul. But each program was ported in its own way, and what
  mattered was that the old version and the new never both decided. It did try its map engine on a pilot first, as an overhaul would.
- **Map work has no shape of its own.** The few map features here run in different ways. Map work has been set aside for much of this
  time, so we would look again when it resumes.
- **The names.** "Research request" is longer than we would like, but Research is already a type. "Target" is ours, and you may know a
  better word.

A task inherits its feature's shape, as you suggested. The shape's questions are answered once, for the feature, and a task gets at most
one or two more from it. A standalone task has types and no shape. Every feature by number, and what became of each name we tried, is
in [shapes.md](shapes.md).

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
4. Start no other agent unless the question says so. Three of the 29 do, each in one narrow case: a hook that protects work from
   being lost, a comparison that would be costly to undo, and a figure someone is about to act on where a mistake would be costly.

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
behind them are in [questions-1.md](questions-1.md) and [questions-2.md](questions-2.md); you need not read those.

# The checklists in use now

Unchanged since round 1, and still waiting for your ruling. Counts are from 2026-12-01 to 2026-12-19. **We have hardly any record
of what these checklists catch**, as nothing writes down that a question changed someone's mind.

| Checklist | Answered since 1 December | Known to have caught | We suggest |
|---|---|---|---|
| [Approach](checklists-in-use.md#approach) | 690 tasks | nothing recorded this month | keep, but cut it for tooling work |
| [When work resists](checklists-in-use.md#when-work-resists) | 0 | nothing this month; useful in October | keep for map work |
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

1. Are these four shapes right: Overhaul, Changeover, Target and Research request?
   - May we write a question list for Changeover next? We suggest yes: standalone tasks is one, and its move is still ahead.

**Still open from round 2**

2. Are the two lines, and the four rules for answering, the right amount of care? Please look at a few in [hooks.md](hooks.md).
3. Is anything wrong or missing in [the overhaul's ten questions](overhaul.md)?

**Still open from round 1**

4. Are the eleven types right, or would you join some? Research and Map are used least.
5. Should procedures go by how far a change reaches, as they do now, and question lists by type?
6. For a hook, should we add a tenth question, "Does it leave correct work alone?" We suggest yes.
7. May a small change to a hook answer only question 1 and the ones it touches?
8. When a session tells you a figure, should it also check that the name still says what was counted? We suggest yes.
9. Should a new or changed measuring tool be run on a small case whose answer we know? We suggest yes, for tools only.
10. May a quick count answer only questions 1, 3, 4 and 10?
11. Do you agree with the last column of the table above? The largest change is cutting the approach checklist for tooling work.

Round 1 also asked whether to record when a question changes what someone does. The trial of twenty tasks above would do that, so
a yes to question 2 covers it.
