## Derived dependencies and a parallel run (2026-08-30, feature 172)

- **Weighed**: the skip of an unchanged suite existed, but each suite was held to all four shared helpers. The GM asked for the
  dependencies to be refined (172 `request.md`). Measured first, the refinement saved little on the two helpers edited most: 20 and 19
  of 21 suites depended on them all the same. The GM was told so and accepted three parts together: the derivation, a parallel run and
  a split of the largest helper.
- **Taken**: `affected_alone`, `derived_from_code`, `doubt_runs_it`, `derivation_tested` and `suites_in_parallel`, for `why.md`'s
  reasons. A change to one helper went from 21 suites to 4, and one to the make and rewrite helper from 21 to 5; the whole run went from
  194 s to 63 s on the same content. All the suites were checked, and none needed to be taken out of the parallel run.
- **Rejected**: following direct references alone, which would skip a suite that a change had broken; a list of the shared helpers in
  the code, which did not know the helpers the split itself made; one file a function in the split, since past three files the shared
  parts still tie every guard together; holding `review-gate.sh`'s suite to the whole of `scripts/`, as it reached two scripts, both seen
  by the derivation; a retry of a suite that fails at times.
- **Reopens**: a suite skipped on content that breaks it.

## A suite is judged by what it read (2026-10-17, feature 383 amendment 3, 383 T28)

- **Weighed**: the 44 landings of tooling since 2026-10-03 reached a median of 5 suites, but the two held to all of `scripts/` ran on
  42 of them. The GM agreed that a suite whose inputs had not changed was worth leaving out (383 `request.md`, Amendment 3).
- **Taken**: `read_when_green`. 38 of the 44 suites could be recorded; the other six kept the derived answer.
- **Rejected**: splitting `review-gate` and `entry-gate`, whose parts would each need a clone of their own.
- **Reopens**: a suite skipped although something it depends on, and the recorder did not see, had changed.

## Long suites in shards (2026-11-20, 451 D17, 451 T20, 451 T21)

- **Weighed**: three suites set the length of every full run. Each split was timed against the whole suite, in a full run and after one
  edit.
- **Taken**: `long_suite_split`, the bar of about 20 s a GUESS and never a gate. The `l7r-gate` suite was split.
- **Rejected**: splitting the `sync-with-main` and `entry-gate` suites, which made neither run shorter: after an edit of
  `entry-gate.sh`, 23.1 s and 23.3 s split against 22.4 s and 22.8 s whole.
- **Reopens**: a suite past the bar that sets the length of the full run and that a split would shorten.

## Several greens a suite (2026-11-27, 451 T304)

- **Weighed**: a suite's one green, shared by all trees, was replaced by each tree in turn: 60 of 63 were rewritten within an hour with
  three builders at work.
- **Taken**: `green_kept_by_content`, 6 a suite, a GUESS. Of 1,072 suite runs, 194 (18%, an upper bound) had followed another tree's
  green.
- **Reopens**: more than 6 trees writing one suite's greens, or a suite run again on content whose green is among those kept.

## A suite whose messages were not kept runs (2026-11-26, 451 T281)

- **Weighed**: the messages a suite rendered in one store shared by all trees, where one tree's run overwrote another's, or in a store for
  each tree, which a skipped suite does not fill.
- **Taken**: a store for each tree, a green suite's messages kept beside its green; in `affected_alone`, a suite with none kept runs
  again, since the full run judges every suite's messages.
- **Reopens**: suites run again for want of kept messages often enough to lengthen the full run.

## The correctness tier runs the changed hooks' suites (2026-11-29, 461 T182)

- **Weighed**: nearly every suite depends on the guard's or the gate's binary, so a promotion ran 34 to 136 suites in a ten-minute span.
  The GM ruled that a changed hook calls for that hook's tests and not for all of them (461 T182).
- **Taken**: `own_hook_at_tier`, every suite left to the promotion to `main`. Over the tier's snapshots 7 to 20 it picks 0 to 3 suites.
  Answers RN-194 with `own_hook_at_tier`.
- **Rejected**: counting the Rust behind a launcher as the launcher's own source, since the crates' tests judge it at that tier (commit
  e64a9f7c7e, its Decisions list).
- **Reopens**: a full run red in a suite that the tier left out.

## What a held suite and the tier's choice take in (2026-11-29, 464 T74, 464 T79)

- **Weighed**: any edit of a shell file moved the inputs of the `l7r-gate` and `sync-with-main` suites while the tier chose neither, and
  an edit of a settings file that `sync-with-main`'s suite copies moved nothing, so the suite stayed unrun.
- **Taken**: under `doubt_runs_it`, `sync-with-main`'s suite is held to every file of `scripts/`, the `Makefile` and what it reaches, and
  no longer to the other suites (165 files to 39, then 52). Under `derived_from_code`, a file read from the real tree by a path from the
  suite's directory counts. Under `own_hook_at_tier`, a suite is also chosen by the shell files it depends on.
- **Rejected**: teaching the derivation to pass over quoted text, as a quoted string can be code that runs (commit cd456abb88); choosing
  `sync-with-main`'s suite from its recorded reads, as it reads git and cannot be recorded; making the two suites a special case at the
  tier, since any suite whose shell files moved would run at the full run anyway (both cd456abb88); naming the one settings file in the
  code, where a pattern finds the next one too (commit 0d02fe598d).
- **Reopens**: a file that a suite reads by another form of path, changed with the suite unrun.

## A shared module chooses its direct readers (2026-12-01, 467 T38; kept 2026-12-02, 467 T49)

- **Weighed**: a change to a shared module of the guards chose none of the four guards that read it. Following the readers of readers
  would choose 55 of 60 guards.
- **Taken**: in `own_hook_at_tier`, the guards whose own module reads the shared one directly. Of 115 promotions since 2026-11-29, none
  was red in a guard's suite that the choice had left out (counted 2026-12-02 from the lane's log of its runs:
  `docs/process/process-decisions/part-6.md`, "make hooks-changed keeps a shared module's direct readers").
- **Rejected**: the readers of readers, which is the full run again; one step of them without the three most-read modules, 23 to 44
  guards, with no miss to answer.
- **Reopens**: a promotion's full run red in the suite of a guard that reaches the changed module only through another.

## No hook changed, no hook test (2026-12-05, 516 T82)

- **Weighed**: running the hook tests in every validation, against running them only where a hook had changed since their last full run.
  The GM ruled for the second: `specs/503-top-level-tidy/rulings-2026-12-05/part-2.md`, "Validation skips the hook tests when no hook
  changed".
- **Taken**: `affected_alone`, which held the same choice for each suite already. The skip of the whole target is
  `PUSH_NEEDS_GREEN_GATE.hooks_test_skipped`. The ruling has all the hook tests run once any hook has changed: they are all asked then, and
  a suite already green on the same content stands on that green.
- **Reopens**: a suite red in a full run although no hook path had changed.

## A fix-up's attempt runs what the fix reached (2026-12-05, 468 T203)

- **Weighed**: at `CHECKS_RERUN_ONLY_WHAT_CHANGED.partial_rerun`, where the choice was made.
- **Taken**: the exception to `affected_alone`: the suites the fix-up's files do not reach stand on the red attempt's greens.
- **Reopens**: a suite red on `develop` that a fix-up's attempt had kept.

## The tier counts its own greens (2026-12-07, 477 T84)

- **Weighed**: the tier passed over the `l7r-guard` suite on a green from a builder's tree, while each of its own runs of the same
  content had been red.
- **Taken**: in `own_hook_at_tier`, a suite the tier chooses is skipped only on a green of the tier's. One it does not choose may stand
  on any green, or the tier could never report all suites green.
- **Rejected**: asking the same of every other run, which was not where the fault lay: the tier is the stricter place, so its green
  still counts for them (commit 539767b299, its Decisions list).
- **Reopens**: a suite red in one tree and green in another on the same content, outside the tier.

## One suite by name (2026-12-08, 477 T182)

- **Weighed**: `SUITE=` was passed over in silence and nothing ran, though builders had been told to use it. Either refuse it or run it.
- **Taken**: in `affected_alone`, `SUITE=<guard>` runs that suite, every shard, even where it is green already.
- **Rejected**: a refusal naming another variable, as the one suite is what its caller wants.
- **Reopens**: a run of one suite taken for a run of them all.

## The tier runs the suites it was red in (2026-12-21, 499 T04; 2026-12-22, 501 T60)

- **Weighed**: the search for the change behind a red ran a suite only where its hook had changed, so it blamed a change that had merely
  touched the hook, and that change was put out of the batch. `develop` was then read as green on a test's green of about 7 hours
  before, though a fresh run of that test was red (501 T60). The test read the host's `/proc`, so its result hung on the state of the
  machine (`specs/501-lane-builder-followups-8/archive/plan-done/025-T60-T60.md`, "THE CAUSE"). A suite's kept green could mislead
  the search in the same way.
- **Taken**: `HOOKS_NAMED` in `own_hook_at_tier`: the suites that were red are run by name, and on no earlier green.
- **Rejected**: a key of everything the test depends on, which 501 T60's line asked for: the plan found that the key already
  held what the test took from the tree, not the test's own file alone, and that no key over the tree can hold the machine's state
  (`specs/501-lane-builder-followups-8/archive/plan-done/025-T60-T60.md`, "THE CAUSE").
- **Reopens**: a change put out for a suite's red that stood before it.

## The rules named, and one test found empty (2026-12-24, 522 T66)

- **Weighed**: whether the card says what the tests now hold, or what was decided, where the two differ (`why.md`,
  `derivation_tested`).
- **Taken**: `derivation_tested` stands as feature 172 decided it, and the test is a fault of the code, filed as 523 T57.
- **Reopens**: 523 T57 closed with no floor that can be held over the real roster.
- **Measurements**: of the full gates that ran suites, how many they ran again.
  - `2026-12-24T11-15-49Z`: 53 green runs with nothing kept across a fix-up ran a median of 63 suites, 76 at most.

## Where the code and the text disagreed at the close-out (522 T66, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `deps.rs` finds a suite that
  drives the Rust guard by searching the raw text, so a comment naming `l7r-guard` or `l7r-gate` counts and a binary driven only through
  a helper is missed. Its helper filter also drops the files directly in `scripts/` or `scripts/hooks/` and every `*-gate.sh`, though a
  suite's code names them.
- **Taken**: `derived_from_code` stands as decided, and the code is to follow, filed as 523 T76.
- **Rejected**: the text brought to the code, which would accept what the faults do: a suite that reaches the binary only through a
  helper, or whose code names a script directly in `scripts/` or `scripts/hooks/` or a `*-gate.sh`, keeps its key when that source
  changes and is skipped as green.
- **Reopens**: an edit of the guard's Rust turns red a suite that names l7r-guard or l7r-gate only in a comment, so the comment was the one sign of a real dependency (523 T76).

## The real tree asked by a check (2026-12-24, 491 T30)

- **Weighed**: the four tests that held the derivation to the real tree read every script in an unoptimized build, so each builder's run
  of the guard's tests paid for the size of the repository. Either make them faster or ask the same rules once a landing.
- **Taken**: in `derivation_tested`, `l7r-guard deps --check` as a step of `make static`, with a unit test of it on a small tree.
- **Rejected**: a scan inside the gate's `check tree-scans`, since no gate crate may depend on the guard. The test 523 T57 is about was not
  carried over: over a list of one guard its floor held nothing.
- **Reopens**: a derivation broken on `staging` that is met only at the landing, and costs more there than the tests did.

## A suite on no roster refused (2026-12-19, 496 T31; placed 2026-12-25, 528 T64)

- **Weighed**: three suites that no roster name ran, one with a failing case, seen on 2026-12-18. The case held to a
  rule 473 T03 had changed on 2026-12-01 (496 T31's plan section). Only a shard without its suite was
  refused. That every guard has a test is older (127 FR-015 and FR-016; the guide to writing a guard dates the ruling to 2026-08-24).
- **Weighed**: which decision owns it: this one, `CHECK_PROVEN_TO_FIRE`, `TESTS_WRITTEN_WITH_CODE` or `GATE_RUNS_WHOLE_SUITE`.
- **Taken**: `suite_on_no_roster_refused`, here: the roster is the list the skip picks from, so changing how it is made means weighing
  both. The summary was widened for it.
- **Rejected**: `CHECK_PROVEN_TO_FIRE`: it asks that a check be tried on a known fault, not that its test be run by the gate.
- **Rejected**: `TESTS_WRITTEN_WITH_CODE`: it says when a new test is written and first run.
- **Rejected**: `GATE_RUNS_WHOLE_SUITE`: it refuses a picked subset in place of the gate, not a suite the gate does not know.
- **Reopens**: a suite found that `make hooks-test` neither ran nor refused.

## A suite whose files moved keeps no green (2026-12-25, 524 T92)

- **Weighed**: a suite's green was kept at the key taken as the whole run started, so an edit made before the suite ran, then put back,
  left content green that no suite had run on. It was found while mending the area stamp's fault, which is what the task's line files
  (524 T92's plan section, "THE SAME CAUSE elsewhere").
- **Taken**: in `green_kept_by_content`, the key taken again once the suite is green. It costs one more derivation a job, 0.27 s
  (measured 2026-12-25, `time` of one call in a pool tree).
- **Rejected**: one check at the end of the run that takes back the greens it kept: a run killed before it would leave them standing, and
  taking one back could drop another tree's honest green of the same content.
- **Reopens**: the second derivation makes a full `make hooks-test` longer by more than 10% (a GUESS).

## A variable the run does not read is refused (2026-12-26, S1269)

- **Weighed**: a further attempt after 477 T182, not enough because it mended one name, `SUITE=`, and left every other passed over in silence.
  `make hooks-test HOOKS_ONLY=context-cap-hooks` was meant to run one suite. Make passes over a name no recipe reads, so all
  96 suites ran, 25 minutes (S1269's task line).
- **Taken**: `unread_variable_refused`: the target typed by itself takes only the names it reads, an escape (`*_OK`) and the lane's `L7R_`
  settings.
- **Rejected**: reading `HOOKS_ONLY=` as a second name for `SUITE=`: the next wrong name would run every suite again.
- **Rejected**: judging every name under another make too: that make's own variables reach this one, and are no mistake.
- **Reopens**: a run refused for a variable it was right to be given.

## A floor under what the shared helpers reach (2026-12-26, S1368, filed as 523 T57)

- **Weighed**: a further attempt after feature 172, not enough because a plain bug. What the floor counts over, and where it stands: the
  test found empty counted over one guard, since the guards had moved to Rust and left one hook file in `scripts/hooks/`.
- **Taken**: in `derivation_tested`, `deps --check` counts over every suite in `tests/hooks/`, a split one once, and asks for a share of them:
  75 in 100 for the most widely shared helper and 33 in 100 for `guardlog.sh`.
- **Rejected**: a count, which the retiring of a few suites would turn red; a list of the suites' names, a second roster to keep; `guardlog.sh`
  asked to reach nearly every suite, as it once did: a guard in Rust writes its log without it.
- **Reopens**: a floor red where the derivation is right.
- **Measurements**: suites reached, of 82, on 2026-12-26 by `deps --check` with each floor set to 101 for the count.
  - The most widely shared helper 74, `guardlog.sh` 37; with no helper followed, 3 and 2.
