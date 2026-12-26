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
