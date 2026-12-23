# What the documents' CLAUDE.md sweep moves (503 T02), for T79 to place

Every passage below stood in `research/CLAUDE.md` and is quoted whole, as it stood at `8f96625b26`; the sweep left a short form of each
rule there. The other seven files lost nothing that is not said elsewhere (`documents.md`).

**How to place one**: put it in the document named, corrected as its "Out of date" line says, and leave out what that document already
says. Then write under it where it went. The GM's words are not altered.

**When all are placed** (done, 2026-12-23): in `research/CLAUDE.md`, take out the sentence that sends a reader to this file and add `citing.md` to its
table; and in `research/record-checks.md` re-aim "is in `CLAUDE.md`, "Checking"" to `editing-the-record.md`, where that part went in
feature 383.

The passages are in two parts, for the size bar: 1 to 8 here, 9 to 12 in [`documents-moves-2.md`](documents-moves-2.md).

## 1. Lines 52 to 63

- **Goes to**: `research/record-checks.md`.
- **Out of date in it**: None.
- **Placed**: 2026-12-23, `research/record-checks.md`, whole.

> ## A finding is checked against the code before its feature closes (GM 2026-10-10, feature 378)
>
> A `research record` feature that changes a question's findings has a task, after the research, to look up whether the code conforms. Where code decides
> what the question decides, its `Research:` claim cites the question's findings page (a drawing-page pointer alone is
> not re-owed by a changed finding) - added if missing - and `impl-drift` records the
> verdict (`make claims-owed`, `claims-bundle`, `claims-checked`). Where no code implements it yet, the feature's
> `implementation-check.md` says `- NNNN: no code implements it - <why>; searched: <what>` (only where no code decides it). A DRIFTED verdict is the result the GM asked to see
> in `make claims-report`; it names its fix, `fix: claim` or `fix: code`, and its effect. A claim the code does not literally
> match, where the behavior is fine (nothing a reader of the map would see, no finding contradicted), is fixed by RESTATING THE
> CLAIM, never the code (`docs/process/feature-work/part-2.md`, GM 2026-11-19); a `fix: code` drift is a defect, fixed
> where the feature's spec asks or as that file says. `make impl-check F=<n>` lists what is
> owed, and no feature of this type closes until it reports nothing missing.

## 2. Lines 65 to 78

- **Goes to**: `research/money-requests.md`.
- **Out of date in it**: None. The GM's words also stand in `specs/391-comparative-money-sources/request.md`.
- **Placed**: 2026-12-23, `research/money-requests.md`, whole; its bullet that sent a reader to `CLAUDE.md` now says "below".

> ## Comparative money sources (GM 2026-10-18, feature 391)
>
> The record's sources serve a premodern East Asian setting, and a European source never shapes a map. MONEY is the one
> exception: players know shillings from Austen and Dickens, so another society's wages and prices, converted by the same
> purchasing-power method as a koku, give them a yardstick. The GM: *"not because we will use it to establish the actual
> value of a koku, but because ... that can serve as a useful way for our real-life players to get a sense of what these
> wages were like."*
> - **What it is**: a SOURCE on another society's money (its wages, prices, household budgets) - not a cross-cultural method.
> - **Its limits**: money questions only; never a koku's value, a Rokugani price or wage, or anything on a map; never cited
>   for how a place was built, farmed or lived in; not sought out unless the GM asks for it or approves it.
> - **How it is marked**: the source carries the kind `comparative` (`research/source-tags.json`); a question citing it is
>   tagged `subject=comparative,money` and lives in the "Comparative money" section. `make record` refuses a comparative
>   source cited by any other question; `source-applicability` judges it on its own society's terms.
> - Why, in the GM's words: [`docs/guidance/research/research-record-rules.md`](../docs/guidance/research/research-record-rules.md), under the same heading.

## 3. Lines 80 to 91

- **Goes to**: `research/editing-the-record.md`.
- **Out of date in it**: None.
- **Placed**: 2026-12-23, `research/editing-the-record.md`, whole.

> ## A question has a size (feature 250 D14, GM 2026-09-26)
>
> A question's PROSE stays under 20,000 bytes (`l7r-gate check question-size`; `make quick` fails on one a
> change touched; `make question-sizes` lists all). Its HTML comments count, since a check's bundle reads them (474 T06); its notes and originals do not: they are bounded where they
> are read (`make check-bundle ... FOR=quote-check` splits them into bundles of at most 12,000 bytes, one agent each). One
> over it is split along its topics: a finding stays with the decision it drove; each part is its own question with its
> heading and notes; the joins POINT at each other, never restate each other's evidence; the source page keeps a sentence
> pointing to where the moved section lives, in the one form the triage follows: `<a class="moved" href="NNNN-<slug>.html">`
> (a plain link makes the moved blocks owed as removed, and `check question-size` refuses it). Never trim a claim to fit (451 T184, the GM 2026-11-23: *"no edit to maintain
> entry size should ever be substantive"*): a size edit that drops a number, label, qualifier, quoted passage or name the
> page no longer holds is refused. A page that is one indivisible topic gets its own limit in `research/size-limits.json`,
> only with the `size-exception` check's INDIVISIBLE verdict.

## 4. Lines 93 to 99

- **Goes to**: `research/STYLE.md`, which holds all of it but the last sentence.
- **Out of date in it**: `record/xref.py` is now `rust/gate/crates/research/src/record/xref.rs`. STYLE.md is over the size bar and may not grow: mark this one already there, and correct the same kind of path in its section 7 (`record/absence.py`, now `absence.rs` in that folder).
- **Placed**: 2026-12-23, already in `research/STYLE.md` (sections 1 to 4 and its opening); the last sentence's two facts, which it lacks, went to `research/editing-the-record.md`, the end of "The record is the ONE home per topic". The path in STYLE.md's section 7 corrected, and its "four labels" to five.

> ## How a section reads (GM 2026-09-29, feature 292)
>
> Every section follows [`STYLE.md`](STYLE.md): a TOPIC under a plain-English title, opening with a short account of what
> the thing was and why, then short bullets each led by a bold question or statement; no `Sources:` roster; the GM's
> inciting question nowhere. The **`record-style`** agent judges a restyled section against the guide, after `make
> style-prepass`. How the maps DRAW a thing is its own page, the question's `.drawing.html`; `make record` writes the links
> both ways (`record/xref.py`); its rule of the map may be a `<div class="spec">` holding a list.

## 5. Lines 101 to 113

- **Goes to**: `research/editing-the-record.md`.
- **Out of date in it**: "A heading is the question a reader would ask" was overturned by the GM on 2026-09-29 (STYLE.md, section 1: a title names the topic). Keep the rest.
- **Placed**: 2026-12-23, `research/editing-the-record.md`, its first bullet corrected.

> ## Who the record is for (GM 2026-09-05, feature 180)
>
> The reader is a casual RPG enthusiast at the map, not the next session. They go map -> modal -> "See
> references" (the QUESTIONS we asked) -> the answer on the research page -> the sources. So:
>
> - **A heading is the question a reader would ask from the map**, the answer allowed in the same line. The
>   bookkeeping (date, feature, task) is an HTML comment on the next line, never in the heading.
> - **An anchor is stable**: a renamed heading owes its inbound links - the class entries' `Entry:` tags
>   (`l7r-gate check entry-headings`, `rust/gate/crates/registry/src/headings.rs`, fails the gate on one that resolves to nothing). A section deliberately not
>   written is `research/contents.json#<section> (no dedicated entry - recorded as silent)`.
> - A class's explanation names the entries it was written from; that pointer is all that puts a question on a
>   modal. The pointer is exactly the questions the modal's statements rest on (`docs/guidance/maps/modals/references.md` M14), and
>   `modal-research` checks it both ways and searches the record for a question that answers what the modal leaves open.

## 6. Lines 115 to 124

- **Goes to**: `research/citing.md` (new; T79 makes it, "Load this file when: you write a footnote or a registry entry").
- **Out of date in it**: None.
- **Placed**: 2026-12-23, `research/citing.md`, whole.

> ## Five labels (GM 2026-09-05, feature 183; the fifth GM 2026-11-25, feature 451 T236)
>
> A finding and the modal written from it carry one of five labels: **accurate**, **deviation** (the setting
> differs from the history it is based on), **convention** (a glyph drawn at another size or color so the map
> reads), **guess** (searched for, the record silent: it owes its absence note), **unresearched** (not yet
> searched: a best guess drawn meanwhile, owing no search and no note until the backlog, `make research-backlog`,
> reaches it - the GM: *"unresearched would mean that we know we have not yet checked"*). A convention's modal note
> says so in the GM's form and ends with the real size or color, or says it was searched for and not found. The word
> is the same in the entry, the rule, the code comment and the map's notes; an item tag's `data-label` is
> `UNRESEARCHED`, and a pop-up shows an unresearched item on its Guesses tab as it shows a guess.

## 7. Lines 126 to 134

- **Goes to**: `research/citing.md` (new; T79 makes it, "Load this file when: you write a footnote or a registry entry").
- **Out of date in it**: its last sentence, "No check holds it." In its place: "The site's build refuses a bare key in a note, and one linked to the
  wrong kind of target (`rust/gate/crates/research/src/record/rules.rs`); a work named in prose or by surname and not linked is
  `quote-check`'s to report, as `UNLINKED-NAME`."
- **Placed**: 2026-12-23, `research/citing.md`, its last sentence replaced.

> ## Every reference is a link (GM 2026-09-06, feature 190)
>
> A key is never bare. A document we READ links to the first URL on its registry citation line; one we did not
> read (`SUMMARY-ONLY`, `URL: none`, `unfetched` without `READ`) links to its registry entry. The key is the link
> text. A work named in prose, or by its author's surname at first mention in a section, is linked the same way;
> a read document with no entry gets one first (after searching the registry by URL, percent-decoded, and by the
> whole entry), and nothing links to a URL nobody fetched. A new entry records the URL and its READ date. A `Pointers, not
> read:` item with no entry, a page named only as silent or unreadable, and an unregistered summary-only or withdrawn item
> stay plain; a REGISTERED name is linked whatever label surrounds it. No check holds it.

## 8. Lines 136 to 154

- **Goes to**: `research/citing.md` (new; T79 makes it, "Load this file when: you write a footnote or a registry entry").
- **Out of date in it**: An original is stored as `NNNN-<id>.originals.html`, four digits; "a `SOURCES.html` entry" is a file of `research/sources/`.
- **Placed**: 2026-12-23, `research/citing.md`, corrected.

> ## A reference QUOTES what it rests on (GM 2026-09-06, feature 194)
>
> A footnote per assertion - several a sentence when it asserts several things, two on a sentence resting on two
> sources - and every note quotes the passage it rests on, VERBATIM including the source's own spelling and dashes (the
> house-style guard exempts quoted spans). A foreign passage is quoted in English translation, marked: `「English」
> (translated; original: 「原文」)` - the translation follows house style, the original follows the note. English is presumed
> and this project is presumed the translator (feature 292, GM 2026-09-29: *"we should presume the source is in English
> unless ... stated otherwise ... we should presume that all translations are done by this project unless explicitly stated
> otherwise, which allows us to simply say 'translated'"*): an English passage carries no marker, and only a translation by
> someone else names them (`translated by <who>`), or one that says more than its language keeps its words; the original
> is the checker's anchor, never a second quote. A note quoting several passages joins them with `; ` (a passage that
> introduces others ends with `:` before them); the assembly shows them as a list, nested under the introducing one.
> **The original is stored apart** (feature 292, GM 2026-09-29): write the note the natural way, original inline, and `make
> record` moves each `original: 「...」` run into the question's `NNN-<id>.originals.html` beside its notes, leaving a
> placeholder; the assembly puts it back, and the page shows it collapsed behind a click. No check but `translation-check`
> reads an original (the quote-check meets one only where the script could not match it on the page). The same form holds
> in body prose and in a `SOURCES.html` entry. A section carries no `<p><strong>Sources:</strong> ...</p>` roster;
> its sources are the keys its footnotes cite. Nothing is quoted from
> memory.
