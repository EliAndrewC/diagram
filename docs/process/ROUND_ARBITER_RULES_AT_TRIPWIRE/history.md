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

## A ruling: a row of the GM's review, or the arbiter's own record (2026-10-26, 432 T02)

- **Weighed**: each ruling queued as a row of the GM's review, as 375 FR-012 had it and the `decision.md` this directory replaced
  still said, against the ruling kept in `arbiter.jsonl` and a question alone put to him.
- **Rejected**: the row: 443 of the queue's 465 open rows were not his to decide (observed 2026-10-26, 432's audit), and the GM
  had come to ignore the queue; he asked that what ends up in it be known to be important (432's `request.md`).
- **Taken**: `ruling_binds` recorded in `arbiter.jsonl` alone, a question for him written in `for_gm` (432 FR-001, T02); the queue
  itself is `GM_REVIEW_AFTER_LANDING`'s.
- **Reopens**: a ruling that decided what was his, found with no `for_gm`.

## A second red gate: a typed `make done`, or the gate itself (2026-10-21, 405 T44)

- **Weighed**: the hook asking a typed `make done` alone, against the gate's own recipe and `make land` asking, after 405
  T11's 05:09 `make land` ran its gate and landed past `red-gate@2026-10-21T05:02:38Z`, still owed (405 T44's line).
- **Taken**: `red_gate_held` asked in `done`'s first step and among `make land`'s cheap refusals on an engine landing,
  `ARBITER_OK` its escape, as 405's amendment 4 records.
- **Reopens**: a gate run past an owed red-gate trigger.

## A put-back: held for everyone, or for its author (2026-11-22, the 449 arbiter fix)

- **Weighed**: a reversal holding every check dispatch in the tree, against only those of the session or builder whose Edit
  made it, after a put-back by 451's builder on `rust/guard/shared/src/speckit.rs` refused every check of 449 T302's builder,
  which never touched the file (451's rulings on `reversal:<file>`).
- **Taken**: `reversal_tripped` stamped with its author and holding only that author's dispatches, a row naming none holding
  all; commit bce1e28014.
- **Reopens**: a loop carried on by a second session over a file its first put back.

## A unit's round count: per feature, or following the unit (2026-11-25, 451 T227, T248)

- **Weighed**: the count kept per active feature and restarted at any later batch, against following the unit and restarting
  only where its subject moved upstream, after record-format on 0097 ran four times across features on 2026-11-24 with no
  tripwire and its rounds spanned two batches ten `origin/main` moves apart (451 T227's and T248's lines).
- **Taken**: both (`round_capped`), for the reasons why.md gives; commits 358de4441d and f2d1bb9cb8. They change the record checks
  alone; a review check's two rounds stay counted within a feature. T248 narrows how the round arbiter's ruling on
  `round:modal-depiction|modal:hamlet/woodland-commons@3` was built (`specs/374-match-the-research-continued/arbiter.jsonl`): a
  fresh count for a change no earlier round saw. T227 carries out no ruling; it mended a count lost when the active feature changed.
- **Reopens**: a third round on one unit with no trigger.

## The lane's own red (2026-11-27, 461 T17)

- **Weighed**: the red-gate trigger for every run, against leaving the landing lane's own runs to the lane, the lane's tree
  and an open batch, or its runner, telling them apart so a variable set by hand changes nothing (461 T17's line).
- **Taken**: the lane's runs left to the lane (`red_gate_held`); commit 9dfdb30bcd. The ground is 461's plan D6, step 4, under its
  FR-008, that no existing check is dropped: inside the lane the tripwire is kept, keyed by task, and fires at a task's second red.
- **Reopens**: a by-hand landing that passes as the lane's.

## The reversal read: the whole log, or a screen and an index (2026-11-27, 451 T383, T392, T443, T458, T459)

- **Weighed**: reading the feature's whole event log on every Edit (78.3 ms of a pool tree's 89.8 ms Edit hook, 451 T392's
  line), against a screen of each line before its parse (451 T383, T458), a chunked read and a derived index the reader keeps.
- **Taken**: both, `CHUNK`, `WINDOW` and `STALE` GUESSes from the 2026-11-27 measurement; `SWEEP_AGE` an hour, a GUESS
  from 451 T459's line set far past that measurement's 12 ms rebuild, the longest a live writer's file stands; no rule's
  behavior changed; commits 1e57f6cae2 and d7d9ae77fe.
- **Measurements**: the read priced by chunk and by index (`measurements.jsonl` line 2).
- **Reopens**: a missed put-back, or the Edit hook back near 451 T392's 78.3 ms.

## An ended builder's put-backs (2026-12-09, 477 T278, T312)

- **Weighed**: a builder's reversal rows left for a ruling no one asks, against swept at its own hand-in and, for one that ended
  without one, after `ENDED_S` with no sign of life, after 43 such rows from trees long gone (477 T278's line).
- **Taken**: both sweeps (`reversal_tripped`), `ENDED_S` 6 hours a GUESS, for the reasons why.md gives; commit 5f7409f548.
- **Reopens**: a live builder's row swept.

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

## A work-budget stage's rounds (2026-10-28, ask:444-T02-field-round-15)

- **Weighed**: the work-budget check uncapped, against capped at two by its recorded verdicts and refused after an accept,
  after a stage's rounds 9 to 14 ran past the binding accept on `ask:444-T02-field-round-9` (the ruling's `tooling_fix`).
- **Taken**: `round_capped` for a stage, `ROUND_CAP` 2.
- **Reopens**: a stage held at its cap whose next round changed its total by more than its slack.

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
