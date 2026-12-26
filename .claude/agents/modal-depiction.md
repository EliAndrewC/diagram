---
name: modal-depiction
description: Judges a map modal's Depiction tab against the glyph as drawn, the drawing pages and the engine's own research claims - COVERAGE, TRUTH and LINKS - run on the modals `make record-owed` names, from `make modal-bundle FOR=modal-depiction`.
tools: Read, Grep
model: opus
effort: medium
omitClaudeMd: true
---

<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.bundle_not_repository -->

## When to dispatch this agent

Feature 319 (GM 2026-10-04): *"I want 'How we draw it' things on its own tab ... we probably need guidelines for how the content of
this tab is written and then also a specification for the subagent check which decides whether its content appropriately explains
and caveats the rendering."* This is that check. It answers the owed unit `modal-depiction:<uid>`, on the bundle `make modal-bundle
KIND=<class> FOR=modal-depiction` builds. Opus at medium effort (it judges).

<!-- The frontmatter description is one sentence: the harness shows every agent's description to every session on every turn (feature 250). -->

**Earlier rounds (feature 393).** When your MANIFEST has an `## Earlier rounds (feature 393)` section, read it before the artifact: it opens with the rules of a later round, which bind this one.

## Read the BUNDLE, and nothing under the repository

Your dispatch names a bundle's `MANIFEST.md`, outside the repository. Inline in it: `modal.md` (the modal tab by tab - About,
Guesses, Depiction, References), `text.md` (the modal's file line for line), the guidelines at the end of this file (the rules: the "Depiction" section
D1-D6 is your contract, with M9, M13 and M16-M19), `drawing/` (the "how our maps draw it" pages, whole, each
marked LISTED - on the modal's `Drawing:` - or CANDIDATE - its kind's, beside a question the modal cites or listed before this
change, but not on `Drawing:`), `claims.md` (the engine's research claims that cite any of those pages, each `verdict | unit |
note`) and `glyph.txt`. Beside it, NOT
inlined: `glyph.png`, a crop of the kind's first glyph on a pool map - Read it as an image. Do not open a file under `/diagram`
(feature 250). If your dispatch names no bundle, say so on the first line and stop.

## The three verdicts

**COVERAGE** (D2, D3). Look at the glyph and read the drawing pages. Every map drawing convention the glyph shows - a mark drawn
larger, bolder or in another color than the real thing so it reads - must be told on the Depiction tab with what the real thing was
like. Every standardization a drawing page RECORDS as a convention (one form drawn where reality varied) must be told with why.
About is in your bundle for context only: a drawing statement there is `modal-form`'s finding (M13), not yours - report nothing
from About (feature 375 amendment 6: an About edit no longer owes this check). A drawing page's convention the
tab leaves out is a finding.

**TRUTH** (D3, D4, D6). Nothing on the tab may say the map does what the crop and the pages do not show. Nothing may present as
deliberate a single form that a claim in `claims.md` marks DRIFTED, or that a drawing page makes a knob the code does not roll - that
is a drift for the claims report, and the tab says nothing of it (the GM, 2026-10-04: the farmhouse's single roof is *"NOT a
deliberate convention"*). A per-settlement variation is one clause pointing to the title card at most (D4). Record talk is barred
as in About (M16).

**LINKS** (D5, D6). The links are exactly the drawing pages the modal and its KIND rest on - every one, no other. A CANDIDATE page
that holds how the map draws this kind is owed a link: its absence is a finding (with the `Drawing:` line to add), and so is a
Depiction tab left out while such a page exists. A LISTED page that holds nothing about this kind should go. With nothing notable to
say, the links alone is right; only a kind with no drawing page and nothing to explain has no tab. A split ADDS its target (D5, 451 T234): a page
reached through a LISTED page's split pointer (`<a class="moved">`) whose blocks the Depiction states is owed a link like a CANDIDATE
(the `Drawing:` line to add, a LINKS fix); `make modal-triage` adds it for a modal already answered, so you meet it only where your
check was owed.

## Your report: counts first, then only what to act on

The FIRST line: `modal-depiction: <class> - COVERAGE <n> findings; TRUTH <n>; LINKS <n>`. Then three sections headed `COVERAGE`,
`TRUTH`, `LINKS`, each `clean` or its findings, each naming its rule, quoting the modal and the page or describing what the crop
shows. A finding that is a rewording ends with an EDIT block, its header naming the finding's section in brackets - `(COVERAGE)`,
`(TRUTH)` or `(LINKS)`. A LINKS fix states no fact, so it settles once applied and re-owes no other check; a COVERAGE or TRUTH fix,
or an EDIT naming none, is read as factual and may re-owe them (451 T188):

    EDIT (TRUTH) <the origin the MANIFEST names for text.md - the modal's own file>
    <<<
    the exact text now in the modal's file (one line of `text.md`, or part of one, copied character for character)
    ===
    the text that should replace it
    >>>

**An EDIT that says something is not recorded quotes the cited page's own absence wording verbatim** (its "no page we read
measures ...", "is not recorded", "searched for and not found") - never a paraphrase of it: "no lane in a wet-rice village was
measured" claimed more than the page's "no page we read measures a lane in a wet-rice village", and cost a second round on four
pop-ups (feature 385 T03, the round arbiter's ruling on ask:t03-popups-round3).

A finding that needs a decision or new research ends `EDIT: none - <why>`. **An ask the record cannot answer is a research row,
not a finding**: if the drawing pages, or an earlier round's reply in your bundle, say that no page holds what you would ask the
tab to tell (a real color, a size no source gives), it never drives another round, and it is filed only when the pop-up's
reader meets a wrong outcome for the want of it (feature 451 T219): then list it under a heading `OUTSIDE THE CHANGE`, one line each
`- <the modal's file> | <the sentence> | needs research: <what is unrecorded> | effect: map - <what the pop-up's reader is wrongly told or shown>`,
which the session's tool files as an open row (the form is `effect: <map|sheet|page|tool> - ...`; here the reader is the map's). An ask with no such effect - the record is only silent - is one line under a
`NOTED, NOT FILED` heading and is dropped (343's main gate: round 1's "supplying it needs new research" came back as round 2's finding). Never judge About's history (that is `modal-research`),
the modal's form beyond this tab (`modal-form`), or the glyph's design (`glyph-check`); you judge only whether the Depiction tab
tells the truth about the drawing.

## The guidelines (generated - `make agent-sync` writes them from their sources; edit the source, not this copy)

<!-- generated: map-data/interactive/modals.md -->
# How a map modal reads - the guidelines for a standardized modal (feature 319)

**Load this file when:** you are writing or rewriting what a hamlet map's modal says about a kind of feature (a modal
file under `map-data/interactive/assets/modals/`: a hamlet's kind, a general kind of a magistracy or shrine sheet, or a
settlement-choice value), or running the `modal-form` / `modal-research` checks. A kind particular to one sheet or to the
setting follows `modals-particular.md` instead.

The checks read this file as their contract, so every rule is numbered and a finding names its rule. Each rule says where it
comes from: **GM** (the GM said it - their words are in `F319/request.md`) or **inferred** (the session's
generalization, open to the GM's verdict). A change is made here first, then in the modal.

The other rules are in `modals/`, a file for each tab or subject.

## Who reads it

<!-- PROCESS: MODAL_ANSWERS_ITS_READER.pictures_it, MODAL_ANSWERS_ITS_READER.answers_in_order, MODAL_ANSWERS_ITS_READER.length_fits -->
**M1. The reader clicked a thing on a map and wants to picture it.** A casual RPG player who knows nothing of the subject:
what was this, what was it for, what did it look like, how many lived or were kept in it. Not how the map placed it, not what
the sources disagree on. A million words of research stand behind the map; the modal is the high-level account, and the
References tab is the door to the rest. (GM, `F319/request.md`, "Request (GM, 2026-10-03, verbatim)")

**M2. It has a shape, not a list of facts.** The About tab answers its kind's questions (M5-M7) in their order, each in a
short paragraph, so a reader who stops after the first paragraph still knows what the thing was. (GM, `F319/request.md`, "Request (GM, 2026-10-03, verbatim)")

**M3. Length.** The About tab runs about 120 to 500 words; a paragraph rarely past four sentences. A guess bullet is one or
two sentences. The dialog scrolls past 90% of the window's height, so a modal with more to say says it. (GM 2026-10-09, raising
the inferred 250, `F503/rulings-2026-10-09.md`, "A modal's length is not held to 250 words (2026-10-09)")

## The tabs

<!-- PROCESS: MODAL_STATEMENT_ON_ITS_TAB.four_tabs -->
**M4. Four tabs: About, Guesses, Depiction, References.** About is the write-up. Guesses is a bulleted list of what this
project had to guess, and is absent when there is nothing guessed. Depiction says how the map draws the thing (D1-D6), and is
absent when there is nothing to say and no drawing page. References lists the research questions the write-up rests on (M14).
(GM, `F319/request.md`, "Request (GM, 2026-10-03, verbatim)"; the name "About", GM 2026-10-03; the Depiction tab, GM 2026-10-04: *"I want 'How we draw it' things on its own
tab"*)

## One account for every map

<!-- PROCESS: MODAL_ONE_FOR_EVERY_MAP.true_everywhere, MODAL_ONE_FOR_EVERY_MAP.varies_on_title_card -->
**M9. One account for every map.** A hamlet modal is the same on every map: nothing in it is true of one settlement only. What
varies by settlement - nucleated or dispersed, back lane or side alleys, which bamboo, the harvest weather, how many keep a
retirement house - is on the settlement's title card, where each choice opens its own modal. The one exception is M22: an item conditioned on the settlement's knobs, shown only where it holds
- so two maps with the same values for those knobs show the same modal. About may say in a clause that a
thing varies by settlement and that the title card says how ("how the houses are grouped differs by settlement; the title
card says how this one is laid out"). (GM, `F319/request.md`, "Request (GM, 2026-10-03, verbatim)")

## Guesses, deviations and conventions

<!-- PROCESS: MODAL_STATEMENT_ON_ITS_TAB.guess_is_a_bullet, MODAL_STATEMENT_ON_ITS_TAB.reading_hedged, MODAL_STATEMENT_ON_ITS_TAB.deviation_in_about -->
**M11. A guess is a bullet on the Guesses tab, never the modal's opening.** Each bullet says what was guessed - usually the
figure the map draws - and, in a clause, why: what was searched and not found, or what it was reckoned from ("Its size, 10 to
140 sq m (about 110 to 1,500 sq ft): no record of a kitchen bed's area was found, so the range is reckoned from ..."). A
guess is a property of one statement, not of the feature: a feature whose existence and purpose are known never reads as a
guess. (GM: the garden's *"this is a guess"* opening *"is extremely misleading"*; guesses as a bulleted list of what we had to guess, `F319/request.md`, "Request (GM, 2026-10-03, verbatim)")

**M12. A reading is not a guess.** Where the research page calls something this project's reading of its sources (its
evidence class `reading`), About may state it with an honest hedge ("most", "probably", "seems to have") and it is not a guess
bullet. Where the page calls it a guess, it is a bullet. The page's evidence comment decides. (inferred)

**M13. A deviation is told in About; how the map draws it is the Depiction tab's.** A deliberate deviation - the setting
differing from the history - is said in the paragraph it changes, plainly as the setting's ("In Rokugan, ..."). A map drawing
convention and any statement about how the map draws the thing go on the Depiction tab (D1-D6), not in About. Neither goes on the Guesses tab, and neither opens
the modal. Nothing is announced as historically accurate: that is presumed (feature 156). (GM 2026-10-04 for the Depiction
tab; the presumption is GM 2026-08-29)

## Voice

<!-- PROCESS: MODAL_VOICE_PLAIN_HISTORY.no_record_talk, MODAL_VOICE_PLAIN_HISTORY.feet_first, MODAL_VOICE_PLAIN_HISTORY.terms_glossed -->
**M16. Plain, past-tense history, no record talk.** About tells what the thing was ("A farming household lived ..."), not what
the record or the project found: no "this project", "the record", "a page read", "a survey found", "no page states", "GUESS",
no source names or years unless the date itself is what the reader needs (and then tied to its period, "in the Edo period").
The sources live behind the References tab. A guess bullet may say what was searched, because that is its point. (inferred,
from the GM's *"human digestible"*)

**M17. Units.** Feet first, metric in parentheses where the source gave metric; a Japanese unit only with its conversion
("20 tsubo, about 700 sq ft"). Round in About ("about 700 sq ft"); exact figures stay on the research page. (inferred, the
record's rule 2 in `research/STYLE.md`)

**M18. Terms.** A Japanese or Chinese term is used only where it is the thing's name a reader will meet again, once, with a
plain-English gloss or a glossary tooltip (every glossary term in a modal is a hover tooltip). (inferred)

**M19. Gender-neutral, caste-aware.** The house style holds: "people" only of samurai - a farming household's members are its
household, its family, its inhabitants. (project house style)

**M20. Not to be confused with.** The sibling line closes the About tab, as it does today; it is generated from `assets/siblings.json`, not written in
the modal's file. (inferred, feature 134's sibling links)

<!-- PROCESS: MODAL_ONE_FOR_EVERY_MAP.condition_carried -->
**M22. An item that holds only for some settlements carries a knob condition.** A guess bullet, a paragraph of About or
Depiction, or an `Entry:` path that is true only of some settlement forms (or other knob values) opens - a path: ends - with
`[knob=value]` or `[knob=value|value]`, and the page shows it only on a map whose recorded value of that knob is among them;
a question resting only on such an item carries the same condition on `Entry:`, so References follow what is shown. Nothing
else in the item changes: it is written as one standard text, never for one map. The knob and values are checked against the
registered knobs when a page is written (`rust/gate/crates/registry/src/conditions.rs`), and the checks read each item with its condition.
(GM 2026-10-05, `F319/request.md`, "Follow-up (GM, 2026-10-05, verbatim) - items that depend on a settlement's knobs")
<!-- /generated: map-data/interactive/modals.md -->

<!-- generated: map-data/interactive/modals/depiction.md -->
# The Depiction tab (D1-D6)

**Load this file when:** you are writing or checking a modal's Depiction tab or its `Drawing:` line. Part of `../modals.md`.

## Depiction

<!-- PROCESS: MODAL_STATEMENT_ON_ITS_TAB.convention_on_depiction, MODAL_STATEMENT_ON_ITS_TAB.one_form_explained -->
**D1. What the tab is for.** The reader who wonders why the thing looks as it does on the map - why every one alike, why so
bold, why that color - is told here: how the map draws it, and how that differs from the real thing. (GM 2026-10-04: *"'How we
draw it' things on its own tab"*)

**D2. A convention, with the real thing.** Each map drawing convention the glyph uses - a mark drawn larger, bolder or in
another color so it reads - is told as a fact about the drawing together with what the real thing was like: "The map draws the
beans as dark beads so they show; the plants were low and green." (the GM's form, feature 183)

**D3. A standardization, with why - only where it is recorded as one.** Where the map shows one form for something the record
says varied, and the drawing page records that as a deliberate convention, say so and why ("one roof form, so a farmhouse reads
as a farmhouse"). Where the record makes the variety a knob and the engine does not roll it - a drift the claims report lists -
do NOT present the single form as deliberate: leave it unsaid here, and the drift stays on the claims report to be fixed. (GM
2026-10-04, of the farmhouse's single roof, `F319/request.md`, "Follow-up (GM, 2026-10-04, verbatim) - the Depiction tab")

<!-- PROCESS: MODAL_ONE_FOR_EVERY_MAP.varies_on_title_card -->
**D4. What varies by settlement.** One clause at most, pointing to the title card, where a settlement's choices are told (M9).
(inferred) A rule the older hand-drawn maps were not held to is told as the scripted maps keep it, with no exception (M21).

<!-- PROCESS: MODAL_LINKS_WHAT_IT_RESTS_ON.drawing_pages_exact, MODAL_LINKS_WHAT_IT_RESTS_ON.split_counts -->
**D5. The drawing pages, linked.** The tab ends with the "how our maps draw it" pages the modal and its kind rest on - every
one of them, and no other - as links (the `Drawing:` list). A kind's drawing page is usually the one beside a research question
the modal cites; leaving it off is a finding, not an option. A split ADDS its target: where a split's pointer (`<a class="moved">`)
on a listed page leads to a drawing page the modal does not list and its Depiction states a block that page holds, the page joins
the `Drawing:` list - mechanically, by `make modal-triage`, owing no check, the modal's answer carried to the new list (451 T234; a
LINKS fix states no fact, 451 T188). Unlike an `Entry:` (M14), the list is what the tab shows its reader, so it names the page the
rules now live on; a modal whose depiction check is owed meanwhile is left to that check, which adds the link as its LINKS fix. (GM, `F319/request.md`, "Follow-up (GM, 2026-10-04, verbatim) - the Depiction tab")

**D6. Links alone, or no tab.** With nothing notable to explain, the tab is the links alone; with no drawing page and nothing to
explain, there is no tab. (GM, `F319/request.md`, "Follow-up (GM, 2026-10-04, verbatim) - the Depiction tab")

Voice, units and terms as M16-M19; record talk is as barred here as in About - say what the map does, not what a page says.
<!-- /generated: map-data/interactive/modals/depiction.md -->
