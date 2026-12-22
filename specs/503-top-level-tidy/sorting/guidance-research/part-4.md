# The sorting of the research guidance, part 4 of 4 (T32)

The result, the decisions with their three answers, and the passages marked A1 to A12: [../guidance-research.md](../guidance-research.md).

## `docs/guidance/research/research-record-rules/part-3.md`, lines 1 to 174

| lines | what it says | kind | new place, or why dead | mark |
|---|---|---|---|---|
| 1-4 | title and place among the parts | dead | goes with the split |  |
| 5-9 | three rules for how an entry reads, from the GM's reading of one | decision | `RECORD_WRITTEN_FOR_PLAYER`, `why.md` |  |
| 10-15 | a term the reader would not know is a tooltip, from one glossary for the map and the record | decision | `RECORD_WRITTEN_FOR_PLAYER.terms_explained`; `glossary.py` is dead | A12 |
| 16-26 | a note for a session is an HTML comment, and what counts as one | decision | `RECORD_WRITTEN_FOR_PLAYER.notes_hidden` |  |
| 26-27 | the `Sources:` roster stays visible | dead | reversed by feature 292: no roster; the build refuses one | A7 |
| 27-30 | what is not a note for a session: a source's link, a GM ruling, an honest label with its date | decision | `RECORD_WRITTEN_FOR_PLAYER.notes_hidden`, corrected | A8 |
| 31-42 | no history of the document in the document | decision | `RECORD_WRITTEN_FOR_PLAYER.no_history` |  |
| 42-44 | an absence note keeps its search visible | decision | `CITATION_QUOTES_PUBLIC_PAGE.absence_noted`, corrected | A5 |
| 45-54 | the prepass and `record-format` hold it, and stay apart from `quote-check` | decision | `RECORD_WRITTEN_FOR_PLAYER`, `enforcement`; one question an agent to its `why.md` |  |
| 54-57 | the registry is under the glossary but not the other two rules, and whether it should be is the GM's to say | decision | `RECORD_WRITTEN_FOR_PLAYER.registry_apart`; the open question is not carried: nobody has asked it since spec 209 |  |
| 58-66 | the citations pages of features 211 to 301 | dead | went with feature 301 |  |
| 67-76 | how a note stood on a citations page, its derived script and its test | dead | `make citations` is now `make record`; the page, the script and the test are gone |  |
| 77-80 | each cited work is explained once, in two write-ups of one to three sentences | decision | `SOURCE_JUDGED_BEFORE_USE.explained_once` |  |
| 80-85 | the works list is derived from the entries; a key with no write-up fails | decision | `SOURCE_JUDGED_BEFORE_USE.explained_once`; the citations page is dead, `site.rs` derives the list at a question's foot |  |
| 86-97 | a source is judged when its write-ups land and before its numbers reach a map | decision | `SOURCE_JUDGED_BEFORE_USE.judged_first` |  |
| 97-99 | a source found NOT-APPLICABLE is listed for the GM, and its claims keep their label until the GM rules | decision | `SOURCE_JUDGED_BEFORE_USE.not_applicable_listed` | A9 |
| 99-101 | the check of 319 sources on 2026-09-07 | dead | finished; feature 211's `research.md` holds it |  |
| 102-114 | the record is HTML, not Markdown; the page's head, ids and roster as of 2026-09-06 | dead | `research/CLAUDE.md`, "The record IS HTML", says it as it is now; the files named are gone |  |
| 115-118 | where the page's own mechanics are | reference | already in `research/CLAUDE.md`, "The record IS HTML" |  |
| 119-126 | the settlement rule files were moved into the record, and why | decision | `RECORD_ONE_HOME_PER_TOPIC`, `history.md` |  |
| 127-129 | a page holds the finding, the decision and the specification | decision | `RECORD_ONE_HOME_PER_TOPIC.three_things` | A8 |
| 130-136 | a specification's form: real feet, no engine name, saying what it rests on; retired once coded | decision | `RECORD_ONE_HOME_PER_TOPIC.specification_marked` |  |
| 137-139 | a rule the engine holds with its reason is not written twice | decision | `RECORD_ONE_HOME_PER_TOPIC.not_written_twice` |  |
| 140-143 | nothing names a retired rule file; the four pages that replaced them | dead | no check holds it, and feature 303 dissolved the four pages; `research/CLAUDE.md` has the sentence |  |
| 144-146 | where the inventory of the move is | dead | finished; feature 229's `research.md` is it |  |
| 147-154 | a modal is written from a section that can move under it; what the GM asked | decision | `MODAL_ENTRY_DRIFT_CHECKED`, `why.md` |  |
| 155-160 | the push refuses until each named pair is answered | decision | `MODAL_ENTRY_DRIFT_CHECKED` |  |
| 161-164 | a narrower key was priced and refused: 27 of 30 in place of 28 | decision | `MODAL_ENTRY_DRIFT_CHECKED`, `history.md` |  |
| 165-170 | `record-format` and `quote-check` never open a modal, so neither is this check | reference | already in `research/record-checks.md`, its last section |  |
| 171-174 | a renamed heading owes its links; the form for a section not written | decision | `RESEARCH_POINTER_NAMES_FRAGMENT.anchor_stable` |  |

## `docs/guidance/research/research-record-rules/part-4.md`, lines 1 to 142

| lines | what it says | kind | new place, or why dead | mark |
|---|---|---|---|---|
| 1-4 | title and place among the parts | dead | goes with the split |  |
| 5-14 | what `make record` builds; notes numbered from 1; maps link the small pages | decision | `RECORD_BUILT_FROM_FRAGMENTS.built_not_committed`; notes at the foot to `RECORD_WRITTEN_FOR_PLAYER.notes_at_foot` |  |
| 15-20 | built on main, never committed; nothing in the tools reads a built page | decision | `RECORD_BUILT_FROM_FRAGMENTS.built_not_committed` |  |
| 21-26 | a pointer names the fragment; the check and the renaming tool | decision | `RESEARCH_POINTER_NAMES_FRAGMENT` |  |
| 26-29 | the landed specs were swept too | decision | `RESEARCH_POINTER_NAMES_FRAGMENT`, `history.md` |  |
| 30-35 | why a question has a size | decision | `QUESTION_SIZE_CAPPED`, `why.md` |  |
| 36-42 | 20,000 bytes, question and notes; what the record held then | decision | `QUESTION_SIZE_CAPPED`, `history.md`: the cap that counted notes was replaced by the next passage | A10 |
| 43-51 | since feature 292 the cap counts the prose alone, the notes bounded at 12,000 bytes a batch | decision | `QUESTION_SIZE_CAPPED.prose_counted`, `.notes_batched` |  |
| 52-58 | HTML comments count: 19% of the pages' bytes, read by every check | decision | `QUESTION_SIZE_CAPPED.comments_counted` |  |
| 59-64 | applied to what a change touches at `make quick`, to all at `make static` | decision | `QUESTION_SIZE_CAPPED`, `enforcement` |  |
| 65-66 | split along topics, a finding staying with its decision | decision | `QUESTION_SIZE_CAPPED.split_by_topic` |  |
| 67-68 | each part is a question with its own `Sources:` line and notes | decision | `QUESTION_SIZE_CAPPED.split_by_topic`, without the `Sources:` line | A7 |
| 69-75 | the joins point and do not restate; no split that strands a finding; a pointer left behind | decision | `QUESTION_SIZE_CAPPED.joins_point` |  |
| 76-94 | a claim is never trimmed to fit; what the check sees, what it cannot, and the escape | decision | `QUESTION_SIZE_CAPPED.never_trimmed`; the two pages' story to `history.md` |  |
| 95-102 | a page of one indivisible topic may have its own limit, on the `size-exception` verdict | decision | `QUESTION_SIZE_CAPPED.own_limit` |  |
| 103-112 | why the record left its directories for tags | decision | `RECORD_PLACED_BY_TAGS`, `why.md` |  |
| 113-118 | a number is an identity, never an order; the first section that takes a question's tags is its home | decision | `RECORD_PLACED_BY_TAGS.home_by_tags`, `.number_is_identity` |  |
| 118-122 | every tag has a page; a home follows the place a reader looks at from the map | decision | `RECORD_PLACED_BY_TAGS.home_follows_place` |  |
| 122-125 | old pointers rewritten with no redirect; where the measurements are | decision | `RECORD_PLACED_BY_TAGS`, `history.md`; `research/moved-303.json` is read by the pointer check still |  |
| 126-132 | why another society's money may be cited, in the GM's words | decision | `MONEY_SOURCES_ONLY_COMPARED`, `why.md`; feature 391's request holds the words |  |
| 133-135 | it is a source, not the purchasing-power method | decision | `MONEY_SOURCES_ONLY_COMPARED.source_not_method` |  |
| 136-138 | not sought unless the GM asks or approves | decision | `MONEY_SOURCES_ONLY_COMPARED.not_sought` |  |
| 139-142 | the tag marks it, the build refuses it elsewhere | decision | `MONEY_SOURCES_ONLY_COMPARED.money_questions_only` |  |

## `docs/guidance/research/source-tags.md`, lines 1 to 36

| lines | what it says | kind | new place, or why dead | mark |
|---|---|---|---|---|
| 1-5 | when to load it; it is `tags.md` in a source's bundle | reference | `research/source-tags.md`, beside `source-tags.json` |  |
| 6-14 | what the tags are for, their marker, and that the block below is derived | reference | `research/source-tags.md`; the rule is `SOURCE_JUDGED_BEFORE_USE.tagged` |  |
| 15-15 | the marker that opens the derived block | reference | `research/source-tags.md`; `contract.rs` finds the block by it |  |
| 16-20 | the five periods, each with its explanation | reference | `research/source-tags.md`, derived by `make source-tags-contract` |  |
| 21-28 | the eight regions, the same way | reference | `research/source-tags.md`, derived |  |
| 29-35 | the six kinds, and the GM's notes, which carry no marker | reference | `research/source-tags.md`, derived |  |
| 36-36 | the marker that closes the derived block | reference | `research/source-tags.md` |  |
