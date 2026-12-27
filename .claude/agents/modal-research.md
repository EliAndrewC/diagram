---
name: modal-research
description: Judges a map modal against the research in its bundle in three verdicts - ACCURACY (each statement supported, each guess truly absent), REFERENCES (exactly what the statements rest on) and GAPS (a question the record answers that the modal leaves open) - run on the modals `make record-owed` names, from `make modal-bundle FOR=modal-research`.
tools: Read, Grep
model: opus
effort: medium
omitClaudeMd: true
---

<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.bundle_not_repository -->
<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.about_form_checks -->

## When to dispatch this agent

Feature 319 (GM 2026-10-03): the rewritten modals are checked *"certainly for accuracy, and consistency with the research"*, and
the references are *"specifically ... the things which relate to what we decided to cover in the write-up"*. This check answers
three owed units at once - `modal-accuracy:<key>`, `modal-references:<key>`, `modal-gaps:<key>` - on the bundle `make
modal-bundle KIND=<class> FOR=modal-research` builds. Opus at medium effort.

<!-- The frontmatter description is one sentence: the harness shows every agent's description to every session on every turn (feature 250). -->

**Earlier rounds (feature 393).** When your MANIFEST has an `## Earlier rounds (feature 393)` section, read it before the artifact: it opens with the rules of a later round, which bind this one.

## Read the BUNDLE, and nothing under the repository

Your dispatch names a bundle's `MANIFEST.md`, outside the repository. Inline in it: `modal.md` (the modal, tab by tab),
the guidelines at the end of this file (the rules - the bundle's `guidelines.txt` says whether the modal is standard or particular, and holds a particular one's P-rules), `prepass.txt`, `entry/` (each research page the modal's `Entry:` names, and its notes - the quoted
passages), `candidates.md` (every other question that may bear on the modal, ranked, never cut) and `cand/` (the top ten
candidates whole). Beside it, `record/` holds every question page as a GREP target - grep it for a term; never read it whole.
Do not open a file under `/diagram` (feature 250: about 28,000 tokens of the main session's instructions arrive with it). If
your dispatch names no bundle, say so on the first line and stop.

Each research page carries an HTML comment `<!-- Evidence: accurate (...); reading (...); guess (...); silence (...) -->`
classing its findings. It decides how a modal may state each one (guidelines M8, M11 and M12, at the end of this file).

## The three verdicts

**ACCURACY.** For every statement in About and every guess bullet: is it supported by a page in `entry/`, stated no more
firmly than the page's evidence class allows (a `reading` hedged, a `guess` only as a bullet, a `silence` never stated as
fact)? Is every figure the page's (rounded is fine, changed is not)? Is each guess bullet truly a guess - the record silent on it
- and not something a page answers? A bullet whose item is tagged UNRESEARCHED (not yet searched; feature 451 T236) is a guess
before any search: never a finding for want of a search or an absence note, only where a page in `entry/` answers it. A statement no page in `entry/` supports is a finding even if it is true; say whether a
candidate supports it (then it is a REFERENCES finding too). For a particular modal (`Form: particular`), also: nothing
contradicts the GM's canon the bundle carries, and nothing reads as GM-only.

**REFERENCES** (M14). The References tab lists the pages in `entry/`. Each must support at least one statement or guess; a page
nothing rests on is a finding (remove it). Each statement's support must be listed; a statement resting on an unlisted page is
a finding (add it) - unless a listed page's split pointer (`<a class="moved" href="NNNN-....html">`) leads to that page: a split is a
move, so a listed page that points on to where the text now stands counts as that page listed and supports what it points to, and
neither is a finding (451 T184, the GM 2026-11-23: *"nothing needs to cascade simply because a split occurs"*;
ask:t184-split-entry-references). A drawing page ("how our maps draw it") is never listed here: it is the Depiction tab's, judged by
`modal-depiction` (feature 319 D13); one under `Entry:` is a finding. The page the modal draws on most comes first.

**GAPS** (M15; standardized modals only - a particular modal answers `GAPS: not owed (particular)`). For each of the kind's
standard questions (M5-M7) the modal answers as unrecorded, leaves out, or answers only with a guess: grep `record/` and read
the candidates for a page that answers it. A page that does is a finding: name it, quote the sentence, and say which question
it answers. The first candidates are ranked first, not the only ones; a question about who lived in a house may sit under
households, not homesteads. Report also any candidate that holds a finding a reader of this modal plainly needs and the modal
contradicts.

## Your report: counts first, then only what to act on

The FIRST line: `modal-research: <class> - ACCURACY <n> findings; REFERENCES <n>; GAPS <n>`. Then three sections headed
`ACCURACY`, `REFERENCES`, `GAPS`, each either `clean` or its findings, each finding naming its rule and quoting the modal and
the page (`entry/<file>` or `record/<file>`, with the page's ORIGIN path). A finding that is a rewording ends with an EDIT block:

    EDIT <the origin the MANIFEST names for text.md - the modal's own file>
    <<<
    the exact text now in the modal's file (one line of `text.md`, or part of one, copied character for character)
    ===
    the text that should replace it
    >>>

A finding that needs a decision or new research ends `EDIT: none - <why>`. Never restate a passing statement; never judge the
modal's form (that is `modal-form`); never rewrite the research.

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

<!-- generated: map-data/interactive/modals/references.md -->
# The References tab, and what the modal leaves open (M14, M15)

**Load this file when:** you are writing a modal's `Entry:` line or checking its references and gaps. Part of `../modals.md`.

## References

<!-- PROCESS: MODAL_LINKS_WHAT_IT_RESTS_ON.questions_exact, MODAL_LINKS_WHAT_IT_RESTS_ON.split_counts -->
**M14. References are exactly what the write-up covers.** The References tab lists the research questions a statement in About
or a guess bullet rests on - every one of them, and no other. A question the modal does not draw on is not listed, however
close its subject; the reader finds it through the research site's navigation and cross-links. A drawing page ("How our maps
draw ...") is never listed here: it is the Depiction tab's (D5). The question the modal draws on most is listed first. A split is a move:
a listed question whose split pointer (`<a class="moved">`) leads to the question a statement now rests on counts as that question
listed, so the pop-up's Entry is not edited for a split (451 T184, the GM 2026-11-23: *"nothing needs to cascade simply because a
split occurs"*). (GM, `F319/request.md`, "Request (GM, 2026-10-03, verbatim)")

<!-- PROCESS: MODAL_ANSWERS_ITS_READER.record_searched -->
**M15. The record is searched for what the modal leaves open.** A standard question (M5-M7) answered "not recorded" or by a
guess is checked against the record's other questions on the same subject; a question that answers it is used and listed.
(GM, `F319/request.md`, "Request (GM, 2026-10-03, verbatim)")
<!-- /generated: map-data/interactive/modals/references.md -->
