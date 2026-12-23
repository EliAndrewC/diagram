## A builder's last steps: the brief alone, or a hold at its stop (2026-11-21, 451 T84)

- **Weighed**: the filings and the plan review left to the session, asked of the builder by its brief, or held at the builder's stop;
  the hold reading the report's text, or the verdict store.
- **Rejected**: leaving them to the session: over the night's 29 tasks, 43 builders, about 16 reports asked for a filing and every
  review went back (451 T84's line). The brief alone: 27 of 205 builders had dispatched a review themselves, 35 calls, none
  refused, so nothing but the briefs had stood in the way (its plan section). The report's text: its brief asked for the
  verdict store, and no reason is recorded.
- **Taken**: `not_ready_held`, with `review_awaited`, `cap_passes` (at 451 T12's cap),
  `gate_unanswered` at `ASK_LIMIT`, 40 s, a GUESS, and the escape `STOP_OK` (`escapes_apart`).
- **Reopens**: `STOP_OK` taken in more than 5 of the last 50 landed tasks (10%, a GUESS), each escape counted as a task of its own,
  an upper bound; it replaces the old trigger, an escape taken on most of a week's holds.
- **Measurements**:
  - `2026-12-22T23-18-15Z`: from 2026-11-22 to 2026-12-22, 257 holds, 42 escapes with `STOP_OK`, 207 passes on a review out, 164 past
    the cap and 2 on a gate unanswered; none of these in the last 50 landed tasks. The background hold: 62 holds, 2 escapes, of
    them 7 and 2 in the last 50. The tests' own entries, 71, are counted apart.

## A builder's own background run: the brief, or the stop (2026-11-29, 464 T83)

- **Weighed**: 464 T68's brief, which asks for checks in the foreground, against a hold; a guard of its own, against a rule in the
  builder-stop guard; the shell's end read from its completion notice, or from `/proc`; one wait of 600 s, or 170 s repeated;
  `STOP_OK` as the escape, or a token of its own.
- **Rejected**: the brief alone: builders still stopped so, each time waking the session, and the GM asked why (464 T83's
  line). A guard of its own: this one has the builder test, the cap and the escape already. The notice: it comes after the shell
  ends. One long wait: 93 of 93 moved calls went at 180 s, 79 of them with a timeout of 600 s. `STOP_OK`: a live run would pass
  on the other hold's reason (all from 61734172dd's Decisions and `docs/process/audits/builder-background-stop.md`).
- **Taken**: `background_held`, with `WAIT_S` at 170 s, `cap_passes` and `escapes_apart`.
- **Reopens**: one wait of `WAIT_S` itself moved to the background, or `BACKGROUND_STOP_OK` taken in more than 5 of the last 50 landed
  tasks (10%, a GUESS), each escape counted as a task of its own, an upper bound.

## The not-ready hold past the builder tier (2026-11-30, 464 T117)

- **Weighed**: the hold at every review tier, against at `builder` alone.
- **Rejected**: every tier: 464 T113's builder was held for a `make decide` and a plan review that its tier does not owe, and
  escaped with `STOP_OK` (464 T117's line).
- **Taken**: `builder_tier_only`; `background_held` keeps every tier (258faf85aa's Decisions).
- **Reopens**: a tier past `builder` that asks a review of the builder again.

## A task whose review is replaced (2026-12-12, 485 T04; 2026-12-18, 489 T89)

- **Weighed**: the plan review asked at the stop of every task, against only of those that owe one.
- **Rejected**: every task: a procedure's close-out is the session's dispatch after the hand-in (485 plan D5), so a builder could never
  answer the hold; and 73 review passes over work landing no code cost 9.5 M tokens for 4 blocked, all answered in text alone
  (489 T89's line).
- **Taken**: `review_replaced`: the procedure by 485 T04, the filing checklist by 489 T89 on the GM's yes (489 T89's line).
- **Reopens**: a procedure or a checklist passing work that a plan review would have blocked.

## A decision of its own (2026-12-12, 483 T42)

- **Weighed**: the two holds under `PLAN_REVIEWED_BEFORE_TICK`, `LIVE_RUN_NOT_ABANDONED` or `BUILDER_PRE_REVIEW`, or under an ident
  of their own.
- **Rejected**: the first: 483 T40 ruled them out of it. The second is a session's turn ended on a detached run. The third is the
  review tier's setting, which `builder_tier_only` only reads.
- **Taken**: one ident for both, since each says that an agent stops with its work finished, and they share the guard's builder
  test, cap and recording.
- **Reopens**: a hold of the guard's that is about something else.

## The background hold: builders, or every agent (2026-12-19, 489 T78)

- **Weighed**: the hold on dispatched builders alone, against every agent; the refusal naming the wait alone, or the kill too.
- **Rejected**: builders alone: on 2026-12-18 a measuring agent ended at 15:26Z with a hung `find` of its own running, seen only when
  the GM noticed at about 17:00Z (489 T78's line). The wait alone: a hung run has no end to wait for.
- **Taken**: `background_held` for any agent, its refusal naming the `kill` of the shell's tree.
- **Reopens**: a hung command of an agent's found by hand after its stop.

## A task handed in, held on a tree behind it (2026-12-20, 497 T03)

- **Weighed**: whether a task is open read from its box in the session's tree alone, or from the hand-in on record too.
- **Rejected**: the tree alone: 495 T37's builder, handed in at 16:46:31Z on 2026-12-19, was held for a review, since the
  coordinator's tree had not taken the hand-in and still held the task's stub; the same would hold any task's builder (497 T03's
  plan section).
- **Taken**: the hand-in since the latest start read as the tick it carries, a later start holding again; `not_ready_held` itself
  stands as decided, a started, open task held.
- **Reopens**: a task handed in whose section the hand-in had not judged.

## The hand-in: a pass of its own, or the reading of an open task (2026-12-22, 511 T16)

- **Weighed**: a rule passing every task handed in, as the conversion first wrote it from the code, against `not_ready_held` as
  decided, a started, open task held.
- **Rejected**: the pass as a rule: no ruling narrowed the hold, 497 T03 having only a plan review's CLEAR; and it would pass a task its
  hand-in left open.
- **Taken**: `not_ready_held` as decided. Where the code passes more, there and past the cap (`cap_passes`), it is to follow the text,
  filed as 511 T20.
- **Reopens**: a ruling that a task handed in and left open may stop unreviewed.
