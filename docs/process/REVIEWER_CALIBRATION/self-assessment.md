# REVIEWER_CALIBRATION: self-assessment
<!-- PROCESS: REVIEWER_CALIBRATION -->

- [ ] Each reviewer's figures come from the records, and every measure the records cannot give is printed as such, never guessed.
  evidence: `make reviewer-calibration`'s output, its table and its "What the records cannot give" section, with the count of each.
  origin: 479 T13's plan section ("a measure the records cannot give printed as such, never guessed"); spec FR-028.
- [ ] The wording-only reader still reads a fix with no visible change: `paperwork` is still the ledger's class for a wording or
  record finding, and the share its `acted on` cannot tell (`applied or filed as ...`) is small beside the share it reads.
  evidence: the ledger's class definition quoted, and the command's wording-only and "cannot tell" counts.
  origin: 479 T13's plan section (the reader the builder names and pins; the `task` crate's wording check judges a task's commits,
  not a finding's fix).
- [ ] No ruling is read as an overturn that its record does not say is one: the round arbiter's `accept` still closes a unit
  whether its reviewer was upheld or overruled, with no field telling them apart, or a field now says so and the command reads it.
  evidence: the arbiter's ruling form (`.claude/agents/round-arbiter.md`) quoted, and three `accept` rulings of the reviewer with
  the most capped rounds read in full, each said upheld or overturned with its `why`.
  origin: RN-100 ("adversarial subagents always saying that something falls short or is problematic"); the first reading,
  2026-12-07, counted every accept as an overturn and read three modal checks as too harsh, when 7 of 8 read in full upheld
  their reviewer.
- [ ] A reviewer is never read as within for want of regression marks: the marks the records hold are tied to a reviewer, or
  listed as untied.
  evidence: the command's count of marks read, tied, untied and unread, and `make task-time`'s regression count over the same days.
  origin: RN-100 ("Rubber stamping is indeed a real concern"); the first measurement found no mark in any task line.
- [ ] Each line is still a GUESS, or a measurement now sets it and `ident.json`'s value names that measurement.
  evidence: `ident.json`'s `values`, each line's `measurement`, and the `measurements.jsonl` line any names.
  origin: spec FR-028 ("every threshold on them is a GUESS until measured").
- [ ] One ident records reviewer calibration and no other ident records a reviewer's.
  evidence: the idents under `docs/process/` listed, with each `decision.md` that speaks of a reviewer's calibration.
  origin: spec SC-021.

## What is wrong that no item covers?
