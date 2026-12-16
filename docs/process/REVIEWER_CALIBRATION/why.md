An adversarial review agent can fail either way: it can pass work that later proves wrong, or find fault with everything it is
shown, so that its findings are applied or waived as noise. Neither is seen from one review. So each reviewer's leaning is a
figure, read from the records the reviews already leave - the review ledger, the round arbiter's rulings and the task lines'
regression marks - by the same measures and the same lines for every reviewer, so that it can be tuned on evidence. Every line
is a GUESS: no measurement has set one, and `ident.json` holds each with its `measurement` null.

- **`one_ident`: one measure for every reviewer.** Whether a reviewer is too harsh or too lenient is to be a figure measured
  the same way for every reviewer, so this ident records every reviewer's and the command reads every reviewer the ledger's
  `check` column or a round ruling names. It stops at the reviewers those records name, since it reads nothing else: an agent
  whose runs write no ledger row is not read. The seeded-flaw test, which gives a self-assessment's assessor a
  known flaw, is not read either; why it is kept out of this measure, no source says.
- **`too_harsh`: findings that change nothing, or that the arbiter overturns.** A wording-only fix is a ledger row of class
  `paperwork` (the ledger's class for a wording or record finding, against `geometric` and `judgment`) whose `acted on` says it
  was fixed, by its words (`fix`, `fixed`, `rewritten`, `reworded`, `amended`, `applied`, `relabeled`, `corrected`,
  `redrawn`). An overturn is read from the round ruling's `reviewer` field alone, `upheld` or `overturned`, which the round
  arbiter's ruling form asks of a capped round's `accept` (ROUND_ARBITER_RULES_AT_TRIPWIRE's): an accept closes the unit whether
  its reviewer was upheld or a standing finding was waived, and of 8 accepts read in full before the field existed, 7 upheld
  their reviewer, the one overturn said only in the ruling's prose. A ruling's reviewer is its `unit`'s word before `|`, else
  its `trigger`'s after `round:`. `HARSH_WORDING` and `HARSH_OVERTURNED`, each 0.25, are GUESSes no measurement sized. Past
  either the reviewer's reading is `too harsh` (`too harsh and too lenient` where `too_lenient` holds too), and nothing more
  happens (`acts_on_nothing`).
- **`too_lenient`: a high pass rate while what it passed regresses.** A run is one (date, check, subject, wall) of the ledger,
  and it passes when every row of it is class `nothing`, since the verdict cell's words differ by check (PASS, CLEAR,
  FAITHFUL, clean) while the class column is every row's. A regression passed is a task line's `[regresses: <ref>]` mark
  naming a change that a passing run's subject names: a task by its `<feature> T<n>` words, a commit by a word of 7 or more hex
  digits that is a prefix of its sha or has it as one. The side needs both, a high pass rate while problems surface later in
  what it passed. `LENIENT_PASS`, 0.9, and `LENIENT_REGRESSIONS`, 1, are GUESSes. Its limit: no task line carried a
  mark at any of the three runs, so the side has never been able to read a reviewer lenient.
- **`min_runs`: a share is read only over enough runs.** `MIN_RUNS`, 20, is a GUESS no source sizes; under it a reviewer's
  figures are printed and its reading is `too few runs (under 20)`.
- **`unread_said`: a gap is printed, never filled.** The first reading counted every capped round's `accept` as an overturn and
  read three modal checks as too harsh, which reading the rulings in full showed wrong; so what the records cannot give is
  printed under "What the records cannot give", each with its count: the ledger's rows above its measured table (they carry no
  class); a capped round's accept whose ruling says neither `upheld` nor `overturned` (every one before the field), counted in
  no overturn share; the arbiter's `ask` rulings, which name no reviewer in a field; a `paperwork` finding whose `acted on`
  reads `applied or filed as ...`, counted apart as `cannot tell`; a mark tied to no passing run, or whose tag cannot be read,
  listed by name; and the seeded-flaw test's record, not read.
- **`remeasured`: read again as the work moves.** 100 landed tasks a measurement is a GUESS. The count starts at the last
  `measurements.jsonl` line's base commit, exact to the landing, since a count by day leaves the landings later on the day
  measured in neither period. Its limit: `make process-owed` counts a landing by its `<feature>: T<n> ticked (make land)`
  commit on `origin/main`, and since 2026-12-08 the lane's tasks are ticked `ticked (promoted onto develop, check-<n>)`, which
  it does not count, so the trigger read 22 landings after the base of 2026-12-07 when more than 200 tasks had landed, and
  was never owed. Instead of waiting on it, run the command by hand and add its line.
- **`acts_on_nothing`: a reading is reported, not acted on.** While every line is a GUESS, a reviewer sharpened or softened on
  a reading would be tuned on a guess; acting on nothing keeps a wrong line's cost to a misreading, not a mistuned reviewer. The
  first step that acts on a reading - an agent file's instructions changed on it - is declared on the card before it is taken.
  Instead of tuning a reviewer read too harsh or too lenient, read its findings by hand, and move a line only on a measurement.
