## The session's model, or one for every check (2026-09-07)

- **Weighed**: checks run on whatever the session runs on, against one named model for all.
- **Taken**: `tier_pinned`, then as Opus for every check. The GM ruled it: `specs/503-top-level-tidy/rulings-2026-09-07.md`.
- **Reopens**: a model stronger than Opus made the session's.

## One model for all, or a tier each (2026-09-19, 251; 2026-09-21, 260)

- **Weighed**: Opus throughout, against a model and an effort chosen for each check.
- **Taken**: `judgment_on_opus` and `downgrade_after_trial`, `tier_pinned` now holding a tier a file.
- **Rejected**: a downgrade on the agent's own word, or on one run.
- **Reopens**: a downgraded check that missed a fault a later reader found.

## A builder's model (2026-12-04, 470 T103)

- **Weighed**: a tier pinned for builders as for checks, against the session's.
- **Taken**: `session_tier_named`.
- **Reopens**: builders wanted on a model other than the session's.

## A table in the code, or a decision (2026-12-23, 503 T43)

- **Weighed**: the table and the workflow document standing alone, against a decision they cite.
- **Taken**: a decision (503 request.md, 2026-12-22), stated as it stands since 251 and not as first ruled.
- **Reopens**: a way to choose a tier that needs no table.
- **Measurements**: how many tiers rest on a trial
  - `2026-12-23T17-31-51Z`: of the table's 43 rows, 12 are marked a guess

## Agents that follow a procedure, on Sonnet ahead of their trial (2026-12-28, the GM)

- **Weighed**: the trial first, as before, against the move first and the trial after.
- **Taken**: the move first, for six agents that follow a procedure or a checklist (`downgrade_after_trial`). The GM: "doing things like
  cutting over to Sonnet in advance of some of the measurements that we would ordinarily take ... seems like it is probably worth doing".
  The week's usage ran at some 2.3% an hour, against 1% wanted.
- **Rejected**: the same for what judges (`round-arbiter`, `pace-look`, `spec-fidelity` on a spec or a plan's decisions), and `escalation-check`,
  which failed on Sonnet on 2026-11-26.
- **Reopens**: S2582's figures: a fault let through that Opus found, or a run that costs no less.

## A builder of a plain measurement, on Sonnet ahead of its trial (2026-12-28, S2591, the GM)

- **Weighed**: every builder on the session's model, as since 470 T103, against Sonnet where the work follows a procedure. The entry "A
  builder's model" reopened: the GM asked for Sonnet "if you are just taking a measurement".
- **Taken**: `session_tier_named` with one exception, started by the lane's runner and not pinned in the file, so that one setting,
  `builder-model`, ends it. Why these tasks and no others: `docs/process/audits/builder-model.md`.
- **Reopens**: S2582's figures: a plain figure made on Sonnet that a later reader corrects, or a finished task that costs no less.
- **Measurements**: `measurements/2026-12-28/s2591-plain-measurements/results.md`, the 24 plain measurements before it.

## A builder's effort, low against medium (2026-12-28, S2548)

- **Weighed**: low effort, never tried below medium, against medium. Higher ones had been: feature 293 kept medium, and the GM puts `xhigh` at
  three times the time and tokens for no better outcome.
- **Taken**: a trial by turns, by the task's id (`builder-effort`); the comparison before it favors neither half. The GM, 2026-12-28: "maybe low
  will turn out to take more tokens because we end up having more turns and iterations and bugs ... But we won't know unless we measure".
  It is judged on the price of a finished task with all its builders and reviews, second builders, and reds in promotion
  (`docs/process/audits/builder-effort.md`). S2560 reads it, sets the value that stands and writes the outcome here.
- **Reopens**: a new model, or a builder's price a task that moves by half.

## Small changes to tooling, on Sonnet by turns (2026-12-28, S2596, the GM)

- **Weighed**: every small change moved at once, as the plain measurements were, against half of them. The GM asked for a try "while
  establishing the measurements"; some 80 are finished a day, so two arms side by side answer in about a day.
- **Taken**: `session_tier_named` with a second exception, by turns, the setting's value `small-by-turns`. How a small change is told and which
  digit parts the arms: `docs/process/audits/small-changes-on-sonnet.md`.
- **Reopens**: S2606's figures, which make it every small change or none.
- **Measurements**: `measurements/2026-12-28/s2596-small-by-turns/results.md`, the two halves before it.

## Two more agents on Sonnet, and the plan review, ahead of a trial (2026-12-28, the GM)

- **Weighed**: a trial first for process-format, fix-reader and the plan review of a task's section, against the move first.
- **Taken**: the move first (`downgrade_after_trial`): the first two at once, the plan review by S2609. The GM: "I'm generally fine moving things
  to Sonnet that we think would work well in Sonnet, as long as we are keeping track of whether or not they have been tested and measured".
- **Reopens**: what S2630 and S2609 read of them, past the GM's bars of 5% serious and 20% edge cases.

## A table in the code, or a setting (2026-12-28, S2635, the GM)

- **Weighed**: a further attempt after 499 T83 and 519 T27, not enough because the rule was too loose: `SETTING_CHANGED_WITHOUT_TASK` spoke of
  numbers and switches, and no one took a model's name for one.
- **Weighed**: the table in the Rust with the file edited beside it, against a file under `.settings/` and one command for both. The entry "A
  table in the code, or a decision" reopened. The GM: "Why does changing Opus to Sonnet require a code change? ... it means that it is not
  just a setting that we can tweak, which will make it slow to fix in the future."
- **Taken**: the setting (`set_by_command`), with what shows each tier in its row (`unmeasured_listed`) and a move explained (`move_says_why`).
- **Rejected**: the agents as rows of `knobs.json`, whose values every tree reads from the coordinator's tree: Claude Code reads an agent's
  file in the tree the session stands in, so the two could never be held alike.
- **Reopens**: a way to give Claude Code an agent's model from outside its file, which would leave one place.

## Every builder at low effort, before the trial's end (2026-12-28, the GM)

- **Weighed**: the trial by turns to some 340 finished tasks an arm, about three days, against low for all at 23 finished tasks.
- **Taken**: low for all but a builder that mends a red (`builder-effort`), the GM: "not obviously a disaster ... and might be a really huge
  savings". Low's typical price was a third less, a range that still held no saving, with fewer second builders. S2560 holds the figures.
- **Reopens**: S2560's looks at 40 and 150 tasks: work plainly worse, or a kind of work, by its type, crate or size, that needs medium.

## The plan review of a task's section on Sonnet, by an agent of its own (2026-12-28, S2609, the GM)

- **Weighed**: a further attempt after S2582, not enough because other: it asked for three more cases before the move; after S2586, S2544 and
  S2117, not enough because other: they took rounds or reading off; after S2565, not enough because other: it measured and took nothing off; and
  after S2592, not enough because other: it moved the process rule alone, and left the section on Opus. **The cause**: every plan section is judged on
  the dearest model, whatever it asks. More recorded cases first, against the move first. The GM: "we don't have to do those measurements in
  advance ... just making the changes that we believe will help and then measuring them after the fact".
- **Taken**: `downgrade_after_trial`: `plan-review`, Sonnet at medium effort, dispatched by `make decide`. A feature's plan, a batch, specs and
  rulings on the GM's words stay with `spec-fidelity` on Opus.
- **Taken**: every task whose number ends in 0 is read on Opus too, by the same agent on a bundle of its own and blind to the first verdict,
  until ten are kept: one in ten of the first 100. A block by either holds the work, since a fault found would else be built.
- **Rejected**: `spec-fidelity` as the second reader: two texts would be compared, and not two models.
- **Reopens**: the GM's bars passed, 5% of serious faults missed or 20% of edge cases: its instructions are mended first, and only then does it
  go back.
- **Measurements**: before the move, `measurements/2026-12-28/sonnet-5-6/results.md`: right in 9 of 9 runs, at 143 k against 227 k a run.
  Three of the nine, S2087's, caught a missing earlier attempt, which is `rule-check`'s to judge since S2592.

## One sheet for every model and effort (2026-12-28, S2647, the GM)

- **Weighed**: each trial with its own list, as S2560, S2606, S2630 and S2644 had; a sheet for each setting; or one for the builders and the agents
  alike. The GM: "when thinking about the model that we use and the effort level that we use, then we probably want to have a custom checklist
  that exists only for evaluating those settings with the same sort of rigor around them".
- **Taken**: one sheet, `.settings/sheets/model-and-effort.md` (`judged_by_sheet`), which two settings and every agent's row name. The questions are
  the same for all; what differs, a check's misses, is a row of its table.
- **Taken**: the price judges, with minutes and reds beside it, and the look after a set reckons it so. Tasks landed an hour follow the count of builders.
- **Taken**: no tool refuses a move whose questions are unanswered: `trial_looked_at` never holds a set, and the GM moves ahead of trials.
- **Rejected**: a list under `docs/process/question-lists/`: those are asked by a task's type, and a setting is moved with no task.
- **Measurements**: `measurements/2026-12-28/s2647-model-effort-sheet/results.md`, the sheet filled in for two trials of the day.
- **Reopens**: a move read by a list of its own again, or one kept that a later reader finds plainly worse on a figure the sheet does not ask.

## A trial's case built with nothing done by hand (2026-12-28, S2614, `downgrade_after_trial`)

- **Weighed**: a first attempt. S2582 finished its cases by hand: a leg's effort, the paths inside a bundle, the change not yet committed with
  its task's section, and a gate handed to each run.
- **Taken**: `model-trial prepare` takes each itself and says when a case is not fair. The change is the commit the tree made next, less the
  review ledger, the task files and the histories, which can tell a replayed check its answer; the section is the frozen bundle's.
- **Rejected**: the diff rebuilt from the recorded transcript; the commit holds it whole, with what code was written after.
- **Rejected**: the closed task file as the section: it is written after the review and can name what the review found.
- **Reopens**: a trial that fixes a case by hand, or throws runs out for a wrong setup.

## Low effort read at 78 finished tasks (2026-12-28, S2560, `judged_by_sheet`)

- **Weighed**: low kept, back to by turns, or medium for a kind of work. At the same sizes a task costs 23.7% less than before (15.2% to 30.6%), and of the
  15 tasks in trouble each was read: one red of broken behavior, caught in time, and one bug of a task's own, never seen to happen.
- **Taken**: low stays, and no kind of work is given medium: none has enough tasks on low to say so.
- **Rejected**: the default of `builder-effort` set to low now: bugs found after a day are not in yet. S2723 sets it.
- **Reopens**: a severe fault of a low task's own making, or S2723's look.
- **Measurements**: `measurements/2026-12-28/s2560-low-first-look/results.md`.

## Every check judged by the GM's bars, its words mended before its tier (2026-12-28, S2610, `downgrade_after_trial`)

- **Weighed**: a further attempt after S2582, not enough because the rule was too loose: it asked for the known faults and gave no share that may be
  missed, so both checks were failed on every finding in every run; and after S2609, not enough because the rule was too loose: it put the
  bars for the plan review alone.
- **Weighed**: `builder-step-check` back on Opus, against staying. S2625 put its questions anew, and Sonnet gave Opus's verdict on 15 steps, six
  runs each. The page it had been failed on, `light.md`, both models now refuse, for its row counts no fault.
- **Taken**: the bars for every check, and the order: read what was missed, mend the words once, run the same cases again, then the dearer
  tier. The GM: "another option is to ask ourselves whether a better checklist or set of instructions could have helped Sonnet".
- **Taken**: `note-mark-check` stays on Sonnet at high effort: one item of seven missed in 3 of 4 runs, 3 of 28 verdicts, which stops nothing.
  Two Opus runs disagreed on two items of ten.
- **Rejected**: its instructions mended now: it is inside the bars, and new words would owe a trial of their own.
- **Reopens**: a serious fault that `note-mark-check` let by, or its edge misses past 20% on more than the one bundle tried.
- **Measurements**: `measurements/2026-12-28/sonnet-5-6/results.md`, whose verdicts of the two are by the older rule.

## The first agent below medium: `measure-reader` at low (2026-12-29, S2644, `downgrade_after_trial`)

- **Weighed**: a first attempt for an agent; builders had gone to low before it (S2548, S2560). The GM: "I never tested out going below medium, and this
  seems like a good time to at least see what that results in".
- **Taken**: low, on 60 figures it had settled at medium, read again at both efforts. It costs 23% less (10% to 34%), missed one serious case in 36, as
  medium did, and one edge case in 60.
- **Rejected**: its words mended now: it is inside the bars, and new words would owe a trial of their own.
- **Rejected**: the kept verdict as the answer key. Worked by hand, 3 of the 40 kept as a miss or a damage had been neither, and a fourth is none by the page as it is now.
- **Reopens**: a miss or a damage it read as good, found later on more than one figure in twenty of those looked at.
- **Measurements**: `measurements/2026-12-28/s2644-low-measure-reader/results.md`.

## `session-desk` at low, ahead of its reading (2026-12-29, S2778, `downgrade_after_trial`)

- **Weighed**: a further step after S2644, which left the other agents to this task: replay first, as there, against the move first.
- **Taken**: the move first. The desk files, holds and closes things in the live lane, so no case can be run again. S2782 reads 100 live runs at low against
  94 at medium.
- **Rejected**: the other agents in the same change: one at a time, so that a fault has one cause. They are S2783's.
- **Reopens**: S2782's figures: over 5% serious faults or 20% edge cases, or a run that costs no less.
- **Measurements**: `measurements/2026-12-29/s2778-low-session-desk/results.md`.

## Tasks marked mechanical, on Sonnet ahead of their trial (2026-12-29, S2864, the GM)

- **Weighed**: a first attempt for this work, after S2591 and S2596, which moved other kinds. Left to the small changes' trial, a move or a rename is
  on Sonnet only where its kind is `local` and its rule is served, and then by turns.
- **Taken**: `session_tier_named` with a third exception, told by a mark in the task's own file and not by its words. A marked task is in
  neither arm of the small changes' trial. The GM: "that kind of renaming things or moving things around could be a Sonnet task".
- **Rejected**: telling such a task by its title: "move" and "rename" open work that decides where a line is cut too.
- **Rejected**: a setting of its own: `builder-model` ends it, and a mark taken off ends it for one task.
- **Reopens**: S2868's figures: of ten built again on Sonnet, one or more wrong after its brief was mended, or a finished task that costs no less.

## A builder that mends a red at the setting too (2026-12-29, S2879, `session_tier_named`, the GM)

- **Weighed**: a further attempt after S2548, not enough because other: it, and the move of 2026-12-28 after it, left the menders at the user's own
  effort, so that a mend at low would not hide what the trial cost. That trial has ended (S2560). The GM: "have we measured anything that
  indicates that medium is better than low". Nothing has.
- **Taken**: `builder-effort` holds for a repair on the run list, a batch's fix-up and the correctness tier's repair, and the line of the last two keeps
  the effort they started at. By turns, the last two have no task and so no arm.
- **Rejected**: a setting of its own for the menders: no figure asks for another value.
- **Reopens**: menders at low that leave the same red standing more often than those before 2026-12-29.

## Several agents in one call (2026-12-29, S2875, `set_by_command`)

- **Weighed**: a first attempt: 43 agents were set one by one on 2026-12-29, a commit and a filing each.
- **Taken**: `A=` takes several names, which share the model, effort and reason, in one commit. All or none, each refusal said, so that
  no call leaves a list half set.
- **Rejected**: an agent already on the tier passed over in silence: a set that changes nothing is refused for one, and so for each.
- **Reopens**: agents set one by one again for one reason.

## Builders that mend failing tests, on Sonnet ahead of their trial (2026-12-29, S2860, the GM)

- **Weighed**: every builder of a red on the session's model, as S2591, S2596 and S2864 left it, against Sonnet where the red is in tests alone. The GM
  asked for it at low effort.
- **Taken**: `session_tier_named` with a fourth exception, by a setting of its own, `test-mends-model`, for the first builder alone. The builder is told to
  give back a red that shows broken behavior, since no output tells one for certain.
- **Taken**: low effort, `test-mends-effort`. It answered as medium did on the five past reds that both settled, three of broken behavior among them; both failed the largest.
- **Rejected**: S2864's reasons against a setting of its own and against telling a task by its title. This work must end without ending `builder-model`'s trial, and a
  title that says tests fail names the whole of the work, where "move" does not.
- **Reopens**: S2876's figures: a test that asks less than before, broken behavior mended as a test, or a price no lower.
- **Measurements**: `measurements/2026-12-29/s2860-test-mends/results.md`; the week's spend on such builders is 0.5% of all.
