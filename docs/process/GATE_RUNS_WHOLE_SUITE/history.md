## Stop at the first failure, or report them all (2026-08-15; placed 2026-12-26, 503 T66)

- **Weighed**: one way for every run, against the way the question asks for. The gate reports all since the GM's decision of 2026-07-25.
- **Taken**: `probe_or_survey`, moved here from the engine's guide to the loop.
- **Reopens**: a gate cheap enough to run again for each failure.

## A guard for a rule the notes already gave (2026-08-08, recorded by no feature or task; commit 7308a9b025)

- **Weighed**: leaving the rule in the development notes, where it had stood since 2026-07-25, or holding it with a guard. A session
  that had read the note ran a filtered test, went to the gate and lost 3.9 minutes and the fix's turns to a test of the same file
  its filter left out; the whole file would have taken about 45 seconds.
- **Taken**: `whole_before_gate` held by a guard that stopped `make done` once where the last local run since a source edit was a
  filtered one, so that asking again went through and it could never lock a session out; and an escape for the case where the
  affected tests did run whole in another way.
- **Rejected**: the note alone: it was read and not followed.

## The two in one command refused (2026-08-26, recorded by no feature or task; commit 03b26932d2)

- **Weighed**: telling a session not to chain `make quick` and `make done`, or refusing the command. The pair was run together 3 times
  in one task, 1.5 minutes of the same tests over again.
- **Taken**: the command refused. The next entry replaces this.

## Combined rather than refused (2026-08-30, 162 T10 and 162 T11)

- **Weighed**: the GM's question whether the tooling should combine the two instead of rejecting them (the request of feature 162).
  The refusal had fired 37 times and was escaped in the very next call 23 times.
- **Taken**: `quick_folded`, for the reason `why.md` gives, and `unsure_left_alone` beside it. The spec had a `make quick` with
  arguments, a pipe or a redirect go through unchanged; as landed, a `make quick` that is a whole piece of the command is dropped
  with them, since `make done` was taken to do all its work.
- **Rejected**: keeping the refusal: it spent a round trip to save one warm `make quick` (4.1 s, measured when
  the rewrite was made).
- **Reopens**: a rewrite that loses a session its command.

## The escape asks for a reason (2026-08-30, 170 T03)

- **Weighed**: a bare `GATE_OK`, which every command guard accepted while its text asked for a reason, or refusing it.
- **Taken**: `reasoned_escape` refuses a token with no reason, as every command guard's escape does; the reason
  for it and the floor are `GUARD_ESCAPE_STATES_REASON`'s.
- **Reopens**: `GUARD_ESCAPE_STATES_REASON` changing its floor, or no longer asking for a reason.

## The guard's subset block left with pytest (2026-11-19, 449 T213)

- **Weighed**: what the guard could still hold once no make target ran pytest, the one runner whose filters it read.
- **Taken**: the block deleted from the guard, `whole_before_gate` kept as a rule for any test runner that picks a subset
  (`docs/process/iteration-loop.md`), its unit now the crate.
- **Reopens**: 522 T57, which rules whether a guard holds it again.

## The rule against branches is another decision's (2026-12-07, 481 T06)

- **Weighed**: one guard-table row held two rules, no `-k` subset before the gate and no branches, with a guard and an escape for
  each; whether both stand under one decision or each under its own.
- **Taken**: each under its own, since feature 481 grouped the table by decision (its FR-003), so a row serving two decisions came
  to both. No branches, the no-branch guard and its escape `NO_BRANCH_OK` are `NO_LOCAL_BRANCHES`'s; this decision keeps the
  gate's rules and `GATE_OK`. The row was copied whole into both, so this decision's old table still named the branch rule until
  the conversion.
- **Reopens**: `NO_LOCAL_BRANCHES` withdrawn, or no longer holding the rule.

## A builder's run is the tests its change reaches (2026-12-18, 489 T80)

- **Weighed**: `make builder-checks` running every test of each crate the builder changed, as it had, or only the tests that reach the
  change. The GM asked that a code change not rerun the tests it cannot affect (feature 489's request, 2026-12-18; 489 T70). Whole runs of changed crates had taken builders 4,193 s in 18.3 h; the
  selection was modeled to save 1,219 s of it, and missed no real red among those whose tests were found (489 T70,
  `docs/process/CHECKS_RERUN_ONLY_WHAT_CHANGED/measurements/2026-12-18/489-t70-own-crate-selection/results.md`).
- **Taken**: the tests that reach the change, and the crate's declared readers; the whole crate where the change cannot be followed
  (its manifest, `build.rs` or `tests/` changed, or a line the selector cannot name). The correctness tier still runs each changed crate whole
  before `develop` moves. This is the exception `whole_before_gate` makes for a builder's run. 489 T80 did not weigh it against that
  rule by name.
- **Rejected**: the whole crate wherever a test helper changed, as 489 T70's line had it: it saved 502 s in place of 1,219 s and caught
  no further real red.
- **Reopens**: over the last 100 landed tasks (a GUESS), the share of changed-crate test time the selection saves is under half the
  modeled 29% (1,219 s of 4,193 s; the half a GUESS); or a real red in a changed crate that the selection
  let through to the correctness tier (`docs/process/audits/declined-test-run-levers.md`).

## The conversion: the rules kept as decided, three faults filed (2026-12-24, 522 T03)

- **Weighed**: the card saying only what the guard still does, against the decision as it was made; and whether `GATE_OK` is an escape
  taken as routine, as the 96% escape rate of `docs/process/audits/guards-make-and-gate.md` suggested.
- **Taken**: `whole_before_gate` stays on the card with no guard behind it, since no ruling withdrew it (522 T57). That
  `make done` leaves out checks `make quick` runs is filed as 522 T56, and the escape read inside a longer token as 522 T59. The
  escape rate is no sign against the rule in the window measured: no escape in it was this guard's own.
- **Rejected**: dropping `whole_before_gate`: a guard lost with its test runner is no decision on the rule.
- **Reopens**: `GATE_OK` itself taken in more than 5 of the last 100 landed tasks (a GUESS; a bound, each escape taken as a task of
  its own).
- **Measurements**: the guard's firings, 2026-11-23 to 2026-12-23
  - `measurements/results/2026-12-24T07-01-35Z/`: 13 firings - 1 rewrite, 1 refusal for want of a reason, 11 escapes, all 11 on
    `REVIEW_GATE_OK` and none on `GATE_OK` itself - over 3,580 tasks named by `develop`'s commits

## Where the code and the text disagreed at the close-out (522 T03, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found: `whole_before_gate` (522 T57),
  `quick_folded` (522 T56) and `reasoned_escape` (522 T59), as `why.md` states beside each. `Before the gate, run the WHOLE affected
  test file - not a -k subset` in `loop.md` is stale too (522 T57): lines 69-70 say the gate-hooks guard "refuses a `-k` subset as
  the only run before the gate", but gate_hooks.rs refuses no subset and CLAUDE.md says "No guard holds this rule".
- **Taken**: the text stands, decided before the conversion ("its `-k` subset block left with pytest, feature 449 T213"; "no `-k` subset before the gate"; "rewritten to `done` alone, its superset"; "The escape is `GATE_OK` with a reason"), and the code is to follow, by the tasks the conversion's entry above files.
- **Rejected**: the text brought to the code: it would accept what the faults do: a reader trusts a guard to stop a subset run that nothing stops, and pays a second gate run; a hand-picked subset followed by `make done` goes through with nothing said, and a missed test costs another gate run; a session whose quick was dropped believes those seven checks ran when they did not; a command carrying another gate's escape runs both quick and done unrewritten, quick's work paid for twice, and is logged as this guard's escape.
- **Reopens**: a session's `make done` is refused by gate-hooks because its only test run since the last edit was a selected subset (522 T57); over the last 100 landed tasks (a GUESS, the window of the conversion's trigger above), the share whose gate went red after an `ONLY=` run alone is no higher than the share after a whole-crate run of the same crates (a GUESS; 522 T57); a listing of both targets' checks shows each of the seven text and ident checks already running inside `make done` (522 T56); a ruling is found that `REVIEW_GATE_OK` was meant to stand the quick-and-done rewrite aside as well as its own gate (522 T59).

## The rule told, with no guard behind it (2026-12-25, S1334, filed as 522 T57)

- **Weighed**: a further attempt after commit 7308a9b025 (2026-08-08), not enough because its guard read pytest's filters alone and left
  with pytest. The gate-hooks guard reading `ONLY=` as it once read those filters, or `whole_before_gate` told alone.
- **Taken**: told alone, for the reason `why.md` gives, and its escape dropped with nothing left to escape. In the transcripts kept
  from 2026-12-12 to 2026-12-25 no session typed this project's `make done` after an `ONLY=` run, or typed it at all
  (`measurements/2026-12-25/s1334-subset-before-gate/results.md`). This settles the fault the two entries above left to 522 T57.
- **Rejected**: the guard again: it would have fired on nothing in that window, and would need a record of each tree's last test run
  kept to do so.
- **Reopens**: of the last 100 landed tasks, more than 5 (a GUESS) with a hand-typed `make done` whose last test run before it was
  an `ONLY=` run, as that directory's `scan.sh` and `tally.awk` count it.

## Another gate's escape no longer turns the rewrite off (2026-12-26, S1335)

- **Weighed**: a further attempt after 169 T02 to T05 and 523 T54, not enough because a plain bug: the first built the shared reader,
  so that a mention opens no guard, and the second made it take a token by its whole name, where it had taken `REVIEW_GATE_OK` for
  `GATE_OK` (522 T59); both left the rewrite itself searching the command for the letters.
- **Taken**: the rewrite asks the shared reader, so `reasoned_escape` turns `quick_folded` off only where `GATE_OK` itself is used, never
  where it is mentioned. The code is brought to the text; no rule changed.
- **Rejected**: a whole-word search of the rewrite's own: a mention would still turn it off, against
  `GUARD_ESCAPE_STATES_REASON.used_not_mentioned`.
- **Reopens**: a ruling is found that `REVIEW_GATE_OK` was meant to stand the rewrite aside too.

## The checks the gate lacks still run (2026-12-26, S1333, filed as 522 T56)

- **Weighed**: a further attempt after 162 T10 and T11, not enough because they took `make done` for a superset of `make quick`, so a
  session was told that seven text and ident checks had been covered when none of them ran. Three mends: those seven run as steps of
  `make static`; the notice alone corrected; or `quick` rewritten to `make doc-checks` rather than dropped.
- **Taken**: `quick_folded` rewrites `quick` to `make doc-checks`, which holds all seven. It costs what the seven cost, 27 s one after
  another on 2026-12-26 by `time` on each, only where a session asked for them.
- **Rejected**: the seven inside the gate: two of them were red on this task's base that day, for faults that other open tasks hold
  (S2018, S2039), so every batch's gate would have been red for work not its own; and the landing asks five of the seven already
  (`rust/gate/crates/cohort/src/push.rs`). The notice alone: the session would have to ask again for what it had asked.
- **Reopens**: `make done` runs all that `make doc-checks` runs, so that the rewrite pays for it twice.
