# Feature 525: a failure in promotion costs minutes, and only the change that caused it

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-25

**Status**: Open

**Affects**: tooling, review process

**Approved**: the GM, 2026-12-25, "sounds good please proceed with that"

**Input**: this feature's `request.md`, whole; its last section, "2026-12-25, about 2:10 PM ET: the strategy signed off", rules. The approval
answers the four points that stand there, numbered as here. `numbers.md` and `night-1225.md` are evidence, not his words. What is neither his
words nor those four points is listed under Choices.

## Why

Promotion tests a batch of changes from `staging` and moves `develop` to it. From 2026-12-22 to 2026-12-25T19:09Z, 64 of 517 batches failed,
and after a failure the next promotion came a median 18 minutes later, 1,610 minutes in all. Of the 52 failures that named a failing test, 10
were tests that fail by chance, and those 10 held promotion about 222 minutes.

Those figures, and every one below with no other source, are observed 2026-12-25, method: the `snapshot`, `run`, `probe`, `recheck`, `eject`,
`waits`, `lock-waited` and `moved` rows of promotion in the lane's log (`l7r-lane/lane.jsonl`), the attempts' logs beside it, and the `Phase`
rows of promotion's tree, all since 2026-12-22T00:00Z. Nine of the 10 are `numbers.md`'s own reading of the logs, and the tenth
is check-4003. Two that it lists as chance are taken out, since each was a real fault mended in the code: check-3894 (bff1dab473) and check-3902
(38f1f44f6c), whose batch failed `builder-steps` as well.

## Scope

Four points, and nothing beyond them. Each says what stands, why the recent cases got past it, what is required, the rule it changes, what was
tried before, and how we will know. A rule is named as `<IDENT>.<rule>`, its card in `docs/process/<IDENT>/`.

Out:

- Compiling less in general: "That feels like it shouldn't be part of this feature unless it has to do with promotion-specific aspects of
  building" (the GM, about 2:00 PM).
- A tier of fast tests alone, standalone S972. The signed strategy leaves it out. S972 stays open: the GM is
  told the measured result, 4% of the batches' minutes saved and 23 of 31 real failures missed (`numbers.md`), and decides.
- How a bad change is found, taken out and repaired. Promotion takes it out and goes on without it already, and a run after a failure mostly
  uses again what has passed: both left the strategy.
- Filings that compiled and tested. Built already as standalone S1524 (53d78f25ff), so no task here.
- Validation, which is held since 2026-12-22 on the GM's word. Nothing here turns it on or changes its own runs.
- The checks a builder runs, and the hooks' suites, which promotion does not run now (528 T96).
- New checks for promotion. The reads of the whole repository (tables, links, pointers, file sizes) left it on 2026-12-24 for `make static`
  (491 T30), and bringing one back is a question for `CHECK_RUN_AT_LATEST_STAGE.earlier_only_if_develop_breaks`.

## Point 1: a failed test is run again at once, alone

**What stands.** Two reruns, both for the suites of hooks and neither for a Rust test. `RED_CHARGED_TO_ITS_CAUSE.moving_suite_red_run_again`
is promotion's (`lane_tier/src/snapshot/red/stray.rs`): it acts only once the search for the culprit has begun, and has never run. The other
is validation's (`lane_batch/src/run/flaky.rs`). For every other failure the lane says it is not tried again, since a retry "would cost a whole
run on every true red" (`lane_batch/src/halve.rs`). After a failure promotion does run the failed crate again on the tip of `staging`, but only
where newer work there touched it (`red/tip.rs`): that asks whether the failure is mended, not whether it was chance.

**Why the cases got past it.** Nothing asked. In check-4003 one test failed on a comparison of two times, and the change was about to be taken
out when the session stopped the runner; run again by hand it passed four times of four (the session's account).

- **FR-001**: When a test program ends with failed tests in promotion, those tests are run again at once, once: by name, in the program
  already built, one at a time, with no other test of that program beside them. The rest of the batch goes on meanwhile.
- **FR-002**: Every failed test passes: the program counts as passed, and with nothing else failed the batch is promoted. A test that fails
  again is dealt with as today. A test that passed beside one that failed again is charged to no change, and is reported.
- **FR-003**: Not run again, and dealt with as today: a build that fails; a program that ends without naming the test that failed; a check
  that is no test. However many tests failed, all are run again.
- **FR-004**: The same holds in every run promotion makes of the tests, a search's and `develop`'s among them, or a chance failure there would
  charge the wrong change.
- **FR-005**: Each test that failed and then passed is reported as a task, which the runner files itself once the batch is dealt with. The task
  names the test, its crate, the batch, both outputs, the machine's load, whether `develop` holds the test, and each change of the batch that
  touched the crate. The outputs are kept with it, since the lane keeps only its last 50. Where an open task names that test, the new case is
  added to it and no second one is filed. A report that cannot be filed wakes the session.
- **FR-006**: A real but rare fault is not hidden by the pass:
  - the pass is kept as no green of the crate, so the next run that asks for the crate runs the test;
  - the task is closed by a cause found and mended, in the test or in the code, never by the test passing again;
  - a test reported a second time within 7 days (GUESS) puts its task at the front of the queue;
  - where the batch brought the test or changed its crate, the task starts from that change as the likeliest cause.

**The rule**: a new one of `RED_CHARGED_TO_ITS_CAUSE`, `failed_test_run_again_alone`. `moving_suite_red_run_again` stays for the suites, and
both end a passed batch by the same step.

**Tried before**: 501 T03 and validation's rerun, each built on a case of a hook's suite. The reason given against more, a whole run for each
true failure, does not hold here: a few named tests run in a program that stands built.

**How we will know.** It works: minutes promotion stood after a failure that a rerun answers, about 222 over 10 cases before, none after. It broke
nothing: of the first 20 tests reported, how many had a fault in the code and not in the test; more than 2 (GUESS) and the rule is weighed
again. It is used: the reruns, counted in the lane's log.

## Point 2: what takes seconds runs before the compiling

**What stands.** The gate and the builders do so: `GATE_PREFLIGHT_FIRST.cheap_first` and `builder_checks_cheap_first`. Promotion does not. It
runs the checks the setting `check-tier-checks` names, now `rust-changed` alone, and then `builder-steps`, put last "because it then uses the
program the checks have built" (`lane_runner/src/runner/check.rs`). That reason ended on 2026-12-24, when promotion began to use `develop`'s
kept tools (a209f79190). Within `rust-changed` a group's builds all come before its tests, those of programs already built among them
(`rustc/src/rustc/once.rs`, `side.rs`).

**Why the cases got past it.** `builder-steps` failed in 8 of the 64, four times alone. It takes about a second, and was told a median 6.8
minutes after the run began, 37.0 in check-3923. The first test of a batch that compiled began a median 3.4 minutes after its snapshot (204
batches since 2026-12-23T22Z), and 21.3 at the longest.

- **FR-007**: Promotion's quick checks run before anything is compiled, and each failure among them is told before any compiling starts. When one
  fails, `develop` is asked that check at once. Where the same finding stands there, the run goes on, and FR-010 decides at its end. Otherwise
  the run ends, and the failure is dealt with as today. `builder-steps` is one of them. So are the questions the runner itself asks of a
  snapshot: a task id used twice, a revert that `develop` lacks, a feature closed with work owed.
- **FR-008**: A check's place comes from what it takes, read by the runner in the lane's own log: the checks run in the order of their median
  time over the last 20 runs (GUESS), the shortest first. A check that can compile, or that runs crates' tests, is
  never a quick one, whatever its median, and comes after all of them: `rust-changed` has had a median under a minute, and then a run of 14. The
  runner tells such a check by what its command calls, not by a list, and every other check is a quick one. A check with no run yet goes first
  of its kind, and takes its place from the next run on. So nobody lists an order, and nobody has to remember it when adding a check.
- **FR-009**: Within `rust-changed`, a test program that stands built is run while the compiling goes on, not after it. Nothing is
  listed here either: the run asks this of each crate already. These are the tests that read tables and lists, wherever the change
  touched the table and not the crate. A failure there is said at once and does not stop the compiling.

**The rule**: a new one of `GATE_PREFLIGHT_FIRST`, `promotion_cheap_first`. `BUILDER_STEP_WEIGHED.asked_at_promotion` stands: the check is still
promotion's and still in no builder.

**Tried before**: 516 T08 put `builder-steps` last. 516 T55 ran one group's tests beside the next group's builds, which left a built program
waiting for its own group. 491 T30 took the slowest reads out and left the order alone.

**How we will know.** It works: the time from the snapshot to a quick check's failure, a median 6.8 minutes before. After, under 1 minute: the
set-up (0.17 minutes or less in nine batches of ten) and the checks themselves. It broke nothing: failures met only in the batch after one that
a quick check ended; more than 2 of the first 20 (GUESS) and the early end is weighed again. It is used: the runs a quick check ended.

## Point 3: a failure no change caused holds up nobody

**What stands.** More than the session told the GM. By `RED_CHARGED_TO_ITS_CAUSE.develop_asked_first` promotion runs the failed crate on
`develop` before it charges anyone (`red.rs`, `red/bisect/base.rs`, `beyond.rs`, `placed.rs`). It works, and in promotion: it was asked after
42 of the 64, a median 2.4 minutes after the run ended and 9.3 at the longest, and `develop` failed too in three. `FOREIGN_RED_EJECTS_NOTHING`
is validation's alone.

**Why the cases got past it.** What is missing is what is done with the answer:

- check-4000: `develop` failed the same three tests, and was seen to a minute after the run ended. Nobody was charged. But the batch stayed
  behind `develop`'s repair all the same, and the next promotion came 33 minutes after the failure; 15 and 13 minutes after check-3854 and
  check-3863.
- check-4001: the same three tests, but `develop` passed. The cause of both was the machine: another `awk` had been installed at 16:50Z, and
  was mended by hand between the batch's run and `develop`'s (the session's account). `develop`'s code was
  the same in both answers. A pass on `develop` is read as the batch's fault. Only a mend that
  reached `staging` in time ended the search for a culprit.
- check-4003 was no such case. The failing test came with the batch's last change, so `develop` does not hold it and its pass said nothing;
  the record named the right change. Point 1 answers it.

- **FR-010**: Where each failed test of a batch fails on `develop` too, and each finding of a check stands there, the batch is promoted, and
  `develop`'s one repair is filed or joined as today. The same finding is the same complaint of the same file or step, its figures aside: in
  check-3925 both sides had one file past its stated size, by 1,052 bytes and by 1,109. A test that lists findings is compared by them. Not where
  a build failed on either side, since it hides what else may fail, nor where one failure is the batch's alone: then as today.
- **FR-011**: Where `develop` runs the failed tests and they pass, they are run once more on the batch, alone, before a change is charged or a
  search begins. They pass: no change caused the failure, the batch is promoted, and the report of FR-005 says that they failed twice, that
  `develop` passed, and that the cause is likely the machine. They fail: as today. The program the batch built is kept for it, so that nothing
  is compiled again. Where `develop` does not hold the test, its pass is no answer, the line says so, and the failure goes on as today.
- **FR-012**: A test that has failed twice is said in the lane's log at that moment and not at the run's end. `develop`'s answer is said
  within ten minutes of the failed test in 19 of 20 failures where it is asked, also when the run would go on longer; the plan chooses how. What
  was done is said as soon as it is known. A line that asks nothing of the session wakes nobody.

Today `develop` is asked only when the batch's run is over, since both use promotion's one tree. From the first failed test to that end took a
median 2.1 minutes, more than 5 in 9 of the 52, and 25.2 at the longest. Three answers came later than ten minutes: 12.2, 16.8 and
17.9.

**The rule**: `RED_CHARGED_TO_ITS_CAUSE.develop_asked_first` is changed: a failure `develop` has is still owed as one repair, and no longer
holds the batch. FR-011 is a new rule there, `asked_again_after_develop`.

**Tried before**: 519 T31 and 526 T35 made promotion ask `develop` of every kind of failure. They weighed whom to charge, and not what becomes of
the batch; and no source weighs a cause that has gone by the time `develop` is asked.

**How we will know.** It works: the minutes from "`develop` fails too" to the batch's promotion, about 32, 8 and 10 in the three cases, and
after it under 3 (GUESS), what moving `develop` takes. And the minutes from the failed test to
`develop`'s answer: 39 of 42 within ten now, 19 of 20 after. It broke nothing: a batch promoted so after which `develop` fails a test it had
passed; none is allowed. It is used: the batches promoted by FR-010 and FR-011, each counted.

## Point 4: where the time goes after a failure is measured, and only what shows is mended

**What stands.** The log has a row for each step, and nobody has added them up: `night-1225.md` lists the split of the search's minutes, and how
far waits on a lock slowed a batch, as not measured. After the 64 failures, 439 minutes went to sorting out (median 4.0) and 145 to the
next snapshot (median 0.6). Two of those last waits were over 12 minutes: 18.5 after check-3923, ended by hand, and the one the GM named.

**The gap of 2026-12-25**, from the ejection at 13:13:05Z to check-3958's snapshot at 13:36:53Z. Two leads, neither a result:

- At 13:14:33Z the log says that 527 T23, built on the change taken out, waits for that change's repair r716, and that the batch is cut at
  `develop`'s own tip. So nothing was left to test: by `DEPENDENT_WAITS_FOR_REPAIR.nothing_passes_it` everything behind waits too. The repair
  reached `staging` at 13:34:00Z, 2.9 minutes before the snapshot.
- The runner logged waits on builders' guard locks: 166 s and 126 s on b6, where r716 was being built, and 767 s on b3, ending 13:35:42Z.

- **FR-013**: The first task measures and changes nothing. It accounts for that gap first, then for each failure since 2026-12-22, in parts that
  add up: from the failed test to the run's end, to `develop`'s answer, the search, the taking out, the wait for a repair, the wait on a lock,
  the next snapshot, the next promotion. The script and its result are kept.
- **FR-014**: What each part should take is worked out from what it does, never from what it took (RN-258). After a change is taken out, for one,
  the next snapshot needs only a look at `staging`, so seconds.
- **FR-015**: Fixes are filed as tasks of this feature from that result alone, the largest first, each with the rule it changes and its three
  figures. A cause that takes under 5% of the time after failures (GUESS) is written down and left. How far a wait reaches behind a repair may be
  such a fix. A fix that would change how a bad change is taken out goes to the GM first.

**The rule**: none for the measurement. **Tried before**: 494 T52 let documents pass such a wait, and 502 T38 had waits on a lock logged with
who holds them. Neither asked how much of the time after a failure they are.

**How we will know.** It works: the median from a failure to the next promotion, 18 minutes before, with a goal set from the result and not here.
It broke nothing: changes found red for the absence of what they were built on; none. It is used: the causes the result names, each with its
task or the word that it is left.

## Success Criteria

- **SC-001** (FR-001, FR-002, FR-004): over the first 200 batches (GUESS), no batch is held and no change taken out for a test that passes when
  run again alone, and each such batch is promoted with no hand in it.
- **SC-002** (FR-003): a build that fails, a program that names no failed test and a check that is no test are each dealt with as before.
- **SC-003** (FR-005, FR-006): each test that failed and passed has one open task with both outputs, however often it came back; none is closed
  without a cause.
- **SC-004** (FR-007, FR-008): each failure of `builder-steps` is told within a minute of the snapshot (GUESS), with nothing compiled; and a
  check added with no place given runs before the compiling where it takes seconds.
- **SC-005** (FR-009): a table made wrong, its crate unchanged, is told while the compiling still goes on.
- **SC-006** (FR-007, FR-010, FR-011): check-3925, check-4000 and check-4001, replayed, charge nobody and are promoted, check-3925 running on past a
  `builder-steps` failure that `develop` has too; check-4003 is promoted by FR-001.
- **SC-007** (FR-012): in 19 of 20 failures where `develop` is asked, its answer stands in the log within ten minutes of the failed test, however long
  the run goes on.
- **SC-008** (FR-013, FR-014, FR-015): the gap of 2026-12-25 is accounted for to the minute, and each fix filed names the part of the result it
  rests on.

## Choices

Of this spec, none of them the GM's words. The simpler route was taken in each.

- **"Alone"** is the failed tests by name, one at a time, in their own program. The batch's other compiling goes on beside them: stopping it would
  cost every batch, and a test that fails under load alone is caught by FR-011.
- **Run again once**, since he said nothing of a second time.
- **A test the batch itself brought is treated alike**: it passes, the batch is promoted, and its task names the change that brought it.
- **The runner files the report**, with the code `make task-add` uses, so that no session has to be there.
- **A quick failure of the batch's own ends the run**: it cannot be promoted, and the next batch shows what else is wrong.
- **A failure of a test does not end the run**: `develop` may have it too, and the batch is then promoted on the rest of its results.
- **A batch may be promoted onto a `develop` that fails**: it brings no failure that `develop` lacks, though it may add to the figures of one
  `develop` has (57 bytes in check-3925), and the repair is under way.
- Also ours: every figure marked GUESS, the ten minutes and 19 of 20 of FR-012, and the names of the new rules.

## Review history

- 2026-12-25, round 1: CHANGES REQUIRED, 6 items (quick failure `develop` has; compiling never quick; answer within ten minutes; no limit on
  reruns; 10 chance cases; S972 stays open), applied.
- 2026-12-25, round 2: CHANGES REQUIRED, 1 item (what a promoted batch may add), applied.
- 2026-12-25, round 3: FAITHFUL.
