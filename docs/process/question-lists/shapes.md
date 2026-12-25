# The shape of a feature

**The four shapes are approved** (the GM, 2026-12-22: "yes those 4 shapes are right"). The rest of this page is still a draft for his
review (500 T54 and T63). No tool reads it yet, and no question list is in force until he signs it off.

The [type](types.md) says what one task is about. The shape says how the whole feature runs, and in which order.
After the GM's second round the shapes were drafted again, this time from the record: all 101 features from 400 to 501 were placed
first (there is no 482), and a shape was kept only where

- several features share it,
- such work will still be a feature once [standalone tasks](#what-will-be-standalone-tasks) exist, and
- knowing it changes what we would ask or do.

Four passed, and the GM has approved them:

| Shape | What it is | How it runs | Features | Its questions |
|---|---|---|---|---|
| **Overhaul** | one change made many times over, too costly to redo if it is wrong | design, reference change, trials one at a time, rollout | 7 | drafted: [overhaul.md](overhaul.md) |
| **Changeover** | the way something works is replaced by a new way, while work goes on | settle the new way, build it, move over, delete the old | 10 | drafted: [changeover.md](changeover.md) |
| **Target** | a figure is to be brought to where we want it | measure, take the worst part, measure again, stop when it is enough | 4 | none; the label only |
| **Research request** | a set of questions about the world, answered for the record | plan, search, write, check, reply | 24 | none needed: its steps are in `research/money-requests.md` and the research guides |

- **Overhaul**: the process decisions' new format (479, 481, 483, 485, 490, 495, 500). It is one overhaul spread over seven features.
- **Changeover**: the port to Rust (449, its rest in 478), the landing lane (461, 464), the develop branch (463, its last step in 476),
  one home for the documents (484), one way to record that a task is done (486), Spec Kit retired (496), and standalone tasks (498).
  Seven changeovers in ten features. *What knowing it changes*: we ask what happens to work already under way, whether the old way
  and the new can both act at once, and when the old one is deleted.
- **Target**: every new map seed passes (417), a tenth of the calls (427), each step of drawing a hamlet within a budget (444), fast
  tests (491). *What knowing it changes*: we ask for the figure at the start, and for what will count as enough. The next task is
  chosen by measuring, so the tasks cannot all be listed on the first day.
- **Research request**: the money questions, from fruit and salt to horses and armor (400 to 404, 408, 410, 411, 412, 414, 416, 418,
  419, 420, 422, 423, 428, 431, 450, 453, 454, 480, 487, 488). *What knowing it changes*: every figure asked for gets a verdict, even
  "the sources are silent", and the feature ends with a reply to whoever asked. It is not called just Research, because that is
  already the name of a type.

**Overhaul or Changeover?** In an overhaul every piece gets the same change, so one mistake in how it is done is repeated a hundred
times; that is why it has trials. In a changeover the new way replaces the old one, and the danger is in between: work lost in the
move, or two ways at once. The port to Rust was counted as an overhaul in the last draft. It moved here because each program was
ported in its own way, and its rule was that the old version and the new never both decide. It did try its map engine on a pilot
first, as an overhaul would. A feature that is truly both takes the shape whose mistake would cost more.

## Features that need no shape

Seven: 406 (every tool measured), 413 (the money tooltip), 432 (the GM's review list), 433 (a magistracy house redrawn), 443 (the tools
for the work budget), and two not yet worked, 455 (research beside the build) and 459 (several sessions sharing builders).

Six make or rework one thing, once, and the seventh redraws one sheet. We tried a shape for them, "New tool", and dropped it: they
follow no order that other work does not, and what one would ask ("is it used?") belongs to the types of their tasks. They are simply
marked as having no shape.

**Map and engine work does not share a shape.** The few such features here run in different ways: three are Targets (417, 427, 444),
two are piles of follow-ups (405, 452), one redraws a sheet (433), and the rest are small speed fixes and trials. But map work has
been set aside for much of this time, so this should be looked at again when it resumes.

## What will be standalone tasks

Forty-nine of the 101 would not be features at all once feature 498 lands. They get no shape.

| What they are | Features | Count |
|---|---|---|
| Piles of follow-ups | 405, 452, 462, 465 to 475, 477, 489, 492, 493, 494, 497, 499, 501 | 22 |
| One small change or question | 407, 409, 421, 424, 425, 434, 436, 438, 445, 446, 448, 460 | 12 |
| Lists of separate fixes, filed together | 415, 426, 429, 430, 435, 440, 442, 451 | 8 |
| A question answered by a trial | 437, 439, 441, 447, 456, 457, 458 | 7 |

## What became of each candidate

| Candidate | What we did | Why |
|---|---|---|
| Overhaul | kept as it is | the GM's own, and seven features share it |
| Changeover | kept | ten features share it; standalone tasks (498) is the GM's own example |
| Research | kept, as Research request | the most common of all |
| Target | added from the record | four features share it, and none of the candidates fit them |
| Sweep | dropped | it becomes standalone tasks |
| Incident | dropped | it becomes standalone tasks; 460, its one example, is a single question about the GM's desktop freezing |
| Experiment | dropped | see below |
| New tool | tried and dropped | nothing in common but being new |
| Map | tried and dropped | too few, and they run differently |

**Experiment** needs a correction. The last draft said there had been none since 460 and that they belonged to earlier months. In fact
seven were filed between 27 October and 26 November, and three of those (456, 457, 458) were never closed. The GM's conclusion holds all
the same: none of the seven has a task list, none has been filed since, and one question with one measurement is a standalone task of
the type Measurement.

## How a task gets its feature's shape

1. **The feature names its shape and the phase it is in**, or says it has none. A successor that takes over the work takes both over.
   <!-- PROCESS: QUESTIONS_ANSWERED_IN_PROPORTION.shape_asked_once_a_phase -->
2. **Each phase ends at a gate.** The shape's questions for that phase are answered there once, for the feature. No task answers them
   again. A shape with no questions is only a label.
3. **A task inherits the shape and the phase.** The phase may add a question or two of its own to the task, after those of its types.
   Fixing a tool between two trials is Check or Lane by type, and the phase adds: is the cause fixed, or only the case we saw?
4. **A task that has nothing to do with the shape says so** and inherits nothing. These lists are themselves such a task: they stand in
   500, beside the conversion trials. A standalone task has no feature, so it has types and no shape.

**How the features were placed**: by the opening of each one's specification and request, and for the unclear ones by what they set
out to reach (2026-12-22). One reader did it, and a few could go another way: 486 and 484 rest on less than the other changeovers,
and the smallest research requests (404 is one figure) could be standalone tasks.
