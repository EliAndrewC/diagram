# Principle XII, "Historical Grounding Bookends": the rows on sources and citations

Load this file when: you need the ruling on a rule of constitution Principle XII, lines 1752-1855: sources, quotations, footnotes,
the research boxes. The rest of the principle is in [grounding.md](grounding.md). How a rule was ruled, and the clauses holding
none: [the unit's head file](../c-research-and-placement.md).

"The doctrine" is `docs/guidance/research/research-doctrine.md`; "the record's rules" is `research/CLAUDE.md`. "Owed at the push"
means: `RECORD_CHECKS_OWED_BY_WORDS` names the check from the words that changed and "the push refuses a unit with no answer
recorded at the content pushed". "The build" is `make record CHECK=1`, the push's `record` row
(`rust/gate/crates/cohort/src/push.rs`), which refuses a record that does not build.

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XII-15a | 1752-1755 | every research finding names its sources (GM 2026-08-27) | enforced | the `quote-check` agent lists "the assertions that carry NO footnote and rest on something outside the record"; owed at the push |
| XII-15b | 1754 | an entry ends with a `**Sources:**` line | dropped | replaced by the footnotes (XII-17a) and by feature 292: the record's rules say "no `Sources:` roster". `research-record-rules/part-2.md` still says the roster stays: T10 corrects it. T08, 2026-12-19: stays dropped, on this ground. T10, 2026-12-19: corrected. |
| XII-15c | 1755 | the registry says what each source was used for | wanted | Home: the record's rules, "A `Used for:` line"; stands there. The build refuses a line that names no real section. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-15d | 1758-1761 | primary and scholarly work first, then a serious reference, and an encyclopedia's own references over its article | wanted | Home: the doctrine, "And the sources"; stands there. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-15e | 1761-1764 | an AI-generated encyclopedia or summary is never a citable source | enforced | the build refuses a cited URL on `research/blocked-domains.json` (`record/blocked.rs`); `rust/guard/src/guards/blocked_fetch_hooks.rs` refuses the fetch. A site not yet on the list is the GM's to add |
| XII-15f | 1764 | a web-search summary is a pointer to sources, never a source | enforced | with XII-20a, by the same check |
| XII-15g | 1764-1766 | findings older than the rule are re-sourced when next revisited, not wholesale | dropped | its occasion is past: the sweep of 2026-09-06 brought the record's 780 footnotes under the rule (`research-record-rules/part-2.md`), and what still lacks a source carries an absence note. T08, 2026-12-19: stays dropped, on this ground. |
| XII-15h | 1753-1754 | the same of a finding first written outside the record, as in a feature's `research.md`: it names its sources | wanted | Home: the doctrine, "And the sources", which does not say where it binds. XII-15a's check is owed by the pages of `research/` alone; none was found that reads a feature's `research.md`. Added by T07. T10, 2026-12-19: stands in the home named, which now says it binds wherever a finding is first written. |
| XII-16a | 1768-1774 | every registry key records the URL where the source can be read (GM 2026-08-28) | wanted | Home: the doctrine, "And the sources"; stands there. Its test, `tests/interactive/test_page.py`, went with pytest and no Rust check was found. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-16b | 1774-1775 | a source with no stable URL records `URL: none` and why | wanted | Home: the same; stands there. No check found. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-16c | 1771-1772 | the interactive map's references modal links each source | dropped | replaced by the GM's ruling of 2026-09-05 (feature 180): "instead of listing individual sources on the references modal, we will list the questions which we asked and researched", and those pages link the sources. `l7r/diagram/interactive/CLAUDE.md`, "The references are QUESTIONS, not sources", holds it. Added by T07. T08, 2026-12-19: stays dropped, on this ground. |
| XII-17a | 1779-1783 | a citation is a footnote at the assertion with the key, its link and the passage quoted verbatim (GM 2026-09-06) | enforced | `make quote-verbatim` matches the passage on the page, and `quote-check` gives VERBATIM, DIFFERS or NOT-ON-PAGE; owed at the push |
| XII-17b | 1783-1784 | one footnote for each assertion, several in a sentence that makes several | enforced | `quote-check`, as XII-15a |
| XII-17c | 1784-1786 | the check confirms, before the entry lands, that the quotation is on the page and supports its assertion | enforced | `quote-check`'s SUPPORTS, PARTIAL or DOES-NOT-SUPPORT; owed at the push, `scripts/gates/entry-gate.sh` |
| XII-18a | 1788-1792 | a source is cited only where the passage backs the assertion and can be read at a public link (GM 2026-09-06) | enforced | `quote-check`'s READABLE or NOT-READABLE; owed at the push |
| XII-18b | 1792-1794, 1816 | a claim whose source cannot be read may stand, labeled with an absence note: no key, no link, what was searched and when | wanted | Home: the record's rules, "ABSENCE"; stands there. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-18c | 1794-1795, 1818 | the registry entry stays as the record of the search | wanted | Home: the same; stands there. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-18d | 1795-1798 | the GM's own campaign notes are the one exception: canon, not evidence (GM 2026-09-07) | wanted | Home: the record's rules, "The one exception"; stands there, his words in `docs/gm-rulings/part-3.md`. The entry now links the notes on GitHub and no longer says `URL: none` (feature 307). T10, 2026-12-19: stands in the home named, the GM's words in `research-record-rules/part-2.md` too. |
| XII-18e | 1800 | a note has one of three forms: citation, absence (work is owed) or grounds (nothing is owed, its reason from a closed list) (GM 2026-09-12) | wanted | Home: the record's rules; stands there. Nothing refuses a note of no form since `test_footnotes.py` went: its classifier's one caller is `make footnote-census`, which counts 64 such notes among the record's and says "the gate will name them" (run 2026-12-18). Filed as T26. T10, 2026-12-19: stands in the home named, the GM's words given whole in `research-record-rules/part-2.md`. |
| XII-18f | 1800 | a grounds note never carries a claim about how a place was built, farmed, planted, governed or lived in, nor a labeled guess about the physical world | enforced | `quote-check`'s `GROUNDS-MISUSED`; owed at the push |
| XII-18g | 1800 | an absence note searched by two dated passes may be marked `settled`, and re-opens when what can be read changes | wanted | Home: the same; stands there. Its test went with pytest. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-18h | 1818 | the registry entry of a source that could not be read is labeled SUMMARY-ONLY, with what was searched and seen | wanted | Home: `docs/guidance/research/research-record-rules/part-2.md`; the label stands there, without what was searched and seen. The build reads it (`not_read` in `rust/gate/crates/research/src/sources.rs`) and links such a key to its registry entry, never to a page; nothing asks for the label. Added by T07. T10, 2026-12-19: stands in the home named, "ABSENCE", what was searched and seen added. |
| XII-19a | 1802-1806 | a foreign passage is quoted in English translation, marked as one, the original after it and never as a second quotation; a source's own English needs no mark (GM 2026-09-07) | wanted | Home: the record's rules, "A reference QUOTES"; stands there. Its test went with pytest. T10, 2026-12-19: stands in the home named, the GM's words in `research-record-rules/part-2.md`. |
| XII-19b | 1803-1805 | the note names the language and the translator | dropped | replaced by the GM's ruling of 2026-09-29 (feature 292), which the record's rules quote: this project is presumed the translator, the language is the original's own, and only another translator is named. T08, 2026-12-19: stays dropped, on this ground. |
| XII-19c | 1806 | a translation is the project's own English, in house style | wanted | Home: the same; stands there. T10, 2026-12-19: stands in the home named, unchanged. |
| XII-19d | 1807-1808 | the original is checked on the page, and the translation against it | enforced | `make quote-verbatim` matches the original; the `translation-check` agent judges the translation, owed at the push. The constitution names `quote-check` for it, whose contract now says it is not its to judge |
| XII-20a | 1811-1814 | a source is cited only after it has been read, for what its text says in context (GM 2026-08-27) | enforced | the `source-reader` agent (READ, NOT-FOUND or CONTRADICTED), owed at the push on a new or changed note |
| XII-21a | 1823-1825 | every task says `research: rendering` or `research: physical` when it is made (GM 2026-08-27) | enforced | `make task-add` writes the line on every box it files (`rust/gate/crates/task/src/task_add.rs`); a box written by hand is checked by nothing |
| XII-21b | 1825-1830 | a ticked `physical` task has its boxes ticked: `research pass`, `source-reader confirmed`, `recorded and cited`, `quote-check confirmed`, `source-applicability confirmed` | enforced | `rust/gate/crates/checks/src/checks/documents/research_boxes.rs`, and the tick's own refusal (`rust/gate/crates/task/src/tick/text.rs`) |
| XII-21c | 1826-1827 | an existing finding that answers the question is a valid research pass, cited | wanted | Home: the doctrine, which lacks it in those words; `ARCHIVE_READ_BEFORE_WEB` has the existing research searched first. T10, 2026-12-19: stands in the doctrine's part 1, "The historical grounding bookends". |
| XII-22a | 1837-1839 | every cited registry entry says what the work is and why it applies | enforced | the build: "whose registry entry has no write-up" (`record/site.rs`) |
| XII-22b | 1839-1843 | the write-up states the source's honest limits | enforced | `source-applicability`, which judges the limits; owed at the push on a changed write-up |
| XII-22c | 1843-1845 | a write-up is written once and derived into every page that cites the work | enforced | the build derives it (`works_html` in `rust/gate/crates/research/src/citations.rs`) |
| XII-22d | 1833-1837, 1847-1848 | a source is judged before its numbers, claims or details reach a map or a rule (GM 2026-09-07) | wanted | Home: the record's rules, "A source is judged before it is used"; stands there. A `physical` task's fifth box holds it (XII-21b); for work under no such task nothing does. T10, 2026-12-19: stands in the home named, the GM's words in `research-record-rules/part-3.md`. |
| XII-22e | 1849-1851 | a note is written once, and the built page carries the notes it cites and their works at its foot | enforced | the build numbers and places them (`record/notes.rs`, `record/site_notes.rs`) |
| XII-22f | 1851-1852 | a pointer to the research names the question's file, never a built page | enforced | `RESEARCH_POINTER_NAMES_FRAGMENT`: it "names the source the record's pages are built from ... never a built page" |

## The words these rows quote

Each stands whole in the file named, so nothing is lost with the constitution but the last.

| row | the GM's words, by their opening | date | stands in |
|---|---|---|---|
| XII-17a, XII-17b | "Anytime we add a new reference in order to support something" | 2026-09-06 | `specs/194-quoted-footnotes-html-record/request.md` |
| XII-18a | "If we are linking to online sources whose content" | 2026-09-06 | `specs/195-cite-only-what-can-be-read/request.md`; the doctrine |
| XII-18d | "it is correct to make L7R setting notes an exception" | 2026-09-07 | `docs/gm-rulings/part-3.md` |
| XII-18e | "what can we do in the future to not label things" | 2026-09-12 | `specs/235-grounds-notes-are-not-absences/request.md` |
| XII-19a | "for foreign language things we want to quote the English translation" | 2026-09-07 | `specs/202-quote-the-translation/request.md` |
| XII-21a, XII-21b | "anytime we have a documented requirement" | 2026-08-27 | the header of `research_boxes.rs` |
| XII-22a to XII-22d | "whatever subagent check we create" | 2026-09-07 | `specs/211-citations-pages/request.md` |
| none: superseded on 2026-09-06 (XII-18a) | "it is perfectly acceptable for us to assert a claim" | 2026-08-27 | found in no other file in full; `.claude/agents/source-reader.md` holds part |
