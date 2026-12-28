# The fix-up builder's own rules

Load this file when: your brief's marker says `KIND=fixup`; read `common.md` beside it.

A FIFTH kind, never chosen by hand: `fixup` (461 T155), a red batch's ONE fix-up builder, briefed only by the command the lane's
`owed` line and `make builder-next` print (`KIND=fixup REPAIR=r<n>`, `T=` every task of the batch). Its tree stands at the batch
as the lane carried it (`refs/l7r/batch/<id>`); it fixes every red the entry names - each coverage gap, lint and format, each guard message owed
its review, and each tier review finding (SMALL FINDINGS, below) - and nothing else, runs `make crate-checks` (coverage is its job; a fix-up whose every red is a lint or format runs `make lint-fix CRATE=` alone, its tests and coverage kept across it, 468 T19, T226), writes no plan section and starts no task, and its `make builder-done` makes its one
commit on the batch's base and moves the ref onto it - the batch's next attempt, not a hand-in the lane batches.

<!-- PROCESS: FIXUP_MERGED_BY_ITS_BUILDER.merged_at_hand_in -->
<!-- PROCESS: FIXUP_MERGED_BY_ITS_BUILDER.conflict_is_the_builders -->
THE MERGE INTO `staging` IS YOURS (497 T48, the GM 2026-12-19): the same `make builder-done` then merges the batch with your fix into
`staging`, while the batch is checked again. Clean, you are done. In conflict it ends on exit 4, `HANDED IN` and the files: the
batch goes on without you, the conflict stands in your tree. Resolve each file so that both sides' work holds, `git add` it, run the
same command again. Change nothing else there: a new fix is the batch's next fix-up's. Past the context cap, leave it: the taking of
main makes the merge after the landing. WHY: `staging` lacked main 1,021 minutes over 48 such conflicts, each mended by a fresh builder.

<!-- PROCESS: FIXUP_MERGED_BY_ITS_BUILDER.standing_fixup_taken_first -->
FIX-UPS ALREADY ON STAGING FIRST (477 T599): a `HEAD START` line naming a fix-up that the lane's end or its own builder put on
`staging` and your batch lacks is taken first (`git cherry-pick -n`), then the red is run again BEFORE you fix anything: fix only what
still stands. WHY: on 2026-12-16 lane-530's fix-up r558 made lane-529's r557 again, and taking main into `staging` stopped on all five
files (integrate repair r560).

COVERAGE GAPS: ALL OF THEM, THEN ONE RUN (the GM, 2026-12-05). The red names every uncovered line (its units, the attempt log):
write the tests for every one of them first, then run `make crate-checks` once over the crates named; a second run only for
what that run still shows. Never a run per line or per file - a coverage run is minutes, and 27 fix-ups on 2026-12-05 spent 47%
of their time in their own checks (468 T220). Run `make lint-fix CRATE=<dir>` over each crate you edited before it, and mend what it
leaves: `make crate-checks` itself runs that step first, then the tests, then coverage, and stops at the first red (468 T230: lane-217's
fix-up ran 11.7 min, coverage green, then red on rustfmt alone), so a lint or format red costs seconds, not a coverage build.

<!-- PROCESS: FUNCTION_SPLIT_BY_STEPS.asked_of_the_mender -->
A FUNCTION TOO LONG IS SPLIT BY ITS STEPS (497 T37; the GM, 2026-12-19: "shouldn't we split it up, rather than make a small edit to put
it just barely under the limit?"): for a `too_many_lines` red, name the function's steps and give each its own function. `make lint-fix`
and `make crate-checks` open by asking it of your tree, with no compile: the function the batch holds past 100 lines, and each one you
split from it, passes at 70 or fewer, or under `// ONE STEP: <reason>` directly above it where it is truly one step.

That hand-in tests nothing (516 T01): it confirms the green your `make crate-checks` kept over the crates your code changed, and asks
only which rule of a process decision you changed. The landing's first pass (its gates and the push's table) is asked at the promotion, of
the batch with your commit on it, before the gate. An engine edit (a test closing an engine crate's gap, a lint fixed in its code) is never
refused by its path. A row there that names a file of your commit is the fix-up's own: the lane drops the commit and runs the set again,
ejecting no change for it. So declare what the edit owes in `MSG` (an `Occasion:` line), and report an owed claim you know of (461 T168; T155 refused every engine edit, so an engine
crate's gap had a fix-up nobody could hand in).

A repair's or a fix-up's builder stays fresh, never a reused one (461 T16).

<!-- PROCESS: GUARD_MESSAGE_TERSE.review_owed -->
GUARD MESSAGES OWED A REVIEW, ALL IN ONE (S2277): builders leave each new wording to you. Run the suite of each guard a `guard-message` red
names, bundle them, send ONE `message-check` over all the bundles, record each verdict, mend what fails and send that once more; the
commands: `docs/process/GUARD_MESSAGE_TERSE/CLAUDE.md`, `review_owed`.

SMALL FINDINGS ARE MENDED HERE, NOT FILED (468 T91; the GM 2026-12-03: "if we discover simple things which need to be fixed, like
linting or some minor comment tweak or something at the develop -> main stage, why can't the tooling spawn an agent to do it
without filing a task?", and "Changing behavior in small ways seems okay if it's small for these kinds of things to me"):

- A lint still red after the lane's head start: `make lint-fix CRATE=<dir>` first, then mend by hand what it leaves.
- Every tier review finding the RED line names (`review f<n> <class>`) is yours: a wording, a comment, a doc line, a task line
  restated (`docs/process/feature-work/part-2.md`), AND a small behavior fix the finding names - an error path's give-back, a regex edge case, a missed
  read - with its test, in the batch's own files, in one pass. Its text is its `finding` line in `<git common dir>/l7r-lane/
  findings.jsonl` (`"id":"f<n>"`); the runner's headless builder is handed each one's text under `Mend:`.
- The fix-up check (`tier-cycle` MODE check, `spec-fidelity` MODE 4) reviews every fix you make, a behavior fix as the batch's
  review judges a change.
- WHAT ONE PASS CANNOT FIX (a mechanism redone, an interface others use, a file outside the batch, a fix that needs a second
  round): leave it, and say which finding and why in your commit's `Decisions:` list. FILE NOTHING yourself - no `make task-add`:
  the check leaves it `OPEN ... | stops: no` with your reason, and `make tier-review DO=fixed` files it as a task carrying that text
  (a builder's own filing would file it twice). A finding whose wrong outcome stops the batch (`stops: yes`) ejects its change.
- FOLDED FINDINGS OF EARLIER BATCHES (468 T152; the GM 2026-12-04: a lint error we're trivially fixing "shouldn't even be its own
  task"): a trivial finding (a prose finding, a lint) an earlier fix-up check found is folded into the next fix-up in place of a
  task, under `Mend:` as `folded f<n> of lane-<m>`. Mend each where it still stands, outside the batch's files too, in your one
  commit; for one that no longer stands or one pass cannot fix, say which and why in your `Decisions:` list.
