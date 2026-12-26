The research is searched before a guess is drawn or the GM is asked, and an unsearched choice says it is one

- `search_first`: how a place was built, farmed or lived in is a question for research. The search comes before a guess where other code
  will be built on the choice, or where a guess would be likely to look wrong on the map.
- `unresearched_allowed`: any other new choice may be drawn as a best guess labeled `UNRESEARCHED`, with no search. `make
  research-backlog` lists it until it is searched. While the GM has put research off, every new choice is drawn so
  (`RESEARCH_WAITS_ON_SWITCH`).
- `guess_means_searched`: `GUESS` is the label of a question that was searched and on which the record is silent. It says what was
  searched.
- `ladder`: the order is our own documents, then the record and a search, then what the finding allows. No step is skipped.
  `MAPS_FOLLOW_RESEARCH_UNASKED` says what follows a finding or a silence.
- `search_before_asking`: the GM is asked such a question only after a search that did not settle it. The question says what was
  searched, what was found and what is left open. A reviewer who writes that something wants a ruling has found a question to search.
- `finding_written_down`: what a search finds goes into the record whether or not any code changes.

**Asked, not refused**, so there is no escape: item 3 of `docs/process/approach-checklist.md` asks where each constraint comes from.
`impl-drift` reports an `UNRESEARCHED` claim that its page already answers.
