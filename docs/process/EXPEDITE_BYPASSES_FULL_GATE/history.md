## The full gate first, or afterwards (2026-11-28, 461 T101)

- **Weighed**: an urgent fix waiting for the full gate, as 461 T101 did, over two hours from finished code to `main` with its place in the
  queue skipped (the request section below), against landing on its own tests with the gate after it.
- **Taken**: `named_expedite`, `own_tests_first` and `gate_owed_after`, for the rest of that session, which might call an expedite itself
  for a fault that was that day's worst bottleneck. The leave ended with the session, since he took the day for a one-time thing. The GM's
  words are in `specs/461-landing-lane/request.md`, "The GM, 2026-11-28 (evening): an expedite does not go through an hour of checks"; the
  session's reading of them was told to him and stood. Answers RN-030 with `named_expedite`. Answers RN-033 with `gate_owed_after`.
  Answers RN-034 with `named_expedite` and `own_tests_first`. Answers RN-035 with `named_expedite`.
  Answers RN-109 with `own_tests_first` and `gate_owed_after`. Answers RN-162 with `named_expedite`.
- **Reopens**: an expedited change that breaks `main` in a way the full gate would have caught.

## The stamp's escape alone, or the push's conditions too (2026-11-28, evening)

- **Weighed**: `GATE_STAMP_OK` alone, under which 461 T130 still ran a full `make done` of 652 s before its push (the request section
  below), against an escape on the push's two conditions.
- **Taken**: `gate_excused` (commit bc922d6730), which the GM approved: the same request, "The GM, 2026-11-28 (evening): the true
  expedite bypass, approved". Answers RN-033 with `gate_excused`. Answers RN-045 with `gate_excused`. Answers RN-109 with `gate_excused`.
  Answers RN-162 with `gate_excused`.
- **Rejected**: the session adding it unasked: it removes a check on `main`.
- **Reopens**: `EXPEDITE_OK` used where the GM named no expedite.

## The process's own fixes: the usual route, or this one (2026-11-28, late evening)

- **Weighed**: the approved escape filed as a task behind two others, against building it at once.
- **Taken**: for that session, a change that fixes the process went by this route, without a plan section, a review or the lane; its bound
  was that session, and changes that fix the process. The GM's words are in `specs/503-top-level-tidy/rulings-2026-11-28/part-2.md`.
- **Reopens**: the GM asking for it again.

## A landing that holds up everything (2026-11-29)

- **Weighed**: another round of the lane for a change that everything else was waiting on, against `main` moved to it by hand.
- **Taken**: the direct route, `gate_owed_after`, for that landing alone. The GM ruled it: `specs/503-top-level-tidy/rulings-2026-11-29.md`: a test left failing would be caught
  by a later run. `F461/measurements/2026-11-30/461-t243-like-restated/results.md` records the move.
- **Reopens**: a failure so let through that no later run caught.

## Two rulings kept in a folder, or a decision (2026-12-22, 503 T42)

- **Weighed**: the escape standing in the code with its bound told only in the rulings, against a decision it cites.
- **Taken**: a decision (503 request.md, 2026-12-22). The rulings' bound is kept as it was given and not widened.
- **Reopens**: the process review ruling on what may land before its full gate.
- **Measurements**: the commits that name the escape
  - `2026-12-22T22-18-38Z`: one, the commit that added it; a push's own use is not kept in git

## A chance test's fix behind the batches it mends (2026-12-24, 526 T42)

- **Weighed**: a fix waiting on `staging` for its promotion, whose batches its own fault turned red, against `develop` moved to it ahead of
  the others.
- **Taken**: `develop_for_chance_red` and `develop_tests_first`. The GM's words are in `specs/526-lane-builder-followups-16/request.md`,
  "2026-12-24: a fix of a flaky test put onto develop at once". It was done by hand that day (commits 09c9f7c63d and cf93afcade).
  Answers RN-035 with `develop_for_chance_red`. Answers RN-057 with `develop_for_chance_red`.
- **Rejected**: the tests run with promotion stopped: a fix that proved red would have cost promotion its run for nothing.
- **Reopens**: a fix put on `develop` so that turned a later batch red.

## A fix for the gate it must pass (2026-12-27, 530 T13)

- **Weighed**: a further attempt after 461 T101, 461 T130, 461 T232, 468 T44, 526 T42 and the two leaves of November above, not enough
  because the rule was too loose: a route that waited on the GM's word whatever the fix mended, one that no card told of, one for a red by
  chance alone, and leaves that ended with their occasion. `named_expedite` for every fix, or an exception for one that could land only
  through what it mends. On 2026-12-01 a test that hung stopped promotion; its fix waited behind it and `main` stood still for about 2.5
  hours (`F503/rulings-2026-12-02.md`, RN-066, and the note).
- **Taken**: `broken_gate_gone_round`. The `[blocking]` route was built already, with no card saying so. That the session may take the push
  itself where that route is stopped too is read from the GM's question there, why it had not gone by the bypass the first time. Nearer
  grounds are his of 2026-11-30 (`F503/rulings-2026-11-30.md`, RN-057 and RN-058): "you should be able to escalate those fixes to bypass
  the normal processes when necessary, right?", and why he had to remind the session of the bypass. `named_expedite`, which this
  narrows, is no ruling of his: it is the session's reading of his words, told to him (put right by 530 T20).
  Answers RN-066 with `broken_gate_gone_round`.
  Put right the same day by the coordinating session: the push itself waits for the GM's yes, as `named_expedite` has it. A question of theirs
  is not a leave, so whether the session may push unasked has been put to them; their answer settles this.
- **Rejected**: his word asked each time: the wait he objected to would be longer by it.
- **Reopens**: a fix sent round a gate that could have passed it, or one that broke `main`.

## That a fix by hand is no expedite is told in its checklist (2026-12-27, 530 T21)

- **Weighed**: a further attempt after 530 T13, not enough because a question was missing: it wrote the same sentence on this card and at the head of
  `docs/process/hand-edit-checklist.md`.
- **Taken**: the checklist's, which whoever fixes by hand reads first. `named_expedite` still sends every change the GM has not named by the
  usual route, a fix by hand among them, so nothing changes in what is done.
- **Rejected**: the sentence kept on this card alone: a hand fix is made without opening it.
- **Reopens**: a fix made by hand pushed to `main` as an expedite.

## The rule written again around `develop` (2026-12-27, S2197)

- **Weighed**: a further attempt after 461 T101, 461 T130, 461 T232, 468 T44, 526 T42, 530 T13 and the two leaves of November 2026, not enough
  because the rule was too loose, and in 530 T13 because nothing enforced the rule: the route was made when work landed on `main`, so a plain bug that stopped promotion had no command, only a push to `main` that waited on the GM. Its cause: the urgent route
  led to `main` after the work had moved to `develop`. Asked whether the session may push such a fix unasked, the GM answered: "Why would main be in
  the loop at all?  I thought develop was where these fixes matter.", "you do indeed have nmy permissioin" and "this should probably be its own process
  decision, maybe?" (the task's own title keeps the words).
- **Taken**: `mends_what_stops_it`, `broken_check_alone_skipped`, `skipped_check_run_after` and `gm_told_each_time`, with `develop_tests_first`
  as it was, all held by `make develop-fix` and promotion's runner; and `gate_excused` as the one rule for `main`. They take the place of
  `develop_for_chance_red`, `broken_gate_gone_round`, `named_expedite`, `own_tests_first` and `gate_owed_after`. His leave covers a fix of
  what would hold it back and nothing wider, so `mends_what_stops_it` still sends every other urgent change by its turn.
  Answers RN-030 with `mends_what_stops_it`. Answers RN-034 with `develop_tests_first`. Answers RN-066 with `mends_what_stops_it`.
  Kept as it is, by the GM's own ruling of 2026-11-29 (`F503/rulings-2026-11-29.md`): the direct route of a `[blocking]` task to `main`, which
  runs whether validation is on or not. His question of this day may bear on it, so the session tells him it is there.
- **Rejected**: an ident of its own beside this one: two decisions would then say how an urgent fix goes, and the old one would hold a single
  line for `main`. Promotion held until the skipped check has run: a failed build of the tools would hold back its own mend.
- **Reopens**: a fix put on `develop` so that was no mend of what stopped promotion; or a skipped check still owed a day after its fix went in.

## The hand-in lands nothing on `main` itself (2026-12-28, S2275)

- **Weighed**: a further attempt after 468 T44, 468 T46, 530 T13 and S2197, not enough because other: S2197 gave a fix that waits behind the gate it mends its
  own road to `develop`, and left standing the one of 468 T46, by which the hand-in of such a change of tests or scripts tried `main`, its builder
  waiting. In the event log it ran once, on 2026-12-02 for 468 T75, and failed. S2197 kept a direct route to `main` and spoke of promotion's.
- **Taken**: the hand-in's road goes, with the mode of `scripts/land-tooling.sh` that only it called. No rule changes: `mends_what_stops_it` puts such a fix
  on `develop`, where the GM said it matters, and promotion still tries each `[blocking]` change on `main`.
- **Weighed**: that promotion's own route has pushed nothing since 2026-12-26: 9 tries of 9 refused over one commit that does not apply to `main`.
  The road taken out went to the same `main` with the same kind of patch, and is no stand-in for it. S2458 is to mend it.
- **Reopens**: a `[blocking]` fix of tests or scripts that `main` needed before its promotion, and `make develop-fix` could not serve.

## What the command cannot end is not counted against it (2026-12-28, S2517)

- **Weighed**: a further attempt after S2197, not enough because other: its figure `works` counted every stop whose mend stood on `staging`, also those where
  `develop` held no fault. It read 199 minutes, from check-4454 (08:46Z) to 12:05Z. Four batches in a row were red there, each for a fault that a
  waiting change had brought: `develop` passed every check it was asked (the `probe` and `asked-develop` lines of `lane.jsonl`). The mends
  c32f547a34, 58d20fc5f7, d7896cc644 and 4a899feaed also conflict with that hour's `develop`, 421c003918, if only in their records (`git merge-tree`).
  Of the 20 snapshots red from 2026-12-27T23:32Z to 2026-12-28T16:02Z, `develop` was red too in two, check-4440 and check-4441, and moved 53
  minutes after the second began. Two more, check-4460 and check-4462, were judged by an old list in `develop`'s build (S2460): the first moved `develop`
  after 54 minutes; the second had 115 failed tests beside it, and its stop, begun at 13:39Z, was open at 16:02Z.
- **Taken**: `mends_what_stops_it` says which faults it is for. S2517's trigger takes the place of S2197's, its `works` counting the stops the command can end.
- **Taken**: the 199 minutes themselves are left to others. They went to the searches: S2395 (landed on `staging`) shortens the runs of check-4457, S2503 ends a run
  once its red is mended, S2414 would let `develop` take a green part of a batch, and S2497 has a standstill told until it ends. All were filed before this
  task. A stop over 60 minutes of any cause is still a miss of S2460's `works` in `RED_CHARGED_TO_ITS_CAUSE`.
- **Weighed**: that the command had not been used once. For the case it does serve and nobody saw, `develop`'s own build at fault, S2460 has the
  runner name it, filled in (`RED_CHARGED_TO_ITS_CAUSE.standing_red_told_with_fix`).
- **Rejected**: the runner putting each mend onto `develop` by itself: in these four it had nothing to put there.
- **Reopens**: a stop over 60 minutes whose fault `develop` held, its fix on `staging`, and the command not run.
