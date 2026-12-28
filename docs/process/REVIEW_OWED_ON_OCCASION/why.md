Most of what a map review finds, geometry or paperwork, a test can hold. What is left is judgment, whose answer changes only
when the thing judged is new or changed, so that is when it is asked.

- **`change_detected`: the delta is read, not the author's memory.** On a map already in the pool, an element drawn elsewhere in the
  pool is still new to that map.
  - The exception for a map or sheet new to the pool: its whole-map or whole-sheet review is owed there. No source gives a further
    reason.
  - A map is new when its folder is not in the base, unless the delta renamed it.
  - Engine code is read item by item, because a path tells only that something changed. Each element the changed item draws owes
    its check on one map: the first, by tier and then name, of the live maps that engine draws whose legend holds it. The order is
    the one a declared line naming no map uses, so that a change both detected and declared owes one check, not two. One map is a
    guess, made because the cost of reviews would otherwise grow with the pool, and is to be measured when a second village
    exists. Where the code cannot say which, a compound's elements are compared as drawn, each that differs owed on the first map
    where it does, and the map's whole legend is owed only where they cannot be.
  - It stops at what the code or the drawing shows. A placement change redraws nothing, so it is left to `undeclared_refused`.
- **`occasion_declared`: whether a change is substantial is the feature's call**, which no delta shows. The kinds are
  `glyph-redrawn` and `placement-changed` (a `glyph-check`), `new-form` and `new-tier` (`settlement-review`), `layout-revised`
  (`building-review`), `new-program` (`building-review` and `size-audit`), `gm-fix` (`fix-check`) and `none`.
  - A line already on main owes nothing again, so a feature landing in batches owes each batch's alone.
  - The message a commit will carry is read before the commit exists, so a hand-in can answer with its `Occasion:` line.
- **`hand_drawn_exempt`: those maps are to be redrawn by the engine**, so a review of one is spent on a drawing about to go. The
  hand-drawn sheets, magistracies and shrines, stay as they are and keep their review.
- **`map_handed_back_first`: the GM looking at a map sooner teaches more than a reviewer's extra pass over it.** The map is his to see at
  once; the push is where a fault would spread, so the verdict is waited for there and not before. The ruling names no kind of drawing,
  so a sheet is handed back as a map is. No tool holds a session to it.
- **`undeclared_refused`: silence is the case to stop**, such as a tannery moved from the town to the waterside with nobody asked to
  look.
  - The line must be the started task's own, so that a landed feature's old lines never pass new code.
  - The delta is read from the hand-in's own base, so a task is not asked another's review.
  - It covers the engines' drawing and placement code and a map's own spec; why the spec is covered is
    unexplained. A change that redraws an element is owed from the code and asks for no line. Comments, tests, types and moved
    files are no change.
- **`failed_ask_refused`: an answer that never came is not an answer of nothing owed**, and the push is the last place an owed review is
  caught. An exit 1 with an answer is a finding, not a failure. It does not hold the marking of a landing, which decides nothing owed.
- **`line_runnable`: a line naming no real element, map or reason becomes a review nobody can dispatch.**
  - A commit's line is never refused, since a commit message cannot be rewritten. It owes nothing and answers nothing; a later
    commit can carry a better one.
  - Whether a map draws the element is asked after `drawn_first`, as an old drawing cannot tell a new element from a wrong name.
- **`drawn_first`: the elements are read from the drawing**, so an old one hides what is new.
  - The push redraws each such map itself and refuses only where that fails. It redraws only where its delta touches something a
    drawing is made from, because a change to the tools cannot change a map. `make verify` redraws too, and stops where a map still
    hides its reviews.
  - At rust-only the push still redraws a stale hamlet, since one not redrawn would owe no review and so have none set aside; a draw
    that fails there refuses nothing.
  - A hand-drawn sheet is outside it: its `.svg` is its own source, so it is never an old drawing.
- **`ships_on_verdict`: the record is checked, not the review's quality**, which a script cannot judge; the costly failure is a
  review forgotten. So NEEDS-WORK ships, and acting on its findings is left to the session. NOT-REVIEWABLE does not: nothing was
  judged.
  - A verdict holds while the sheet's drawing and notes read as they did, whatever else in the engine moved.
  - It does not see the building guidance a `building-review` also reads: a change there alone keeps the verdict. No source gives a
    reason for that limit.
  - When the owed review may be dispatched is `REVIEW_ON_GREEN_GATE`'s, `REVIEW_ONE_UNIT_PER_DISPATCH`'s, `GLYPH_CHECK_HOURLY`'s and
    `ROUND_ARBITER_RULES_AT_TRIPWIRE`'s. `make tick`'s hold while one is not yet dispatched is `SESSION_STEPS_BACK_HOURLY.tick_held`'s.
- **`ruling_discharges`: the push cannot read which reviews a ruling's words let go**, so the session names them. The discharge
  lapses with the marks because the ruling judged the sheets as drawn then. An accept counts by itself only where it rules on a
  round of that one unit (trigger `round:<unit>@<n>`), the unit has a verdict on record other than NOT-REVIEWABLE, and the drawing
  and notes are as they were ruled on: that is `ships_on_verdict`'s. An accept of a question (trigger `ask:<name>`) names its
  units in its words alone, so it counts only once `make review-discharge` names them. Only a `glyph-check` can be discharged, and
  only on a sheet: only a sheet's marks are read by element, and the discharge is bound to them. On a hamlet's map the command
  refuses, so a `glyph-check` let go there by such an accept stays owed and ships as `ships_on_verdict` has it; no source gives it
  a route of its own.
- **`dispatch_answered`: a refused dispatch is easily taken for a sent one**, and the session then waits on a check that is not
  running. The refusal names the check it refused, so that none is miscounted. It holds every agent type,
  not the map reviews alone, because the same wait follows any of them. It holds a session's own turn, the harness's `Stop`. A
  subagent's end is another event, `SubagentStop`, which this guard does not take, so a builder subagent that ends with a refused
  dispatch unanswered is not held; why it stops there is unexplained. It reads back to the last turn that ended, since a message
  typed while a turn runs does not end it.
  A builder that the context cap stops is asked nothing, since the cap refuses both answers: it would end only by `CONTEXT_OK`, a
  review still owed recorded as dropped.
- **`escape_skips_refusal`: the exemption is from being stopped, not from being counted**, as a later push owes from what this one
  set aside. The escape is for a spec superseded before it was built or, of the map reviews, a change another task declared; a
  sheet's `glyph-check` a ruling let go takes `make review-discharge` instead. It opens the whole gate, the spec half too
  (`SPEC_REVIEWED_BEFORE_BUILD`). Its floor is `GUARD_ESCAPE_STATES_REASON`'s.
