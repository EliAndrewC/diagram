## A hamlet's reviews wait while the Rust stages are iterated alone (2026-11-07, 444 FR-023)

- **Weighed**: a hamlet's reviews asked at each landing as before, or put off until the port switch is thrown back.
- **Rejected**: asked as before: the GM asked, in 444's request.md under amendment 8, that the Rust stages be iterated without the
  Python ones, and FR-023 makes a map that fails past them information, never owed by the landing.
- **Taken**: `hamlet_waits`: 444 FR-023 has the `settlement-review` FR-019 owes, and the `glyph-check` the gate owes, for a pool hamlet
  a Rust stage moves, owed when the switch is thrown back. His words do not name the reviews, so the label is a convention.
- **Reopens**: the switch thrown back to integrated with every row reviewed, when nothing is left for this decision to hold.

## The reviews set aside are written down (2026-11-19, 449 T232)

- **Weighed**: what is owed at the throw back worked out then from the drawings and the landing's base, or recorded as it is set aside.
- **Rejected**: worked out then: in a scratch run, a hamlet edited and pushed at rust-only and then redrawn on main owed nothing once
  the switch was thrown.
- **Rejected**: the escape leaving the gate before the recording, as it did until commit f3cca7d445 (449 T232): the reviews an escaped
  push set aside were never recorded, so once it landed they were dropped for good.
- **Taken**: `units_recorded`, `owed_until_reviewed` and `gone_owes_nothing`, each for why.md's reason.
- **Reopens**: a hamlet's review found set aside with no row.

## A hamlet that is not drawn is redrawn at rust-only too (2026-11-19, 449 T231 and T232)

- **Weighed**: at rust-only, a hamlet whose drawing is not current skipped by the gate's redraw, or redrawn as at integrated.
- **Rejected**: skipped, which 449 T231 had chosen because the units a redraw finds were only set aside: a hamlet not redrawn set
  nothing aside at all.
- **Taken**: `failed_draw_recorded`, by 449 T232: redrawn, at the cost why.md gives, a failed draw recorded and refusing nothing, as
  444 FR-023 has it.
- **Reopens**: a push at rust-only held up by the redraw.

## The moved hamlets' settlement-reviews (2026-11-19, 449 T233)

- **Weighed**: the reviews 444 FR-019 owes for the hamlets the port moved left to the delta, or a row kept open for each.
- **Rejected**: left to the delta: measured in scratch, none was owed at either state of the switch, since the hamlets were in the pool
  already.
- **Taken**: `moved_hamlets_recorded`. The live hamlets were exactly the moved ones, as 449 T233's plan section counted them on
  2026-11-19 (`specs/449-rust-codebase/archive/plan-done/018-T215-T237.md`; commit f54ad7fc46): 5 of the pool's 13, the other 8 the
  exhibits of `legacy-hand-authored-pool/`, which no engine draws.
- **Reopens**: the switch set back to rust-only after a hamlet's review (why.md's limit).

## A renamed hamlet keeps its rows (2026-11-19, 449 T233)

- **Weighed**: a row read by its hamlet's name as written, or followed across a rename.
- **Rejected**: by the name as written: a hamlet renamed at rust-only dropped every open row it had.
- **Taken**: `rename_carries_rows`, by git's rename detection.
- **Reopens**: a hamlet renamed, its rows left under the old name.

## The card's rules (2026-12-24, 523 T82)

- **Weighed**: keeping the whole guard-table row this ident was given by 481 T07, or its own rules alone.
- **Rejected**: the whole row. The green gate is `REVIEW_ON_GREEN_GATE`'s, the occasions, with what makes a map new to the pool,
  `REVIEW_OWED_ON_OCCASION`'s, one unit to an agent `REVIEW_ONE_UNIT_PER_DISPATCH`'s, the glyph check's hour `GLYPH_CHECK_HOURLY`'s,
  the hourly checkpoint `SESSION_STEPS_BACK_HOURLY`'s, the cap of two rounds `ROUND_ARBITER_RULES_AT_TRIPWIRE`'s.
- **Rejected**: the pair guard, `rust/guard/run_state/src/guards/pair_hooks.rs`, kept as this decision's code: it holds the
  row's other rules and none of these.
- **Taken**: the seven rules of the card, each as it was decided.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-24T14-49-33Z/` - 33 rows, all open, 28 `glyph-check` and 5 `settlement-review`, one of these for each of the 5
    live hamlets; none for a hamlet not in the pool; no push refused for a row it could not write in the guard log's 30 days.
- **Reopens**: a rule of the old row that neither this card nor one of the idents above holds.

## Where the code and the text disagreed at the close-out (523 T82, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `WHICH review is owed: its OCCASION (feature 294, GM 2026-10-01)` in `part-1.md` (524 T97): the glyph-check row says a push redraws each live hamlet not current "and refuses where that redraw fails", with no rust-only exception, and names the wait only for the settlement-review.
- **Taken**: the text stands, decided before the conversion ("records each unit it sets aside - and a hamlet whose draw failed, with its elements at the base"), and the code is to follow, filed as 524 T97.
- **Rejected**: the text brought to the code: it would accept what the faults do: a builder at rust-only reads that a hamlet's glyph-check or failed redraw holds the push, and works on it before landing when the gate would let it go.
- **Reopens**: a rust-only push is refused because a live hamlet's redraw failed, or because its glyph-check had no verdict (524 T97).

## 2026-12-27: `port` leaves the settings file, where it stood at its default (503 T70)

- **Weighed**: an entry kept there that says what the code does without it, or its reason kept in a record.
- **Taken**: the record: who set `rust-only`, when and why are in `F503/rulings-2026-12-27.md`. No rule's behavior changed.
- **Reopens**: the setting moved off its default, which puts an entry with its own reason in the file.
