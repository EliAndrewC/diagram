## The callers of what a change altered, at promotion (2026-12-26, S1991)

- **Weighed**: the crates built on a changed one left to validation, as they were; a compile alone, at promotion, of those naming an altered
  public item; their tests there; or the tests of every crate the change reaches.
- **Rejected**: the first: on 2026-12-26 three changes broke four crates they had not touched, past the threshold of 3 in a week, and each
  stood until a later change touched the broken crate, promotion stopped while the cause was looked for.
- **Rejected**: the compile alone: two of the four compiled and failed a test.
- **Rejected**: every crate reached: following each call through every crate built on the change took minutes for one promotion.
- **Taken**: `callers_at_promotion`. It names all four from the change at fault, and adds 3.3 crates a promotion on the mean, none in half of them
  (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-26/s1991-callers/results.md`). The builders still run none.
- **Reopens**: more than 1 such break in a week met after the change reached `develop`; or `docs/process/audits/builder-dependents-tests.md`'s cost.

## A repair is told each red its promotion's search met (2026-12-27, S2092)

- **Weighed**: a further attempt after S1991, S2032 and 516 T03, not enough because the rule was too loose: the crates it picks left out
  three that one cause turned red a second time (check-4213, then check-4217 after its repair r739), and S2032 tells of the snapshot's own
  log alone, not of a red only the search met. The ways: `callers_at_promotion` followed one call
  further, or two; every crate built on the change tested once by the repair of a red in a crate its change had not
  edited; the crates red in the search's own logs named to the repair.
- **Rejected**: the calls followed further. One call does not reach `land_carry` or `programs/rest`, two of the three crates red again; two
  calls reach them and test 10.6 crates more a promotion on the mean, against 4.3 as it stands.
- **Rejected**: the repair's run. `builder-step-check` (af599045fddbe4c80) refused it: the second red was seen once, promotion met it, and it is
  the dependents' run taken out of the builders, for fewer of them, without the GM's word. It holds all three crates, 67 for r739.
- **Taken**: the names. The brief says each crate red in the search's logs and not in the promotion's own. It would have named `land_carry`
  to r739, and nothing to any other of the week's 36 repairs. `measure_where` and `programs/rest` were in no log of check-4213, and are
  still met at the next promotion (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-27/s2092-further/results.md`).
- **Reopens**: a second repair in a week whose next promotion is red by the same cause in a crate neither changed; the repair's run then
  goes to the GM with the count.

## The tests that read a document, run by the builder who changed it (2026-12-26, S1577)

- **Weighed**: a further attempt after S1747 and 496 T35, not enough because each asked about certain files only: `make builder-checks`
  testing every crate that declares it reads a document or a setting the work changed.
- **Rejected**: 0.55 crates more a commit, about two minutes for the one tried, and none of the three faults that came back would have been
  caught: their changes were documents and comments, which compile nothing (`comments_compile_nothing`).
- **Rejected**: `make builder-checks` writing the modal checks' agent files, built and taken out: the GM's word is still wanted, as S1747's
  entry says. S1777 has the promotion runner write them.
- **Taken**: no change; promotion runs those tests.
- **Reopens**: the threshold of `docs/process/audits/declined-document-readers-at-builder-checks.md`.
- **Measurements**: `docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-26/standalone-s1577-document-readers/results.md`.

## A task's own section asks for no second green (2026-12-27, S2230)

- **Weighed**: a further attempt after 516 T01 and S1831, not enough because the rule was too loose: a green was of the whole tree, whatever
  the checks read. A green kept by the files each check reads; or kept where what moved is read by none.
- **Rejected**: one kept for each check: process-idents reads every document outside `specs/`, so an edit there owes a run all the same, now a
  median of 5 s.
- **Taken**: the second, in `green_confirmed_at_hand_in`: the text of a standalone task's own file, and a run asked where nothing moved. Of 280
  such greens in ten busy hours 41 followed an edit of that file alone and 46 no edit seen; of 128 in the next 24 hours, 11 and 14
  (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-27/s2230-greens/results.md`).
- **Reopens**: a promotion red on a standalone task's own file in work whose green stood so.

## A hand-in that goes on after a stop is refused over a known red (2026-12-27, S1808)

- **Weighed**: a further attempt after 516 T01, not enough because the rule was too loose: a hand-in going on after a stop was asked for
  the code edited since and nothing else, so 525 T02's edit of a history file went in seconds after its own check had found it at fault.
  Asking a green of the documents too; the hand-in asking the checks itself; or refusing only what the builder's last check found red.
- **Rejected**: a green of the documents: 148 of 363 such hand-ins had no check since their stop, so each would owe one more run and a
  builder's turn, for faults that have held up no promotion; and 1 of 99 of them landed one, against 3 of 89 whose green was confirmed.
- **Rejected**: the hand-in asking them itself: the GM ruled that out in 516 T01.
- **Taken**: the third, in `green_confirmed_at_hand_in`. Of 1,461 hand-ins in 4.5 days 2 went in over a check that had ended red
  (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-27/s1808-red-hand-ins/results.md`).
- **Reopens**: a promotion red for a document edited between a hand-in's stop and its going on, with no check run between.

## A make file's new target or command, held to its lists in the builder (2026-12-28, S862)

- **Weighed**: a further attempt after S1747 and S1577, not enough because the rule was too loose: they weighed documents, settings and
  faults seen once, and left the make files out; two tests of those have since turned four promotions red in three days. Testing every crate
  that declares a moved read; those on a test program that stands; the two tests alone, in a small crate built for each change of a make
  file; what they ask as a check that compiles nothing; and the tests of the `make builder-checks` recipe, for a change to it.
- **Rejected**: the first: 4,437 crate runs in five days, for at least 12 faults in 30, some 20 by the rate of the repairs whose log is left.
- **Rejected**: the second: such a program stands for about one crate in 25 in a builder's tree.
- **Rejected**: the third, built and taken out: `builder-step-check` (aff47536994414386) refused 11 to 64 minutes a day of builds to compare
  text with text, where 17 of 77 such changes add a target or a command.
- **Rejected**: the fifth, as a step: 9 minutes a day for two reds in 30 days (r626, r718). The recipe's own comment names the tests
  instead.
- **Taken**: the fourth, `make_lists_in_builder`, as that agent proposed: it names all four faults and stops none of 87 sound changes; the
  lists are read from the tree, so an older build answers right
  (`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-28/s862-declared-readers/results.md`).
- **Reopens**: a third red of the recipe's tests, counted from 2026-12-28; or another test of a declared read, the agent files' apart
  (S1777), red at two promotions in 30 days from then for work that did not name its crate (both GUESSES).

## Two of a builder's four doubted steps go to validation (2026-12-28, S2274)

- **Weighed**: a further attempt after 462 T629, 477 T576, 485 T58 and S2320, not enough because other: the first three put a step in every run with no one
  weighing its cost, and the last made the steps cheaper and left them there. `builder-step-check` had refused four steps of `make
  builder-checks` (S2256): the spec lint, the comment form, the format, and the question whether a change is of comments alone.
- **Taken**: `earlier_only_if_develop_breaks` served and unchanged. The spec lint and the comment form go: 24 red runs in 5 tasks in five days for
  118 minutes, and neither fault breaks `develop`. `make static` asks both.
- **Taken**: the kind of a change is asked only with `CRATE=`: 517 of 1,188 runs of 2026-12-28 named none, where nothing compiles whatever the answer.
- **Rejected**: that question moved into the test run, as the reader proposed: starting it may compile the tree's own tools, which a change of
  comments is not to do (`comments_compile_nothing`).
- **Rejected**: the format taken out. The reader's 40.8 minutes in two days added up crates formatted side by side; by the clock they were 10.5, and
  5.0 on 2026-12-28. 39 runs that day were red on it before any compile. Each would have gone on to a wait for a slot, 17 s in the mean, and
  a compile, 9 s at the median when red: about 17 minutes. Its row asks for a reader again.
- **Measurements**: `docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-28/s2274-four-steps/results.md`.
- **Reopens**: the format above 15 minutes a day by the clock, or its red runs under 10 a day (both GUESSES).

## The changed hooks' suites go back to promotion (2026-12-28, S1686)

- **Weighed**: the setting left at `rust-changed` alone, where a hold of 2026-12-21 over two suites red in promotion's own tree had put it
  until 501 T01 landed; or the suites put back. And the default, which still named the lint taken out on 2026-12-05.
- **Rejected**: leaving it: 501 T01 landed (3c2b9842e6) and nothing put the suites back. No ruling asks for the hold, and with validation
  forming no batch either, suites stood red on `develop` unseen: three mended by S1933, five by S1977, found only by running them all.
- **Taken**: the default of `check-tier-checks` is `rust-changed hooks-changed`, as `correctness_at_promotion` and `lint_at_validation` say,
  so a setting put back or a lost record gives them. The standing value is changed by `make tiers SET=`, never by a task's commit
  (`SETTING_CHANGED_WITHOUT_TASK.set_without_a_task`).
- **Reopens**: suites red at promotion for its own surroundings and not for a change, again: mend those suites, and end any hold with
  the command that lifts it named in the task it waits for.

## No open task's file asks for a second green (2026-12-29, S2484)

- **Weighed**: a further attempt after S2230 and S2473, not enough because the rule was too loose for one file alone: S2230 freed the text of a
  standalone task's file, and not its fields, a task filed or a feature's task, and S2473 told the builder to run the checks again. Of 19
  hand-ins refused for documents since 2026-12-28T20:42Z, 8 had open tasks' files alone moved.
- **Taken**: all of those freed, in `green_confirmed_at_hand_in`. `process-idents` refuses nothing for an open task, and tells what its fields will
  owe, as `make decide` does. S2230 asked the whole tree where a feature's file was in the work, for the spec lint, which S2274 took out.
  A run is still asked for a file over the size bar, a ticked box, a task's file gone, and a task filed whose path a decision's files name.
- **Rejected**: the hand-in running the checks itself: the GM ruled that out in 516 T01. Histories freed too: `process-idents` reads them.
- **Reopens**: a promotion red on an open task's file in work whose green stood so.
- **Measurements**: `docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-29/s2484-task-files/results.md`.

## A new verb of the gate, held to its lists in the builder (2026-12-29, 532 T88)

- **Weighed**: a further attempt after S862 and S1747, not enough because the rule was too loose: S862's check read a recipe's command only where its
  verb was listed in part already, so a verb on no list passed it and put a change out of `staging` (check-4780, r765). S1747 refused a question of
  its own at each hand-in, for the launcher's verbs, over one fault (check-4030).
- **Taken**: `make_lists_in_builder` widened: the same run asks, of each verb the work moves, `OPERATIONS`, `BARE` and the launcher's
  `gate_program`. No step is added. It starts for a make file moved, as it did,
  and for a program's `VERBS` or either list moved.
- **Rejected**: starting it for a make file alone, though every change since 2026-12-26 that added a verb moved one: a verb that a hook starts has
  no recipe, and three days are few (the plan review).
- **Measurements**: `docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-29/f532-t88-verbs/results.md`.
- **Reopens**: a promotion red on a verb's lists that `check make-lists` was asked of and passed.
