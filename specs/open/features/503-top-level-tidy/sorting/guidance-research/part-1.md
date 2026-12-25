# The sorting of the research guidance, part 1 of 4 (T32)

The result, the decisions with their three answers, and the passages marked A1 to A12: [../guidance-research.md](../guidance-research.md).

## `docs/guidance/research/CLAUDE.md`, lines 1 to 11

| lines | what it says | kind | new place, or why dead | mark |
|---|---|---|---|---|
| 1-2 | the folder's title | dead | none; deleted by T46 |  |
| 3-4 | the rules are in `research/CLAUDE.md`, the why here; a folder named as an `.md` holds its parts | dead | none; deleted by T46. The pointer to the why is line 4 of `research/CLAUDE.md` |  |
| 5-11 | the index of the three documents | dead | deleted by T46. The first table of `research/CLAUDE.md` has a line for `research-doctrine.md` and one for `source-tags.md`, and its line 4 names `research-record-rules.md`; T66 changes each path as it moves the file |  |

## `docs/guidance/research/research-doctrine.md`, lines 1 to 179

| lines | what it says | kind | new place, or why dead | mark |
|---|---|---|---|---|
| 1-9 | title, where the file came from, where the operative rules are | dead | describes the split of the root `CLAUDE.md`; the pointers are in `research/CLAUDE.md` |  |
| 10-14 | when to load the file | dead | goes with the file; each decision's summary says its own occasion |  |
| 15-26 | the why of every research-driven rule, check or number is written beside it, a rejected design's too | decision | `RENDERING_DECISION_LABELED.why_beside_rule` | A1 |
| 27-34 | every finding names its sources, registered with what each was used for and its URL; primary work first; no AI-written encyclopedia; a search summary is a pointer | decision | `CITATION_QUOTES_PUBLIC_PAGE.sources_named`; the order of quality to `SOURCE_JUDGED_BEFORE_USE.better_source_first`; the AI encyclopedia to `BANNED_SOURCES_REFUSED` |  |
| 35-44 | a source is cited only once its page was read; a claim whose source could not be read stands on an absence note | decision | `CITATION_QUOTES_PUBLIC_PAGE.read_before_cited`, `.absence_noted` |  |
| 44-47 | the reading is dispatched to `source-reader`, and what it returns | reference | `research/editing-the-record.md`, "Checking"; the agent's file has the verdicts, now READ, NOT-FOUND and CONTRADICTED |  |
| 48-52 | a citation is a footnote at the assertion quoting its passage; a script confirms the words, `quote-check` the support | decision | `CITATION_QUOTES_PUBLIC_PAGE.quoted_at_assertion` |  |
| 53-55 | a foreign passage is quoted in English translation, marked | decision | `CITATION_QUOTES_PUBLIC_PAGE.translation_marked` | A2 |
| 55-56 | the GM's campaign notes are exempt: canon, not evidence | decision | `CITATION_QUOTES_PUBLIC_PAGE.canon_exempt` |  |
| 57-62 | the record is HTML, a stem a question, built by `make record`, never committed; a pointer names the fragment | decision | `RECORD_BUILT_FROM_FRAGMENTS.built_not_committed`; the pointer to `RESEARCH_POINTER_NAMES_FRAGMENT` |  |
| 63-68 | each cited work has two write-ups and tags, a write-up stating only its own limits | decision | `SOURCE_JUDGED_BEFORE_USE.explained_once`, `.tagged` |  |
| 68-69 | a source is judged when its write-ups land and before its numbers reach a map | decision | `SOURCE_JUDGED_BEFORE_USE.judged_first` |  |
| 70-76 | a source only the GM can fetch goes at the end of the download list, in the GM's form, never only in chat | decision | `DOWNLOAD_COPY_MARKED_BY_GM.list_appended` |  |
| 77-86 | who the record is for, and the five classes a rendering decision falls in | decision | `RENDERING_DECISION_LABELED.five_classes`; the reader to `RECORD_WRITTEN_FOR_PLAYER` | A1 |
| 86-91 | each decision is recorded in the research, the operative document, the point of change and the spec; an unlabeled guess is the one failure | decision | `RENDERING_DECISION_LABELED.recorded_in_places`, `.guess_labeled` |  |
| 92-96 | the reader reaches the record by question; a heading is the question a reader would ask, its anchor stable | decision | `RECORD_WRITTEN_FOR_PLAYER.heading_is_question` |  |
| 97-104 | an entry has tooltips for terms, session notes in comments, no history of itself | decision | `RECORD_WRITTEN_FOR_PLAYER.terms_explained`, `.notes_hidden`, `.no_history` |  |
| 105-111 | a limitation accepted is recorded with its cost, the alternatives priced and who chose | decision | `RENDERING_DECISION_LABELED.limitation_recorded` |  |
| 111-116 | the worked example: a channel's width at true scale | reference | `history.md` of `MAPS_DRAWN_TRUE_SIZE` (T28), whose case it is; 0068's drawing page already has the ruling |  |
| 117-123 | the search is run before the GM is asked; an ask says what was searched, found and left open | decision | `GM_ESCALATIONS_FILTERED.searched_first` |  |
| 123-125 | a reviewer who writes "this wants a ruling" has found a question, not handed it on | decision | `GM_ESCALATIONS_FILTERED.searched_first` |  |
| 126-131 | a guess is the last resort: the search first, for any doubt | decision | `RESEARCH_BEFORE_GUESS.search_first` | A3 |
| 132-141 | restated 2026-11-25: a new rendering decision may be drawn UNRESEARCHED onto the backlog, unless other code builds on it or a guess would look wrong | decision | `RESEARCH_BEFORE_GUESS.unresearched_allowed` |  |
| 142-148 | the research switch: what `deferred` stops and what lets one search through | decision | `RESEARCH_WAITS_ON_SWITCH` |  |
| 149-156 | several supportable forms become a knob rolled per settlement, never a choice | decision | `ATTESTED_FORMS_ROLLED.forms_rolled` |  |
| 156-160 | the ladder, and calibrated liberty for a degree | decision | `RESEARCH_BEFORE_GUESS.ladder`; `ATTESTED_FORMS_ROLLED.degree_chosen` |  |
| 161-164 | a form attested only in modern sources is not drawn | decision | `PREMODERN_FORMS_ONLY.modern_form_dropped` |  |
| 164-171 | it binds what the GM once asked for too, and modern counts; the cases of the duck pen, the dikes and the hamlet shrines | decision | `PREMODERN_FORMS_ONLY.modern_count_unused`; the cases to its `history.md` |  |
| 172-179 | the list of the parts | dead | goes with the split |  |

## `docs/guidance/research/research-doctrine/part-1.md`, lines 1 to 171

| lines | what it says | kind | new place, or why dead | mark |
|---|---|---|---|---|
| 1-4 | title and place among the parts | dead | goes with the split |  |
| 5-12 | a feature that changes what a map says of the world is grounded before it is built and checked after; why it does not bend | decision | `GROUNDING_AT_BOTH_ENDS`; the reason to its `why.md` |  |
| 13-23 | before the design: what was real, whether the design matches, what governs it in reality | decision | `GROUNDING_AT_BOTH_ENDS.opening_analysis` |  |
| 24-28 | an existing finding counts as the research; a claim written in a rule does not; the dike-pond case | decision | `GROUNDING_AT_BOTH_ENDS.finding_not_claim`; the case to `why.md` |  |
| 29-35 | before "done": the drawn picture looked at against the findings; the rape-flower case | decision | `GROUNDING_AT_BOTH_ENDS.picture_checked`; the case to `why.md` |  |
| 36-50 | calibrated liberty: when one reading in a range may be chosen, what it must disclose, what it may not do | decision | `ATTESTED_FORMS_ROLLED.degree_chosen` |  |
| 51-58 | what the record is for, two passages in the GM's words | decision | `RENDERING_DECISION_LABELED` and `RECORD_WRITTEN_FOR_PLAYER`, `why.md` of each; the words to a dated rulings file |  |
| 59-61 | a decision not recorded when made cannot be recovered | decision | `RENDERING_DECISION_LABELED`, `why.md` |  |
| 62-68 | for land, farming and settlement China decides and Japan breaks the tie | decision | `CHINA_FIRST_THEN_JAPAN.china_decides` |  |
| 69-70 | both are researched and recorded, a difference resolved to China and said | decision | `CHINA_FIRST_THEN_JAPAN.both_recorded` |  |
| 71-75 | the physical layer is Chinese, the cultural surface Japanese | decision | `CHINA_FIRST_THEN_JAPAN.layers_divided` |  |
| 76-77 | where it was already applied | reference | `history.md` of `CHINA_FIRST_THEN_JAPAN` |  |
| 78-82 | the GM's canon wins over the historical default; the Lion canals | decision | `CHINA_FIRST_THEN_JAPAN.canon_wins` |  |
| 83-91 | nothing our own documents answer is put to the GM; a stale document is what to raise | decision | `GM_ESCALATIONS_FILTERED.documents_first` |  |
| 92-95 | our documents, then the record, then a knob or the easier route; no rung skipped | decision | `RESEARCH_BEFORE_GUESS.ladder`, the order of the rungs; the knob or the easier route to `MAPS_FOLLOW_RESEARCH_UNASKED.silent_record_easier` |  |
| 96-97 | rung 1: search, and write the finding down whether or not code changes | decision | `RESEARCH_BEFORE_GUESS.ladder` |  |
| 98-99 | rung 2: a decisive finding is implemented, and said to be decisive | decision | `MAPS_FOLLOW_RESEARCH_UNASKED.research_followed` |  |
| 100-102 | rung 3: two forms make a knob whose value depends on the seed and its name alone | decision | `ATTESTED_FORMS_ROLLED.forms_rolled`, `.seed_and_name` (held by `roll` in `rust/phases/src/pyrand.rs`) |  |
| 103-108 | rung 4: a silent record gives a knob or the easier route; what stays the GM's | decision | `MAPS_FOLLOW_RESEARCH_UNASKED.silent_record_easier`; what is the GM's to `GM_ESCALATIONS_FILTERED` |  |
| 109-114 | the worked example: lane access required, its form a knob | reference | `why.md` of `ATTESTED_FORMS_ROLLED` |  |
| 115-116 | where knob and drawing disagree the placer is wrong | decision | `MAP_RULE_KEPT_BY_ITS_PLACER` (the engine list's) |  |
| 116-119 | a check measures the drawing, never the knob | decision | `CHECK_PROVEN_TO_FIRE.drawing_measured` (the engine list's) |  |
| 120-128 | why the record is one file an entry: a page was 23% to 98% of a check's context | decision | `RECORD_BUILT_FROM_FRAGMENTS`, `why.md` |  |
| 129-133 | where a question, its notes and a source stand | reference | already in `research/CLAUDE.md`, "Where things are"; nothing to move |  |
| 134-139 | footnote numbers are given at the build and typed nowhere | decision | `RECORD_BUILT_FROM_FRAGMENTS.numbers_at_build` |  |
| 140-144 | the split was checked by bytes and by the section count and heading ids | dead | a finished one-time split; `SOURCES.html` and its comment are gone |  |
| 145-148 | a check reads the fragment because its agent file says so | decision | `RECORD_CHECK_READS_BUNDLE`, `why.md` |  |
| 149-156 | every page and PDF the record cites is copied whole, against its going away | decision | `CITED_PAGES_ARCHIVED.every_page` |  |
| 157-160 | the copies are private and shown nowhere public; one working copy on the host | decision | `CITED_PAGES_ARCHIVED.kept_private` |  |
| 160-164 | the GM's own downloads are archived beside them; where the mechanism is described | reference | `research/downloads.md`, which has the first part already |  |
| 165-169 | the backfill of read pages was held for feature 312; until then a page is archived when cited | dead | 312 landed: `source-filter` and `040-uncited-works` hold it; the rule is `SOURCE_JUDGED_BEFORE_USE.uncited_filtered` |  |
| 169-171 | a search looks in the archive first | decision | `ARCHIVE_READ_BEFORE_WEB` |  |
