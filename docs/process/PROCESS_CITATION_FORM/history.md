## Every place of a rule cites it (2026-12-13, 486 request.md, "The GM's words, 2026-12-13"; 485 T23)

- **Weighed**: a decision's rules named on its card alone, or also at each place that carries them; and which places count.
- **Rejected**: naming the rules alone: the rollout then had no step that found where a decision is referenced.
- **Rejected**: tests and specs as places, by the GM's word.
- **Taken**: `every_rule_site_cites`, as a step of the conversion of each decision, and a duplicate noted and cited to both decisions, the
  first half of `owner_cited_first`.
- **Reopens**: a place found uncited after its decision's conversion closed.

## A rule that only points is cited too (2026-12-15, 485 T33, 485 T38)

- **Weighed**: five places of a rule that only names another decision's: cited to the owner alone, or to both.
- **Rejected**: the owner alone: the pointing rule would have no place a check reads.
- **Taken**: `owner_cited_first` for it as for a duplicate, with no note and no task, since nothing is recorded twice.
- **Reopens**: a pointing rule whose places cannot be told from its owner's.

## The citation loses its copied summary (2026-12-15, 483 request.md, "The GM on the citation's copied summary (2026-12-15)"; 485 T53, 485 T54)

- **Weighed**: the summary copied into every citation, as it then was, or a bare citation and a command that prints what it names.
- **Rejected**: the copied summary: the GM judged it the wrong level of detail. 171 citations in 50 files carried one.
- **Rejected**: a summary no longer asked for but still allowed: a builder copying an old line would bring it back.
- **Rejected**: every word after the names stripped: many `GUESS` and `NONE` citations carry their reason there.
- **Taken**: `citation_bare`. A line naming several decisions passes again, the ban on it having served the summary alone.
- **Reopens**: the GM's word.

## An ident of its own (2026-12-25, 528 T85)

- **Weighed**: which decision owns the three rules: `DECISION_FILES_HELD_TO_FORMAT`, `SETTING_CITES_ITS_DECISION`,
  `CONCERN_FITS_EXISTING_IDENT`, `CODE_COMMENT_SAYS_WHY`, or an ident of its own.
- **Rejected**: `DECISION_FILES_HELD_TO_FORMAT`: it governs how a decision's own files are written; a citation stands outside them.
- **Rejected**: `SETTING_CITES_ITS_DECISION`: it asks a number for a marker and compares its value; these rules hold for any place of a rule,
  and would stand if no number were ever checked.
- **Rejected**: `CONCERN_FITS_EXISTING_IDENT`: it says which decision takes a concern, not where that decision's rules are then named.
- **Rejected**: `CODE_COMMENT_SAYS_WHY`: it governs what a Rust comment explains, for a reader of the code; a citation is read by tools too, and
  stands in every kind of file.
- **Taken**: this ident, its three rules together because each decides what a rule's list of places holds; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T08-14-19Z/` - 3,965 citations of a decision with a summary and none carrying a copy; 130 of 1,564
    rules with no citation read, 105 of them named nowhere outside their decision's files and `specs/`.
- **Reopens**: a rule on how a place names its decision that this card does not hold.
