## The GM's waiver or an agent past the cap, and the tripwires (2026-10-10, 375 T16, FR-010, FR-011)

- **Weighed**: a check past its round cap waiting on a waiver in the GM's words (`REVIEW_ROUNDS_OK`), against an agent that
  rules on the process at the cap, from the GM's request of 2026-10-10 recorded in 375's `request.md` that progress not stop
  at a round cap and a loop be caught when it happens; and the tripwires firing as a pattern appears, against a timer.
- **Weighed**: every extra round approved by the GM in advance, as he had done for one feature that ran without him
  (`specs/503-top-level-tidy/rulings-2026-10-04.md`), against a ruling at each cap.
- **Taken**: the round arbiter's one binding ruling (`ruling_binds`) on a round cap (`round_capped`, record checks capped at
  two like the review checks) and on the A -> B -> A, second red gate and cascade tripwires (`reversal_tripped`,
  `red_gate_held`, `cascade_tripped`), each holding only what would feed the loop, for the reasons why.md gives; commit
  6ae1baf407.
- **Measurements**: the cascade wire's threshold from 372's waves 98 to 111 (`measurements.jsonl` line 1).
- **Reopens**: a tripwire past 5 of the last 50 landed tasks, each trigger taken as a task (10%, an upper bound, a GUESS), or
  an `ARBITER_OK` escape in that span.

## The cascade's count and its re-arming (2026-10-10, 375 T16, amendment 1)

- **Weighed**: counting every check dispatch, as the threshold's measurement did through the feature report (375 plan D8,
  D9), against the dispatches the record-check hook sees, where the wire was built (record, modal and impl-drift); and a ruled
  cascade left silent, as batch 3 first built it (commit a684fbe80f, "a ruled cascade does not re-trip"), against live after
  any ruling.
- **Taken**: the hook's own count, commit 6ae1baf407, no source weighing why the review checks are left out; the wire live
  after any ruling, its trigger advancing and firing again only once `CASCADE_MIN` more dispatches since still pass the ratio,
  "one round's worth of checks, after a `continue` or an `accept` alike" (375 plan amendment 1; 375 T16's verify note,
  "raised per ruling"), commit 2d81ceb0c7.
- **Rejected**: a ruled cascade silent for the rest of the feature, by amendment 1.
- **Reopens**: a review-check loop the count misses: more than one review dispatch a changed line over `CASCADE_MIN` with no
  trigger.

## The escape only where the arbiter is missing (2026-10-10, commit f997b79add; no task records it)

- **Weighed**: `ARBITER_OK` as the arbiter's holds' open escape, as 375 plan amendment 1 lists it, against taken only where
  `round-arbiter` is missing from the session's agent list, since Claude Code picks up a new agent file mid-session (it picked
  up `round-arbiter`'s own on 2026-10-10, as that commit's refusal says), the one case the arbiter cannot be dispatched.
- **Taken**: the narrowing, in the refusal's words, commit f997b79add, a 375 follow-up; its restart advice cut by 451 T170's
  message budget (commit a231b80c2c), the limit kept.
- **Reopens**: an `ARBITER_OK` escape with `round-arbiter` in the agent list.

## A ruling's tooling fix: prose, or an open item (2026-10-10, 379 FR-001 to FR-004)

- **Weighed**: an arbiter's recommended fix stated in its ruling's prose, against a field of its own that holds the
  feature's ticks until it is made or declined, after a ruling of 2026-10-10 recommended filing its fix as a tooling row
  and nothing filed it (379's spec).
- **Rejected**: filing the fix as a tooling row: that is how the first was lost.
- **Taken**: `fix_held`, made in the feature at hand or declined as an overhaul to the GM's review, the closing check holding
  it too, for the reason why.md gives.
- **Reopens**: an open fix holding a feature's ticks for work that cannot make it.

## The arbiter before the GM, and no waiver past a cap (2026-10-10, 379 FR-007, FR-009, FR-010)

- **Weighed**: a session stopping to ask the GM how the process should go (a cap, a waiver, a stuck choice of route), against
  asking the arbiter first, as the GM's approval of 379's amendment 2 asks; and the review cap's `REVIEW_ROUNDS_OK` kept,
  against retired.
- **Taken**: `asked_first`, through one command that records the question as a trigger and builds its bundle; the spec
  review's cap of five (the GM's ruling of 2026-09-12) to the arbiter too; `REVIEW_ROUNDS_OK` retired, its refusal naming the
  arbiter.
- **Reopens**: an ask the arbiter returns as the GM's to answer in more than 5 of the last 50 landed tasks (10%, a GUESS).

## A batch at the cap: a ruling each, or one (2026-10-11, 375 amendment 2, FR-017)

- **Weighed**: a ruling for each unit at its cap, against one for every round trigger owed at once, after 343's 15 pop-ups
  reached the cap together, from the GM's approval of 375's amendment 2.
- **Taken**: one ruling with exceptions (`ruling_binds`, `BATCH=1`), a spec review's own rounds ruled alone; rounds the
  session names ahead of their cap may join it.
- **Reopens**: a batch ruling whose exceptions outnumber the units it rules alike.

## A batch: every queue's rounds, or one queue's (2026-12-24, 516 T67 and three rulings' fix)

- **Weighed**: every owed round trigger ruled together, against those of the ruled trigger's own feature and page queue, after
  finished rulings were refused over other features' rounds (`ask:510c-source-reader-cap-0449`, `ask:512-stone-third-rounds` and
  `ask:518-0547-source-reader-3`, the last over 48 of them).
- **Taken**: `ruling_binds` by feature and page queue, a row naming its queue where a pages tree filed it; the prompt's owed line
  leaves a running queue's rounds to it, and so does a batch made outside the pages trees: a row that names no queue goes
  with every queue's of its feature, so the coordinator's batch still took in rounds a running queue was ruling. One named in `TRIGGERS=` is no exception: its
  hold ends with the queue's own ruling, or with the queue.
- **Reopens**: one cause ruled differently in two queues' batches.

## A page's round at the coordinating session's prompt: named, or left to its page (2026-12-24; in no task, the commit that adds this entry)

- **Weighed**: a research page's round named once its queue ends (516 T67, the entry above), against never named there.
- **Rejected**: once its queue ends: 127 of the about 130 triggers owed were pages', and the line stood in the session 938 times on
  2026-12-24, telling it to rule what it had been told to leave.
- **Taken**: the prompt's owed line names no round on a page (`q:`). The trigger stands and refuses that page's next check, so the session
  at work on the page rules it (`round_capped`). A pop-up's round is named once its queue ends, as before.
- **Reopens**: a page left unfinished because nobody was told of its round.

## A quote-check fix that keeps failing (2026-10-19, 399 FR-002 to FR-004, FR-006)

- **Weighed**: every quote-check pass counted (391's row 5), against the passes told apart by the kind of edit before them,
  from 0251's six passes; the GM's ruling, recorded in 399's `request.md`, takes the kinds and sends kind B, a fix that keeps
  failing, to the arbiter.
- **Rejected**: counting every pass: two of 0251's six were owed only by another check's few-word fix (kind C,
  `QUOTE_CHECK_SETTLED_BY_OTHER_FIX`'s).
- **Taken**: `quote_fix_held`, counted per footnote across sessions and landings, `HOLD_AT` 2; a footnote flagged twice
  unchanged not held, for the reasons why.md gives.
- **Reopens**: a footnote held where no fix was tried.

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
- **Taken**: both (`round_capped`), for the reasons why.md gives; commits 358de4441d and f2d1bb9cb8.
- **Reopens**: a third round on one unit with no trigger.

## The lane's own red (2026-11-27, 461 T17)

- **Weighed**: the red-gate trigger for every run, against leaving the landing lane's own runs to the lane, the lane's tree
  and an open batch, or its runner, telling them apart so a variable set by hand changes nothing (461 T17's line).
- **Taken**: the lane's runs left to the lane (`red_gate_held`); commit 9dfdb30bcd.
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

## A plan review's third round: the session's memory, or the guard (2026-10-18, 385 T16)

- **Weighed**: a plan round past the cap held back by the session remembering the rule, against the round guard counting a
  plan review's rounds per task and tripping at the cap, the arbiter's tooling fix on `hour:385-approach-checklist@9`.
- **Taken**: `round_capped` for a plan review, `PLAN_ROUND_CAP` 2 a task.
- **Reopens**: a plan round past the cap run unrefused.

## A round count's start: the task's, or its own (2026-12-10 to 2026-12-16, 477 T342, T581, T601)

- **Weighed**: a plan round counted through the task's earlier settled rounds and a spec pass running on past its FAITHFUL,
  against a repair section's rounds counted from its own heading and a FAITHFUL ending the pass, after repair r437's first
  review was called round 3 and cleared by an accept, r560's taken as 485 T76's round 3, and 483's next amendment refused as
  round 8 of a pass already FAITHFUL (each task's line).
- **Taken**: both (`round_capped`), for the reason why.md gives.
- **Reopens**: a first review refused as a later round again.

## Where a ruling counts: the tree that asked, or any (2026-11-27 to 2026-12-14, 451 T482, 463 T93, 477 T321, T520)

- **Weighed**: a ruling or a trigger read only where it was written, against read wherever the feature's record stands, after
  a ruling recorded in a pool tree left its trigger owed in the common directory and the arbiter was dispatched again (477
  T321), a cap guard refused a round a `continue` allowed for its ruling sat in the coordinator's record (477 T520), a tree's
  second red gate was owed where no reader looked (463 T93), and a ruling discharged a red gate no guard owed (451 T482).
- **Taken**: a trigger owed and ruled once wherever it is asked (`ruling_binds`, `red_gate_held`, `round_capped`), and a
  ruling on an unowed trigger refused, naming the owed one.
- **Reopens**: a ruled trigger named owed again.

## A fix built inside the task that lands it (2026-11-30 to 2026-12-14, 451 T182, 477 T196, 486 T11, T16)

- **Weighed**: an open fix holding the very task that builds it, against settling it with that task's landing, after 451
  T177's fix could not be settled (`make arbiter-fix-done` wanted its test on main) and a batch's ticks were refused for a fix
  already handed in on a task the batch lacked (477 T196).
- **Taken**: `fix_held` settled by the done row in the hand-in commit that carries the fix (451 T182's settling at the
  landing retired by 486 T16), its state a tracked row naming its task, read from the tree judged (486 T11, T16).
- **Reopens**: a fix held open past the landing that carried it.

## An open fix's hold: the whole feature, or the ruling's part of it (2026-12-20, 494 T75)

- **Weighed**: an open fix holding every tick of its feature, against holding the ruling's task and the feature's closing alone
  where the fix is a task being worked, after the fix of a ruling on 490 T92 held 490 T94's hand-in about 50 minutes on
  2026-12-19 (494 T75's line).
- **Rejected**: the narrower hold for any fix filed as a task, since a filed task can wait for days with nothing bringing it back;
  and for a task on the run list with no builder, since the list runs to hundreds of tasks.
- **Taken**: `fix_held` narrowed while a builder's tree holds the fix's open task or it is prioritized, for the reason why.md
  gives; the fix's own task stays held, so its hand-in carries the fix, and the builders' queue reads the same rule.
- **Reopens**: a feature's fix found open with its task closed.

## The card's rules (2026-12-16, 485 T136)

- **Weighed**: keeping the guard-table rows this ident held whole, the review checks' green-gate, occasion, one-unit and
  hourly glyph rules among them, against the arbiter's own rules alone.
- **Rejected**: the whole rows: those rules are `REVIEW_ON_GREEN_GATE`'s, `REVIEW_OWED_ON_OCCASION`'s,
  `REVIEW_ONE_UNIT_PER_DISPATCH`'s, `GLYPH_CHECK_HOURLY`'s and `PORT_DEFERRED_REVIEWS_RECORDED`'s, and the kind C settlement
  `QUOTE_CHECK_SETTLED_BY_OTHER_FIX`'s.
- **Taken**: the eight rules of the card.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-16T09-45-37Z/` - in the span of the 50 landed tasks from 2026-12-13, 22 round, 3 reversal
    and 1 cascade triggers ruled and 50 asks, no red gate, none owed, no `ARBITER_OK` escape: 4 tripwires, under the
    trigger's 5.
- **Reopens**: a stop this card no longer covers (a green-gate, occasion, one-unit or glyph round) being sent to the arbiter
  as if it were one of its rules.

## An accepted spec that changes: the count goes on, or begins again (2026-09-12, 503 T43)

- **Weighed**: five rounds for the life of a spec, against five for each time it is brought to acceptance.
- **Taken**: `round_capped`, begun again. The GM ruled it: `specs/503-top-level-tidy/rulings-2026-09-12.md`: the cap was meant for a spec's first writing, and work under way
  changes specs that were accepted.
- **Reopens**: a spec accepted and changed again so often that its rounds, added up, pass ten in a week.
