The GM's words are kept in one place, and a rule said to be the GM's names the file that holds them

**Refused** by `l7r-gate check gm-attributions`, in `make quick` and at the push:

- `record_named`: a research page's comment, a CANON claim in the map code or a line of the two building procedure documents
  (`docs/guidance/maps/buildings.md`, `docs/guidance/maps/building-programs.md`, and their parts) that calls something the GM's
  ruling, in one of the wordings why.md gives, and names no record of his words that exists: a feature's `request.md` (or a part
  of it) or `gm-request.md`, its `gm-review.jsonl`, its dated `rulings-<YYYY-MM-DD>.md`, or, until it is deleted,
  `docs/gm-rulings.md` and its parts. Instead: name the record by its feature's number (`F498/request.md`); a path already written
  still passes.
- `second_hand_refused`: a task list, an audit or a commit message that quotes him is no such record.
- `baseline_shrinks`: an attribution that stood unbacked when the check was made is listed in
  `docs/settings/gm-attribution-baseline.jsonl`, which only shrinks. A row added is refused. Instead: take it out and name the
  record. A row whose attribution is mended or gone is refused. Instead: `scripts/gates/l7r-gate.sh check gm-attributions
  --prune`.

**Refused** by `l7r-gate check process-coverage`, in `make quick` and at the push:

- `note_pointer_followed`: in the process reviewer's notes a pointer line of one fixed form stands in place of the GM's words, and the
  notes' two readers, that check and `make coverage-bundle`, read it as those words. One that finds no words is refused, and so is a line
  under an item's id line that opens as a pointer and is not in the form. Instead: write it as the refusal shows, with the heading and
  the opening words as their file has them.

**Passes**:

- `disclaimer_passes`: a text that says no record of the GM's words backs it, which claims no ruling. The check reads "no record
  of the GM's words" or "no record of his words", and no other form.

**Held by no check**:

- `words_kept_at_one_home`: the GM's words stand once, in the `request.md` of the feature that recorded them, or, where none did, in the
  dated rulings file of the feature then at work, by the day they were given. Any other document under `docs/` names that file and the
  heading, and quotes a short phrase only where its exact wording is the rule.
- `not_his_said`: with no record found, the rule is not the GM's. It says whose it is, the record's or a session's, and is held to
  what the research shows.

**Escape**: none. A rule whose words cannot be found goes by `not_his_said`.

Kept by hand, cited nowhere: `not_his_said`, by whoever finds no record of his words.
