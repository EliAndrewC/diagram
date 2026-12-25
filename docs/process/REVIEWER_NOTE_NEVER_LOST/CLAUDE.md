Every note for the process reviewer keeps an id and a status until a process decision covers it or it is declined

An item is a quoted passage of the GM's in the notes, or a section of them that quotes none. A note kept elsewhere before
`one_place_for_notes`, and each part of a split item, is an item too: a row found by its source and its quoted words, with no id written
beside it. An item's status is `UNCOVERED`, `COVERED` by named idents, or `DECLINED` with its reason.

- `every_item_ledgered`: each item in the notes has an id written beside it, and every item has one row in `docs/process/coverage.jsonl`,
  a new one entering `UNCOVERED`. Its words stand in the notes, or behind a pointer as
  `GM_ATTRIBUTION_NAMES_HIS_WORDS.note_pointer_followed` asks.
- `coverage_lost_with_reason`: an item goes back to `UNCOVERED` only with a dated reason added to its row's `returns`. One split into
  an `UNCOVERED` part needs that, or a recorded ruling that it was covered only in part.
- `row_never_removed`: a row is never taken out, nor a return once recorded. An item no longer wanted is `DECLINED` with its reason.
- `asked_at_filing`: `make file-staged` asks the same check where a filing touches the notes, the ledger or what they point at.
  What a refusal does to the filing is `LANDING_TAKES_FINISHED_WORK.filing_holds_back`'s.
- `one_place_for_notes`: a new note is written in `docs/process/reviewer-notes.md` or its parts alone, and other files point at it. No
  tool holds this.
- `coverage_judged_when_asked`: whether a decision speaks to the note it is said to cover is judged by the `coverage-check` agent when
  someone asks, by `make coverage-bundle`, 8 items a bundle (`BUNDLE_ITEMS`, a GUESS); no landing waits for it. It rules `CAPTURED`,
  `PARTIAL` or `MISSED`, and `make coverage-checked` records the ruling, which changes no status by itself. A `PARTIAL` that quotes
  distinct concerns is ground to split the item on them.
- `measurement_units_named`: a bundle gives each cited ident's files whole, but only names the units under its `measurements/`. The agent
  rules on the decision and its `measurements.jsonl`, and opens no unit.

`l7r-gate check process-coverage` refuses a breach of any of the first three rules, in `make quick` and at the push. No refusal here has
an escape: each names the line and its fix.
