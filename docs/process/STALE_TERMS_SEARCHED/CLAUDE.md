Before a later spec round, the old value of a change is searched for

- `searched_before_sent`: before the guard `review-round-hooks` sends a spec review's later round, it compares the feature directory with
  the snapshot of the last dispatch. A criterion left behind refuses the dispatch, with no round counted and the snapshot unmoved. Mend
  the lines and dispatch again; each dispatch is searched anew. Where only lines with an old value are found, the round goes out and
  its dispatch says how many and how to list them. Where the search fails, the round goes out and its dispatch says it was not
  searched, why, and how to search by hand.
- `old_value_beside_subject`: a candidate is any other line that names a subject, a backticked term the old and the new line share, and
  still carries a word or number the change dropped. A replaced line with no such term yields none.
- `subject_in_its_sense`: a plain word is named only as its code span; any other term bare or in a span, never inside a longer word.
- `touched_words_alone`: an old value is a word the change touched, never one only wrapped onto another line.
- `criterion_left_behind`: a success criterion citing a requirement the change rewrote, itself untouched, is a candidate, in
  `spec.md` or a part in its `spec/` folder.
- `rewritten_line_spared`: a line the same change rewrote from one already about the subject is none.
- `records_not_searched`: the GM's request files, `research.md`, `measurements.json`, every `.jsonl` log, `plan-done.md`,
  `tasks-done.md`, `archive/`, `measure/`, the Review history and a `verify:` note yield none. Every other text file is searched.
- `reason_passes`: `STALE_TERMS_OK="<why they stand>"` in the prompt sends the round where the candidates were read and are not stale.
  With no reason it is refused.
- `searched_by_hand`: `make stale-terms F=<feature> [AGAINST=<git ref>]` prints every candidate and refuses nothing. `spec-amend` runs it
  before it commits a changed value.
