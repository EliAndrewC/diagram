# research/ - the historical record: its index and its rules

This file loads with every research file a session reads, so each rule is short here; the documents below hold the rules in full.
Why each is the rule is in the process decision that its `PROCESS:` line names, under `docs/process/`.

| when you | load |
|---|---|
| write a footnote or a registry entry, or label a finding | [`citing.md`](citing.md) |
| write or edit a question, edit a registry entry, split a question over its size, build a check's bundle, read a source page, meet a blocked, banned or uncited source | [`editing-the-record.md`](editing-the-record.md) |
| write or restyle a section | [`STYLE.md`](STYLE.md) |
| need a source only the GM can fetch, archive a cited URL, or the GM says "ingest" or "sync" | [`downloads.md`](downloads.md) |
| push a change to the record: which checks it owes and how to record an answer | [`record-checks.md`](record-checks.md) |
| choose or judge a source's tags | [`source-tags.md`](source-tags.md), derived by `make source-tags-contract` |
| add or change a rule of citation, or rename a tool that holds one: its row names what holds it, and a new rule gets its row in the same change | [`citation-rules.md`](citation-rules.md) |
| meet a question no rule here settles: when a guess may be recorded, how a finding of two forms becomes a knob, which country a map follows | the process decisions `RESEARCH_BEFORE_GUESS`, `ATTESTED_FORMS_ROLLED` and `CHINA_FIRST_THEN_JAPAN`, in `docs/process/` |
| work a money request (a GitHub issue from gm-assistant's money skill) | [`money-requests.md`](money-requests.md) |

`language.md` is about the engine (why its rebuilt phases are Rust), not about the record.

## Where things are

| what you want | where it is |
|---|---|
| a question's research | `questions/NNNN-<heading id>.html`; its notes beside it in `.notes.html`, their originals in `.originals.html` |
| how our maps draw it | the same stem's `.drawing.html`, with `.drawing.notes.html` and `.drawing.originals.html` |
| a question's tags | the comment under its heading, `<!-- tags: subject=a,b; setting=countryside,town; level=detail -->`; the values are in `tags.json` |
| the sections and their order | `contents.json`: a section takes questions by a rule over their tags |
| a cited source's registry entry | `sources/010-works-cited/<range>/NNNN-<key>.html`, the range its number's ten thousand (`20000`); one read, kept and not cited, `sources/040-uncited-works/` |
| a source's tags, and how lists of works are grouped | `source-tags.json`, `source-sections.json` |
| two sections a reader could confuse | `confusables.json` |
| the copy of a cited page | its row in `archive/`; the copy itself is in a private repository (`downloads.md`) |
| the download list | `to-download/`, its `part-NNN.md` files read in order |
| a glossary term | `map-data/interactive/assets/glossary/<range>/NNNN-<term>.json`, filed the same way; `research/assets/glossary-variants.txt` maps a word to its term |
| how a record page looks and behaves | `research/assets/`: `record.css`, `record.js`, `site.css`, `site.js`, `theme.js`; hover a reference and its note appears beside it |
| the money conversions | `research/assets/money-conversions.json`, copied from gm-assistant by `make money-conversions`; `money-eras-awaiting.json` beside it, the eras it still lacks |
| the page a reader opens | `site/`, built by `make record`: never committed, never edited |

- `NNNN` is a question's identity, never its order. Find one by `ls research/questions/*-<words>*` or a grep over
  `research/questions/`.
- Never print whole: a listing of `sources/010-works-cited/`, or `source-attempts.jsonl`, `not-kept.jsonl`, `confusables.json`
  and `research/assets/glossary-variants.txt`. Grep them.
<!-- PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.source_named -->
<!-- PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.retired_refused -->
- A pointer to a question names its FILE, `research/questions/NNNN-<heading id>[.drawing].html`, and to a section
  `research/contents.json#<section id>`. An older form is refused, the new one named from `moved-303.json`.

## Editing

<!-- PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.anchor_stable -->
- Edit the question's file, then `make record` (`CHECK=1` writes nothing and names every refusal). A new question or registry
  entry is `make reserve`; a renamed heading is `make fragment-move`, which mends every pointer to it; a regrouping is an edit to
  `contents.json` alone.
<!-- PROCESS: RECORD_BUILT_FROM_FRAGMENTS.built_not_edited, RECORD_BUILT_FROM_FRAGMENTS.prefix_reserved -->
<!-- PROCESS: RECORD_PLACED_BY_TAGS.regrouped_in_one_file -->
<!-- PROCESS: RESEARCH_SESSION_LOAD_CAPPED.four_questions, RESEARCH_SESSION_LOAD_CAPPED.ten_keys -->
- A write session takes at most four questions and ten new registry keys.
- Every page is read through `make source-pages ... SOUGHT="..."`, its outcome recorded with `make source-outcome`.
- A question's prose, its HTML comments counted, stays under 20,000 bytes (`make question-sizes`). One over it is split by its
  topics, never trimmed: no size edit drops a number, a label, a qualifier, a quoted passage or a name.
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.bundle_not_repository -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.words_compared -->
- A check reads a bundle (`make check-bundle`), never the repository, and runs only on what `make record-owed` names.

## Who the record is for

A casual RPG enthusiast who clicked through from a map, not the next session.

- The title names the topic in plain English; the question that prompted it appears nowhere.
- A term the reader would not know is a glossary tooltip, never wrapped by hand.
- Anything for a session is an HTML comment: a feature, a task, a make target, an engine name, a search's date and terms, a GM
  ruling and the file that holds its words. The visible text tells a decision as the project's choice.
- No history of the document in the document: a changed finding is rewritten, and git holds the old wording.
<!-- PROCESS: RECORD_ONE_HOME_PER_TOPIC.specification_marked, RECORD_ONE_HOME_PER_TOPIC.not_written_twice -->
- How the maps draw a thing goes on the drawing page, in real feet, with the rule the map follows. A rule the engine's code
  already states with its reasoning is not written again.
- A subject a reader would not think to ask about opens with a `<p class="intro">` saying why it is here.

## What a claim owes

<!-- PROCESS: RENDERING_DECISION_LABELED.five_classes, RESEARCH_BEFORE_GUESS.unresearched_allowed -->
**One of five labels**, the same word in the entry, the code and the map's notes: accurate; deviation (the setting differs from
history); convention (a mark drawn at another size or color so the map reads); guess (searched for, the record silent: it owes an
absence note); unresearched (not yet searched: it owes no note until `make research-backlog` reaches it).

**A reference QUOTES what it rests on**: each assertion has a footnote, in one of three forms (`<li data-note="<key>">` in the page's
`.notes.html`):

- CITATION, `<a href="https://..."><code>key</code></a> - 「passage」`: the passage verbatim, the link a public page where it can
  be read - never a paywall, a login, an abstract page or a search summary. A foreign passage is given in English,
  `「English」 (translated; original: 「原文」)`.
- ABSENCE, `no publicly readable source<!-- searched YYYY-MM-DD: what was tried -->` and then what the search found. It supports a
  stated silence or a guess of ours, never what a page we could not read is said to hold.
- GROUNDS, `no source is owed: <reason>`, the reason one of `measured on our own maps`, `the record's own silence`, `follows from
  the definitions`, `physical necessity`, `a drawing convention`, `this project's decision`. Never for how a place was built,
  farmed, governed or lived in.

The one exception: the GM's own campaign notes are canon. Their `l7r-*` keys keep the link to their registry entry, which cites the
notes on GitHub.

<!-- PROCESS: SOURCE_JUDGED_BEFORE_USE.judged_first, SOURCE_JUDGED_BEFORE_USE.explained_once -->
**A source** has a registry entry saying what the work is and why it applies, with its limits, and is judged by the
`source-applicability` agent before its numbers or details reach a map or a rule. Search the registry by URL before making a new
key. Nothing is quoted from memory, and nothing links to a URL nobody fetched.

## Comparative money sources

<!-- PROCESS: MONEY_SOURCES_ONLY_COMPARED.never_sets_value, MONEY_SOURCES_ONLY_COMPARED.money_questions_only -->
A European source never shapes a map. The one use for another society's money (a Regency household's wages, say) is a yardstick for
players: the source is tagged `comparative`, cited only by a question tagged `subject=comparative,money`, never for a koku's value,
a Rokugani price or anything on a map, and not sought unless the GM asks for it or approves it.

## When findings change

<!-- PROCESS: MAPS_FOLLOW_RESEARCH_UNASKED.research_followed, MAPS_FOLLOW_RESEARCH_UNASKED.firm_decision_stands -->
Where the research shows a place otherwise than a map draws it, the map is changed, unasked. Only a firm decision to the contrary, a
labeled deviation or a ruling of the GM's, goes to the GM.

<!-- PROCESS: RESEARCH_CLAIMS_CHECKED.closes_checked -->
A feature that changes a question's findings also checks the code that rests on them: `make impl-check F=<n>` lists what is owed, and
the feature does not close until it reports nothing missing. A claim that misstates code behaving rightly is restated; the code
is not changed to fit it.
