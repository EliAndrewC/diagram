A page of the research record is written for a casual reader; a note to a session goes in an HTML comment

- `heading_is_question`: a question's heading is one a reader might ask from the map, with no date, feature or task in it.
- `session_note_hidden`: what helps only a session - a date of research, a task, a code name, a search log, how far a source was
  fetched - stands in an HTML comment, never in visible text or a footnote.
- `history_not_told`: visible text does not say what the page used to say or when it was corrected. Git keeps that.

**Held by two checks**, neither with an escape:

- `format_checked`: the `record-format` agent judges each question whose visible words changed: its VOCABULARY, SESSION NOTE and HISTORY
  verdicts. A finding is mended on the page before it lands.
- `shape_refused_at_build`: the record's build (`make record`, and the push by `make record CHECK=1`) refuses a question that shows
  `Grounds:` or `Evidence:`, carries a `<strong>Sources:</strong>` roster, or has an intro (`<p class="intro">`) that is not a paragraph,
  not the only one, not the first paragraph or that cites a note. The refusal names the file and what to write.
