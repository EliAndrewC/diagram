# Invoking a review agent - part 2 of 2

Part 2 of [reviews.md](../reviews.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## A finding OUTSIDE the delta is still yours to fix

GM 2026-08-17. An independent reviewer pointed at a DELTA reliably
turns up defects that have nothing to do with it - that is the reviewer working, not the reviewer
overreaching - and the finding is the session's to deal with: FIXED in the work at hand where it is in the code being
worked on, else FILED as a task in the same turn, never left unsaid
([`feature-work/part-2.md`](../feature-work/part-2.md), "FIX DEFECTS WHERE YOU FIND THEM"). The same holds of a
defect a diagnostic shows or a number that proves wrong. A fix that would be an architectural change (a stage reordering, a
new subsystem, a placement engine rewritten) is filed WITH its measurement, its mechanism and an
implementation sketch, which is a deliverable rather than a shrug.

A finding is a defect only where it is a WRONG OUTCOME - a map that reads wrong, a research finding contradicted, a check or tool
that answers wrongly - never a difference from what was expected, from the Python or from a convention's wording (the same
part). Before any fix, name what a reader of the map would see differently; a found-and-left item is
filed only with that effect or the finding it breaks.

Do not reach for the regression rule's "pre-existing failures stay ledgered" here. That clause is about
what BLOCKS a push, not about what you owe a defect you have seen.

Worked example, the paddy size floor (2026-08-17). Three `settlement-review` findings arrived that
had nothing to do with basin size: lane frontage regressed past the 94 ft threshold `homesteads.py`
records as its own diagnosed defect, the three shared byres collapsed onto three farmsteads
(median nearest-byre 373 ft), and a windbreak was clipped with 23 clumps drawn wholly off-canvas.
All three were fixed in that feature - 106/59/65/77 ft lane medians, byre median 107 ft, zero
off-canvas clumps - and the *first* attempt at the lane fix (a relaxation ladder) is recorded at the
point of change as having measurably done nothing, because a fix that fails is worth as much to the
next reader as the one that works.

## No review is held at a turn's end (feature 383)

The pair guard's stop branch - a turn could not end on a green gate with an owed review undispatched - and the gate's
`PAIR_OK` waiver it read are retired: a review comes due at the hourly checkpoint or at the landing. What the guard's stop
branch holds a turn for now is a dispatch a guard refused, neither sent again nor recorded dropped (`pair_hooks/dropped.rs`).

## `impl-drift` is owed by the claims index, not by an occasion (feature 316)

<!-- PROCESS: RESEARCH_CLAIMS_CHECKED.owed_refused -->
`impl-drift` judges the research claims of the engine and of the procedures for building and compound maps against the questions they cite. It is not a map
review: it is owed when `make claims-owed` names a claim (new, its code changed, or its question's findings moved), and the push
(`scripts/gates/claims-gate.sh`) holds it. One bundle per file or per batch (`make claims-bundle MODULE=<file>`), the reply recorded
with `make claims-checked BUNDLE=<dir> REPLY=<file>` (its listed notes kept in the `noted.jsonl` of the feature whose claims the
round checks, 477 T36: `F=` where given, else the one the bundle's MANIFEST names - `make claims-bundle F=`, never the active
feature - a reply listing notes refused where neither names one, 477 T43), a row of the ledger's measured table per pass as for
any check. A DRIFTED line
names its fix, `fix: claim` or `fix: code`, with its effect; `claims-checked` refuses one without it (feature 449 T196).
