## The cheap checks: before the gate, or inside it; and a tree check (2026-10-10, 375 FR-004, plan D14)

- **Weighed**: the cheap checks left to the session before it runs the gate, against a phase inside `make done` that runs them
  first and stops there, from 372's wave 106, whose gate went red about six times on causes a cheap check finds.
- **Taken**: the phase inside the gate, `cheap_first`, and the tree check, `tree_still`, for the reasons why.md gives (375 T23,
  commit 598a79e663); its steps the derived files, the research pointers and the quick tier with coverage on the changed
  engine files, the spec lint run as `make quick`'s line (the next entry); the files the gate writes itself measured on a
  gate run and excluded by name.
- **Weighed**: keeping the record build in the phase, 43 of its 51 s at load 7.4 (`m:preflight-cost`), against dropping it.
- **Taken**: keeping it (plan amendment 2), for the reason why.md's `cheap_first` gives.
- **Weighed**: the phase with an escape, against none.
- **Taken**: `PREFLIGHT_OK` the phase's escape, its reason required and logged (amendment 2), its case not stated there;
  amendment 2 gives no reason of its own.
- **Reopens**: a slower step kept in the phase, which plan D14 puts to an exception check.

## The spec lint: a step of the phase, or `make quick`'s line (2026-10-10, 375 T23)

- **Weighed**: the spec lint on the delta's spec directories as a step of the phase of its own, as plan D14 and 375 T23's
  line list it, against the `make quick` line that already ran it (`spec-lint.py --delta`, added 2026-10-08 by commit
  551c4969c9 at feature 328 wave 54's close, which no task line records).
- **Taken**: `make quick`'s line: 375 T23's preflight (commit 598a79e663) runs no spec lint of its own, its docstring
  listing spec-lint on the delta inside the quick tier. No task line records the choice and no source gives its reason; the
  line stands in `_quick` still (477 T409's plan lists `spec-lint --delta` among its lines).
- **Reopens**: a spec-lint red found at the gate that `make quick` did not run.

## A probe test left in the tree: run, or refused first (2026-10-17, feature 385's tooling fix)

- **Weighed**: a probe test file a diagnosis left under `tests/` running in the full suite, against the preflight refusing
  to start while one stands; the round arbiter found four in pytest's failure list on red-gate@2026-10-17T17:21:08Z, its
  tooling fix for feature 385 (commit 34831ef151, which no task line records).
- **Taken**: the refusal, first in `cheap_first`, for the reason why.md gives.
- **Reopens**: a gate turned red by a probe file the pattern `test_zz_probe*.py` misses.

## Every change in the tree check, or only the changes the gate reads (2026-10-21, 405 T41, plan D15)

- **Weighed**: failing the gate on any tracked change while it runs, against passing a change no phase of the gate reads.
- **Rejected**: any change: the gate could not run beside the claims round, whose records it does not read (405 T41's line).
- **Weighed**: a change unseen by its semantic id (a docstring or comment edit) for a `.py` file outside the byte-hashed
  `page` and `browser` areas alone, as the gate stamp's own semantic id reads it, against widening that to any file whose
  semantic id is unchanged.
- **Rejected**: any file: the stamp's own semantic id decides, so the gate's tree check and its stamp cannot disagree (405
  T41's plan, its exits).
- **Taken**: `unseen_changes`, asked by the gate-write guard too (commit b9663cb511): the claims round's records, the review
  ledger among them, and the active feature's `found.jsonl`, `arbiter.jsonl`, `claims-carried.jsonl` and `tasks.md`, the
  last the claims carry's box; a `.py` change of an unchanged semantic id outside those areas; no feature's `plan.md` (D15),
  for the reason why.md's `unseen_changes` gives; what the gate-write guard refuses on that answer, and its escape, are its own
  decision's (485 T25).
- **Reopens**: a gate voided by a record it does not read, or a change it reads passed.

## A HEAD move during the gate: the whole tree a move, or each file it changes (2026-10-21, 405 T41, plan D15)

- **Weighed**: a HEAD move while the gate runs failing it, against reading the before and after trees across the move and
  calling the run moved only where a changed path is not unseen.
- **Taken**: across the move, file by file (commit b9663cb511, D15), for the reason why.md's `tree_still` gives; a running
  gate voided by the claims round's edits and killed, 5 minutes of machine time (measured 2026-10-21, as 405 T41's plan
  records it).
- **Reopens**: a gate voided by a commit of only unseen changes, or a commit of a seen change passed.

## The coverage step: in every gate, or on demand (2026-10-21, 405 T47, plan D25)

- **Weighed**: the changed lines' coverage in every gate's preflight, against only in `make preflight`.
- **Rejected**: every gate: it was 98 s of T19's 5-minute gate, the gate's own run measured coverage again, and the quick tests ran twice
  (13 s); since 2026-10-20 the preflight ran 46 times and refused 8, of which the coverage step refused about 2, one of them wrong
  (measured 2026-10-21, 405 T47's plan, its item 4), the question 405 T47's line set, how often the step refuses a gap the gate would find
  later; the gate's own 100% floor judges every changed line minutes later (D25).
- **Weighed**: reusing the step's coverage pass inside the gate, against the gate's own coverage run alone.
- **Rejected**: the reuse: the gate measures coverage over the full suite, a different run (405 T47's plan, its exits).
- **Taken**: on demand, `make done` passing `--no-coverage` (commit 177098da7c); 449 T071's plan kept the step a Python door
  for `make preflight` and put it in phase 4 with pytest, and the Rust preflight holds no coverage step.
- **Reopens**: more than 10% of the last 50 landed tasks with a gap the gate's floor found that the step would have found in
  seconds; the share and the window a GUESS.

## The preflight on a verified tree: run first, or stand aside (2026-11-10, 449 T070)

- **Weighed**: the preflight ahead of the reuse path, as plan D14 of 375 set it since a stale derived file is invisible to
  the reuse key, against standing aside on a tree the gate has verified.
- **Taken**: `verified_skips` (commit 919438218b), by 449 T070's plan item "AN UNCHANGED TREE RUNS NO TEST": the preflight
  stands aside on a verified tree, so `make done`'s already-verified path starts no test (449 SC-002's second half,
  `m:done-unchanged-after`).
- **Reopens**: a stale derived file landed through the reuse path.

## A map file the gate's roll rewrote: excused, or a move (2026-11-19, 449 T222)

- **Weighed**: a tracked map file rewritten mid-gate excused where the roll census `_census.py` wrote named it, against every
  tracked move counted.
- **Taken**: every tracked move counted (commit 888d20fd9d), 449 T222's line removing the preflight's roll-census read since
  nothing writes the census; the rule's reason is why.md's `tree_still`.
- **Reopens**: a gate's own phase that writes a tracked file again.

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
