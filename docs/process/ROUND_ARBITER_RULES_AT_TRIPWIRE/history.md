## A ruling's place: one file a feature, or its task's own (2026-12-25, S1526)

- **Weighed**: one `arbiter.jsonl` for all of a feature's tasks, a second file beside each task, or the task's own file.
- **Rejected**: the one file: two sessions ruling on two tasks change one file. A second file beside the task: the GM, 2026-12-25, "I guess I
  don't understand why it's not in the task file itself".
- **Taken**: `ruling_beside_its_task`. A task's text ends where its rulings begin, so a ruling owes no new plan review, and a merge takes
  them by row. `fix_state_in_tracked_row` names the row, not the file. S1535 (2026-12-26) moved the standing rows: F444.T16's 39 came to
  108 KB, so `ruling_beside_its_task` puts a row its task's file has no room for in `rulings/<task>.jsonl`.
- **Reopens**: a ruling lost in a merge of a task's file, or one its task's reader did not find.

## A trigger whose task is closed: named, or dropped (2026-12-25, 527 T32)

- **Weighed**: every unruled trigger named, against those of open tasks alone, after three of ticked tasks stood at each prompt.
- **Taken**: `owed_trigger_named` for open work, the lane's asks not read by the box, as why.md says.
- **Reopens**: a trigger dropped whose ruling would have changed something.

## A batch: every queue's rounds, or one queue's (2026-12-24, 516 T67 and three rulings' fix)

- **Weighed**: every owed round trigger ruled together, against those of the ruled trigger's own feature and page queue, after
  finished rulings were refused over other features' rounds (`ask:510c-source-reader-cap-0449`, `ask:512-stone-third-rounds` and
  `ask:518-0547-source-reader-3`, the last over 48 of them).
- **Taken**: `ruling_binds` by feature and page queue, a row naming its queue where a pages tree filed it; the prompt's owed line
  leaves a running queue's rounds to it, and so does a batch made outside the pages trees, for the reason why.md gives.
- **Reopens**: one cause ruled differently in two queues' batches.

## A page's round at the coordinating session's prompt: named, or left to its page (2026-12-24; in no task, the commit that adds this entry)

- **Weighed**: a research page's round named once its queue ends (516 T67, the entry above), against never named there.
- **Rejected**: once its queue ends: 127 of the about 130 triggers owed were pages', and the line stood in the session 938
  times on 2026-12-24, telling it to rule what it had been told to leave.
- **Taken**: the prompt's owed line names no round on a page (`q:`). The session at work on the page rules it (`round_capped`, as
  why.md says); a pop-up's round is named as before.
- **Reopens**: a page left unfinished because nobody was told of its round.

## One trigger a page and round, not one a footnote (2026-12-24, 526 T75)

- **Weighed**: a trigger for each footnote flagged twice, as 399 built it, against one for the page naming them all, after the
  hold stopped question 0486's already allowed read about 10 minutes for a second footnote (the `tooling_fix` of
  `round:quote-check|q:0486@4`, `specs/514-money-debt-and-clothing-care/arbiter.jsonl`).
- **Rejected**: naming only the footnotes the refused bundle carries, since a page's notes may go out in several bundles of a
  round, each then opening a trigger.
- **Taken**: `quote_fix_held`, one trigger for every footnote of the page flagged `HOLD_AT` rounds running.
- **Reopens**: a page ruled twice in one round.

## A put-back on a file no check has read (2026-12-17, 477 T726, ask:b4-facts-reversal)

- **Weighed**: a put-back tripping on every file, against only where the arbiter's bundle could be built (check rounds on the
  file or a history of it), against only where some check has rounds on it, after a put-back in a builder's `facts.rs` held the
  coordinating session at least 17 minutes on a bundle refused as empty (477 T726's plan section).
- **Taken**: the rounds alone (`reversal_tripped`), a dispatch running, returned or aborted counting alike, for the reason why.md
  gives; commit 36ddc19b59.
- **Rejected**: the bundle's whole condition, since its history half would put a `git log` in the Edit hook.
- **Reopens**: a put-back loop on a file with no check rounds, found in any of the last 50 landed tasks (a GUESS).

## A capped round's accept: upheld, or overturned (2026-12-07, 479 T29)

- **Weighed**: an accept that closes a unit either way, against one naming whether the reviewer was upheld, after 7 of 8
  modal accepts read on 2026-12-07 upheld the reviewer and garden-pond's overturned it in prose alone (479 T29's line).
- **Taken**: `upheld` or `overturned` on the ruling (`ruling_binds`), refused without, for reviewer calibration; commit
  50bf57451c.
- **Reopens**: reviewer calibration unable to read an accept's upheld or overturned in more than 1 of the last 50 landed
  tasks' capped accepts (a GUESS).

## A round count's start: the task's, or its own (2026-12-10 to 2026-12-16, 477 T342, T581, T601)

- **Weighed**: a plan round counted through the task's earlier settled rounds and a spec pass running on past its FAITHFUL,
  against a repair section's rounds counted from its own heading and a FAITHFUL ending the pass, after repair r437's first
  review was called round 3 and cleared by an accept, r560's taken as 485 T76's round 3, and 483's next amendment refused as
  round 8 of a pass already FAITHFUL (each task's line).
- **Taken**: both (`round_capped`), for the reason why.md gives.
- **Reopens**: a first review refused as a later round again.

## A repair's trigger: its task's, or its own (2026-12-26, S1029)

- **Weighed**: a repair's plan round ruled under its task's trigger, against one that carries the repair's id, after 494 T64 read in
  the code that r637's `continue` on `T40@3` would lift the cap of any later T40 repair.
- **Taken**: its own, `#T40-r640@3` (`round_capped`): its rounds are counted from its own heading.
- **Reopens**: a round let past its cap by a ruling on another subject.

## Where a ruling counts: the tree that asked, or any (2026-11-27 to 2026-12-14, 451 T482, 463 T93, 477 T321, T520)

- **Weighed**: a ruling or a trigger read only where it was written, against read wherever the feature's record stands, after a
  trigger ruled in a pool tree was written owed again ten minutes later by a dispatch from a tree behind staging, whose guard read
  rulings from its own working tree, and the arbiter was dispatched again (477 T321), a cap guard refused a round a `continue`
  allowed for its ruling sat in the coordinator's record (477 T520), a tree's second red gate was owed where no reader looked (463
  T93), and a ruling discharged a red gate no guard owed (451 T482).
- **Taken**: a trigger owed and ruled once wherever it is asked (`ruling_binds`, `red_gate_held`, `round_capped`), and a
  ruling on an unowed trigger refused, naming the owed one.
- **Reopens**: a ruled trigger named owed again.

## A fix built inside the task that lands it (2026-11-30 to 2026-12-14, 451 T182, 477 T196, 486 T11, T16)

- **Weighed**: an open fix holding the very task that builds it, against settling it with that task's landing, after 451
  T177's fix could not be settled (`make arbiter-fix-done` wanted its test on main) and a batch's ticks were refused for a fix
  already handed in on a task the batch lacked (477 T196).
- **Taken**: `fix_held` settled by the done row in the hand-in commit that carries the fix (451 T182's settling at the
  landing retired by 486 T16), its state a tracked row naming its task, read from the tree judged (`fix_state_in_tracked_row`, 486 T11,
  T16).
- **Reopens**: a fix held open past the landing that carried it.

## An open fix's hold: the whole feature, or the ruling's part of it (2026-12-20, 494 T75)

- **Weighed**: an open fix holding every tick of its feature, against holding the ruling's task and the feature's closing alone
  where the fix is a task being worked, after the fix of a ruling on 490 T92 held 490 T94's hand-in about 50 minutes on
  2026-12-19 (494 T75's line).
- **Rejected**: the narrower hold for any fix filed as a task, or for one on the run list with no builder: the list held 290 tasks on
  2026-12-20 and its last may wait for days (494 T75's plan section, D1).
- **Taken**: `fix_held` narrowed while a builder's tree holds the fix's open task or it is prioritized, for the reason why.md
  gives; the fix's own task stays held, so its hand-in carries the fix, and the builders' queue reads the same rule.
- **Reopens**: a feature's fix found open with its task closed.

## The card's rules (2026-12-16, 485 T136)

- **Weighed**: keeping the guard-table rows this ident held whole, the review checks' green-gate, occasion, one-unit and
  hourly glyph rules among them, against the arbiter's own rules alone.
- **Rejected**: the whole rows: those rules are `REVIEW_ON_GREEN_GATE`'s, `REVIEW_OWED_ON_OCCASION`'s,
  `REVIEW_ONE_UNIT_PER_DISPATCH`'s, `GLYPH_CHECK_HOURLY`'s and `PORT_DEFERRED_REVIEWS_RECORDED`'s, and the kind C settlement
  `QUOTE_CHECK_SETTLED_BY_OTHER_FIX`'s; the hour's hold on `make tick` is `SESSION_STEPS_BACK_HOURLY.tick_held`'s.
- **Taken**: the eight rules of the card.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-16T09-45-37Z/` - in the span of the 50 landed tasks from 2026-12-13, 22 round, 3 reversal
    and 1 cascade triggers ruled and 50 asks, no red gate, none owed, no `ARBITER_OK` escape: 4 tripwires, under the
    trigger's 5.
- **Reopens**: a stop this card no longer covers (a green-gate, occasion, one-unit or glyph round) being sent to the arbiter
  as if it were one of its rules.

## Rules the code carried and the card did not state (2026-12-25, 528 T52)

- **Weighed**: six rules found in the code, by `docs/process/placement-checklist.md`: against this card, `BUILDER_SCHEDULING_POLICY`
  (which work is offered), `COORDINATOR_KEPT_AWAKE` (what the session is told), `BUILDER_BRIEF_FROM_TOOLING` (what is briefed) and
  `EXPENSIVE_RUN_NOT_REPEATED` (a run not made twice).
- **Taken**: this card, for both questions: `batch_bar_tripped` and `assessment_dispute_capped` are its rule at two more places, and
  `owed_trigger_named`, `ruled_in_named_feature`, `fix_state_in_tracked_row` and `work_a_fix_refuses_waits` are weighed again
  whenever `ruling_binds` or `fix_held` is.
- **Rejected**: the other four, whose ranking, wakes, briefs and gates stand whatever a ruling holds; the lane not repeating a set
  it was refused is `EXPENSIVE_RUN_NOT_REPEATED`'s, since no ruling is asked there.
- **Reopens**: one of the six changed with no thought of the arbiter's holds.

## A batch that does not land: run on, or stopped at a bar (2026-12-20, 499 T36)

- **Weighed**: a batch run again for as long as its runner is restarted, against a bar, after lane-628 ran 14 times in two hours
  and the GM asked for a change of structure (499's `request.md`, the entry of 2026-12-20 on lane-628); and what the bar counts.
- **Rejected**: every run line counted: it stopped a search for the red change at its seventh attempt, over a gate the lock refused
  and two changes gated alone (499 T36's plan section).
- **Rejected**: an owed line that names the command, for the session to ask: the runner's own ask names the attempts once.
- **Taken**: `batch_bar_tripped`, on red attempts, 6 or 90 minutes, both the task line's starting guesses.
- **Weighed**: the next day, the supervisor restarting a runner stopped at the bar up to `restart-max`, each restart stopping at once,
  as 499 T36 left it, or not restarting it.
- **Taken**: no restart, the stopped batch being no work for a runner (499 T47, 2026-12-21, commit e3d4ee7500).
- **Reopens**: a batch stopped at the bar that would have landed at its next attempt.

## A dispute over a self-assessment: until they agree, or to a cap (2026-12-07, 479 T10, 479 D21)

- **Weighed**: author and assessor answering until they agree, against an arbiter between them, which the GM proposed (479's
  `request.md`, Amendment 2).
- **Taken**: `assessment_dispute_capped`, the round arbiter already there and not a new agent, after two rounds, a guess (479 D21).
  Answers RN-100 with `assessment_dispute_capped`.
- **Reopens**: disputes reaching the arbiter in more than 5 of the last 50 landed tasks (a GUESS set here), each dispute taken as a
  task, an upper bound.

## Where an ask is filed: the active feature, or the one it names (2026-12-09 to 2026-12-12, 477 T282, T379)

- **Weighed**: an ask filed in the active feature whatever it is about, against the one it names, after
  `ask:staging-tip-does-not-compile` went into the closed 484 and was moved by hand (477 T282), and `ask:refs-json-cascade`, given
  `F=483`, was filed in 477, whose every tick was refused until 483 T12 made the fix (477 T379).
- **Rejected**: the fix settled by another feature's task, the ask left where it was: 477 T379's line offered it, and no source says
  why the other was chosen.
- **Taken**: `ruled_in_named_feature`.
- **Reopens**: a feature's ticks refused for a fix that is about another.

## An owed trigger: waited for, or named at each prompt (2026-12-09, 477 T276)

- **Weighed**: a trigger found by whoever meets it, against one named on the prompt or at a Stop, after `ask:lane-477-T241` stood
  unruled for about 7 hours from 03:53Z on 2026-12-09 while every prompt said none was due, and was found by a builder (477 T276).
- **Taken**: `owed_trigger_named`, on the prompt; no source says why not at a Stop.
- **Reopens**: a trigger that is the session's to rule and stands more than an hour (a GUESS) in the span of the last 50 landed tasks.

## Work an open fix would refuse: briefed, or waiting (2026-12-16, 477 T643)

- **Weighed**: a repair or task briefed whatever its hand-in would meet, against held until the fix is made, after repair r576 was
  briefed 3 times on 2026-12-16 for `ask:lane-551-dead-attempt`, while 477 T625, which was to make that fix, got no tree.
- **Taken**: `work_a_fix_refuses_waits`, the fix's own task past the builder count as a repair is.
- **Reopens**: a builder's hand-in refused for a fix that was open when it was briefed.

## A second arbiter's refusal offers no escape (2026-12-26, S1310)

- **Weighed**: the refusal left as it was, offering `FREEZE_OK`, which passes nothing there, in 13 of 13 from 2026-12-09 to 12-26, against
  the line taken off.
- **Taken**: `ruling_binds`: the line is off, its words unchanged on the card.
- **Reopens**: a refusal under this decision that names an escape which passes nothing there.

## The cascade's count: every tree's checks, or the asking tree's (2026-12-26, S1471)

- **Weighed**: a further attempt after the fixes of the 2026-10-11 and 2026-10-19 cascade rulings, not enough because they set the window
  and left out pre-write reads, not whose dispatches count: every tree's over one tree's changed lines, against that tree's own or its
  feature's; and the map reviews left out, as `history/01.md` tells, against counted.
- **Rejected**: the feature's dispatches: the changed lines are one tree's, so a feature in two trees would be weighed on half its work.
- **Taken**: `cascade_tripped` counts the asking tree's dispatches, the reviews among them, from when its builder took it, and starts
  again at the last ruling's time, not at its count, which may be another tree's.
- **Reopens**: a loop of checks spread over a feature's trees with no trigger, or a trigger over checks another tree made.

## A ruling's feature in the coordinator's tree: by its path, or by its name (2026-12-26, S1643)

- **Weighed**: a further attempt after 477 T321, 468 T64 and 477 T520, not enough because of a plain bug: 468 T64 joined the asking tree's
  path to the feature onto the coordinator's tree, and the two differ once one tree has closed it; the others left
  that standing. A `continue` was refused 3 times on 2026-12-25.
- **Taken**: the feature found by its directory's name, open or closed, by the reader and the writer of a ruling (`round_capped`).
- **Reopens**: a round refused after its `continue`, whatever tree asked.

## A refused dispatch in the cascade's count (2026-12-26, S1677)

- **Weighed**: a further attempt after 375 T16 and S1471, not enough because they settled which checks count and never asked whether the
  check ran: one refused at dispatch, by any guard, left a row pending for good, which the cascade counted until its next ruling.
- **Rejected**: leaving out a row still pending past its wait: a guess by age, wrong of a long foreground check.
- **Taken**: `cascade_tripped` counts a dispatch every guard let through, marked by a write kept until then, as 477 T566 did for a review's
  round; the row itself is still written at the decision, under the lock a wave's checks share. A check's bundle is ruled on first.
- **Reopens**: a loop of checks that ran and tripped no cascade because their rows were never marked.

## A ruling's facts: the session's word, or looked up (2026-12-28, S2251)

- **Weighed**: a first attempt at this trouble (RN-054): the facts a question states taken as given, against each that the ruling turns
  on looked up first. Of 771 rulings in 30 days, 7 beside RN-054's rested on a fact that did not hold, a floor
  (`measurements/2026-12-28/s2251-stated-facts/results.md`).
- **Rejected**: the session made to prove its facts in the question: it is the one that believes the old path.
- **Taken**: `ruling_binds`, its words unchanged: the arbiter's file has it look those facts up in the settings, the branches and the
  commands, the one leave it has to read outside its bundle beside the hour's section.
- **Reopens**: a ruling given since that a later one takes back over a fact a look would have shown.

## A process rule judged alone: its cap and its accept (2026-12-28, S2017)

- **Weighed**: a further attempt after 385 T16, not enough because it wired the cap and the accept to the plan review's record, and 529 T03 gave
  a rule judged alone a record of its own with neither. S1154 went five BLOCKED rounds and an accept, and its hand-in asked a sixth.
- **Rejected**: the plan review's trigger for both: a ruling on the one would lift the cap of the other, as S1029 found of repairs.
- **Rejected**: its rounds added to the plan review's: two rounds on a rule would hold the first review of a section written after them.
- **Taken**: `round_capped` counts its rounds since the last accept, under `#<task>-rule@<n>`; `ruling_binds` for it is a CLEAR verdict where the
  hand-in reads one, for the answers as they stand.
- **Reopens**: an accept that some hand-in does not read, or a third round of such a review with no ruling.

## A plan review's third round: the arbiter, or the reviewer again (2026-12-28, S132)

- **Weighed**: a further attempt after 385 T16, not enough because it set the plan cap at the other checks' two and measured nothing. Since
  2026-12-01 the arbiter accepted 67 of 68 plans at the cap, while reviews run at round 3 or later still blocked 7 of 43; a ruling costs
  0.22 M tokens, a review 0.11 M (`F494/measurements/2026-12-25/494-t14-review-worth/results.md`).
- **Rejected**: no cap: a section that never settles would be reviewed without end. The review of a process rule alone raised with it: its
  rounds were not measured.
- **Taken**: `round_capped` with `PLAN_ROUND_CAP` 4, so the arbiter rules at the fifth round, or sooner where a section's text comes back to
  one already judged after another between them, by the digest S1854 keeps with each round.
- **Reopens**: more than half of the plans that reach a third round reaching a fifth.
