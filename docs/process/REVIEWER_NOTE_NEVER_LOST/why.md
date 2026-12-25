The notes were weeks of the GM's messages, long enough that much of what they ask for could be forgotten before a decision took it up.
So each item is counted until something answers it, and the count can be audited.

- `every_item_ledgered`: an item is a quoted passage, so that each concern is counted by itself. A section quoting nothing is an item too,
  so that only the title and the text under it stand outside every item.
  - The id is written in the notes, because a position in the file moves when a passage is added to an earlier message.
  - `COVERED` says that a decision speaks to the concern, not that the concern is solved. `UNCOVERED` is refused nowhere: most items
    were expected to stand so for a long time.
  - An item kept outside the notes is found by its row alone. No source says why no id is written in the file that holds it. A part of a
    split has none because its words may lie inside the GM's own, which nobody edits.
  - An item holding several concerns may be split. Each part is a row that quotes its own concern from the item's words.
- `coverage_lost_with_reason`: the rule is read for each item, so that one item's lost coverage shows even where another gains some.
  - A ruling serves as the reason for a split because it says that the coverage was overstated. A `DECLINED` item can have no such ruling,
    since the agent is given `COVERED` ones alone, so there each part carries its own return.
  - The ledger is compared with the branch's base, or at a filing with `staging`. With no ledger at the base, nothing is compared.
- `row_never_removed`: a row taken out would lose its item in silence. Deleting the notes and the ledger together reports every row gone.
- `asked_at_filing`: the coordinating session's own filings reach `develop` with no batch gate, so the filing is where their notes are
  checked.
  - What is judged is the commit `staging` would take, after any feature directory is held back. A note pointing into a held directory
    is held with it, and the next filing takes both.
  - A change to a file that a note points at can leave the note pointing at nothing, which would refuse every batch after it. There the
    filing is refused only for what it brings: a fault already on `staging` is refused there whatever this filing does, and the filing may
    be its cure. Where the notes or the ledger change, they are judged whole.
  - A changed part of the notes is refused too where the merge by item would not keep it as it stands, such as an id written twice. Left
    to the promotion, that fault would be found only after a whole run.
- `one_place_for_notes`: a note written elsewhere would meet none of these refusals.
- `coverage_judged_when_asked`: the check gives a note a second reading by someone who did not write the decision. It is informal by the
  GM's word (`specs/479-process-idents/request.md`, "The GM's request"), so nothing waits for it. Its size of 8 items is a GUESS, sized by
  the code's own comment to fit one agent's context; no other was tried.
  - No source says what is done on a `MISSED`, or on a `PARTIAL` of one concern. The coordinating session keeps the ledger, and a status
    it then changes meets `coverage_lost_with_reason`.
  - Its rulings go to `docs/process/coverage-rulings.jsonl`, one line each, and a reply out of form is refused whole. The file does not
    exist until the first ruling, and none has been recorded.
  - Where the code falls short: the last item of a part of the notes is bundled with the opening of the next part as if it were its
    own words. The fault is filed.
- `measurement_units_named`: a unit's raw files can run to hundreds of kilobytes, and the decision and its `measurements.jsonl` already say
  what each unit shows, which is what an item is ruled against. The units are named so that the agent knows they exist.
