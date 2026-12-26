A page of the research record is written for a casual reader; a note to a session goes in an HTML comment

- `heading_is_question`: a question's heading is one a reader might ask from the map, with no date, feature or task in it.
- `session_note_hidden`: what helps only a session - a date of research, a task, a code name, a search log, how far a source was
  fetched - stands in an HTML comment, never in visible text or a footnote.
- `history_not_told`: visible text does not say what the page used to say or when it was corrected. Git keeps that.
- `terms_explained`: a word the reader would not know is explained by a tooltip, from the one glossary that the maps use too. A term in it that
  nothing uses is refused at the push.
- `intro_where_unexpected`: a question that a reader would not think to ask opens by saying why it is there.
- `sources_last`: from the map a reader comes to the questions, then to an answer, and to the sources last. A question's notes stand at its foot, numbered
  from 1.
- `registry_apart`: the entries of the sources have the tooltips, and are not held to `session_note_hidden` or `history_not_told`.

**Held by two checks**, neither with an escape:

- `format_checked`: the `record-format` agent judges each question whose visible words changed: its VOCABULARY, SESSION NOTE and HISTORY
  verdicts. A finding is mended on the page before it lands.
- `shape_refused_at_build`: the record's build (`make record`, and the push by `make record CHECK=1`) refuses a question that shows
  `Grounds:` or `Evidence:`, carries a `<strong>Sources:</strong>` roster, or has an intro (`<p class="intro">`) that is not a paragraph,
  not the only one, not the first paragraph or that cites a note. The refusal names the file and what to write.
