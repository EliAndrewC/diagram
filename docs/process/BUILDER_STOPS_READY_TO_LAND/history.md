## A builder's last steps: the brief alone, or a hold at its stop (2026-11-21, 451 T84)

- **Weighed**: the filings and the plan review left to the session, asked of the builder by its brief, or held at the builder's stop;
  the hold reading the report's text, or the verdict store.
- **Rejected**: leaving them to the session: over the night's 29 tasks, 43 builders, about 16 reports asked for a filing and every
  review went back (451 T84's line). The brief alone: 27 of 205 builders had dispatched a review themselves, 35 calls, none
  refused, so nothing but the briefs had stood in the way (its plan section). The report's text: its brief asked for the
  verdict store, and no reason is recorded.
- **Taken**: `not_ready_held`, with `review_awaited`, `cap_passes` (at 451 T12's cap),
  `gate_unanswered` at `ASK_LIMIT`, 40 s, a GUESS, and the escape `STOP_OK` (`escapes_apart`). A builder is told from a defined
  checker by 451's FR-006 and its plan's D8; the escape's floor of two words and eight characters is feature 170's FR-001.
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
- **Taken**: a hand-in on record at or after the task's latest start passes the stop, recorded, since its first pass ran the plan
  gate on the section as the builder wrote it; a later start holds again.
- **Reopens**: a task handed in whose section the hand-in had not judged.

## The hand-in: a pass of its own, or the reading of an open task (2026-12-22, 511 T16)

- **Weighed**: a rule passing every task handed in, as the conversion first wrote it from the code, against `not_ready_held` as
  decided, a started, open task held.
- **Rejected**: the pass as a rule: no ruling narrowed the hold, 497 T03 having only a plan review's CLEAR; and it would pass a task its
  hand-in left open.
- **Taken**: `not_ready_held` as decided. Where the code passes more, there and past the cap (`cap_passes`), it is to follow the text,
  filed as 511 T20.
- **Reopens**: a ruling that a task handed in and left open may stop unreviewed.

## Where the code and the text disagreed at the close-out (502 T66, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `handed_in` in `builder_stop_hooks.rs` (519 T44): it matches any hand-in at or after the start and never asks whether that hand-in left the box open, so a `Leaves open:` or build-half hand-in counts as the tick. `judge_at` in `builder_stop_hooks.rs` (519 T44): `past_cap` is asked of any agent, so under the background hold a defined agent past 300,000 tokens passes with its shell running, though the cap refuses it no call and it could still wait. `judge_at` in `builder_stop_hooks.rs` (519 T44): with a live shell, `Escape::Escaped(why) => return Said::Passed("background-stop-ok", ..)` ends the judgment before the not-ready hold is asked, so `BACKGROUND_STOP_OK` opens both holds. `judge_at` in `builder_stop_hooks.rs` (519 T44): the pass on `handed_in` is given though the task is still open in the hand-in itself. `background.rs` (519 T45): the header lists as an exit "a defined agent, which the cap does not hold, passes too", the behavior `judge_at`'s `past_cap` carries out, and gives no reason for it.
- **Taken**: the text stands, decided before the conversion ("a builder whose brief names a started, open task" is held on "no current CLEAR verdict, or a deferral naming no filed open task"; "holds every agent, builder or not: none ends its turn while a background shell of its own runs", the pass being for "a builder past `CONTEXT_CAP_TOKENS` (its handoff is its exit)"; the not-ready hold's escape is "`STOP_OK="<reason>"` in the final message", `BACKGROUND_STOP_OK` standing in the background hold's row alone; "holds every agent, builder or not: none ends its turn while a background shell of its own runs", the cap's pass being "a builder"'s), and the code is to follow, filed as 519 T44, 519 T45.
- **Rejected**: the text brought to the code: it would accept what the faults do: a builder whose task is still open stops with its plan section unreviewed or its deferral unfiled; a defined agent with a large context ends over its own running or hung shell, unseen; a builder with a shell running and `BACKGROUND_STOP_OK` stops with its plan unreviewed or its deferral unfiled, never told of either; a builder whose task is still open stops with its section unreviewed; a defined agent past the cap ends over its own running shell.
- **Reopens**: a builder whose `Leaves open:` hand-in had its plan section judged at that hand-in is held at its stop for that same section (519 T44); a defined agent past 300,000 tokens, held over its own running shell, is found unable to make the foreground wait or the kill the refusal names (519 T44); a builder told to stop with its run going gives `BACKGROUND_STOP_OK` and is then held for a plan review it cannot ask while that run stands (519 T44); a build half's builder, its half handed in, is held at its stop for a plan review that only the closing half's builder can ask (519 T44); a measure-reader or other defined agent past 300,000 tokens is stopped by its own context's limit while it waits on its shell as the refusal told it to (519 T45).

## The code brought to the text (2026-12-26, S1138, with S1284 and S1285)

- **Weighed**: a further attempt after 464 T83, 489 T78 and 497 T03, not enough because a plain bug: each wrote a pass wider than its
  rule. What says that a hand-in left its task open: its commit's message, or a field of its own on the log's `done` line; and how a
  hand-in whose commit git cannot read is taken.
- **Rejected**: a field of its own: the message already says it, and the lane and the hand-in's tick read it there, so a second record
  could disagree. Holding on an unreadable commit: a builder whose work is done would be held for a review.
- **Taken**: `not_ready_held` passes a hand-in only where its message completes the task, or, the commit
  unreadable, where the log does not have it as a build half's; `cap_passes` passes a builder alone;
  `escapes_apart`: `BACKGROUND_STOP_OK` leaves `not_ready_held` to be asked. No rule's text changed.
- **Reopens**: a hand-in read as completing a task its tick left open, or the other way.

## A build half's builder, its half handed in (2026-12-28, S2016)

- **Weighed**: a further attempt after S1138, whose reading of a completed task took in the build half's too: a plain bug, foreseen by
  502 T66's **Reopens** and found by reading the code, no such hold seen. The builder told from its closing half's by the brief's kind, by
  a later brief in the pool's log, or by its launch.
- **Rejected**: the brief's kind: it passes a second build half's builder on the first one's hand-in. A later brief: the closing half's was
  written 31 s after S2326's hand-in, when the first builder may not have stopped yet.
- **Taken**: `not_ready_held` passes a build half's hand-in made since the stopping builder's launch, as
  `PLAN_REVIEWED_BEFORE_TICK.build_half_later` leaves the section to the closing half. A `Leaves open:` hand-in of any other kind is held.
- **Reopens**: a closing half's builder that stops, its section unreviewed, on its build half's hand-in.
