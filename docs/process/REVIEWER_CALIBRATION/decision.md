# REVIEWER_CALIBRATION: how adversarial a reviewer is, set by measurement

## The decision

A reviewer's adversarialness - how readily it finds fault - is set by measurement, measured the same way for every reviewer. This
is ONE decision shared by every review agent (spec FR-028, SC-021; plan D22): no other ident records a reviewer's calibration, and
a reviewer's own decision cites this one for it.

The two measures are the session's (FR-028), each read per reviewer by `make reviewer-calibration` (the `reviews` crate's
`calibration.rs`, whose module doc names each reader):

- **Too harsh**: its findings often overturned by the round arbiter, or fixed with no visible change (a `paperwork` finding of
  `docs/records/review-ledger.md` whose `acted on` says fixed). A capped round's `accept` in a feature's `arbiter.jsonl` closes the
  unit whether the reviewer was upheld (its last round clean, its findings applied or filed) or a standing finding was waived. Of
  8 such accepts read in full on 2026-12-07, 7 upheld their reviewer; the one overturn (garden-pond's modal-form, an applied edit
  undone) is said only in the ruling's prose. Since 479 T29 a round's accept names `reviewer`, `upheld` or `overturned`
  (`make arbiter-ruled` refuses one without), and the command reads the overturn share from that field alone, over the rulings
  that carry it; an accept before it is counted silent, never as either.
- **Too lenient**: a high pass rate (its runs whose every row is class `nothing`) while problems surface later in what it passed
  (a task line's `[regresses: <ref>]` mark, 471 T18, naming a change one of its passing runs names).

A measure the records cannot give is printed as such by the command, never guessed: the ledger's rows before feature 294, the
overturn of an accept recorded before 479 T29, the arbiter's `ask` rulings, a paperwork finding whose `acted on` reads `applied or filed as ...`, and a regression
mark tied to no passing run.

Every line the readings are taken against is a GUESS (FR-028), held in the code and in `ident.json`'s `values`, each with
`measurement` null: a reviewer is read at 20 runs or more (`MIN_RUNS`); too harsh above 0.25 of its findings wording-only fixes
(`HARSH_WORDING`) or above 0.25 of its capped-round rulings that say so overturning it (`HARSH_OVERTURNED`); too lenient above a 0.9 pass rate (`LENIENT_PASS`) with 1 or more regressions passed (`LENIENT_REGRESSIONS`). Its label, `MEASURED`, is the basis of the readings
themselves: the figures behind them are `measurements.jsonl`'s, not guessed. The lines stay GUESSes until a measurement sets one.

The seeded-flaw test (479 T14) does not feed this measurement (plan D25, amendment 3).

## Its motivation

The GM, 2026-12-07 (`docs/process/reviewer-notes.md`, item RN-100; `specs/479-process-idents/request.md`):

<!-- SOURCE: GM NOTES -->
> Rubber stamping is indeed a real concern, even with adversarial subagent reviews.  As is the opposite, i.e. adversarial subagents always saying that something falls short or is problematic, etc.  Which means we probably need an arbiter to resolve the back and forth, and we should be tuning the degree of "adversarialness" if you understand what I mean.
<!-- END SOURCE -->

Rubber stamping is the too lenient side, its opposite the too harsh side; the round arbiter he names is the record the harsh side
reads. Feature 479 records the calibration as one ident shared by every reviewer, created after the meta-idents (plan D22), so
that each reviewer is read by the same measures and the same lines.

## Its trigger

`landings`, every 100 tasks landed on `origin/main` (a GUESS): `make process-owed` lists it owed, and the measure is run again and
its line added to `measurements.jsonl`.

## Its enforcement and self-assessment

Enforcement `none`: no threshold is acted on yet - the command reports each reviewer's reading and nothing tunes a reviewer on it
while every line is a GUESS. When a reading is first acted on (an agent file sharpened or softened on it), the step that acts
is declared here. Self-assessment: the checklist `self-assessment.md`, each item with the origin that taught it.
