## A docstring-only `.py` edit: unseen, or a move (2026-11-22, 449 T247)

- **Weighed**: keeping the docstring-blind `.py` test, asked of `codeid.py`, against a change unseen on its path and bytes
  alone.
- **Taken**: path and bytes alone (commit baee11705f): 449 T247 deleted `codeid.py`, the last tracked Python outside
  `specs/` and the one reader that could tell a docstring-only edit, with its readers.
- **Reopens**: a tracked source whose comment-only edits void gates.

## The kept section words: unseen, or a move (2026-11-24, 451 T215)

- **Weighed**: the new `dev/claims-section-words.jsonl` (now under `docs/records/`) seen by the tree check, against unseen
  beside the claims round's other records.
- **Taken**: unseen, a claims record no phase reads (`preflight.rs`'s `RECORDS`, commit d66a927dff); 451 T215 moved a
  procedure section's kept words from each tree's own `.git` into the repository so another tree forces none of its claims
  (147 forced to 0 in its replay, the commit's message and 451 T215's plan, its item 9), and registered the file
  where `dev/claims-pages.json` is (451 T215's plan, its Approach); no source gives a reason for the tree check's part beyond
  that.
- **Reopens**: a gate voided by the section words' write, or a phase that reads them.

## The derived files: at the gate alone, or at `make quick` too (2026-11-23, 451 T198)

- **Weighed**: the derived files checked only by the gate's preflight, against checked at `make quick` and the closing checks
  too (the GM's 2026-11-23 request in 451 T198's line to look for gaps like it).
- **Taken**: `derived_in_quick`, pinned by `derived_quick.rs` (commit 22eb592bad), for the reason why.md's `derived_in_quick`
  gives.
- **Reopens**: a derived file the preflight regenerates that `make quick` does not check.

## A check's listed notes: seen, or a claims record (2026-11-25, 451 T229)

- **Weighed**: the new `specs/<feature>/noted.jsonl` seen by the tree check, against unseen beside `found.jsonl`.
- **Taken**: unseen, the active feature's (commit 0447d74516, which keeps the notes out of `found.jsonl`); 451 T229's line
  speaks of the notes alone, and no source gives a reason for the tree check's part.
- **Reopens**: a gate voided by `noted.jsonl`'s write, or a phase that reads it.

## The tree read: on the tree's own index, or a private one (2026-11-27, 451 T446)

- **Weighed**: `git diff HEAD` on the tree's own index, against a private copy of it.
- **Taken**: the private index (commit 4bcfca99fa), for the reason why.md's `tree_still` gives; 142 of 200 commits refused
  beside such diff loops, against 0 of 200 for `git status` (451 T304's measurement, as 451 T446's line quotes it).
- **Reopens**: a gate's commit refused on the index lock while the gate-write guard asks.

## The trees a gate is voided by: any, or its own alone (2026-11-27, 461 T28)

- **Weighed**: 451 T405's three options for a gate voided by a write it never read: (A) a moved path outside every stamp
  area passed as unseen, owing first an inventory of what each gate phase reads outside the areas; (B) the landing
  committing the append-only logs as its own records before its dirty-clone test; (C) every landing gated in the lane's
  tree at its commit, so the clone's writes cannot void it.
- **Rejected**: (A) and (B): the same writes in the gated tree still void it, and neither is needed once nothing but the
  landing writes there (the doc comment of the test commit c0657936a5 adds).
- **Taken**: (C), 461 T28, pinned by that test (commit c0657936a5), for the reason why.md's `tree_still` gives.
- **Reopens**: a landing gated in a tree another session writes.

## The landing cohort's records: unseen in the tree, or out of it (2026-11-28, 462 T595)

- **Weighed**: the cohort records passed as unseen under `dev/cohort-log/` (405 T48, D21), against the run records leaving
  the repository for the tooling-state store.
- **Taken**: the store (commit 097a8ceb5d), the GM's request in 462 T595's line, about 10,000 of the 31,652 tracked files;
  no change of the tree is a cohort record now, and a file under the old folder is seen.
- **Reopens**: a record of the landing written into the tree again.

## The review ledger split by month: unseen still (2026-12-08, 484 T04)

- **Weighed**: the month files of `docs/records/review-ledger/` seen as new paths, against unseen as the one ledger file was.
- **Taken**: unseen (commit 5d9037d897), the split being 484 T04's roll-over within the size bar.
- **Reopens**: a gate voided by a ledger write.

## The active feature's `tasks.md` parts: unseen, or a move (2026-12-09, 477 T330)

- **Weighed**: the parts a `tasks.md` rolls over into seen as other files, against unseen as `tasks.md` is.
- **Taken**: unseen for the active feature's parts alone (commit 348175be6a), 477 T330's roll-over; another feature's part
  is seen.
- **Reopens**: a gate voided by a task filed into a part.

## `make quick`'s order: as written, or the engine build last (2026-12-12, 477 T409)

- **Weighed**: `make quick`'s lines in their old order, the engine build before the text and ident checks, against the cheap
  checks first and `mode-a` last, from the GM's four cuts of 2026-12-12 (483 request.md, in 477 T409's line).
- **Rejected**: the old order: a builder's `make quick` went red on a cheap text check after about 100 s, twice in 483 T33's
  conversion and once in its fix round 1.
- **Weighed**: a separate fail-fast pass of the cheap checks ahead of `make quick`, against reordering `_quick` alone.
- **Rejected**: the separate pass: make already stops a recipe at its first red line, so the cheap lines first are the
  fail-fast pass, and a separate pass would run the cheap checks twice on every green (477 T409's plan, its first
  decision).
- **Taken**: `quick_engine_last`, every check kept and only the order changed, pinned by `derived_quick.rs` (commit
  dffda5ccbe); with the engine stale, a red on a planted `escapes_backticked` came back in 3.6 and 7.4 s, against 62.2 and
  23.7 s in the old order (measured 2026-12-12, 477 T409's plan).
- **Reopens**: a cheap check placed after an engine line.

## One rule, or a rule a behavior (2026-12-13, 483 T59)

- **Weighed**: the one guard-table row 481 T10 moved here, its rule "THE PREFLIGHT AND THE TREE CHECK", against a named rule
  for each behavior the code and its tests hold.
- **Rejected**: the row: it still named the changed engine lines' coverage, gone from the gate since 405 T47, and ran the
  preflight ahead of the reuse path, which 449 T070's plan item reversed.
- **Taken**: `cheap_first`, `verified_skips`, `derived_in_quick`, `quick_engine_last`, `tree_still` and `unseen_changes`;
  the self-assessment the gate's run records and its escape log.
- **Reopens**: the tree check or a `PREFLIGHT_OK` escape in the span of more than 10% of the last 50 landed tasks, a bound
  from above: each tree-check fail or escape in the span taken as a task of its own; or the preflight above 25% of the green
  gates' time over the last 50 landed tasks; the shares, the window and the 25% a GUESS.
- **Measurements**:
  - `measurements/results/2026-12-13T10-59-29Z/` - `make done`'s run records and escapes: 3,068 gates recorded, 22 failed by
    the tree check, the last 2026-11-27; none of the 21 gates in the span of the last 50 landed tasks; December's 200 green
    gates spent a median 17 s (90th percentile 63 s) in the preflight, 11.9% of their time; no `PREFLIGHT_OK` since
    2026-10-01.

## `PREFLIGHT_OK`'s case: any red, or a filed red the change cannot affect (2026-12-15, ask:preflight-ok-case)

- **Weighed**: the escape set for any preflight red at the session's word, its case unstated since amendment 2 (the first
  entry), against set only for a red already filed in a check the change cannot affect, its reason naming the owning task,
  against every use sent to the GM.
- **Rejected**: every use to the GM: the round arbiter declined it as turning a logged escape back into an escalation (ruling
  ask:preflight-ok-case, `specs/485-task-procedures-by-kind/arbiter.jsonl` line 5).
- **Taken**: the filed red the change cannot affect, the round arbiter's ruling (ask:preflight-ok-case), which narrows the
  escape and does not widen it, for the reason why.md's `cheap_first` gives.
- **Reopens**: a `PREFLIGHT_OK` whose logged reason names no filed task, or a filed red the change could affect skipped by it.

## 2026-12-24: the engine line is read as it is written now (516 T09)

- **Weighed**: the test of `quick_engine_last` reading the engine line's new form alone, against reading both forms and failing on a
  `_quick:` where it finds none, after the line's change of form had left the order unenforced.
- **Taken**: both ways of calling the launcher are read, and a `_quick:` with no engine line the test can read fails it.
- **Rejected**: the new form alone added: the next change of form would pass in silence as this one did.
- **Reopens**: `make quick` no longer builds the engine.

## A builder's cheap checks: after its builds, or before them (2026-12-19, 497 T36)

- **Weighed**: the checks that compile nothing run after the tests, one run showing both kinds of red, against run first with a red
  ending the run.
- **Taken**: `builder_checks_cheap_first`, at the GM's question of 2026-12-19 (497 T36), for the reason why.md gives (commit c35c7906dc).
- **Rejected**: the cheap checks run side by side: their lines would come out of order, and they are seconds together (497 T36's plan
  section).
- **Reopens**: the checks that compile nothing taking a minute or more in the builder runs of more than 10% of the last 50 landed tasks
  (the minute, the share and the window a GUESS).

## Where a builder's order of checks belongs (2026-12-25, 528 T62)

- **Weighed**: this decision, `CHECK_RUN_AT_LATEST_STAGE` and `BUILDER_STEP_WEIGHED`.
- **Taken**: this one, by the same rule for the same reason, at another place: what is cheap is asked before what is dear (528's plan
  section for T62, its D4).
- **Rejected**: `CHECK_RUN_AT_LATEST_STAGE`: it says which stage runs a check, not the order within one.
- **Rejected**: `BUILDER_STEP_WEIGHED`: it says whether a builder runs a step at all. D4 does not name this one, and no other source does.
- **Reopens**: a builder's checks ordered by something other than their cost.

## The gate-write guard's refusal placed here (2026-12-25, S89)

- **Weighed**: `write_held_while_gated` here, as a part of `tree_still`, or in an ident of its own, as the entry on 405 T41 above left it.
- **Taken**: a rule of its own here: it holds off the very move that `tree_still` fails the gate for. No behavior changed.
- **Rejected**: a part of `tree_still`: that has no escape and this has one.
- **Rejected**: an ident of its own: it would repeat `tree_still`'s reason and `unseen_changes`' list.
- **Reopens**: the guard refusing a write that the gate's tree check would pass.

## The tests' own reading beside the cheap checks (2026-12-25, S156)

- **Weighed**: the test run started after the cheap checks, as before, against started with them and held before its first compile, against
  a build slot waited for beside them too.
- **Taken**: started with them, `builder_checks_cheap_first` changed: it reads the tree and picks its tests, which compiles nothing, and goes on
  at their green alone. Read one after the other, the two were most of a median 47 s before a compile.
- **Rejected**: the slot taken beside them: a slot would stand idle for the checks, and the tests to build are known only after the pick.
- **Reopens**: the cheap checks outlasting the pick by more than a slot's usual wait.

## Promotion's quick checks before its compiling (2026-12-26, 525 T02)

- **Weighed**: an order written in the setting; one read from the log's times alone; one read from the times and from what each check calls.
- **Taken**: the last, `promotion_cheap_first`, on the GM's "Running the checks that take seconds first does seem good" (525's `request.md`,
  2026-12-25). A check's median is over its last 20 runs (GUESS), and `make -n` shows whether it can compile.
- **Rejected**: a listed order: 516 T08's put `builder-steps` last for a reason that ended with a209f79190, and nobody moved it.
- **Rejected**: the times alone, or the log of past compiles: `rust-changed` has had a median under a minute and then a run of 14, and
  a new check has neither.
- **Rejected**: ending the run at every quick failure: in check-3925 `develop` had the same fault, and no change of the batch brought it.
- **Measurements**: a quick check's failure was told a median 6.8 minutes after its snapshot (observed 2026-12-25, method: the tier's `run`
  rows). It works where the `failed` rows' `minutes` stay under one, it is used where a `run` row holds `ended`, and it broke nothing while few
  failures show only in the batch after such a run. Looked at once 20 runs hold an `ended` (GUESS). `make watchdog` tells the session of a run
  past three times the usual.
- **Reopens**: more than 2 of those first 20 (GUESS) hid a failure that the next batch then met: the early end is weighed again.

## A running gate told by its goals (2026-12-26, S1218)

- **Weighed**: a further attempt after commit 535223b811, not enough because of a plain bug: it asked that the program be make and still
  searched its whole line. The gate's words anywhere in that line, as it was; the goals the make was given, its variables' text left out.
- **Taken**: the goals, read by one function (`running_goals`) that the guard, `own-make` and the gate's lock share. On 2026-12-23 a
  task-add whose TITLE named the gate had a write refused in its tree, no gate running there (509 T29). `write_held_while_gated` keeps its words.
- **Rejected**: leaving out only the values that hold the gate's words: a value may name any goal, and `own-make` is asked for any.
- **Reopens**: a write refused where no make has the goal `done`, or let through where one has.

## A program that stands built tested before the first build (2026-12-27, 525 T03)

- **Weighed**: a further attempt after 516 T55, not enough because other: it set one group's tests beside the next group's builds, and left a
  program that stood built waiting for its own group. The crates with nothing to compile asked before the first build, or between two
  builds; and a listed set of table tests.
- **Taken**: before the first build, `promotion_cheap_first` widened to it (525 FR-009, plan D5). In 93 runs of three days the first such test
  began a median 1.7 minutes after the first compile did, and the asks that must come first took a median 1.3 s
  (`specs/open/features/525-faster-promotions/measurements/2026-12-27/t03-standing-programs/results.md`).
- **Rejected**: between two builds: the asks were over half a minute in 1 of the 93, and the first build is the long one.
- **Rejected**: a listed set: the run asks this of each crate already, and a list wants keeping.
- **Reopens**: the asks over half a minute in more than one run in ten (GUESS), or a test that fails only beside a build.

## How much a builder's cheap check reads (2026-12-28, S2202)

- **Weighed**: a further attempt after S156 and S2077, not enough because other: each made the reading cheaper and left the judging of every
  decision and setting. `check process-idents` judging the whole tree at each `make builder-checks`, against only what the change can move,
  against an answer kept by content.
- **Taken**: what the change can move, `builder_checks_cheap_first` served and unchanged: the decisions the change reaches, the settings of its files
  and of the baseline's, its features' task lines. Validation still judges the whole tree.
- **Rejected**: a kept answer: it would hide the reading that could not matter, and S1111 weighs it for the whole-tree form.
- **Reopens**: a problem of a builder's own files first named at promotion.

## The pick of the tests, and which build answers (2026-12-28, S2225)

- **Weighed**: a further attempt after S156, S2202 and S1975, not enough because other: the first set the pick beside the cheap checks and
  left its work as it was, the second cut one check, the third a part of the launcher's start but not its walk of the sources. Asking only
  what each round added, against a kept reading of each crate; the build that answers asked once a run, against a quicker walk.
- **Taken**: the first of each, `builder_checks_cheap_first` served and unchanged. One change over 46 crates was picked for in 4.5 s where the
  same build of the program took 47 to 53, the tests picked alike on four changes; a start of the launcher takes 1 ms where it took 150 to
  190 (observed 2026-12-28, method: timers in the pick, and the launcher's own spans). The steps between the checks are logged now
  (`tool-start`, `green-tree`, `meets-staging`).
- **Measurements**: 46.8 of the 67 minutes S2225 was filed on were one pick during which no tree of the machine logged anything:
  the machine stood still.
- **Rejected**: a kept reading: it wants a key and a place for what is now read in under two seconds.
- **Reopens**: picks of 13 crates or more at 5 s or above in the mean of a week.

## A change asked of git once, and only its own files read (2026-12-28, S2288)

- **Weighed**: a further attempt after S156, S2077 and S2202, not enough because other: S156 cut the search for the lists alone, S2077
  made the patterns cheaper, and S2202, timed at a quiet hour, left the readings that cost little then. Every reader of the check asked the
  tree for itself, as the whole-tree form must. The change handed to them all, against an index of what each file cites (S1111).
- **Taken**: the first, `builder_checks_cheap_first` served and unchanged: one status and one diff, and the files of the change with those the
  touched decisions' lists hold. A decision come or gone, a history that lost a task, or an uncited setting still has every file read.
- **Measurements**: old and new built alike and unoptimized, six runs each by turns (2026-12-28): comments in seven files, a median of 9.7
  processor seconds to 1.8; a change of 17 files, 19.4 to 7.4. The optimized build that runs after landing was not timed.
- **Rejected**: the index, here: S1111 holds it, for what is left.
- **Reopens**: a problem of a builder's own files first named at promotion, or a median of 1 processor second or above in a week's lines.

## What a run reads before and after its work (2026-12-28, S2286)

- **Weighed**: a further attempt after S156, S2202, S1975 and S2225, not enough because other: each cut or logged a step between the checks, and the test
  run's own two ends stood in no step. A list of what each source holds, kept by the file's stamp, against searching the sources by git,
  which reads them all as well.
- **Taken**: the kept list, `builder_checks_cheap_first` served and unchanged. By a tree's own unoptimized build, on a run that compiles nothing,
  its end took 0.4 to 1.4 processor seconds where it took 7.2 to 9.8, its start 1.2 or less where it took 1.9 to 6.2 (observed 2026-12-28,
  method: `cpu` of the Phase lines `times-kept` and `shared-began`, five runs before and six after). By the optimized build that builders run
  the saving is not shown: its whole run took 2.0 to 6.0 before. Both ends are steps of the event log now, and `times-back` and `cache-stop`
  with them. The tests are picked once more only where a list written is an input of a crate they test.
- **Measurements**: 61.0 of the 318 minutes of 232 runs were in gaps between steps (2026-12-28, 03:45Z to 05:22Z, the event log), 41.4 of them at the
  test run's two ends. The rise of a run's end from 0.6 to 8.8 s that began the task goes with 12 builders at work where 0 to 2 had been:
  steps whose work is fixed rose about 3 times, so load was not shown to explain all of it, and the reading stood there before it.
- **Rejected**: a file watcher: a listing of a pool tree takes 0.33 s.
- **Rejected**: here, one answer a run to what changed, handed to every step: it changes each of them, so it is S2320.
- **Reopens**: `times-kept` or `shared-began` above 1 s of `cpu` at the median of a day; the kept list goes if that `cpu`
  shows no gain and `checks-other-min` is no lower a week on. That figure alone does not decide it: its 4.4 before left out the gaps between steps, so
  naming them adds their time to it.
