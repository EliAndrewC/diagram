A reviewer's adversarialness is read by one measure for every reviewer, too harsh or too lenient against GUESS lines

**Run by** `make reviewer-calibration [JSON=1]` (`rust/gate/crates/review_ledger/src/reviews/calibration.rs`), by hand.

- `one_ident`: this ident alone records a reviewer's calibration; a reviewer's own decision points here for it.
- `too_harsh`: a reviewer reads too harsh above `HARSH_WORDING` (0.25) of its findings fixed with no visible change, or above
  `HARSH_OVERTURNED` (0.25) of its capped-round rulings that carry a `reviewer` field being `overturned` (a ruling with no
  field is in no share).
- `too_lenient`: a reviewer reads too lenient above a `LENIENT_PASS` (0.9) pass rate with `LENIENT_REGRESSIONS` (1) or more
  `[regresses: <ref>]` marks naming a change a run it passed names; the marks are the tags at the head of every task's line,
  open or closed.
- `min_runs`: under `MIN_RUNS` (20) runs a reviewer reads `too few runs`, neither harsh nor lenient.
- `unread_said`: what the records cannot give is printed as such, with its count, never guessed into either measure.
- `remeasured`: once 100 tasks have landed on `develop` after the last `measurements.jsonl` line's base, `make
  reviewer-calibration JSON=1` is run and its line added with its date, command and base; `make
  process-owed` counts them and says when it is due.
- `acts_on_nothing`: no reading tunes a reviewer while every line is a GUESS; the step that first acts on one (an agent file's
  instructions changed on it) is declared here before it acts.

**No escape**: nothing is refused; the command reports.

Kept by hand, cited nowhere: `acts_on_nothing`, by whoever would tune a reviewer on a reading.
