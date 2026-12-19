Most of what a map review finds, geometry or paperwork, a test can hold. What is left is judgment, whose answer changes only
when the thing judged is new or changed, so that is when it is asked.

- **`change_detected`: the delta is read, not the author's memory.** On a map already in the pool, an element drawn elsewhere in the
  pool is still new to that map.
  - On a map or sheet new to the pool, an element some standing one already draws owes no check of its own: the whole-map or
    whole-sheet review is owed there. No source gives a further reason for that limit.
  - A map is new when its folder is not in the base, unless the delta renamed it.
  - Engine code is read item by item, because a path tells only that something changed. Each element the changed item draws owes its
    check on the first map drawing it. Where the code cannot say which, a compound's elements are compared as drawn, and the map's
    whole legend is owed only where they cannot be.
  - It stops at what the code or the drawing shows. A placement change redraws nothing, so it is left to `undeclared_refused`.
- **`occasion_declared`: whether a change is substantial is the feature's call**, which no delta shows. The kinds are
  `glyph-redrawn` and `placement-changed` (a `glyph-check`), `new-form` and `new-tier` (`settlement-review`), `layout-revised`
  (`building-review`), `new-program` (`building-review` and `size-audit`), `gm-fix` (`fix-check`) and `none`.
  - A line already on main owes nothing again, so a feature landing in batches owes each batch's alone.
  - The message a commit will carry is read before the commit exists, so a hand-in can answer with its `Occasion:` line.
- **`hand_drawn_exempt`: those maps are to be redrawn by the engine**, so a review of one is spent on a drawing about to go. The
  hand-drawn sheets, magistracies and shrines, stay as they are and keep their review.
- **`undeclared_refused`: silence is the case to stop**, such as a tannery moved from the town to the waterside with nobody asked to
  look.
  - The line must be the started task's own, so that a landed feature's old lines never pass new code.
  - The delta is read from the hand-in's own base, so a task is not asked another's review.
  - It covers the engines' drawing and placement code and a map's own spec. A change that redraws an element is owed from the code
    and asks for no line. Comments, tests, types and moved files are no change.
- **`line_runnable`: a line naming no real element, map or reason becomes a review nobody can dispatch.**
  - A commit's line is never refused, since a commit message cannot be rewritten. It owes nothing and answers nothing; a later
    commit can carry a better one.
  - Whether a map draws the element is asked after `drawn_first`, as an old drawing cannot tell a new element from a wrong name.
- **`drawn_first`: the elements are read from the drawing**, so an old one hides what is new.
  - The push redraws each such map itself and refuses only where that fails. It redraws only where its delta touches something a
    drawing is made from, because a change to the tools cannot change a map. `make verify` redraws too, and stops where a map still
    hides its reviews.
  - While the port switch stands at rust-only, a hamlet's reviews wait instead: that is `PORT_DEFERRED_REVIEWS_RECORDED`'s.
- **`ships_on_verdict`: the record is checked, not the review's quality**, which a script cannot judge; the costly failure is a
  review forgotten. So NEEDS-WORK ships, and acting on its findings is left to the session. NOT-REVIEWABLE does not: nothing was
  judged.
  - A verdict holds while the sheet's drawing and notes read as they did, whatever else in the engine moved. A sheet changed only by
    a nitpick's fix keeps its verdict once a review of that edit alone passes (`make review-fixed UNIT=<unit> FINDING="<ids>"`). A
    round arbiter's accept or process-fault on the unit stands in for a verdict on the same sheet.
  - It does not see the building guidance a `building-review` also reads: a change there alone keeps the verdict. No source gives a
    reason for that limit.
- **`ruling_discharges`: the push cannot read which reviews a ruling's words let go**, so the session names them. It is bound to the
  marks as they stand, so a later redraw is owed again. Only a `glyph-check` can be discharged, and only on a sheet: only a
  sheet's marks are read by element.
- **`dispatch_answered`: a refused dispatch is easily taken for a sent one**, and the session then waits on a check that is not
  running. The refusal names the check it refused, so that none is miscounted. It holds every agent type,
  not the map reviews alone, because the same wait follows any of them. It holds a session's own turn, the harness's `Stop`. A
  subagent's end is another event, `SubagentStop`, which this guard does not take, so a builder subagent that ends with a refused
  dispatch unanswered is not held; why it stops there is unexplained. It reads back to the last turn that ended, since a message
  typed while a turn runs does not end it.
- **`escape_skips_refusal`: the exemption is from being stopped, not from being counted**, as a later push owes from what this
  one set aside. The escape is for a spec superseded before it was built or, of the map reviews, a change another
  task declared; a review a ruling let go takes `make review-discharge` instead. It opens the whole gate, the spec half too
  (`SPEC_REVIEWED_BEFORE_BUILD`). Its floor is `GUARD_ESCAPE_STATES_REASON`'s.

When a review may be dispatched is other decisions': on a green gate (`REVIEW_ON_GREEN_GATE`), one to an agent
(`REVIEW_ONE_UNIT_PER_DISPATCH`), a `glyph-check` on the hour (`GLYPH_CHECK_HOURLY`), within its rounds
(`ROUND_ARBITER_RULES_AT_TRIPWIRE`).
