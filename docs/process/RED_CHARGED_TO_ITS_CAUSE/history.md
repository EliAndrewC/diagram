## An ident of its own (2026-12-25, 528 T36)

- **Weighed**: which decision owns the charge, which cited none: `DEPENDENT_WAITS_FOR_REPAIR`, `FOREIGN_RED_EJECTS_NOTHING`,
  `EJECTED_COMMITS_ONE_REPAIR`, `RED_CHANGE_TAKEN_OFF_STAGING`, or an ident of its own.
- **Rejected**: `DEPENDENT_WAITS_FOR_REPAIR`: it says what becomes of work once a change is out, not whether the change should be.
- **Rejected**: `FOREIGN_RED_EJECTS_NOTHING`: it says how a stopped batch ends and forms again, which could change with every charge the same.
- **Rejected**: `EJECTED_COMMITS_ONE_REPAIR` and `RED_CHANGE_TAKEN_OFF_STAGING`: they begin once the change to put out is known.
- **Taken**: this ident, each rule as the code has it; no behavior changed.
- **Reopens**: of the last 50 changes put out for a red, all after 2026-12-25, 15% or more with a repair that had nothing to build. The bar
  is the first run's share over its whole span; the bar and the 50 are each a GUESS.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-15-51Z/` - from 2026-11-28 to 2026-12-25, 239 changes were put out for a red, 165 by promotion and 74 by
    validation, and the repairs of 37 (15%) had nothing to build: 16 of the 59 since 2026-12-18. `make lane-eject` was never used.

## The state just before the change asked (2026-12-25, 527 T05)

- **Weighed**: a red placed by who edited the file asked of `develop` alone, or of the state just before the change too; and for a check's
  finding alone, or for a crate's tests as well.
- **Rejected**: `develop` alone: it is green where an earlier change of the set brought the red, and two scenario tests put out the later
  change for it.
- **Rejected**: a check's finding alone: the cause is the same, and a crate's tests or build are 42 of the units of
  promotion's repairs, a file a check or a test names 50.
- **Rejected**: the wrong charge accepted, as the choice between a test's several changes had it, because the output shows the cause to whoever
  repairs it: the ejection is spent by then.
- **Taken**: `prefix_before_asked`. The case was read in the code and not seen to happen.
- **Reopens**: a change ejected by promotion for a red that stood just before it.

## Validation asks the state just before the change too (2026-12-25, S108)

- **Weighed**: a batch's placed red asked of the prefix before its change for the units a crate's or a hook suite's run answers, or for every
  unit a gate reads.
- **Rejected**: the crates' and suites' units alone: a check's finding in a file only the later change edited is the plainest case, and
  only a whole gate answers it. The ejection it saves costs a repair, a builder and the batch's next gate.
- **Rejected**: every placed red bisected with nothing asked: a bisection runs several gates where this runs one.
- **Rejected**: a first-pass refusal's rows left to a task of their own: the cause is the same, and an innocent change is put out by either.
- **Taken**: `prefix_before_asked`, now of validation as well, a refusal's rows with it. The case was read in the code and not seen to happen.
- **Reopens**: a change ejected by validation for a red that stood just before it.

## A failed test run again at once, alone (2026-12-25, 525 T01)

- **Weighed**: a failed Rust test's red taken as the batch's, or the test run a second time; and that run as the whole crate, or as the failed
  tests alone. The GM, 2026-12-25, of running a failed test again by itself, promoting on a pass and reporting it: "sounds good please proceed
  with that".
- **Rejected**: the red taken as it stands: 52 failures of promotion since 2026-12-22 named a failing test, 10 of them were chance, and those
  held it about 222 minutes (observed 2026-12-25, method: the lane's log).
- **Rejected**: the whole run again, which the lane had refused because it costs a whole run on every true red. A few tests in a program that
  stands built do not.
- **Rejected**: a pass kept as a green: the next run that asks for the crate would not run the test.
- **Rejected**: a pass that nobody hears of: a fault that shows now and then would reach `develop` unseen.
- **Taken**: `failed_test_run_again_alone`. The lane's log has one `test-again` row a test.
- **Reopens**: more than 2 of the first 20 tests reported had their fault in the code (a GUESS). It is looked at once 20 are reported, or on
  2027-01-25.

## A mend that comes after the repair is filed (2026-12-26, S1788)

- **Weighed**: a repair's tests run on `staging`'s tip once, as it is filed, or again when `staging` moves in their crates.
- **Rejected**: once: r724's mend came 9 minutes after the filing, named no repair as the lane reads one, and promotion waited until the
  repair was answered by hand. Of the week's 27 repairs answered moot, 12 were for a red mended on `staging` already.
- **Rejected**: asked at every step: an unrelated commit would cost a run.
- **Taken**: `mended_red_starts_no_builder`, for an open repair too, and
  `mended_red_ends_search`, asked before the search begins.
- **Reopens**: a repair closed this way whose red came back.

## A prefix red in another check than the batch's (2026-12-26, 525 T02)

- **Weighed**: a prefix's red in a check the batch is not red in read as the batch's own, as before, or passed over as a test's is.
- **Taken**: passed over, `cured_red_passed_over` widened, and `develop` not moved to that prefix. A batch may now end before its slower checks
  (`GATE_PREFLIGHT_FIRST`), so a change that does not compile would else be put out for the quick check another one fails.
- **Rejected**: only for the checks the batch never asked: one that it passed was mended by a later change, which is this rule's own reason.
- **Reopens**: a check whose red hides the one the search is for.

## The change at fault tried with its mend before it is put out (2026-12-26, S120)

- **Weighed**: a mend on `staging` asked for by crates' tests and hook suites alone, as before; by the quick checks too; and once more for the
  change at fault alone, just before it is put out.
- **Rejected**: as before: `check-3953` was red in `builder-steps`, its mend stood on `staging` 5 minutes after the search began, and 15
  minutes later the change and the mend were both put out, as repair r715. `check-3795` put out a change that was not at fault (S1303).
- **Rejected**: the line that tells of a search promising less, with nothing more asked: the ejection is the cost.
- **Rejected**: a red's whole check asked at every move of `staging`: it takes minutes, so only a commit that touches the change's files asks it.
- **Taken**: `mend_tried_before_ejection`, and quick checks in `mended_red_ends_search` and `mended_red_starts_no_builder`. The line of a search
  now says where no short run answers its red.
- **Reopens**: a change kept this way whose own red the next set shows.

## A red that is only partly `develop`'s (2026-12-26, S2032)

- **Weighed**: a further attempt after 519 T31, 526 T35 and 526 T46, not enough because a plain bug: `develop`'s own red answered, the rest of the red
  was dropped unsaid; and after 477 T500, 497 T61, 519 T29 and S23
  (`LANE_CARRIED_PAST_A_STICK`), whose rules reach one and the same cut, an unreverted change, a red already mended, and a red read as answered
  by the green of one part. Dropped as before, searched for with the snapshot's whole checks, or by its own crates' runs; and the next snapshot
  run at once, or held while the red stands on the tip.
- **Rejected**: as before: `check-4204` ran 14.8 minutes to the red that `check-4203` had shown, 22 with its probe and recheck.
- **Rejected**: the whole checks: `develop`'s part is red in every prefix, so the search would end on the chain's first change.
- **Rejected**: held until the repair is handed in: a mend by another commit would wait for a builder with nothing to build.
- **Rejected**: asked again only when `staging` moves in the red's crates, as S1788's repairs are: these hold every snapshot, and a mend may lie in a
  crate or a setting theirs reads. One crate's run costs less than the snapshot it stands for.
- **Taken**: `develop_asked_first`, widened, and `known_red_not_run_again`.
- **Reopens**: a snapshot red in a unit that the one before it was red in, with no ejection, repair or mend of it between; or promotion held an
  hour by a red that a snapshot then does not show.

## A check refused by a killed runner's leftover (2026-12-26, S1304)

- **Weighed**: a further attempt after 464 T88 and 464 T89, not enough because the rule was too loose: the one read a lock's refusal as no red
  in validation alone, the other ended a runner's gate with it on a TERM alone, and a KILL reaches the runner's pid only. The leftover waited
  out, as validation waits out a gate, or ended; how it is known; and what a refusal is read as where another run holds the tree all the same.
- **Weighed**: which decision states it: `FOREIGN_RED_EJECTS_NOTHING`, whose entry of 464 T88 rejected this one ("it says whose a red is, and
  here there is none"), or this one.
- **Rejected**: `FOREIGN_RED_EJECTS_NOTHING`: its rules begin at a batch of validation's, and a reader of promotion's reds comes here.
- **Rejected**: waited out: promotion reads nothing of its result, and the GM, 2026-12-23: "yes you can kill the leftover test run though I
  have no idea why you thought you needed my permission".
- **Rejected**: any `make` found in the tree ended: one that a session runs there by hand is not promotion's to end. It is waited for.
- **Taken**: `unrun_check_is_no_red`. Each check is recorded while it runs, and a record that stands at a runner's step is a dead runner's.
  At `check-3797`, 2026-12-24, six runs were red in `rust-changed` by this refusal alone, 63 changes were searched, and one,
  37f1ebb5b2, was put out.
- **Reopens**: a change put out for a check that a lock refused, or a run of someone else's ended as promotion's own.

## The part of a red that its search did not reach (2026-12-27, S2093)

- **Weighed**: a further attempt after S2032, not enough because the rule was too loose: `known_red_not_run_again` asked only for a red with an
  open repair, and a crate the search never came to had none. Left unsaid as before, said in a line, held as it stands, or gone on with in
  the same red; and whether a task filed by hand is a repair.
- **Rejected**: as before: `check-4217` was red in three crates, its search ended on two, and `check-4218` ran 10.8 minutes to the third.
- **Rejected**: said in a line alone: the next snapshot would still be red in it.
- **Rejected**: held with no repair: nobody would be mending it, and nothing would end the hold.
- **Rejected**: a task that only `touches` the crate: it may change it for another reason, and promotion would wait for a mend nobody is
  making.
- **Taken**: `known_red_not_run_again`, widened to each crate and suite of the red.
- **Reopens**: a snapshot red in a crate that the one before it was red in, with no ejection, repair, task or pass of it between; or promotion
  held an hour under a task that no builder has.

## The state at the change asked too (2026-12-27, S2139)

- **Weighed**: a further attempt after 527 T05, S108, 499 T04, 477 T194 and 497 T44, not enough because the rule was too loose: the first three
  asked only what stood before the change, where a red that a later change brought is green too, and the last two asked no run.
  Asked at the change for crates' tests alone, or for every placed unit; and the later changes searched by the snapshot's whole checks in
  the usual order, or by the red's own runs with the likely ones first.
- **Rejected**: crates' tests alone: a later change that alters a check's rule does the same to whoever edited the file.
- **Rejected**: the whole checks, where a short run answers the red: each prefix would cost minutes, for a red of one crate.
- **Rejected**: the likely changes alone: a test may read what no manifest names, so the others are searched after them.
- **Taken**: `prefix_before_asked`, widened in promotion and validation. In promotion `check-3716` had put out 498 T07 for a red of 509 T19's,
  and `check-4258` put out S1059 for one of S1772's. Validation's gap was read in the code, and not seen to happen.
- **Reopens**: a change ejected or refused by promotion or validation for a red that a later change of the set brought.

## A batch red only where `develop` is (2026-12-27, 525 T04)

- **Weighed**: a further attempt after S2032 and S2093, not enough because other: their hold spares a red snapshot run twice, and
  held with it work that the red says nothing against. As before, held until `develop`'s repair is in; promoted where every failed test fails on `develop` by name; or by name and by
  what it said, figures aside. And whether an open repair of such a red still holds the snapshots after it.
- **Rejected**: held: no change of the batch brought the fault, and none mends it by waiting.
- **Rejected**: by name alone: a test over a list of files fails on both sides, and in `check-4091` and `check-4092` the lists differed.
- **Rejected**: by every word but figures: `check-4060` and `check-4257` failed the same but for a clock time and a scratch path.
- **Rejected**: held after it: the next batch would wait for the same fault. It is held where the batch's own failure cannot be told from
  `develop`'s, since nothing would be put out and each snapshot would be red again.
- **Taken**: `develop_red_promoted`, and `known_red_not_run_again` narrowed by it. `main` still waits for the repair.
- **Reopens**: a batch promoted with a failure that `develop` did not have; or a red of `develop`'s carried by promotions for a day.

## A failure whose cause is gone (2026-12-27, 525 T05)

- **Weighed**: a further attempt after 501 T03, 501 T59, 501 T60, 519 T31, 525 T01, 525 T02 and 525 T04, not enough because the rule was too loose: `develop` was asked, and its
  pass blamed the batch though the cause might have gone since; the rerun comes seconds after the failure, and a longer cause fails it twice.
- **Weighed**: a failed test that `develop` passes charged to the batch, or run once more on it. And `develop` asked after the run, in it
  by stopping the batch's compiling, from the programs of the last promotion, or beside it in a second tree.
- **Rejected**: charged as before: in check-4001 the machine was mended between the batch's run and `develop`'s, and a pass was read as
  the batch's fault (the three cases held batches about 32, 8 and 10 minutes, observed 2026-12-25, method: the lane's log).
- **Rejected**: after the run: three of 42 answers came later than ten minutes after the failure: 12.2, 16.8 and 17.9.
- **Rejected**: the compiling stopped: what is half compiled is lost, and every true failure pays. The kept programs: they would have been
  `develop`'s own in 11 of 43 asks.
- **Taken**: `asked_again_after_develop`, and `develop_asked_first` in a second tree, `check-develop`. Its build directory is emptied past
  6 GB (a GUESS). Of 87 asks in the first tree none took over ten minutes, 33 about a crate not asked about before among them: median
  1.0, longest 7.58 (observed 2026-12-27, method: `minutes` of the lane's `probe` rows).
- **Reopens**: a batch promoted so after which `develop` fails a test it had passed; or `after` above ten minutes, or no answer, in more than one of
  20 `asked-develop` rows: then the second tree is built after each promotion.

## The tip asked beside the search (2026-12-27, 525 T07)

- **Weighed**: a further attempt after 497 T44, 519 T29, S1788, S120 and S2081, not enough because other: they say when `staging`'s tip is asked and which prefixes
  need no run, and the search stood still while it was asked. The whole crate or its failed tests; and before the search, between its prefixes, or beside them.
- **Rejected**: the whole crate: a test that failed twice failed alone, so its name is enough. What it gives up is a second failure of
  that crate which the first hid: the next snapshot runs every changed crate whole, so none reaches `develop` by it.
- **Rejected**: the search kept waiting: a tip still red, 33 of the 50 answers, cost 40.9 minutes that changed nothing.
- **Rejected**: the prefix under way stopped as the tip passes: a green one moves `develop`, and half a build is lost.
- **Rejected**: a repair or an open task asked by name too: a green closes those, so their crates are run whole still.
- **Taken**: `mended_red_ends_search`, its tests asked by name in the second tree beside the search. A change is put out only after the answer.
  50 such questions took 84.9 minutes from 2026-12-24 to 2026-12-27 (observed 2026-12-27, method: `minutes` of the lane's `recheck` rows with no
  repair and no task).
- **Reopens**: a change put out though the tip passed its failed tests; or searches that a pass ends later than they would have ended waiting, more often than a
  red answer spares them the wait.

## The second tree's size follows what it was built to (2026-12-27, S2216)

- **Weighed**: when the build directory of `check-develop` is emptied. At 6 GB (525 T05's guess) its first build had already filled 96% of that; once past it, a build as large
  would end past it again, and be made anew at each start of the runner, 25 to 99 a day.
- **Rejected**: a larger fixed size: the next growth of the code meets it again.
- **Taken**: `develop_asked_first` stands as it is. The directory is emptied past twice (a GUESS) what it held once built, which the lane keeps with the mark that it was built.
- **Reopens**: more than one `develop-built` row with crates in a day.

## A repair closed with nothing tested (2026-12-28, S2318)

- **Weighed**: a further attempt after 489 T77, 501 T72 and S1788, not enough because a plain bug: `check-4441`'s repair r752 was closed in 23 seconds
  on a pass of the crate's folder, given to `make` as if it were a check, and `check-4442` was red in the same test. Which of a part's units are
  checks told by the snapshot's own red checks, or by the unit's form; and whether a pass of `make` with no recipe counts.
- **Rejected**: by the unit's form: a red of a new kind would be read wrong again.
- **Rejected**: that pass counted, with the units alone told apart: the next name that is no check would close a repair too.
- **Taken**: `mended_red_starts_no_builder` stands as it is. A part keeps the checks its snapshot was red in, and in promotion a run in which
  `make` had no recipe for a word is red.
- **Reopens**: a repair closed as passing on `staging`'s tip by a run in which no test and no check ran.
