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
- **Rejected**: keeping the refusal: it spent a round trip to save one warm `make quick`.
- **Reopens**: a rewrite that loses a session its command.

## The escape asks for a reason (2026-08-30, 170 T03)

- **Weighed**: a bare `GATE_OK`, which every command guard accepted while its text asked for a reason, or refusing it.
- **Taken**: `reasoned_escape` refuses a token with no reason, as every command guard's escape does; the floor is
  `GUARD_ESCAPE_STATES_REASON`'s.

## The guard's subset block left with pytest (2026-11-19, 449 T213)

- **Weighed**: what the guard could still hold once no make target ran pytest, the one runner whose filters it read.
- **Taken**: the block deleted from the guard, `whole_before_gate` kept as a rule for any test runner that picks a subset
  (`docs/process/iteration-loop.md`), its unit now the crate.
- **Reopens**: 522 T57, which rules whether a guard holds it again.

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
