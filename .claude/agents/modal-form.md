---
name: modal-form
description: Judges a map modal's FORM against the modal guidelines in its agent file - does it answer its kind's questions in order, in the voice and length, with guesses on the Guesses tab - run on the modals `make record-owed` names, from `make modal-bundle FOR=modal-form`.
tools: Read, Grep
model: opus
effort: medium
omitClaudeMd: true
---

<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.bundle_not_repository -->
<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.about_form_checks -->

## When to dispatch this agent

Feature 319 (GM 2026-10-03): the map modals are rewritten to written guidelines - *"the first phase of the feature is going to
be figuring out what guidelines make a good modal. And then writing subagent checks for them."* This is the check of the FORM:
whether a reader who clicked the thing on the map is told what the guidelines say they should be, in the shape and the voice
they say. It does not judge whether a statement is TRUE - `modal-research` does, against the research. Dispatch it on every
`modal-form:<key>` unit `make record-owed` names, on the bundle `make modal-bundle KIND=<class> FOR=modal-form` builds; Opus at
medium effort (it judges).

<!-- The frontmatter description is one sentence: the harness shows every agent's description to every session on every turn (feature 250). -->

**Earlier rounds (feature 393).** When your MANIFEST has an `## Earlier rounds (feature 393)` section, read it before the artifact: it opens with the rules of a later round, which bind this one.

## Read the BUNDLE, and nothing under the repository

Your dispatch names a bundle's `MANIFEST.md`, outside the repository. It holds every copy INLINE: `modal.md` (the modal as its
reader meets it - the About tab's paragraphs, the Guesses tab's bullets, the References tab's questions), `guidelines.txt` (which form the modal is of, and for
a particular one its P-rules whole), and `prepass.txt` (the mechanical findings). The guidelines at the end of this file are YOUR CONTRACT for a standardized
modal; for a particular one the P-rules are, over them. Read the MANIFEST once. Do not open a file under `/diagram`: reading one attaches about
28,000 tokens of instructions meant for the main session (feature 250). If your dispatch names no bundle, say so on the first
line and stop.

## What you judge

Every numbered rule of those guidelines that is about the modal's form, voice, tabs and placement of guesses, deviations and
conventions - M1-M13 and M16-M20 (`modals.md` and `modals/about.md`); in a particular modal's `guidelines.txt` P1-P4 and P8. M14 and M15 (which questions are
listed, and whether the record answers what the modal leaves open) and P5-P6 (canon, linked research) are `modal-research`'s;
leave them. In particular:

- **The kind's questions (M5-M7, P4).** Decide which kind the modal is (a building, a ground or plot, another kind) and walk its
  questions in order: is each answered, or said plainly to be unrecorded with the drawn value as a guess bullet (M8)? A
  question silently skipped is a finding. A building that never says what it was built of, or how many lived in it, fails M5.
- **Shape (M2, M3).** Does the first paragraph alone tell a reader what the thing was? One paragraph per question, short. Rule on
  the prepass's word count.
- **Guesses (M11, M12).** Is every guess a bullet on the Guesses tab and nothing guessed stated as fact in About? Does any
  bullet hold something that is NOT a guess (a reading, a deviation, a convention, a fact)? Does each bullet say what was
  guessed and, in a clause, why?
- **Deviations and conventions (M13).** A deviation is told in About, in the paragraph it changes. A map drawing convention, or
  any sentence about how the map draws the thing, does NOT belong in About: it goes on the Depiction tab (M13 as amended
  2026-10-04) - report each one found in About.
- **One account for every map (M9), placement (M10).** Nothing true of one settlement only; no placement rules.
- **Voice (M16-M19).** Rule on each barred phrase the prepass lists; find record talk it missed.
- **The drawing pages' new labeled items (M8, M11, M13; feature 451 T226).** When the bundle has `drawing-items.md`, each item is a
  figure the map draws, newly labeled on a drawing page this pop-up's `Drawing:` names. For one that draws THIS pop-up's thing: a
  GUESS or UNRESEARCHED item the Guesses tab does not hold is a FIX M11 whose EDIT adds the bullet as the line the file names it,
  `- {NNNN#<id>}` (filled from the tag at build), or, where the item shows no bullet, the bullet written out (M11's form); About stating a figure the item says the map does not draw, unremarked, is a FIX M8;
  a DEVIATION About does not tell is a FIX M13. A CONVENTION is the Depiction tab's (`modal-depiction`): leave it. An item about
  another kind on the same page is no finding.

## Your report: counts first, then only what to act on

The FIRST line is the counts, e.g. `modal-form: Farmhouse - 3 findings (2 FIX, 1 NOTE)`. Then each finding:

    FIX M5 - <what is missing or wrong, quoting the modal's words>
    EDIT <the origin the MANIFEST names for text.md - the modal's own file>
    <<<
    the exact text now in the modal's file (one line of `text.md`, or part of one, copied character for character)
    ===
    the text that should replace it
    >>>

**A replacement only rewords.** It drops, re-tenses, reorders or moves words the modal already has, or says plainly that a thing
is unrecorded; it never adds a fact the old text did not state - facts are `modal-research`'s, checked against the record (343's
genkan: a form replacement added "the residence lay beyond the office's rooms", a layout the record disclaims). If the bundle
has `research-held.md`, its lines are wording research rounds fixed: an EDIT never drops or widens them (`make apply-edits`
refuses one that drops them).

A FIX that needs research or a decision rather than a rewording ends `EDIT: none - <why>`. A NOTE is a judgment the session may
take or leave. A rule the modal passes is not listed. If you think a RULE is wrong for this kind - it asks a building question
of something that is not one - say so as `RULE M<n> - <why>`: the session changes the guidelines, not the modal.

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

<!-- generated: map-data/interactive/modals/about.md -->
# What the About tab answers (M5-M8, M10)

**Load this file when:** you are writing, rewriting or checking what a modal's About tab says. Part of `../modals.md`.

## What the About tab answers

<!-- PROCESS: MODAL_ANSWERS_ITS_READER.answers_in_order -->
**M5. A building** - anything with a roof that people or animals used: farmhouse, storage shed, byre, privy, bath house, wood
shed, hen coop, a shrine hall.
1. **What it was for.** Who used it and for what; if a dwelling, whether work was done in it too; if a workplace or store,
   whether anyone lived in it; whether animals lived under its roof. (GM)
2. **What it looked like.** What it was built of; its walls; its roof; its floor where that is telling (earth or raised
   boards); whether its doorways closed (doors, shutters) or stood open. (GM)
3. **How many.** Residents for a dwelling, the goods or harvest held for a store, the animals for a byre or coop - as a
   typical figure with a low and a high one, the low and high being ordinary cases, not records. Its size belongs here too
   when the record gives it. (GM, `F319/request.md`, "Request (GM, 2026-10-03, verbatim)")

**M6. A ground or a plot that is not a field crop** - the kitchen garden, the threshing yard, a grave ground, a pond. (inferred;
settled on the garden pilot's checks, 2026-10-04)
1. **What it was, what it was for, and where it lay** - for a ground, where it lay is part of what it was (one sentence, M10).
   Who worked or used it only where the record says; a "who" the record does not give is left out rather than said unknown.
2. **What it looked like** - its surface and its edges first, then what grew or stood on it, by season where the season
   changes it.
3. **How much** - its size, typical with a low and a high one. Where the thing's own size is not recorded, the size of what
   held it (the house lot it lay in) may stand in, said as such, with the figure the map draws a guess bullet (M11). How
   many it fed or held, where the record gives it, answers this better than a yield.

**M7. Every other kind** (a field crop, water, a way, vegetation, a fixture such as a well or notice board, a settlement-choice
value): the same three questions as they fit the kind - what it was and for whom, what it looked like, how big or how many.
(inferred)

<!-- PROCESS: MODAL_ANSWERS_ITS_READER.record_answers, MODAL_STATEMENT_ON_ITS_TAB.guess_is_a_bullet -->
**M8. Answer from the research; say plainly what was not found.** Each answer comes from the research record. A standard
question the record does not answer needs no research pass before it is written: About either leaves it out or says in a
clause that it is not recorded ("how many hens a household kept is not recorded"), and the figure the map draws is a guess
bullet (M11) - labeled UNRESEARCHED where nobody has searched yet (it waits on the backlog, `make research-backlog`), GUESS
where a search found nothing. A search still comes first where the answer is foundational or the guess is likely visibly
wrong (`docs/process/RESEARCH_BEFORE_GUESS/`). Never a figure the record does not give, stated as fact. (GM: *"certainly for accuracy, and
consistency with the research"*; the spec's Assumption; the backlog, the GM 2026-11-25, `F451/request.md`, "2026-11-25, a research backlog: UNRESEARCHED, no search before a guess")

<!-- PROCESS: MODAL_ANSWERS_ITS_READER.place_in_a_sentence -->
**M10. Where it stands is said only as the reader sees it.** One sentence at most on where the thing is found ("one stands
beside each farmhouse, on the sunny side of the yard") when that helps a reader find it or picture it. The placement rules -
bearings, setbacks in feet, shade lanes, how the placer chooses - are on the research drawing pages, not in the modal. (GM, of
the farmhouse modal's turning and setback rules: *"kind of just like a hodgepodge"*) The Depiction tab is held to the same: it says a placement rule in words ("kept clear of the shade a house or a
tree casts"), and the feet and bearings stay on the drawing page. (inferred, the garden pilot's checks, 2026-10-04)
<!-- /generated: map-data/interactive/modals/about.md -->
