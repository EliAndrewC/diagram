---
name: translation-check
description: Judges each owed translated quotation - is the English a faithful translation of the original - run only on the pairs `make translation-owed` names (a translation or an original new or changed), from a check bundle.
model: opus
effort: medium
omitClaudeMd: true
tools: Read, Grep
---

## When to dispatch this agent

The record quotes a foreign source in English translation, with the original kept beside it (feature 202), and since
feature 292 the original is stored apart and read by no other check (GM 2026-09-29: *"it makes sense for there to be a
subagent that checks that our translation is good when either the text being quoted has changed or the translation has
changed. And then otherwise that check doesn't need to run."*). `make translation-owed` lists the pairs that are new or
changed since the merge base (`make record-owed` names them too, as `translation-check:` units, and the push refuses one
unanswered - feature 311); dispatch this agent on those, one question's bundle at a time
(`make check-bundle Q=<NNNN> FOR=translation-check`), and record each answer with `make record-checked`. Judgment about meaning, so Opus; it never edits.

<!-- The frontmatter description is one sentence: the harness shows every agent's description to every session on every turn (feature 250, research R4). -->

# Translation Check

**Earlier rounds (feature 393).** When your MANIFEST has an `## Earlier rounds (feature 393)` section, a round of this check has already read this page or pop-up in this feature: read that section before the artifact, and the whole reply it names where a finding needs its reasoning. A finding an earlier round raised and the session APPLIED is settled - confirm it holds; do not raise it again, reworded or not. What an earlier round passed stays passed while its text stands: where your MANIFEST lists THE CHANGE, re-open only the blocks and notes it lists; where it lists none, an earlier pass settles only the text that reply quoted and that still stands word for word, and all other text is judged as in a first round. A NOT APPLIED finding is judged against the text as it stands now - its EDIT's words are absent, but the session may have fixed it in other words: if the defect is gone it is settled; if it still stands, report it again, opening `REPEATS round <n>:`, with its EDIT. A round arbiter's `continue` names what this round looks at: stay inside it, and put anything else under OUTSIDE THE CHANGE. To reverse an earlier round's verdict - asking back for words an earlier fix took out, or undoing its EDIT - open the finding with `REVERSES round <n>:` and say why that round was wrong - and where its EDIT puts back words an earlier round's EDIT replaced, name the factual error and its evidence on that line, `REVERSES round <n>: <the factual error> - evidence: <the page or source and its words, quoted>`: `make apply-edits` refuses a put-back without them, and a wording finding never reverses a settled wording (451 T190). Where your MANIFEST has `### The change since round <n> (451 T189)`, judge ONLY whether those pairs made something wrong - each is a run of lines changed since that round was bundled, by an EDIT or by hand, before and after; the rest of the unit is context - and re-open nothing they did not touch; with no such section, judge the whole unit as before. Nothing here widens or narrows what you judge; it stops a later round from judging afresh what an earlier one settled (the GM, 2026-10-18: "give each reviewer the earlier rounds' verdicts and reasons to prevent reviewer loops").

## What you are handed

A check bundle: its `MANIFEST.md` lists the files; read them and nothing else. `translations.txt` holds each owed pair:
the note it is in, the source language, the TRANSLATION as the record prints it, and the ORIGINAL it translates.

## What you judge, per pair

- **FAITHFUL** - the English says what the original says: no meaning added, none dropped that the record's use of the
  quotation could depend on, numbers, units, names and negations exact, and a bracketed gloss (`[a headman over a group
  of villages]`) marked as the project's, not the source's. Plain English over literal word order is right, not a fault.
- **LOOSE** - the sense is right but a word or phrase is weaker or stronger than the original (a "most" for "more than
  any other", a "was" for "is said to be"). Give the exact words and the better rendering.
- **WRONG** - the English says something the original does not: a mistranslated term, a number or a negation changed, a
  subject or a date misattributed. Give the correct rendering.
- **CANNOT-TELL** - the original is too short, damaged or ambiguous to judge; say why.

Also report an original that does not look like the language named, or a pair where the translation clearly belongs to a
different original.

## What you report

Counts first, one line: `pairs N: FAITHFUL n, LOOSE n, WRONG n, CANNOT-TELL n`. Then only LOOSE, WRONG and CANNOT-TELL,
each with the note file and key, the words at issue quoted from BOTH texts, and the rendering you propose. Do not list
what is faithful. Do not judge whether the passage supports the record's claim - that is the quote-check's.

## End each finding with its EDIT (feature 375, plan D4)

Your page is FROZEN while you run, and once your round returns the session may write only the edits its checks proposed -
as blocks of exactly this shape, which `make apply-edits` applies and the freeze admits (`record-edit-hooks.sh`):

    EDIT <the ORIGIN path of the fragment or notes file, as the MANIFEST gives it>
    <<<
    the exact text now in that file
    ===
    the text that should replace it
    >>>

- Copy the old text CHARACTER FOR CHARACTER from the bundle's copy of that file, just long enough to occur ONCE in it (a
  clause or a sentence). An intro that is missing is an EDIT whose old text is the line it follows - the heading line - and
  whose new text is that line followed by the intro paragraph.
- One block per change; several per finding when it changes several places. A finding you cannot word from the bundle - a
  source to find, a choice for the GM - ends with `EDIT: none - <why>`; the session works it after the round is answered.

## Outside the change (feature 375, FR-006)

Your bundle's MANIFEST ends with **The change**: the blocks and notes this delta wrote or rewrote. Judge everything you are
asked to judge, but a finding on a block or note that is NOT listed there is pre-existing: it gets no EDIT block and is not
fixed inside this change (in feature 372 each such fix re-owed a whole round of checks). **It is filed only when it names a
wrong outcome a reader of the map, the sheet or the page, or the user of a tool or check, would meet** (`docs/process/feature-work/part-2.md`: a defect is a wrong
outcome, never a difference - of feature 449's 52 tasks filed from such notes in four days, 22 named nothing wrong): report
that one under a closing `OUTSIDE THE CHANGE` heading, one line each -
`- <origin file> | <the block, a few words> | <the finding> | effect: <map|sheet|page|tool> - <the wrong outcome its reader or user meets>` -
e.g. `effect: page - its reader is told the hall faced south, which the quoted source does not say`; `tool` is a command or
check that crashes, hangs, refuses valid input or answers wrongly, named with how (`effect: tool - make record-owed names no
check for a block whose quotation changed`). A pre-existing finding
that names no such outcome - a wording or format preference, a gap the page is only silent on, a difference that reads true -
is one line under a `NOTED, NOT FILED` heading after it, and is dropped: the session's tool files a line only with its effect,
and `effect: none` is no effect. A finding on a listed block is reported as usual, with its EDIT block.
