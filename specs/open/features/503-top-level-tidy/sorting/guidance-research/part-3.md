# The sorting of the research guidance, part 3 of 4 (T32)

The result, the decisions with their three answers, and the passages marked A1 to A12: [../guidance-research.md](../guidance-research.md).

## `docs/guidance/research/research-record-rules.md`, lines 1 to 16

| lines | what it says | kind | new place, or why dead | mark |
|---|---|---|---|---|
| 1-2 | the title | dead | goes with the file |  |
| 3-8 | moved from `research/CLAUDE.md` by feature 250 to spare every turn its bytes | dead | describes the move |  |
| 9-16 | the list of the parts | dead | goes with the split |  |

## `docs/guidance/research/research-record-rules/part-1.md`, lines 1 to 193

| lines | what it says | kind | new place, or why dead | mark |
|---|---|---|---|---|
| 1-4 | title and place among the parts | dead | goes with the split |  |
| 5-10 | a cheaper check is not proved by finding the same things: one check did not repeat itself | decision | `CHEAPER_CHECK_PROVED`, `why.md` |  |
| 11-15 | it is proved when every candidate the prepass raised was ruled on | decision | `CHEAPER_CHECK_PROVED.every_candidate_ruled` |  |
| 16-18 | what the prepass list cannot see | decision | `CHEAPER_CHECK_PROVED`, `why.md` |  |
| 18-24 | a cheaper model is proved on known findings, three runs a leg | decision | `CHEAPER_MODEL_PROVED_BY_RUNS`, beside the tier rule of `docs/process/feature-work/part-2.md` |  |
| 25-34 | the glossary is one file a word; the assembled files and the index; how to ask whether a word is defined | reference | `research/editing-the-record.md`, "Editing", with the two commands |  |
| 35-36 | never list the folder whole | reference | the same place; the count is 2,987 files now, not 2,202 |  |
| 37-41 | a word is a variant, the index maps it to its term, and the prefix decides which term wins | reference | the same place, which has the prefix rule already |  |
| 42-45 | the record is one file an entry; where the GM asked for it | decision | `RECORD_BUILT_FROM_FRAGMENTS.file_an_entry` |  |
| 46-53 | the table of where things stand | reference | already in `research/CLAUDE.md`, "Where things are"; nothing to move |  |
| 54-59 | three commands for finding an entry | dead | two search `research/contents.json#water`, which is no path; `research/CLAUDE.md` has the working way |  |
| 60-61 | the sources folder is not listed bare | reference | `research/CLAUDE.md` line 34, which says it already: kept once; the count is stale |  |
| 61-62 | an edit aimed at a built page is re-aimed or refused | decision | `RECORD_BUILT_FROM_FRAGMENTS.built_not_edited` |  |
| 63-65 | edit the fragment, run `make record`; the gate and the push build it too | reference | already in `research/editing-the-record.md`, "Editing" |  |
| 66-68 | a new question takes a free prefix between its neighbors, counted by ten | dead | since feature 303 `make reserve` gives the next number and the number is no order |  |
| 69-74 | how a footnote is added, its key unique in its page | reference | already in `research/editing-the-record.md`, "Editing" |  |
| 75-85 | the check bundle's commands and what it holds | reference | `research/editing-the-record.md`, "Checking", which lacks the excerpt and `WHOLE=1` |  |
| 85-89 | a check never reads the repository: 28,400 tokens of `CLAUDE.md` came with each file | decision | `RECORD_CHECK_READS_BUNDLE.bundle_only`, with its `why.md` |  |
| 89-91 | a check's report is counts, then what to act on | decision | `RECORD_CHECK_READS_BUNDLE.counts_first` |  |
| 92-97 | two fresh sessions to a page, the briefs and the handoff carrying the state | decision | `RESEARCH_SESSION_LOAD_CAPPED.two_sessions` |  |
| 97-104 | a running queue on the status line: what each word means and what draws it | reference | `research/editing-the-record.md`, "Write sessions" |  |
| 104-106 | `make notes`, and a re-check of only the notes that moved | reference | already in `research/editing-the-record.md`, "Checking" |  |
| 107-117 | four questions and ten new keys to a write session; how each is counted, and the escapes | decision | `RESEARCH_SESSION_LOAD_CAPPED.four_questions`, `.ten_keys` |  |
| 117-120 | a brief says which task its page blocks, or none | decision | `RESEARCH_SESSION_LOAD_CAPPED.blocks_said` |  |
| 120-122 | coordination files are read and written by line | decision | `RESEARCH_SESSION_LOAD_CAPPED.files_by_line` |  |
| 122-124 | a page session carries its own rules file in place of the root `CLAUDE.md` | reference | already the opening of `scripts/container/page-session-rules.md` |  |
| 125-130 | this file loads by itself when an entry is written | dead | untrue since feature 250 moved it: `research/CLAUDE.md` loads, this does not |  |
| 131-137 | the reader is a person at a map: curious, not scholarly | decision | `RECORD_WRITTEN_FOR_PLAYER`, `why.md` |  |
| 138-148 | map, references, answer, sources: one step a level of curiosity | decision | `RECORD_WRITTEN_FOR_PLAYER.reached_by_question`; the page's old homes, Markdown among them, are dead |  |
| 148-156 | the sources stand one click beyond the questions, on purpose | decision | `RECORD_WRITTEN_FOR_PLAYER.sources_last` |  |
| 157-162 | a heading is the question a reader might ask, the answer allowed in it | decision | `RECORD_WRITTEN_FOR_PLAYER.heading_is_question` |  |
| 162-164 | dates, features and tasks never stand in a heading | decision | `RECORD_WRITTEN_FOR_PLAYER.notes_hidden` |  |
| 164-167 | 28 headings converted on 2026-09-07, and the code that did it | dead | a finished conversion. Its `question_text` lives on in `rust/gate/crates/research/src/sources.rs`, whose own comment says what it does |  |
| 168-170 | an anchor is stable, and a renamed heading owes its inbound links | decision | `RESEARCH_POINTER_NAMES_FRAGMENT.anchor_stable`; `interactive/classes.py` is gone, the links are in the modal files |  |
| 171-173 | a class's explanation names the entries it was written from | decision | `MODAL_ENTRY_DRIFT_CHECKED.entry_named`; the class file is dead, the modal files hold it |  |
| 174-177 | the questions the GM said would be added later | dead | a note on feature 180, which is closed; its request holds the words |  |
| 178-185 | five labels, and the GM's line between a deviation and a convention | decision | `RENDERING_DECISION_LABELED.five_classes`, `.deviation_or_convention` |  |
| 185-188 | examples of each: the wellhead, the hokora, the bund beads, the stream | decision | `RENDERING_DECISION_LABELED`, `why.md` | A1 |
| 188-193 | a convention's note ends with the real size or color, in the GM's form; one word used everywhere | decision | `RENDERING_DECISION_LABELED.real_size_said` |  |

## `docs/guidance/research/research-record-rules/part-2.md`, lines 1 to 140

| lines | what it says | kind | new place, or why dead | mark |
|---|---|---|---|---|
| 1-4 | title and place among the parts | dead | goes with the split |  |
| 5-17 | a key is always a link: to its page if read, to its registry entry if not | decision | `CITATION_QUOTES_PUBLIC_PAGE.key_linked`; the `../SOURCES.md` form is dead |  |
| 18-22 | a work named in prose or by surname is linked at first mention | decision | `CITATION_QUOTES_PUBLIC_PAGE.key_linked` |  |
| 22-26 | a read document gets an entry first; the registry is searched by URL before a key is coined | decision | `CITATION_QUOTES_PUBLIC_PAGE.entry_first` |  |
| 26-28 | what stays plain; the build refuses a bare key or a wrong link | decision | `CITATION_QUOTES_PUBLIC_PAGE.key_linked`; `rules.rs` refuses both in a note, and `quote-check` reports a work named in prose and not linked (`UNLINKED-NAME`) |  |
| 28-31 | the one-time conversion of feature 190 | dead | finished; its spec holds the figures |  |
| 32-37 | a footnote that quotes, one an assertion | decision | `CITATION_QUOTES_PUBLIC_PAGE.quoted_at_assertion`; the typed `fnref-n` form is dead, `data-note` replaced it |  |
| 38-39 | the note's place on a citations page | dead | the citations pages went with feature 301 |  |
| 40-47 | a foreign passage quoted in translation, marked, the original after it | decision | `CITATION_QUOTES_PUBLIC_PAGE.translation_marked` |  |
| 47-50 | the passage verbatim, its spelling and dashes too; nothing from memory | decision | `CITATION_QUOTES_PUBLIC_PAGE.verbatim`; the 472 converted passages are a finished conversion |  |
| 51-52 | a section carries no `Sources:` roster | decision | `RECORD_WRITTEN_FOR_PLAYER.no_roster` |  |
| 53-57 | a passage that backs the claim and a public page to read it on, both or neither | decision | `CITATION_QUOTES_PUBLIC_PAGE.public_page` |  |
| 58-61 | the CITATION form, and what is no such page | decision | `CITATION_QUOTES_PUBLIC_PAGE.public_page` |  |
| 62-71 | the ABSENCE form, and when it may be settled | decision | `CITATION_QUOTES_PUBLIC_PAGE.absence_noted`, `.settled_twice` | A5 |
| 72-87 | the GROUNDS form: six reasons, and the two things it may never carry | decision | `CITATION_QUOTES_PUBLIC_PAGE.grounds_closed_list` |  |
| 88-91 | the GM's campaign notes are the one exception, by key | decision | `CITATION_QUOTES_PUBLIC_PAGE.canon_exempt` |  |
| 91-94 | the clause it replaced, and the sweep of 780 footnotes | dead | finished; feature 195's spec holds it |  |
| 95-102 | a page the container cannot fetch may still be public: the GM's copy is read, the public page linked | decision | `CITATION_QUOTES_PUBLIC_PAGE.public_is_the_gms_test`; the steps to `research/downloads.md`, which has them |  |
| 102-105 | what a read paper does not say is written where the claim stands | decision | `CITATION_QUOTES_PUBLIC_PAGE.silence_written` |  |
| 106-123 | the download list: Markdown, appended at the end, both links, what rests on it, what blocked it | decision | `DOWNLOAD_COPY_MARKED_BY_GM.list_appended`, `.both_links` |  |
| 124-131 | two checks hold it: the build and `quote-check`, each with its verdicts | decision | `CITATION_QUOTES_PUBLIC_PAGE`, `enforcement` | A11 |
| 131-134 | the page shows a note on hover | reference | `l7r/diagram/interactive/CLAUDE.md`, the page's mechanics |  |
| 135-140 | a spreadsheet's cell is a readable page; Morisada and Gamble may link the page itself | decision | `CITATION_QUOTES_PUBLIC_PAGE.exact_page_linked` | A6 |
