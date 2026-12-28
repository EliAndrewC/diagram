## Every moved map, or a map on its occasion (2026-10-01, 294)

- **Weighed**: a whole review for each map whose file moved, against each check asked only when what it judges is new or changed; from
  a census of about 260 runs and about 360 findings, about 160 of them geometric and 110 paperwork (294 research.md, R0).
- **Rejected**: every moved map: the cost grows with the pool and with each engine change (the GM's words in 294 request.md).
- **Rejected**: a report of what moved: no check needs one, and the GM doubted it would tell him more than the map does (294
  request.md; plan.md, D4).
- **Taken**: `change_detected` for what the delta shows and `occasion_declared` for what it cannot (294 plan.md, D1, D3), with
  silence refused by `undeclared_refused` (D2).
- **Reopens**: a defect the GM finds by eye on a map that owed nothing.

## The hand-drawn drawings (2026-10-01, 294)

- **Weighed**: a review of every hand-drawn drawing, against one of those that stay hand-drawn (294 plan.md, D18).
- **Taken**: the sheets alone, `hand_drawn_exempt`, by the GM's ruling on the hand-drawn sheets in 294 request.md.
- **Reopens**: a hand-drawn map that is to stay hand-drawn.

## Where a tweak with no feature declares (2026-10-01, commit af6aac63fd)

- **Weighed**: the `## Occasions` section alone, against a line in the commit message as well; a gap a
  tweak to the torii found.
- **Taken**: both, in `occasion_declared`. A landed feature's pointer declares nothing.
- **Reopens**: a commit line that passes a change its feature should have declared.

## A feature that lands in parts (2026-10-10 and -12, commits 86720be8f4, f556c0bea5)

- **Weighed**: a feature whose every box is ticked on main read as landed for good, against one whose `tasks.md` the delta changes
  read as still going.
- **Rejected**: landed for good: feature 328 landed waves 1 to 8, and the push of waves 9 to 97 was refused as undeclared.
- **Taken**: the delta decides, and a line already on main owes nothing again, in `occasion_declared`.
- **Reopens**: a batch that owes a review an earlier batch's line already had.

## What makes a verdict lapse (2026-10-12, commits 2df357508c, ade027bbae; 2026-11-23, 451 T176, T199)

- **Weighed**: the key of the whole engine, against the sheet the reviewer read.
- **Rejected**: the engine's key alone: one value in one generated program lapsed ten verdicts on sheets it never touched (the gate's
  comment, commit 2df357508c).
- **Taken**: the sheet's drawing and notes, in `ships_on_verdict`, read alike wherever a verdict is asked for (451 T176); the
  arbiter's ruling on the same sheet stands for a verdict; and a nitpick fixed owes a round of its edit, not a full one (451 T199).
- **Reopens**: a verdict carried on a sheet whose change nobody judged.

## A refused dispatch nobody sent again (2026-10-18, 385 T22)

- **Weighed**: where the reading of a turn's refused dispatches begins, the GM's last message or the last turn end (385 plan, D44);
  from a dispatch refused, left unsent and waited on for about 5 hours (the ruling on hour:385-approach-checklist@11), the
  session having counted three refused where there were four.
- **Rejected**: the last message: that day's refusals came after a message taken into the running turn, so it would have missed them.
- **Taken**: the last turn end, in `dispatch_answered`, and a refusal that names its check.
- **Reopens**: a refused dispatch still waited on after a turn ended.

## A drawing that is not current (2026-11-19, 449 T231; 2026-11-28, 462 T590)

- **Weighed**: a line naming the old drawing as a problem, against the push redrawing it.
- **Rejected**: the line alone: the gate read only owed units, so an edited map could ship without its `glyph-check` (449 T231).
- **Taken**: the redraw, in `drawn_first`.
- **Rejected**: the redraw at any engine path: a hand-in of tooling alone spent 23.6 of its 42 s in the review gate, which read five
  maps from the cache and drew two (462 T590).
- **Taken**: the redraw only where the delta touches what a drawing is made from (commit 1d31e4e3c1).
- **Reopens**: a map shipped from an old drawing.

## What the escape skips (2026-11-19, 449 T232)

- **Weighed**: an escaped push ending the gate at once, against the gate running on with only its refusal skipped.
- **Rejected**: ending at once: the reviews the push set aside were then never recorded, and were lost once it landed.
- **Taken**: the refusal alone is skipped, as `escape_skips_refusal` (449 T232's plan section; the gate's comment).
- **Reopens**: an escaped push that leaves an owed review unrecorded.

## Which folder is new to the pool (2026-11-19, 449 T233)

- **Weighed**: a folder not in the base read as moved where one of its files matches a file there, against git's own rename of its
  spec.
- **Rejected**: the matching file: a new hamlet whose spec or notes matched another's text owed no `settlement-review`, measured in a
  scratch fixture (449 T233; the comment in `detected_at`, `rust/gate/crates/review_owed/src/reviews/owed.rs`).
- **Taken**: git's rename, in `change_detected`.
- **Reopens**: a renamed map reviewed as new, or a new one read as renamed.

## Which elements a change to the engine's code redraws (2026-11-20 to -23, 449 T237, T377)

- **Weighed**: a declared line alone, against the changed code read; then, where the code names no element, the map's whole legend
  against its marks compared.
- **Rejected**: the line alone: a redrawn sluice owed nothing until a line was written by hand (449 T237).
- **Rejected**: the whole legend wherever one changed item's elements were not read: 55 other units owed on the county sheet where
  the changed code named the porch literally (ask:glyph-wave-449-T289), and 53 where 48 stood on marks unchanged or only moved, the
  item naming its elements only when it runs (ask:glyph-occasions-emit-449-T351).
- **Taken**: the elements the changed lines name, then the marks compared, then the whole legend, in `change_detected`; on the
  second case 23 units where there had been 53 (that ask's fix note).
- **Taken**: an arbiter's accept recorded for the units it names, as `ruling_discharges` (449 T377).
- **Reopens**: a redrawn element that owed no check, or a whole legend owed again for one element.

## Which line answers a change (2026-11-20, 449 T238)

- **Weighed**: any `## Occasions` section, a line naming the task anywhere, or a line that is the task's own.
- **Rejected**: any section: one whose lines had all landed, or another feature's, passed undeclared placement code; 449 T236's
  commit, replayed with its own line taken out, was refused nothing (449 T238 round 2; the comment on `started_answers`,
  `rust/gate/crates/review_owed/src/reviews/owed/declared.rs`).
- **Rejected**: the task named anywhere: a line that only mentioned the started task, "found by T236" inside another task's line,
  answered for it (449 T238 round 2; the comment on `owns_task`, the same file).
- **Taken**: the started task's own line, in `undeclared_refused`, its reach widened to the engines' placement code; and a line
  naming no element, map or sheet refused with its form, as `line_runnable`.
- **Reopens**: placement code shipped on another task's line.

## What a stale drawing hides (2026-11-23, 451 T164)

- **Weighed**: a map whose drawing is not current named in a general line, against one naming what its last drawing shows it hides.
- **Rejected**: the general line: 449 T289's reviews waited hours on an old engine, two owed for a new porch dropped with no other word.
- **Taken**: the stale engine and the hidden units named, with the warning that there may be more, in `drawn_first` (the header of
  `rust/gate/crates/review_owed/src/reviews/owed/hidden.rs`).
- **Reopens**: an owed review dropped with nothing naming it.

## Whose task and base a push in a shared setup reads (2026-11-23, 451 T166; 2026-11-27 and -29, 461 T42, T194)

- **Weighed**: the marks of the tree the gate runs in, against those of the work being judged.
- **Rejected**: the shared started-task mark under `make verify`: it named another feature's task, or none, so declared work read
  as undeclared (the comment in `scripts/gates/review-tree.sh`).
- **Taken**: the run's own task (451 T166); the hand-in's own base (461 T42); and the message the commit will carry
  (461 T194), all in `occasion_declared` and `undeclared_refused`.
- **Rejected**: the pending message only named in the refusal: the hand-in would still have had no way to answer (commit c852f7806d).
- **Reopens**: a push asked for another task's review.

## A nitpick fixed on a sheet no change owes (2026-11-24, 451 T214)

- **Weighed**: `make review-fixed` asking a full round where it held no copy of the sheet as reviewed, against it reading what is owed
  as the push does.
- **Rejected**: the full round: the push and `make verify` owed nothing for the same edit to a sheet's notes.
- **Taken**: no round where the delta owes none; where one is owed, the sheet as reviewed found again in git's history, and a full
  round only where it is not there, in `ships_on_verdict` (451 T214's plan section).
- **Reopens**: the tools again disagreeing on one sheet.

## Whose rule the turn's end is (2026-12-19, 495 T23)

- **Weighed**: `dispatch_answered` written here, or left for an ident of its own, since it holds every agent type.
- **Taken**: here: this decision's record already held it, and no other ident's card names it.
- **Measurements**:
  - `measurements/results/2026-12-19T12-44-58Z/`: 58 refusals and 17 escapes since 2026-11-19, 10 of the refusals the spec half's; none in the last 50
    landed tasks. 15 of the escapes cite an arbiter's ruling, all before `ruling_discharges` was recorded done.
- **Reopens**: an ident made for agent dispatches in general.

## Where the code and the text disagreed at the close-out (495 T23, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `When you are dispatched` in `glyph-check.md` (495 T30): lines 18-19 say the delta decides only by "an ink class new to a map's `ink_classes`, a `data-kind` new to a sheet" and leave a redrawn glyph to the declared `glyph-redrawn:`. `WHICH review is owed: its OCCASION (feature 294, GM 2026-10-01)` in `part-1.md` (495 T31): line 15 owes "else every drawing map's whole legend" where the code cannot name the redrawn elements, and line 59 has the turn held for any owed unit, where `dispatch_answered` holds only a refused dispatch. `detected_at` in `owed.rs` (495 T32): on a new folder, line 612 owes checks only for elements new to the whole POOL. `set -uo pipefail` in `review-gate.sh` (495 T33): lines 21-22 give "a manifest changed by a mechanical sweep" as a case for `REVIEW_GATE_OK`.
- **Taken**: the text stands and the code is to follow, filed as 495 T30, 495 T31, 495 T32, 495 T33.
- **Rejected**: the text brought to the code: it would accept what the faults do. 495 T30: nothing owed changes, but a reviewer dispatched on a detected redraw finds its occasion missing from its contract; 495 T31: nothing refused changes, but a reader expects more glyph-checks than are owed and a turn-end hold that does not exist; 495 T32: a new map or sheet whose elements are all drawn elsewhere in the pool ships with no glyph-check or size-audit owed for them; 495 T33: nothing refused changes, but a reader is pointed to the whole-gate escape for a case that owes nothing.
- **Reopens**: a redrawn glyph that neither the delta nor a declared line showed (495 T30, 495 T31); a mechanical sweep of
  manifests that the push refuses (495 T33); for 495 T32, the next entry.

## Which elements of a new map owe their own check (2026-10-01, 294; 2026-12-19, 495 T32)

- **Weighed**: every element of a map or sheet new to the pool, against those alone that are new to the whole pool's legend.
- **Taken**: those new to the pool's legend, in `change_detected`: 294 spec.md's edge case ("A map new to the pool: the whole-map
  review, plus the triggered checks for any element new to the legend") and 294 plan.md, D1. The code has held it since 294.
- **Rejected**: the code brought to the card, as the entry above had it for 495 T32: the card had lost this exception when it was
  rewritten (495 T23), though the decision's earlier text had it, so the card was the fault.
- **Reopens**: a defect the GM finds by eye in an element of a new map that owed no check because another map drew it.

## The review first, or the map (2026-08-26, 503 T43)

- **Weighed**: a map held until its review returned, against the map handed back at once and reviewed after.
- **Taken**: `map_handed_back_first`. The GM ruled it: `specs/503-top-level-tidy/rulings-2026-08-26.md`. One review had been 22% of a task's time, the session idle for nearly
  all of it.
- **Reopens**: in more than 5 of the last 50 landed tasks that handed back a map or sheet (10%, a GUESS), the GM meeting a fault that its
  review was about to name.

## An ask of the owed tool that fails (2026-12-25, S1819, named by S1848)

- **Weighed**: a failed `l7r-gate reviews owed` read as nothing owed, against the push refused.
- **Rejected**: nothing owed: an older build of the tool, which did not know a new flag, shipped every owed review in the gate's own
  suite (the gate's comment above `asked`).
- **Taken**: the refusal, in `failed_ask_refused`, for each of the four asks the gate judges by: `--check-declared`, `--undrawn`,
  `--check-drawn` and `--verdicts`.
- **Reopens**: a push refused by it (`unit-list-unknown` in the guard log) where the tool had nothing wrong.

## The occasions stand in the plan (2026-12-26, S1536)

- **Weighed**: a first move of the section: `tasks.md` kept in an open feature for it alone, or the section put in `plan.md`.
- **Taken**: `occasion_declared` reads it from `plan.md`, since an open feature has no `tasks.md` (`TASK_IS_ITS_OWN_FILE.no_list_in_open`). A
  `tasks.md` is still read beside it, so that a section that only moved is no new declaration against a base from before.
- **Reopens**: a declaration written in a plan that the review check did not see.

## The arbiter's two asks as well (2026-12-28, S1989)

- **Weighed**: a further attempt after S1819, not enough because the rule was too loose: it named the asks whose failure let a push
  through. `arbiter spec-owes` and `arbiter unit-ruled` refuse when they fail, so they were left throwing their error away; that, against
  the failure named.
- **Rejected**: left so: a spec with its verdict was refused as having none, once in 6 runs of the sync suite on 2026-12-26, and nothing
  said why. The cause of that one failure was not found.
- **Taken**: `failed_ask_refused` covers the two. An exit past 1 is refused as unknown, `spec-unknown` in the guard log for a spec. An
  exit of 1 is still the answer no, with whatever the tool said printed under it, since the launcher's own refusals end 1 too.
- **Reopens**: a `spec-unknown` row in the guard log: its refusal names the cause that was not found here.

## A dispatch the context cap refused (2026-12-28, S2234)

- **Weighed**: a first attempt at this trouble, which 385 T22's hold and the cap made between them: the hold asked for `make
  dispatch-dropped`, and the cap refused it. The hold asking nothing where the cap would refuse the answer; the cap letting that one
  command through at any size; or both, each where it is true.
- **Taken**: both, in `dispatch_answered`. Nothing is asked for a dispatch the cap itself refused, or past the ceiling; in the wrap-up band
  `dispatch-dropped` is one of the stop point's commands, for a dispatch another guard refused that is not owed.
- **Rejected**: the command let through at any size, alone: a review still owed would be recorded as dropped, as S2225's was.
- **Reopens**: a builder's successor that never sent a review which the cap had refused.
