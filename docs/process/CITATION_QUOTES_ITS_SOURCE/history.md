## A source named, or quoted (2026-09-06, 194 and 195)

- **Weighed**: a source's name with a link, against its words on a page that can be opened. The first six papers read
  whole, which the GM downloaded, bore out about half of what the record had drawn from them (195 T07, 2026-09-07;
  `docs/guidance/research/research-record-rules/part-2.md`).
- **Taken**: `passage_quoted`, `readable_page` and `quote_verified`. The GM asked for it:
  `specs/194-quoted-footnotes-html-record/request.md`.
- **Rejected**: a source seen only in a search summary, cited with a label saying so: a summary is no page on which the
  quotation can be read (195's `spec.md`).
- **Reopens**: claims left without a note because their sources, though sound, are on no public page, in more than 5% of the last 200
  landed tasks that write record entries (a GUESS).

## The GM's own notes (2026-09-07)

- **Weighed**: the setting notes held to the same rule, against an exception written down.
- **Taken**: `gm_notes_excepted`. The GM ruled it: `specs/503-top-level-tidy/rulings-2026-09-07.md`.
- **Reopens**: the notes put where a reader can open them.

## Rules of the record's guide, or a decision (2026-12-23, 503 T43)

- **Weighed**: the rule left in the guide, against a decision the checks cite.
- **Taken**: a decision, by the standard of 503's request (2026-12-22): the choice could have gone otherwise, a wrong record results when it is
  broken, and a check can hold it.
- **Reopens**: the record cited in another form than footnotes.
- **Measurements**: the check's rows
  - `2026-12-23T17-31-51Z`: 1,098 rows of the review ledger name it

## The form refused by the build (2026-12-21, 496 T26; placed 2026-12-25, 528 T64)

- **Weighed**: the tests that held these rules went with pytest, and `make footnote-census` counted 64 notes of no form with nothing
  refusing them (496 T26).
- **Weighed**: which decision owns it: this one, `RECORD_PAGE_WRITTEN_FOR_READER` or `RECORD_CHECKS_OWED_BY_WORDS`.
- **Taken**: `form_refused_at_build`, here: it applies `passage_quoted` and `readable_page` at the build (528 T64's plan section places it).
  Each definition was first run over the live record and narrowed to the doctrine's words, never to a count.
- **Rejected**: `RECORD_PAGE_WRITTEN_FOR_READER`: the same file's refusals of a shown session note, a `Sources:` roster and a misplaced
  intro concern how a page reads, and are not this rule's.
- **Rejected**: `RECORD_CHECKS_OWED_BY_WORDS`: it says when an agent's check is owed, and the build reads every note each time.
- **Reopens**: a note that keeps every rule here refused by the build, or one that breaks a rule here built.

## A key only a comment links (2026-12-26, S1256)

- **Weighed**: a further attempt after 496 T26, not enough because a plain bug: the build looked for a note's linked key in its HTML
  comments too, so a note of no form whose comment held one passed as a citation.
- **Taken**: `form_refused_at_build`, its words unchanged: the key is looked for in what the note shows. No note in the record was of this
  kind that day.
- **Rejected**: comments dropped from every reading of a note: an absence note's search and a settled note's dates stand in one.
- **Reopens**: a note refused though it shows its linked key, or one passed that shows none.

## What a note without a source may say (2026-09-12, 235; placed 2026-12-26, S1900)

- **Weighed**: our own decisions counted among the notes that lack a source, against a form of their own.
- **Taken**: `grounds_closed_list`. The GM asked for it: 235 request.md. With it `read_before_cited` (195) and `absence_backs_silence` (232, 292), whose words
  stood in the research guide alone.
- **Rejected**: a decision for each form of note: changing one means weighing the others again.
- **Reopens**: a reason for owing no source that none of the six covers.

## The exact page linked (2026-10-19, 407 and 420)

- **Weighed**: each footnote held to its entry's first address, against a link to the page that shows the words.
- **Taken**: `exact_page_linked`. The GM allowed it for two works (407); the round arbiter widened it to any (ask:420-timkovski-first-url).
- **Reopens**: links to exact pages that no entry names.
