# The checklists in use now, one by one

For the GM. This is the detail behind the table in [review.md](review.md#the-checklists-in-use-now), moved here unchanged from round 1
(495 T42, 2026-12-19). Counts are from 2026-12-01 to 2026-12-19.

## Approach

- **For**: making a builder ask where each rule and number comes from before working to it. It came from your worry in October that
  sessions spent hours defending numbers nobody had researched.
- **Who answers**: the builder, in the task's plan, before the task can be ticked. Twelve questions.
- **What the answers look like**: three questions are hardly ever used. "Is this a search or repair loop?" was answered "none" or
  the like by 93% of tasks, and "before moving a constant" and "before fitting things into room" by 97% each. They are about drawing maps, and
  nearly all this month's work was tooling. "The budget" said "one landing" in all ten tasks we read.
- **Catches**: none recorded this month. The plan's reviewer reads the answers and sent back 80 of 631 plans between 8 and 18
  December, but nobody noted whether an answer here was the reason.
- **We suggest**: keep all twelve for map work. For tooling keep the goal, where each constraint comes from, how we will know it is done
  and what is actually wrong, and let the type's own list ask the rest.

## When work resists

- **For**: stopping to think when the same thing fails again and again. It is the second part of the approach checklist: nine
  questions. A third part is a list of habits that nobody answers.
- **Who answers**: the builder or session, when a tool says it is owed.
- **Catches**: none since 1 December, as it was never answered. In October one map task answered it three times. "Look at the
  ground before naming a cause" settled three failing maps, after every guess made without looking was wrong.
- **We suggest**: keep it for map work, where it has proved itself.

## Performance

- **For**: making sure that work meant to save time does save time.
- **Who answers**: the builder of a speed task. Seven questions.
- **What the answers look like**: "how does the work grow with the settlement?" and "did any map move?" did not apply to any of the 11.
  Some of the commands it names no longer exist.
- **Catches**: none recorded.
- **We suggest**: use its five other questions to start the Speed-up list. Keep the two map questions for work that is both Map
  and Speed-up.

## Filing

- **For**: taking the place of the plan review where a task changes no code. You approved it on 18 December. Reviewing such tasks
  had cost 9.5 million tokens for 4 objections in 73 reviews, all answered by changing words.
- **Who answers**: whoever files the task answers three questions, and the builder the last. A tool refuses a blank.
- **Catches**: 7 of the 19 filed leftover work as tasks under the last question. Whether it would have been forgotten otherwise, we
  cannot say. The checklist is a day old.
- **We suggest**: let the measurement list replace it for measurements, since that list holds all four questions. Keep it for
  documents and other work without code.

## Phase and budget

- **For**: rebuilding one stage of the hamlet generator at a time. The phase checklist is eight steps, from what the stage must do to the
  final audit. The budget template shows the arithmetic for how much work the stage should need.
- **Who answers**: the builder of that stage. An agent then judges the budget.
- **Catches**: none this month, as map work is set aside. Neither has been filled in since November.
- **We suggest**: keep both as they are, and look again when map work resumes.

## Trial

- **For**: a small feature that only answers a question by measuring, before anyone decides to build.
- **Who answers**: the session running the trial.
- **Catches**: none this month. In October two trials showed that planned speed-ups were not worth it, so they were dropped.
- **The trouble**: the last three, filed on 26 November, still say "Running" and have not been touched since. Measurement tasks now do this job.
- **We suggest**: drop it, and have the measurement list ask its best question, "what result decides it?", which it already does.
  Close the three.

## New building plan

- **For**: a last look at a compound or building plan before it is called done: labels, sizes, gates, privies, fire tubs. It has 27 items
  and stands in `docs/guidance/maps/buildings/part-9.md`.
- **Who answers**: whoever drew the plan. Nothing asks for the answers or keeps them, so we cannot say what it has caught.
- **We suggest**: keep it. When map work resumes, take out the items a tool already checks; several name the tool that does.

## Plan template's rules check

- **For**: a new feature's first plan says how it meets twelve project rules, such as not editing your writing and leaving no known
  regressions.
- **Who answers**: the agent that drafts the plan.
- **Catches**: none recorded. Of the 31 features numbered 467 to 498, 10 have one; several of the others only hold tasks moved from another.
- **We suggest**: cut it down. Most of the rules are already held by a tool or by the approach checklist. Keep those a tool cannot judge:
  historical grounding, your setting, and placing things right the first time.

The template for a new feature's specification is a form to fill in, with no checklist in it.

## Converting a process decision

- **For**: rewriting one process decision into the format you approved. It has an opening check, working steps and closing checks.
- **Who answers**: the builder does the steps. Agents judge the result.
- **Catches**: its closing checks find something every time. The latest conversion drew 20 findings, then 2, then none, and turned up
  two places where a hook did not do what the decision says. Earlier ones found more faults of that kind.
- **We suggest**: keep it. It is still being changed after each trial, and waits for your word before it is used widely.

## Applying a format verdict

- **For**: one small step inside a conversion, where an agent makes the corrections a reviewer asked for and nothing more.
- **Who answers**: that agent. It took the place of a whole builder for each round of corrections.
- **How often**: it runs after most format reviews, five times in the latest conversion. Nobody has counted them all.
- **We suggest**: keep it as part of the conversion. It needs no question list.

## Looked at and left out

- **Self-assessment checklists** for process decisions: the form and its tools exist. Two decisions had one, and both were deleted when those
  decisions were converted. None stands today.
- **The budget reviewer's standards** and the format reviewer's rules are what an agent judges by, not questions for whoever does the
  work.
- **Spec Kit's own checklists** came with the tool we are retiring. None was filled in this month, and 496 T16 deletes them.
- **"The checklist for a new feature"** in the guide to placing things on a map is four steps in one sentence, not a list anyone answers.
- **The builders' rule files** say how to work and where to stop. The only checklist in them is the filing one.

# Where the counts come from

- **Every checklist in use** was looked for in three ways: each file of `docs/process/`, `.tooling/templates/` and
  `scripts/container/builder/` that says "checklist" or is a template; file names with "checklist", "template" or "rubric" anywhere in
  the project; and headings with "checklist" or lists of tick boxes in the documents, agents and scripts. Records, finished features, code and
  test data were left out. The second and third ways found the building plan's list and Spec Kit's.
- **Answered** means every item of the checklist filled in, in the plans and archived plans at commit `1c0a992f13`, and not yet there in the
  last commit of 30 November. A task is counted once. For comparison, 1,948 tasks were finished in that time. Many have no
  approach answers because builders wrote no plan sections for part of it.
- **How the approach answers look**: the share opening with "none", "n/a" or the like, of the 690 tasks' 692 or 693 answers to each question.
  Ten tasks drawn at random were read as well.
- **The reviews' figures** are from `docs/records/measurements/2026-12-18/489-t82-task-reviews/results.md`, the conversions' from
  the 2026-12-15 to 2026-12-19 `citation-trials` folders of `docs/records/measurements/`, and the October catches from
  `specs/385-approach-checklist/retro.md`.
- **Not measured**: how long the answers take to write, and how often a tool refused a task for a missing answer.
