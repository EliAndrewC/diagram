The notes were weeks of the GM's messages, long enough that much of what they ask for could be forgotten before a decision took it up.
So each item is counted until something answers it, and the count can be audited.

- `every_item_ledgered`: an item is a passage and not a whole section, because a section would hide the concerns in it that nothing
  covers. A section quoting nothing is an item too, so that only the title and the text under it stand outside every item.
  - The id is written in the notes, because a position in the file moves when a passage is added to an earlier message.
  - `COVERED` says that a decision speaks to the concern, not that the concern is solved. `UNCOVERED` is refused nowhere: most items
    were expected to stand so for a long time.
  - The GM's words may stand in another file, with a pointer in the note. The check reads the pointer as the words it finds and refuses
    one that finds none, since the note would then be empty.
  - An item holding several concerns may be split. Each part is a row that quotes its own concern from the item's words.
- `coverage_lost_with_reason`: the rule is on each item and not on the count, which a new note rightly raises.
  - A ruling serves as the reason for a split because it says that the coverage was overstated. A `DECLINED` item can have no such ruling,
    since the agent is given `COVERED` ones alone, so there each part carries its own return.
  - The ledger is compared with the branch's base, or at a filing with `staging`. With no ledger at the base, nothing is compared.
- `row_never_removed`: a row taken out would lose its item in silence. Deleting the notes and the ledger together reports every row gone.
- `asked_at_filing`: the coordinating session's own filings reach `develop` with no batch gate, so a check at the push alone would never
  see a note added without an id.
  - What is judged is the commit `staging` would take, after any feature directory is held back. A note pointing into a held directory
    is held with it, and the next filing takes both.
  - A changed part of the notes is refused too where the merge by item would not keep it as it stands, such as an id written twice.
- `one_place_for_notes`: a note written elsewhere would meet none of these refusals. A tool that searches for such notes was not built,
  since most of what it finds only mentions the reviewer.
- `coverage_judged_when_asked`: the check gives a note a second reading by someone who did not write the decision. It is informal by the
  GM's word, so nothing waits for it. Its size of 8 items was set because so many, with their decisions' files, fit one agent's
  context; no other was tried.
  - Its rulings go to `docs/process/coverage-rulings.jsonl`, one line each, and a reply out of form is refused whole. The file does not
    exist until the first ruling, and none has been recorded.
  - Where the code falls short: the last item of a part of the notes is bundled with the opening of the next part as if it were its
    own words. The fault is filed.
