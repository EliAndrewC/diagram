A citation in the research record quotes the passage it rests on, from a page a reader can open

- `passage_quoted`: a claim's footnote names the source, links it and gives the passage word for word. A passage in another language is
  given in English, marked as a translation, with the original kept beside it.
- `readable_page`: the link is to a public page where that passage can be read. With no such page the source is not cited; the note
  says what was searched, or why no source is owed.
- `gm_notes_excepted`: the GM's own setting notes are cited by their registry link though no public page holds them. Nothing else is excepted.

**Checked before an entry lands**; there is no escape:

- `quote_verified`: `make quote-verbatim` compares the quotation with the page, and the `quote-check` agent judges whether it supports
  the claim and whether any claim lacks its note. The push refuses a changed note whose check is unanswered. On an adverse verdict the writer
  corrects the quotation, narrows the claim, links another public page, or writes the absence note.
- `form_refused_at_build`: the record's build (`make record`, and the push by `make record CHECK=1`) refuses a note that is no citation,
  absence note or grounds note; a citation quoting nothing; a quotation in Chinese, Japanese or Korean script not marked translated; a
  search called settled on fewer than two dated passes; a work's key with no link or the wrong kind; and a registry entry with no URL
  or READ date. The refusal names the place and what to write.
