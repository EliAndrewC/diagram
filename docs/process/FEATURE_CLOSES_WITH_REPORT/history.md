## No close without the report and the carried keys (375 FR-009, FR-014, 375 D13)

- **Weighed**: one check asked by every closing route, against a check at some of them; the features closed at its landing asked
  too, against listed once and exempt; a push with an escape, against one with none.
- **Taken**: one check asked by every closing route, `every_route_asks`, for the report, `report_stands`, and the carried keys,
  `carried_key_held`; the features closed at its landing listed once, `earlier_closed_exempt`, and nothing else exempt.
  Answers RN-179 with `every_route_asks`.
- **Taken**: `CLOSE_OK` at the push alone, `push_escape`, its reason held to the floor and recorded
  (`specs/375-enforced-wave-process/plan.md`, the paragraph opening `Amendment 2 (2026-10-10, batch 4, as built)`, not that
  plan's later section `Amendment 2 (FR-017, FR-018)`).
- **Reopens**: `CLOSE_OK` used in more than 10% of the last 50 landed tasks (each escape counted as a task of its own, so an upper
  bound; `make guard-log`, rule `close-ok`), or a feature found closed with no report or without a carried key. The share and the
  window are a GUESS.
- **Measurements**:
  - `measurements/results/2026-12-24T06-14-10Z/` - 127 of 377 closed features are asked by the check: 123 have a report, and
    456, 457, 458 and 466 have none, so this entry's second Reopens case is met (filed as 522 T36). The 4 carried keys all stand.
    `CLOSE_OK` was never recorded.

## `make land` asks the closing check before its gate, and takes `CLOSE_OK` (filed as 451 T307 part 2, closed by 461 T06, 461 D4)

- **Weighed**: the push's checks asked before the landing's gate, against a check of the push first met after it, which costs the
  gate's minutes. No source records an alternative for the escape.
- **Taken**: `make land`'s first pass asks the push's own table, the closing check in it, and skips that check under a `CLOSE_OK`
  that states a reason, as the push skips it, `push_escape`.
- **Reopens**: the first pass's call of that table past 60 s, or none of the last 50 landed tasks refused by it, both a GUESS
  (`docs/process/audits/landing-first-pass-push-table.md`; the window here is counted in landed tasks, whatever span that file keeps).

## A large report cut into an index and parts (462 T555)

- **Weighed**: a report kept whole, against one cut at its tables' rows; 451's `report.md` was 1,496,878 bytes, nearly all in a
  few tables.
- **Taken**: the cut, `large_report_cut`, with `INLINE` at 16 KiB, a GUESS beside 451's sections. `report.md` stays as the
  index, so `report_stands` holds.
- **Reopens**: a report whose index moves most of its sections to parts, which would say `INLINE` is set too low.

## The cut at the md-size bar, with or without `archive/` (477 T245)

- **Weighed**: cutting a report past 65,536 bytes, and only in a feature that has an `archive/` folder, against cutting every
  report at the md-size bar.
- **Rejected**: the larger bound and the folder's condition: 484's 27,274-byte `report.md` went out whole and turned lane-354 red
  on `md-size`.
- **Taken**: 20,000 bytes for every file the writer leaves, the index among them, `large_report_cut`.
- **Reopens**: a change of the md-size bar.

## A feature with only the GM's box open (477 T07)

- **Weighed**: writing the checks 385 and 413 owed, against changing when such a feature reads closed.
- **Rejected**: mending 385 and 413 inside that task: their checks are those features' own work.
- **Taken**: such a feature reads closed only where the check passes, and in progress, saying what it owes, where it does not; a
  bound on what the push asks under `every_route_asks`.
- **Reopens**: a push refused for a feature whose one open box is the GM's review.

## A feature's last box found already built (2026-12-03, 468 T143, 468 T148)

- **Weighed**: such a box ticked by hand after `make feature-report`, or by `make builder-done ALREADY_BUILT=` itself.
- **Rejected**: by hand: the task's line counts three such steps of the session on 2026-12-03, repairs among them.
- **Taken**: the command writes the report and then ticks, the second path under `hand_in_writes_report`. No source gives a reason why
  it writes over a report that stands, nor why a failed report stops only the tick where it answers a lane repair.
- **Reopens**: none given by the source.

## The report of a closing hand-in: its own commit, or the hand-in's (2026-12-14, 486 T15)

- **Weighed**: the report written and committed by the landing, as it was from 468 T148, against the report written by the hand-in that
  ticks the feature's last box.
- **Rejected**: the landing's: the hand-in's tick had already been refused for the missing report, and one record had two writers
  (486 T15's plan section, items 4 and 12).
- **Taken**: `hand_in_writes_report`; the landing's writer went.
- **Reopens**: a hand-in refused because its report could not be written, in more than 1 of the last 50 landed tasks (a GUESS).

## A report that stands when the last box is found already built (2026-12-26, S1181)

- **Weighed**: `make builder-done ALREADY_BUILT=` writing its report over the one that stands, as it did from 468 T148, or keeping it as
  a hand-in's own ticks do.
- **Rejected**: writing over it: no source gave a reason, and what a session has written into the report would be lost.
- **Taken**: `hand_in_writes_report` holds on this path too: only a missing report is written, and the reply says `kept` or `written`.
- **Reopens**: a feature closed on a report that was out of date.

## Where that rule belongs (2026-12-25, 528 T66)

- **Weighed**: this decision, `TASK_TICK_BRANCH`, whose tick is written in the same hand-in, and `DECISION_RECORDED_WHERE_MADE`, the
  group the survey listed it in.
- **Taken**: this decision: a change to `report_stands` would mean weighing it again.
- **Rejected**: `TASK_TICK_BRANCH`: it says where a tick is written, and would stand unchanged if no report were owed.
- **Rejected**: `DECISION_RECORDED_WHERE_MADE`: a feature's report is an account of its work, not a decision.
- **Reopens**: a feature closed with no report owed.

## The promotion asks the closing check (2026-12-25, 527 T03)

- **Weighed**: the check in every hand-in, as 522 T36 had built it, against the check at promotion. A status line turned to a closing
  word had been asked first by the push of `develop` to main: 456, 457 and 458 reached `develop` with no report in 502 T20's hand-in
  (2cf1bd312f).
- **Rejected**: the hand-in: a step added for every builder, with no row in `docs/settings/builder-steps.json` and no word of the
  GM's; taken out on 2026-12-24 (07a6d1567f).
- **Rejected**: an ejection of the change that closed the feature: its revert keeps `specs/`, so the feature would stay closed.
- **Taken**: `every_route_asks` at promotion, once a batch, of each feature the batch turned to closed; the batch is held and the change
  named.
- **Reopens**: a feature closed after this that the push to main is the first to refuse.

## What a feature leaves to check later goes to a task (2026-12-25, S1579)

- **Weighed**: the GM's words, 2026-12-25: a feature may make a judgment call and record that its research comes later, "but we should turn
  those into standalone tasks instead of blockers for closing out the feature"; 385, 413, 488, 504, 506 and 521 stood open for it. The check dropped from the close, against one that a task must hold; the task written by hand, against one the close writes;
  a feature's own open lookups moved by hand, against moved by the hand-in that closes the feature.
- **Taken**: `follow_up_held` and `lookup_let_go`.
- **Rejected**: the check dropped: what is owed would be held by nobody.
- **Rejected**: a task of the type Research for a check of our page against our code: research, the GM said the same day, is "doing internet
  searches for new academic papers and wikipedia articles"; the rest is documentation, and runs while research is off.
- **Reopens**: a task that holds a check closed with the check still owed; or more than 20 such tasks open at once (a GUESS), which
  would say that they are filed and not done.

## A hand tick lets the lookups go too (2026-12-25, S1611)

- **Weighed**: `make tick` moving the lookups first and putting the tree back where the tick refuses, as a hand-in does, against judging
  the feature without them and moving them after the tick.
- **Taken**: `lookup_let_go` at `make tick` and at `ALREADY_BUILT=` as at a hand-in, the lookups judged as gone and moved after the tick;
  and a lookup that a builder holds left where it is, at every route.
- **Rejected**: the put-back: the coordinator's tree may hold the session's own uncommitted edits, which it would take away.
- **Reopens**: a lookup lost by a tick, or renamed while a builder had it.

## A finished feature closes by itself (2026-12-25, S1537)

- **Weighed**: the session closing by hand each feature it finds finished, against every route that ends a feature's last task closing it.
  The GM (2026-12-25): "why do we still have just a ton of open research features from the research that we have already finished? Is
  there like a process issue there?"
- **Rejected**: by hand: 26 of 54 open features stood finished on 2026-12-25, after three earlier repairs (468 T148, 486 T15, 477 T07 and T08).
- **Rejected**: closing over what is still owed: 7 of the 26 owed a check or a fix, which would then be held by nobody.
- **Taken**: `hand_in_writes_report` at a hand tick too, whatever box of the GM's stands; `last_task_moved_away`; `unclosed_said`.
- **Reopens**: a feature listed as a fault by `make open-features` for more than a day (a GUESS), or one closed over an unreviewed row.

## The list of the features closed before the report goes (2026-12-26, 503 T61)

- **Weighed**: the list of names kept, against the closed folder (498 T13) saying it. The GM called the file "legacy" (503 FR-013).
- **Taken**: `earlier_closed_exempt` read from the feature itself: in the closed folder, numbered below 375, with no `report.md`. On
  2026-12-26 that lets off 246 features, all of the list's 250 names but four that have a report: 142, 170, 293 and 372.
- **Rejected**: the closed folder alone: a feature that finishes is moved there before the push asks, so nothing would be refused.
- **Rejected**: the folder a feature stood in at the push's base: it asks git at every route, and lets off each later closed feature too.
- **Reopens**: a feature numbered below 375 is reopened, or one closed since is let off.

## A `CLOSE_OK` whose reason is too short is refused in words (2026-12-26, S1343)

- **Weighed**: a short reason ignored, as it was, against one refused as `GATE_STAMP_OK` and `LEDGER_ROWS_OK` are at the same push.
- **Taken**: `push_escape` refuses it at the push, which records it (`CLOSE_OK-no-reason`), and in the first
  pass of `make land` and of a hand-in, so that it is met before the gate.
- **Rejected**: a warning alone: the push would go on under an escape its writer believes was taken.
- **Reopens**: a push refused for a short `CLOSE_OK` where no feature was closing.

## A claims round a feature leaves is the session's task (2026-12-26, S1685)

- **Weighed**: a further attempt after S1579, not enough because it filed every check as a builder's work. S1626, filed for 449 on 2026-12-25, held five questions whose claims were written and owed only their impl-drift check. It
  went on the builders' list, and a builder may not run that round (`context_cap_hooks/split.rs`), so its builder could do none of it.
- **Taken**: `follow_up_held` files two tasks where both kinds are owed: what must be written, for a builder, and the claims round, held on
  `session` in the pool's hold file as it is filed.
- **Rejected**: letting that builder run the round: the round's agents and replies are what ran builders out of context (451 T237).
- **Rejected**: filing nothing for it, since the push asks an owed claim anyway: the close would then rest on a check no task holds.
- **Reopens**: a builder handed a task whose every line owes only its impl-drift check; or a claims-round task open more than 14 days (a GUESS).

## A close ticks no box, and a finished feature is known by its tasks (2026-12-26, S2100)

- **Weighed**: a further attempt after S1537 and 477 T08, not enough because both went by the GM's box in a `tasks.md`, which no open feature
  has since S1536: the tick of the box had nothing to tick, and `unclosed_said` looked for the box and so named no feature.
- **Taken**: `last_task_moved_away` without the tick; `unclosed_said` as it stands, kept by asking for no open task.
- **Reopens**: a finished feature left open that no hand-in named.

## A feature withdrawn before any task owes only the GM's words (2026-12-27, S1814)

- **Weighed**: every closed feature owing a report, as it was, against one that was withdrawn with no task ever filed owing none. 459 was held on
  2026-12-26 for a report of where its time went, though nothing was built under it; the GM asked whether that was "just the original procedure and we
  are applying it without thinking about whether it made sense here".
- **Taken**: `withdrawn_unbuilt`: the GM's words in its `request.md` alone, whatever else a close asks. The line of `make file-staged` names only
  what each held directory owes.
- **Rejected**: the same for a feature `Superseded by` another, or one withdrawn after a task was filed: the first is not what the GM asked about,
  and work may stand under the second.
- **Reopens**: a feature let off that had work done under it, or a measurement carried to one and lost with it.
