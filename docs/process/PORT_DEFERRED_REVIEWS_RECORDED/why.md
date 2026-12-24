What a push owes is read from its delta against the landing's base. Once the push lands and the hamlet is redrawn there, the delta no
longer holds the new element, so a review set aside and written nowhere is owed by nothing when the switch is thrown back.

- **`hamlet_waits`: while the Rust stages are iterated alone, a hamlet's map is information**, and no landing waits on it. The wait ends
  at the throw back, not at a date.
  - It stops at the hamlets, the one tier the ported stages draw. A building or compound sheet is drawn by another engine, so its
    reviews hold the push as `REVIEW_OWED_ON_OCCASION` has them.
  - It covers every check a hamlet can owe, its `glyph-check` and its `settlement-review` alike.
- **`units_recorded`: the row stands in a tracked file because the review files do not**: a verdict is kept under one checkout's git
  directory, and the debt must be read from any tree. Two trees' rows both stand when they merge (`merge=union`).
  - A unit whose row is open already gets no second one.
  - The refusal is the one this decision makes. A push let through without its rows would lose them for good. For the same reason
    `REVIEW_GATE_OK`, which skips every refusal of the gate, skips no recording; used on this refusal it lets the push go with the
    rows unwritten, so it is not meant for this case.
- **`failed_draw_recorded`: what a hamlet owes is read from its drawing**, so an edited hamlet left undrawn would set nothing aside. The
  redraw is cheap, about 0.2 s measured, and is asked only of a push that touches what a drawing is made from.
  - A failure is information too, so it refuses nothing. Which elements were new is then not known; the row keeps those of the base,
    and the comparison is made once the hamlet draws.
  - While it still will not draw, the row names no unit. At integrated a hamlet that will not draw is refused by
    `REVIEW_OWED_ON_OCCASION.drawn_first`.
- **`moved_hamlets_recorded`: no delta shows this debt**, since a `settlement-review` is detected only for a map new to the pool.
  - It takes every live hamlet, not those a push touched, because all of them are drawn by the ported stages alone. The hand-drawn
    hamlets of `legacy-hand-authored-pool/` are left out: no engine draws them, so the port moved none.
  - A limit: were the switch set back to rust-only after the reviews were done, each push would owe every live hamlet again, moved or
    not. That is accepted while the switch only goes forward.
- **`rename_carries_rows`: a row is keyed by its hamlet's name**, so a rename would drop it. A rename is git's own detection over the
  delta, the hamlet's spec moved with it from a folder that is gone. A hamlet renamed so that git does not see it loses its rows.
- **`owed_until_reviewed`: the review found is recorded on main**, so that no other tree owes it again.
  - A review is found as `REVIEW_OWED_ON_OCCASION.ships_on_verdict` finds one, NEEDS-WORK included.
  - It is recorded only by a push that ships: a review cleared by a refused push would stand for a hamlet edited again before it
    lands.
  - A review clears the rows set aside up to its time, never a later one: an element that came back is owed again.
- **`gone_owes_nothing`: there is nothing left to look at.** Where the map's drawing is not current, its elements are not known, and the
  row stays owed.
