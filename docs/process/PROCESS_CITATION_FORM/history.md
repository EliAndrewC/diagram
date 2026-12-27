## Every place of a rule cites it (2026-12-13, 486 request.md, "The GM's words, 2026-12-13"; 485 T23)

- **Weighed**: a decision's rules named on its card alone, or also at each place that carries them; which places count; and what a place in
  a file with no comment form owes.
- **Rejected**: naming the rules alone: the rollout then had no step that found where a decision is referenced.
- **Rejected**: tests and specs as places, by the GM's word.
- **Rejected**: describing documents as places, by the session: the guides then in view were a hand-written third copy of each rule, due to
  be retired (486 request.md, the session's answer of 2026-12-13).
- **Taken**: `every_rule_site_cites`, as a step of the conversion of each decision, and a duplicate noted and cited to both decisions, the
  first half of `owner_cited_first`. A place that takes no comment is listed as uncited, with why (485 T23's plan section, which records no
  other option). Answers RN-014 with `every_rule_site_cites`. Answers RN-095 with `every_rule_site_cites`.
- **Reopens**: a place found uncited after its decision's conversion closed.

## A rule that only points is cited too (2026-12-15, 485 T33, 485 T38)

- **Weighed**: five places of a rule that only names another decision's: cited to the owner alone, or to both.
- **Rejected**: the owner alone: the pointing rule would have no place a check reads (485 T38's plan section, case (a)).
- **Taken**: `owner_cited_first` for it as for a duplicate, with no note and no task; the reason is `why.md`'s, under that rule.
- **Reopens**: a pointing rule whose places cannot be told from its owner's.

## A rule the root file only shortens (2026-12-15, 485 T33, 485 T38)

- **Weighed**: the citation in the root `CLAUDE.md`, as 485 T33 had put it, or on the page that holds the rule's full text (485 T38's line,
  case (c)).
- **Rejected**: the root: one such citation added 136 bytes to every launch.
- **Taken**: `every_rule_site_cites`, the page with the full text. The root is cited only for a rule no such page holds.
- **Reopens**: the root `CLAUDE.md` no longer loaded at every launch. Set here, no source giving a trigger.

## The citation loses its copied summary (2026-12-15, 483 request.md, "The GM on the citation's copied summary (2026-12-15)"; 485 T53, 485 T54)

- **Weighed**: the summary copied into every citation, as it then was, or a bare citation and a command that prints what it names.
- **Rejected**: the copied summary: the GM judged it the wrong level of detail. 171 citations in 50 files carried one
  (485 T54's plan section, as are the next two reasons).
- **Rejected**: a summary no longer asked for but still allowed: a builder copying an old line would bring it back.
- **Rejected**: every word after the names stripped: many `GUESS` and `NONE` citations carry their reason there.
- **Taken**: `citation_bare`. A line naming several decisions passes again, the ban on it having served the summary alone.
  Answers RN-095 with `citation_bare`.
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
