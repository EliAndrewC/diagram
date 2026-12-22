# Your review, round 2: the question lists

For the GM (500 T37, 2026-12-21). Nothing new here is in force. It waits for your sign-off, in as many rounds as you want.

**What we ask of you:** say whether the two answers below are what you had in mind. The questions from round 1 that you have not
answered yet are at the end, with our suggestions.

# What changed, and why

| You asked | What we did | Where |
|---|---|---|
| Does the overhaul need its own category, at the level of a feature? Are there others like it? | Yes. A feature now has a **shape**. There are four, and a task inherits its feature's. | [types.md](types.md#the-shape-of-a-feature) |
| What does an overhaul have to think about? | Ten questions in four phases, drafted from the conversion trials. | [overhaul.md](overhaul.md) |
| Should a question say how its answer is found, so that it gets the right amount of care? | Yes. Every question now has two lines: what settles it cheaply, and what sends you deeper and how far. | [hooks.md](hooks.md), [measurements.md](measurements.md) |

The questions themselves are the same as in round 1, and so are the eleven types. The details about each checklist we already use
moved to [a page of their own](checklists-in-use.md), to keep this one short.

# The shape of a feature

You said that an overhaul is a category a feature has, and that a task might inherit it while having categories of its own. We
think that is right, and that they are two different things:

- **The type says what a task is about**: a hook, a measurement. There are eleven, and a task can have several.
- **The shape says how a whole feature runs**, from start to end. A feature has one, or none.

| Shape | What it is | Its phases |
|---|---|---|
| **Overhaul** | one change made many times over, too costly to redo | design, reference change, trials one at a time, rollout |
| **Sweep** | a pile of follow-ups with no one goal | sort, work through, close |
| **Incident** | something broke and did harm | stop the harm, find the cause, fix it and its like, look back |
| **Experiment** | a question answered by trying | the question and what settles it, the run, the decision |

Of our last 41 features, going by their titles, 8 are parts of an overhaul, 20 are sweeps and one looks into an incident. The
other 12 are plain features and need no shape. Experiments were features of their own in earlier months.

**How it reaches a task.** A shape's questions are answered once, for the feature, at the end of each phase. A task never answers
them again. It gets its own types' questions, and perhaps one or two more from the phase. For example, take a task that mends a
check between two conversion trials. Its type is Check. From the feature it also gets: is the cause fixed, or only the case we
saw?

**What the trials taught.** The overhaul's list asks for things we did late or not at all. We ran the tools over every decision at
once only after trial 11. We agreed on what counts as a fault only after trial 12. We had no table of the trials until you asked,
after trial 14, if so many was normal.

# How much care an answer gets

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

As in round 1, and still not built:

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

1. Is the shape what you had in mind? Should we start with all four, or with Overhaul alone? We suggest Overhaul alone at first:
   it is the only one with questions, and the others rest on less.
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
