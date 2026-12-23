# Building, pop-up and package guidance sorted: part 3

Part 3 of [guidance-buildings.md](../guidance-buildings.md), which says what each column, mark and new place means. This part holds the
pop-up rules and `package-boundary.md`. The rules' numbers (M1 to M22, D1 to D6, P1 to P8) are what the checks' findings and the code's
messages cite, so each decision's card says which number each of its rules had.

## docs/guidance/maps/modals.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-7 | title; when to read it, with which modal files it covers | reference | MODALS, its head |
| 8-12 | the checks read it as their contract, each rule numbered and marked GM or inferred; a change is made here first and then in the modal | reference | MODALS, its head; "GM or inferred" goes to each decision's `history.md` |
| 13-16 | the list of its parts | dead: the old split | none; T80's split writes its own |
| 17-23 | M1: the reader clicked a thing and wants to picture it; no account of placing or of what sources dispute | decision | `MODAL_ANSWERS_ITS_READER` |
| 24-26 | M2: a shape and not a list; each question in its order | decision | `MODAL_ANSWERS_ITS_READER` |
| 27-30 | M3: 120 to 500 words, short paragraphs | decision | `MODAL_ANSWERS_ITS_READER` |
| 31-38 | M4: the four tabs, what each holds, when one is absent [Q] | decision | `MODAL_STATEMENT_ON_ITS_TAB` |
| 39-47 | M9: one account for every map; what varies is on the title card | decision | `MODAL_ONE_FOR_EVERY_MAP` |
| 48-55 | M11: a guess is a bullet, with its reason, never the opening [Q] | decision | `MODAL_STATEMENT_ON_ITS_TAB` |
| 56-59 | M12: a reading is stated with a hedge and is no guess | decision | `MODAL_STATEMENT_ON_ITS_TAB` |
| 60-66 | M13: a deviation is told in About, a convention under Depiction; accuracy is presumed and not announced | decision | `MODAL_STATEMENT_ON_ITS_TAB` |
| 67-74 | M16: plain past-tense history, no talk of the record [Q] | decision | `MODAL_VOICE_PLAIN_HISTORY` |
| 75-78 | M17: feet first, rounded in About | decision | `MODAL_VOICE_PLAIN_HISTORY` |
| 79-81 | M18: a foreign term only where it is the thing's name, with its gloss | decision | `MODAL_VOICE_PLAIN_HISTORY` |
| 82-84 | M19: "people" only of samurai; no gender given | reference | already the house style, in the root `CLAUDE.md`; MODALS keeps a line for the checks, which are not given that file |
| 85-87 | M20: the sibling line closes About and is generated; "the docstring" is now the modal's file | reference | MODALS "What the page writes", corrected; the texts are `assets/siblings.json` |
| 88-95 | M22: an item true only of some settlements opens with its knob's condition [Q] | decision | `MODAL_ONE_FOR_EVERY_MAP`; "`interactive/conditions.py`" is gone: `rust/gate/crates/registry/src/conditions.rs` checks it; how a condition is written: MODALS |

## docs/guidance/maps/modals/about.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-6 | the part's own head | dead: the old split | none |
| 7-16 | M5: what About answers for a building - what for, what it looked like, how many | decision | `MODAL_ANSWERS_ITS_READER`; the questions in full: MODALS "The questions" |
| 17-26 | M6: the same for a ground or plot that is no field crop | decision | the same two |
| 27-30 | M7: the same for every other kind | decision | the same two; "the rollout adds a section here" is dropped with the rollout, feature 319's, which is over |
| 31-38 | M8: answers come from the record; what it lacks is left out or said so, the figure drawn a guess bullet; never a figure stated as fact that the record does not give [Q] | decision | `MODAL_ANSWERS_ITS_READER` (the first half), `MODAL_STATEMENT_ON_ITS_TAB` (the guess); when a search comes first is the research doctrine's (T32) |
| 39-43 | M10: where a thing stands, in a sentence, as a reader sees it; no placing rules [Q] | decision | `MODAL_ANSWERS_ITS_READER` |

## docs/guidance/maps/modals/references.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-6 | the part's own head | dead: the old split | none |
| 7-10 | M14: References lists every question a statement rests on, and no other; no drawing page; the most used first | decision | `MODAL_LINKS_WHAT_IT_RESTS_ON` |
| 10-14 | on from the same line: a split's pointer counts as the question listed [Q] | decision | `MODAL_LINKS_WHAT_IT_RESTS_ON`; `modal_split_pointer.rs` looks for this clause in this file, so the two move together |
| 15-17 | M15: a standard question left open is looked for in the record's other questions | decision | `MODAL_ANSWERS_ITS_READER` |

## docs/guidance/maps/modals/depiction.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-6 | the part's own head | dead: the old split | none |
| 7-10 | D1: what the tab is for [Q] | decision | `MODAL_STATEMENT_ON_ITS_TAB` |
| 11-14 | D2: a convention told with the real thing beside it | decision | `MODAL_STATEMENT_ON_ITS_TAB` |
| 15-20 | D3: a standard form told with its reason only where it is recorded as one; a drift is never called deliberate | decision | `MODAL_STATEMENT_ON_ITS_TAB` |
| 21-23 | D4: what varies, in a clause; no exception for the older maps | decision | `MODAL_ONE_FOR_EVERY_MAP` |
| 24-31 | D5: every drawing page the modal rests on is linked, and no other; a split adds its target by itself | decision | `MODAL_LINKS_WHAT_IT_RESTS_ON`; `modal_split_pointer.rs` looks for this clause too |
| 32-34 | D6: links alone, or no tab | decision | `MODAL_STATEMENT_ON_ITS_TAB` |
| 35-35 | the voice rules hold here too: say what the map does, not what a page says | decision | `MODAL_VOICE_PLAIN_HISTORY` |

## docs/guidance/maps/modals/older-maps.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-4 | the part's own head | dead: the old split | none |
| 5-8 | M21: the older maps are never named, nor an exception made for them; a sheet's hand-drawn building plans are not these maps | decision | `MODAL_ONE_FOR_EVERY_MAP`; "`_base.py`" is gone: `OLDER_MAPS` in `rust/gate/crates/registry/src/about.rs` refuses it |

## docs/guidance/maps/modals/page-moved.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-6 | the part's own head | dead: the old split | none |
| 7-10 | a modal is written from the questions its `Entry:` names, and a page that moved under it used to go unnoticed [Q] | decision, existing | `MODAL_ENTRY_DRIFT_CHECKED` [waits: its conversion] |
| 11-13 | what `make record-owed` names: a page's words changed, or the modal's own text | decision, existing | `RECORD_CHECKS_OWED_BY_WORDS` [waits: its conversion] |
| 13-17 | on from the same line: a new guess on a drawing page owes the form check, after the triage | decision, existing | `RECORD_CHECKS_OWED_BY_WORDS` [waits] |
| 17-19 | how an owed check is answered; the push refuses until then, and the escape | decision, existing | `RECORD_CHECKS_OWED_BY_WORDS` [waits]; the commands to type: MODALS "When its page moves" |
| 19-23 | a modal in the old form owes `entry-drift`, and what escapes it; no mechanical key tells a changed meaning from upkeep | decision, existing | `MODAL_ENTRY_DRIFT_CHECKED` [waits] |
| 24-26 | `record-format` and `quote-check` read a page and never a modal | reference | MODALS "When its page moves" |
| 27-30 | a renamed question owes its inbound links; how a missing entry is declared | decision, existing | `MODAL_ENTRY_DRIFT_CHECKED` [waits], whose decision holds "an `Entry:` that names no section fails outright" |

## docs/guidance/maps/modals-particular.md

| lines | passage | kind | new place |
|---|---|---|---|
| 1-9 | title; when to read it; rules numbered as in `modals.md` | reference | MODALS "What is one place's own"; "`compound_kinds/particulars.py`" is gone: such a kind is a file of `assets/modals/sheet/` with `Form: particular` |
| 10-14 | P1: what is particular: this place's or the setting's own | decision | `MODAL_PARTICULAR_SPEAKS_CANON` |
| 15-17 | P2: written once for its sheet and not reused [Q] | decision | `MODAL_PARTICULAR_SPEAKS_CANON` |
| 18-20 | P3: the same tabs and reader, 80 to 400 words | decision | `MODAL_ANSWERS_ITS_READER`, the length of its particular form |
| 21-24 | P4: what About answers for it, and why it is here | decision | `MODAL_ANSWERS_ITS_READER`; the questions: MODALS "The questions" |
| 25-31 | P5: canon stated as fact with no reference; nothing against it; nothing only the GM may see; what may be invented [Q] | decision | `MODAL_PARTICULAR_SPEAKS_CANON` |
| 32-35 | P6: real history it draws on is linked | decision | `MODAL_LINKS_WHAT_IT_RESTS_ON` |
| 36-39 | P7: which checks it gets, and which it does not | decision | `MODAL_PARTICULAR_SPEAKS_CANON` |
| 40-41 | P8: the voice rules hold, the setting's names used freely | decision | `MODAL_VOICE_PLAIN_HISTORY` |

## docs/guidance/maps/package-boundary.md

The question was whether to split the Python package `l7r.diagram`. That package is deleted, and what its replacement is made of is already
several crates, so the page answers a question nobody can ask. One sentence of it is alive.
T45 deleted the file on 2026-12-23; the last column says where each passage now stands.

| lines | passage | kind | new place | done by T45 |
|---|---|---|---|---|
| 1-10 | title, when to read it, and that the GM decided it on 2026-08-27 [mode] | dead: the package is gone | none | deleted, dead |
| 11-21 | the question as it was asked: two packages or one, with estates planned [mode] | dead: the same | none | deleted, dead |
| 22-23 | the decision's one live sense: building maps and settlement maps are one project in one repository | reference: nothing holds it and no result is wrong by it, so it is no decision | `l7r/diagram/CLAUDE.md`, a sentence in place of the row that points here (line 47); "one package" is dropped | moved: the opening line of `l7r/diagram/CLAUDE.md`; the row that pointed here is gone |
| 24-41 | the first finding: what the two share, re-checked in October [mode] | dead: it names `compound.py`, `citybudget.py`, `check_village`, `l7r/diagram/labels/` and `pipeline/`, all gone; each `Cargo.toml` states what is shared today | none | deleted, dead |
| 42-46 | the second finding: the documents are split already [mode] | dead: this feature dissolves the documents it names | none | deleted, dead |
| 47-53 | the third finding: a second project would carry this one's process [mode] | dead: building maps are a crate of their own already (`rust/mode_a/`) with no process of their own | none | deleted, dead |
| 54-57 | what a new building type adds: a declaration, a program, checks, a pool folder, reviews | reference | NEW TYPE, which has each of them already: kept once | in place already: `docs/guidance/maps/buildings/part-8.md`, "Adding a building type", steps 2 to 5, which T65 moves to NEW TYPE |
| 58-63 | on from it: every new building type is also a thing a settlement map may draw, and its sheet then follows that map | reference | NEW TYPE, beside step 5 | moved: the end of step 5 of the same list, so T65 moves it with the step. "Building count is not the trigger" went with the dead prediction |
| 64-71 | the prediction: a generator of building plans would be the sign to split [mode] | dead: it has come to pass, `rust/mode_a/src/compound/` | none | deleted, dead |
| 72-79 | how to split the code when that comes, by namespace package | dead: the same | none | deleted, dead |
| 80-84 | the names chosen for the parts [mode] [GM: his words of 2026-12-22, about 10:37, in `request/01-2026-12-22-about-9-49-am-eastern-opening.md`, are for building maps and settlement maps; the renames are T57's and T62's] | dead: overtaken | none | deleted, dead |
