## No close without the report and the carried keys (375 FR-009, FR-014, 375 D13)

- **Weighed**: one check asked by every closing route, against a check at some of them; the features closed at its landing asked
  too, against listed once and exempt; a push with an escape, against one with none.
- **Taken**: one check asked by every closing route, `every_route_asks`, for the report, `report_stands`, and the carried keys,
  `carried_key_held`; the features closed at its landing listed once, `earlier_closed_exempt`, and nothing else exempt.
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

## The hand-in asks the closing check (522 T36)

- **Weighed**: the hand-in at `staged` asking the check itself, against leaving it to the promotion of develop to main. That hand-in
  asks none of the push's rows, so 456, 457 and 458, closed by a status line in 502 T20's hand-in (2cf1bd312f), reached develop with
  no report.
- **Taken**: the check asked there of every touched feature that reads closed, `every_route_asks`, with the push's own judgment and
  no escape. The reports of 456, 457, 458 and 466 were written with it. 466 closed on 2026-12-01 by a filing, which asked
  no closing check before 477 T34, and a push to main by hand.
- **Reopens**: a feature closed after this with no report.
