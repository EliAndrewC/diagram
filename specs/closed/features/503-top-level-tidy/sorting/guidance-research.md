# The sorting of the research guidance (T32, FR-020)

Load this file when: you judge this sorting (T33, T36), correct it (T35), or move `docs/guidance/research/` by it (T46, T66, T74).

**Result, 2026-12-22, at develop 0c5200a29f: 12 files, 1,256 lines, 286 passages - 217 decisions, 33 reference, 36 dead.** The
decision passages say the same rules up to four times over; they come to 34 decisions, below. All are gone: the index, `CLAUDE.md`, by T46, the rest by S1901. Corrected by
T35 on the findings of [`readings/guidance-a-1.md`](../readings/guidance-a-1.md), and by T36 on those of [`readings/guidance-2.md`](../readings/guidance-2.md).

- **A program names every document of the folder**, so nearly all of it is T66's and only the index is left to T46: "What names each file".
- **Twelve passages are at odds with a later ruling, or stale**: A1 to A12, below.
- **Five passages of the GM's words stand in no request, rulings file or `docs/gm-rulings`**: "His words", below.
- **Eight of the decisions exist but are still to be converted**, and what joins one waits for its conversion. Twenty-one are new, five are converted.

**How to read a line.** `lines` are the source file's, first to last with no gap; a line two passages share is in both. A decision's line names
the decision and, after the dot, a proposed name for the rule. `why.md`, `history.md` or `enforcement` after a name: that part of the decision
takes the passage. "Dead" is text about something gone or finished, or about the arrangement of these files.

## The files

| file under `docs/guidance/research/` | lines | its list | passages | decision | reference | dead |
|---|---|---|---|---|---|---|
| `CLAUDE.md` | 11 | [part-1.md](guidance-research/part-1.md) | 3 | 0 | 0 | 3 |
| `research-doctrine.md` | 179 | [part-1.md](guidance-research/part-1.md) | 29 | 24 | 2 | 3 |
| `research-doctrine/part-1.md` | 171 | [part-1.md](guidance-research/part-1.md) | 32 | 25 | 4 | 3 |
| `research-doctrine/part-2.md` | 45 | [part-2.md](guidance-research/part-2.md) | 31 | 28 | 2 | 1 |
| `research-doctrine/part-3.md` | 42 | [part-2.md](guidance-research/part-2.md) | 36 | 32 | 3 | 1 |
| `research-doctrine/part-4.md` | 107 | [part-2.md](guidance-research/part-2.md) | 30 | 26 | 1 | 3 |
| `research-record-rules.md` | 16 | [part-3.md](guidance-research/part-3.md) | 3 | 0 | 0 | 3 |
| `research-record-rules/part-1.md` | 193 | [part-3.md](guidance-research/part-3.md) | 39 | 22 | 11 | 6 |
| `research-record-rules/part-2.md` | 140 | [part-3.md](guidance-research/part-3.md) | 23 | 18 | 1 | 4 |
| `research-record-rules/part-3.md` | 174 | [part-4.md](guidance-research/part-4.md) | 30 | 20 | 2 | 8 |
| `research-record-rules/part-4.md` | 142 | [part-4.md](guidance-research/part-4.md) | 23 | 22 | 0 | 1 |
| `source-tags.md` | 36 | [part-4.md](guidance-research/part-4.md) | 7 | 0 | 7 | 0 |

## The decisions, and the three answers

One row a decision, for all its passages. **Else**: how it could have gone otherwise. **Broken**: the wrong result. **Held by**: what holds it
today; where a question has still to be written, the row says so.

### New

| decision | else | broken | held by |
|---|---|---|---|
| `RESEARCH_BEFORE_GUESS`: the search comes first, and the order of the rungs. What follows the search, a finding implemented or a silent record given a knob or the easier route, is `MAPS_FOLLOW_RESEARCH_UNASKED` | guess, or ask the GM, and search later | a guess stands where the record has an answer | `docs/process/approach-checklist.md` item 3; `make research-backlog`, which lists what was drawn unsearched; `impl-drift`, which refuses an UNRESEARCHED a page answers |
| `GROUNDING_AT_BOTH_ENDS` | trust the checks, which prove only that a map agrees with itself | a map of something that never was: rice and rape in flower side by side | the plan template's question, "The historical grounding bookends" |
| `ATTESTED_FORMS_ROLLED` (one with T30's) | pick the likelier form, or pick by hand | maps alike where history allowed them to differ | `impl-drift` (IN-STEP asks that attested forms be rolled); `settlement-review`; for the seed and the name alone, `roll` in `rust/phases/src/pyrand.rs` and `rust/mode_a/src/compound/roll.rs`; on a sheet, what T30's row names |
| `CHINA_FIRST_THEN_JAPAN` | Japan first, the better documented | land and settlements of the wrong country | the `research-pass` agent's rules; the plan template |
| `PREMODERN_FORMS_ONLY` (takes the same rule out of T31's H) | draw a well-documented modern form | a map with a thing of a later age, as the duck pen was | the `research-pass` verdict, which counts only premodern practice. No reviewer asks it of a map: `impl-drift` needs the question |
| `RENDERING_DECISION_LABELED` | draw, and explain when asked | a reader is told a guess is a finding; a limitation chosen on purpose is "fixed" | the claims' grammar and coverage (`rust/gate/crates/claims/src/claims/grammar.rs`), `impl-drift`; "Decisions Recorded" in the spec template |
| `CITATION_QUOTES_PUBLIC_PAGE` | cite by name, as most books do | a claim its source does not support | the site's build (`rust/gate/crates/research/src/record/rules.rs`, `citations.rs`), `make quote-verbatim`, `quote-check`, `source-reader` |
| `SOURCE_JUDGED_BEFORE_USE` | use any source that has the number | a number from another age or country drives a map | `source_tags.rs` and `site.rs` in the build; `source-applicability`; `source-filter` |
| `BANNED_SOURCES_REFUSED` | leave it to each reader's judgment | a machine-written page cited as evidence | `rust/gate/crates/research/src/record/blocked.rs`; `blocked_fetch_hooks.rs` |
| `CITED_PAGES_ARCHIVED` | trust the page to stay | a dead page leaves its footnote beyond checking; a public copy breaks copyright | `rust/gate/crates/research/src/record/archive.rs` refuses a cited page with no copy |
| `RECORD_WRITTEN_FOR_PLAYER` | write for the next session | a player meets task numbers and unexplained terms | `record-format`, `intro-check`, `record-style`; `rules.rs` for the shapes |
| `RECORD_BUILT_FROM_FRAGMENTS` | edit whole pages, committed | a check reads a whole page for one entry; numbers out of order | `record_edit_hooks.rs`, `new_file_hooks.rs`, the build |
| `RECORD_PLACED_BY_TAGS` | a folder a subject | a question filed where no reader looks, and moved by hand | `rust/gate/crates/research/src/record/contents.rs` |
| `RECORD_ONE_HOME_PER_TOPIC` | rule files beside the record | two texts of one rule drift apart | `record-style`, for where a rule of the map stands. `not_written_twice` needs a question there |
| `QUESTION_SIZE_CAPPED` | no limit, or trimming to fit | a check reads too much, or a claim is lost to a trim | `rust/gate/crates/checks/src/checks/question_size.rs`; `size-exception` |
| `RECORD_CHECK_READS_BUNDLE` | let a check open the repository | each file read brings 28,400 tokens of `CLAUDE.md` | `check_bundle_hooks.rs` |
| `CHEAPER_CHECK_PROVED` | ask that it find the same things, which no check repeats | a weaker check taken for a good one | `record-format` must rule on every candidate |
| `CHEAPER_MODEL_PROVED_BY_RUNS` | move a check to a cheaper model on one good run | a check that finds less, and nobody knows | `agent_models.rs` pins each agent's model; the three runs need a question where a pin is changed |
| `RESEARCH_SESSION_LOAD_CAPPED` | one long session | cost grows with the square of the length | `rust/gate/crates/pages/src/brief_load.rs`; `make reserve`'s refusal of an eleventh key |
| `MONEY_SOURCES_ONLY_COMPARED` | no European source at all, or free use of them | a Regency wage sets a price in Rokugan | `comparative_misuse` in `site.rs`; `source-applicability` |
| `ROOM_BEFORE_PACKING` | pack what will not fit, or drop it | hours spent defending a number nobody researched | the round arbiter's question, "is this packing?"; `docs/process/approach-checklist.md`; `make tunables`. One decision with T30's and with `placement/part-3.md` 42-43 in the engine list |

`RESEARCH_BEFORE_GUESS`, `GROUNDING_AT_BOTH_ENDS`, `ATTESTED_FORMS_ROLLED`, `CHINA_FIRST_THEN_JAPAN`, `PREMODERN_FORMS_ONLY`,
`RENDERING_DECISION_LABELED` and `ROOM_BEFORE_PACKING` are about maps and carry T28's mark. The why beside a rule and the accepted limitation
stand with the five labels because the choice is one: what is written down when something is decided.

### Standing, converted

| decision | else | broken | held by |
|---|---|---|---|
| `HOUSE_STYLE_CORRECTED` | correct quotations too | a source's words changed | `house_style_hooks.rs`; it has the rule, so nothing joins |
| `ARCHIVE_READ_BEFORE_WEB` | search the web each time | a page is paid for twice, or read through a summary | `archive_first_hooks.rs`; `make source-pages` refuses a second read with no reason |
| `MAPS_FOLLOW_RESEARCH_UNASKED` | ask the GM before a map is moved, or where the record is silent | the map stays wrong until he answers | `escalation-check`, tests 4 and 5 |
| `DEFECT_IS_WRONG_OUTCOME` | mend the code for each mismatch | work that is right is sent back | item 12 of `docs/process/approach-checklist.md`; `impl-drift`, which names a fix and its effect |
| `AGENT_MODEL_BY_WORK_KIND` | a default model | reading paid at the dearest rate, or judging done by the cheapest | `agent_model_hooks.rs`; it has the rule, so nothing joins |

### Standing, still to be converted: what joins one waits

| decision | else | broken | held by |
|---|---|---|---|
| `GM_ESCALATIONS_FILTERED` | ask the GM whenever in doubt | the GM decides again what was decided, and the work waits | `escalation-check`, tests 2, 4 and 5 |
| `DOWNLOAD_COPY_MARKED_BY_GM` | write in the GM's copy, or insert in the middle | his marks are lost, or he misses an entry above where he stopped | `download_copy_hooks.rs`; `make download-add`; the push |
| `RECORD_CHECKS_OWED_BY_WORDS` | run every check on every change | tokens wasted, or a changed claim unchecked | `make record-owed`; `scripts/gates/entry-gate.sh`; `research_boxes.rs` for a task's boxes |
| `RESEARCH_CLAIMS_CHECKED` | close when the research is written | a map goes on contradicting a finding | `make impl-check`; `scripts/gates/claims-gate.sh` |
| `RESEARCH_POINTER_NAMES_FRAGMENT` | point at the built page | the pointer names nothing in the repository | `l7r-gate check research-pointers` and `entry-headings` |
| `RESEARCH_WAITS_ON_SWITCH` | always search | searches run while the GM has put them off | `research_switch_hooks.rs` |
| `MODAL_ENTRY_DRIFT_CHECKED` | trust sessions to remember | a pop-up says what its page no longer does | `l7r-gate record entry-owed`; `scripts/gates/entry-gate.sh`; `entry-drift` |
| `HOST_REPO_NO_GIT_WRITES` | allow a commit there | the GM's repository changed under him | `repo_safety_hooks.rs`; it has the rule, so nothing joins |

## What became of the decisions (S1900, 2026-12-26)

Thirteen are written under the names above, but where this says otherwise; S1901 moves the files and takes the reference rows.

- **Joined to a decision that makes the same choice**: `ATTESTED_FORMS_ROLLED` (with `degree_chosen` and `seed_and_name`);
  `CITATION_QUOTES_PUBLIC_PAGE` to `CITATION_QUOTES_ITS_SOURCE`; `RECORD_WRITTEN_FOR_PLAYER` to `RECORD_PAGE_WRITTEN_FOR_READER`; `QUESTION_SIZE_CAPPED` to
  `RESEARCH_QUESTION_SIZE_CAPPED`; `BANNED_SOURCES_REFUSED` to `PAGE_FETCH_CHECKED_FIRST`; `RECORD_CHECK_READS_BUNDLE` to
  `RECORD_CHECKS_OWED_BY_WORDS.bundle_not_repository`; `CHEAPER_MODEL_PROVED_BY_RUNS` to `CHECK_AGENT_PINS_ITS_TIER.downgrade_after_trial`; `ROOM_BEFORE_PACKING`
  to `ROOM_GIVEN_BEFORE_PACKING`.
- **Other names**: a limitation accepted is `DECISION_RECORDED_WHERE_MADE.accepted_limit_recorded`; the search before the GM is asked is
  `RESEARCH_BEFORE_GUESS.search_before_asking`; a page's outcome is `PAGE_FETCH_CHECKED_FIRST.every_read_recorded`; a task's boxes are
  `RECORD_CHECKS_OWED_BY_WORDS.task_boxes`; the class's entry is `MODAL_ENTRY_DRIFT_CHECKED.entry_resolves`.
- **No rule made**: `counts_first`, the form of a check's reply, which each agent's file states.
- **A9**: kept as the record's guide has it, its history saying why.
- **Moved** (S1901, 2026-12-26): the inventory is `research/citation-rules.md` and `research/citation-rules/part-2.md`, without its "stated in" column;
  the tags are `research/source-tags.md`; the rest of the reference is in `research/editing-the-record.md` and the decisions. The folder is gone.
- **His words**: the last three of the five are copied; the first two stood there already (527 T79).

## What names each file

By `git grep` for the path over the tree without `specs/`, on 2026-12-22. A comment or a document's pointer is not counted here.

| file | the string that names it | so it is |
|---|---|---|
| `research-doctrine.md` and its four parts | `citation_inventory.rs` (`DOC`, and `PARTS`, whose `part-<n>.md` it walks in order to the first absent); `scripts/land-tooling.sh` line 43 (the folder by a pattern) and its refusal; `tests/hooks/test-land-tooling.sh`; `tests/hooks/test-blocked-fetch-hooks.sh`. `rules.rs` prints "doctrine row 17" and "row 57" with no path | T66's |
| `research-record-rules.md`, with the parts that a reader sent there needs | `rust/gate/crates/checks/src/checks/question_size.rs` line 133: the refusal sends its reader to "A question has a size" | T66's |
| `source-tags.md` | `rust/gate/crates/research/src/tools/contract.rs` (`CONTRACT`), which `bundle/keys.rs` copies as `tags.md`; three test fixtures; the Makefile's help | T66's |
| `CLAUDE.md` | nothing | T46's, which deleted it |

T66's plan names the doctrine and `source-tags.md`; the record rules are the third. The walk stops at the first part absent, so the doctrine's
parts leave together or the inventory is read short. The check asks for 60 rows or more, and its file list must follow the table.

**Where reference goes.** `research/CLAUDE.md` is over the 20,000-byte bar already, so it takes only a line in its table for each new file:
`research/citation-rules.md` (the inventory, in two parts) and `research/source-tags.md`. The rest goes to `research/editing-the-record.md`,
`research/downloads.md` and the decisions.

## At odds with a ruling, or stale beside one

| mark | the passage | what it is at odds with | as it moves |
|---|---|---|---|
| A1 | `research-doctrine.md` 15-26 speaks of "features drawn larger than true scale for legibility"; 77-86 and `research-record-rules/part-1.md` 185-188 give the oversized well and the 6 ft hokora as conventions | "To scale means true size (2026-07-21)", which says a text calling something oversized may predate it | the first is corrected to true size. The others rest on the GM's later words (2026-09-05, feature 183) allowing a glyph at another scale, and his of 2026-11-26 on the aqueduct: kept, with a pointer to `MAPS_DRAWN_TRUE_SIZE` and its exceptions. The hokora is in neither exception T28 lists |
| A2 | `research-doctrine.md` 53-55: the note names the language and the translator | the GM, 2026-09-29 (feature 292): this project is presumed the translator, so only another is named | corrected |
| A3 | `research-doctrine.md` 126-131: the search first, always | his own later ruling, 2026-11-25, in the next passage | the two written as one rule, the later one deciding |
| A4 | `research-doctrine/part-4.md` 29-34: his words of 2026-10-12 "stood only here and in" the arbiter's file | nothing of his; `docs/gm-rulings/part-3.md` holds them now, and `.claude/agents/round-arbiter.md` line 103 says the same stale thing | the clause goes, in both |
| A5 | `research-record-rules/part-2.md` 62-71 and `part-3.md` 42-44: the search shown in an absence note | the GM, feature 292: the search log is hidden in a comment | corrected to the form in `research/CLAUDE.md` |
| A6 | `research-record-rules/part-2.md` 135-140: only Morisada and Gamble may link the exact page | no ruling of his: the round arbiter widened it to any work (`research/CLAUDE.md`, the CITATION form) | corrected to the wider rule, said to be the arbiter's |
| A7 | `research-record-rules/part-3.md` 26-27 and `part-4.md` 67-68: a visible `Sources:` roster | feature 292, whose style the GM accepted; the build refuses a roster | dropped |
| A8 | `research-record-rules/part-3.md` 27-30 and 127-129: a ruling of the GM's may stand visible, with its date and words | the GM, 2026-09-29 (feature 292): no visible ruling | corrected: the choice is told as the project's, the ruling in a comment |
| A9 | `research-record-rules/part-3.md` 97-99 and row 28 of the inventory: a source found NOT-APPLICABLE waits for the GM's ruling | the GM, 2026-10-25: whether a finding applies is for our processes, not for him | the reader is asked to rule: his words were of findings, not sources, and `research/CLAUDE.md` says the same as the passage |
| A10 | `research-record-rules/part-4.md` 36-42: the cap counts the notes | the GM, 2026-09-29: the prose alone, as the next passage says | kept as history only |
| A11 | `research-record-rules/part-2.md` 124-126: a note's form "is only counted" | no ruling: the build refuses a bad form (`rust/gate/crates/research/src/record/rules.rs`; rows 8, 10 and 13 of the inventory) | corrected to say the build refuses it |
| A12 | `research-record-rules/part-3.md` 15: of an unused glossary term, "nothing refuses one" | no ruling: `make glossary CHECK=1` refuses it (`rust/gate/crates/research/src/tools/glossary.rs`), and the push asks it (row 45) | corrected to say so |

No passage is worded by a mode: `git grep` for "Mode A" and "Mode B" finds none in the folder.

## His words

Each quotation was searched for, in its own words, in every `request.md` and dated rulings file under `specs/` and in `docs/gm-rulings/`.
These five are in none; an inventory of feature 496 copies them, and is no record. Each goes whole into a dated rulings file of this feature
before its passage changes:

| passage | opens | file |
|---|---|---|
| `research-doctrine.md` 119-121 | "This is a category of question which should ALWAYS be based on" | `rulings-2026-08-18.md` |
| `research-doctrine.md` 153-155 | "One of our goals in this map generation project" | `rulings-2026-08-18.md` |
| `research-doctrine.md` 129-131 | "if a question came up where we had to make this kind of a decision" | `rulings-2026-08-26.md` |
| `research-doctrine/part-1.md` 53 | "one of my goals is to be able to create HTML versions" | `rulings-2026-08-26.md` |
| `research-doctrine/part-1.md` 57 | "it is very important that all decisions that we make" | `rulings-2026-08-26.md` |

## Left for others

- `research/CLAUDE.md` line 134 said of a bare key "No check holds it"; `rules.rs` refuses one in a note since 496 T26. The passage
  is now in `sweep/documents-moves.md`, section 7, whose "Out of date" line corrects it (T99).
- Pool notes and research pages cite `research-doctrine.md` by its bare name, so a search for the path alone misses them: 5 of the pool's
  hamlet notes and 11 files under `research/`.
