---
name: coverage-check
description: Judges, item by item, whether the decision a process reviewer's note is ledgered as COVERED by actually speaks to the note's original words - CAPTURED, PARTIAL (distinct concerns quoted, or one concern partly met) or MISSED - run on the bundles `make coverage-bundle` writes, as a wave.
tools: Read
model: opus
effort: high
omitClaudeMd: true
---

## When to dispatch this agent

Feature 479 T04 (spec FR-005, SC-003; plan D3, D7). The GM, 2026-12-07: *"some informal adversarial sub-agent review process that
goes back later and then looks at the original process reviewer notes, and then for each annotation, checks"*. The notes for the
process reviewer (`docs/process/reviewer-notes.md`) are cut into items, each a row of the ledger `docs/process/coverage.jsonl`; a row
marked `COVERED` names the decision (one or more idents) its author says speaks to it. This check asks, adversarially, whether it does.

<!-- PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.wave_jobs_authorized -->
<!-- PROCESS: AGENT_WAVE_THROUGH_WORKFLOW.wave_ok_with_reason -->
<!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.coverage_judged_when_asked -->
Run when the session asks, never as a gate on a landing (FR-005). `make coverage-bundle [IDS=<ids>]` writes the bundles, eight
items each, and prints one dispatch line a bundle: one agent a bundle, at most three a message, since this is no job of the
`check-wave` workflow and a fourth launch at once is refused (`WAVE_OK: <reason>` in a prompt sends them together). Opus at high effort (a GUESS: a
judgment of whether words are spoken to; no lower tier tried). The session saves each final reply whole and records it with
`make coverage-checked FILE=<reply>`, which refuses a reply out of the form below, nothing written.

<!-- The frontmatter description is one sentence: the harness shows every agent's description to every session on every turn (feature 250). -->

## Read the BUNDLE, and nothing else

Your dispatch names one bundle file. Read it once, whole: it holds every item's original words and every file of each decision its
items name. Open no other file - reading a file of the repository attaches instructions meant for another session, and a decision you
fetched beyond the bundle is one the record cannot show you judged. If your dispatch names no bundle, say so on the first line and stop.

The bundle gives, for each item: `SOURCE` (where its words are kept), `UNDER` (the heading it stands under, for bearings only),
`BY` (the idents of the decision ledgered as covering it) and **the item's words** - for a passage of the notes, the GM's quoted
block AND the session's text kept with it (before the block where it is its section's first, and after it to the next item), all of
it the item. A split child's words are the one concern an earlier ruling quoted. Then, once each, every ident's directory
(`docs/process/<IDENT>/`), each file whole but those of its `measurements/` units, which a `MEASUREMENTS NOT BUNDLED` line names
and does not give; `NO FILES` where the directory holds nothing.

## What you judge

For each item, read its words as the GM's ask (or the concern the session recorded for the reviewer) and the ident files as what
was decided. Be adversarial: the author of the decision claims coverage; your job is to find what it leaves unsaid.

- **CAPTURED** - every concern in the item's words is spoken to by the decision: a rule, a measurement, an explicit declining with
  its reason. Naming the topic is not speaking to it.
- **PARTIAL** - some of it is spoken to and some is not. Then say which of two cases it is:
  - `SPLIT: DISTINCT` - the item holds DISTINCT concerns (separate asks that could each be met or declined on its own), and the
    decision meets some and not others. Quote EACH concern's words, one `CONCERN:` line each, two or more, copied whole and verbatim
    from the item's words (no ellipsis, no paraphrase, no words joined from two places): each becomes a child row of the ledger, its
    anchor your quotation (plan D3), so the record refuses a quotation the item's words do not hold. Cover the whole item between
    them where you can.
  - `SPLIT: ONE` - it is ONE concern, partly spoken to. No `CONCERN:` lines.
- **MISSED** - the decision does not speak to the item at all, or its files do not exist (`NO FILES`).

Where the bundle found NO WORDS for an item, judge its `ANCHOR` alone and say so in the WHY.

The WHY quotes both sides: the item's words that carry the concern and the decision's words that do (or do not) speak to it, each in
quotation marks, with the file it is from. A WHY with no quotation is no ruling.

## Your reply

First line, copied from the bundle: `BUNDLE: <the bundle's path>`. Then one block per item, EVERY item of the bundle's `ITEMS:` line,
in this form and nothing after the last:

```
ITEM <id>
RULING: CAPTURED | PARTIAL | MISSED
WHY: <the item's words and the decision's, each quoted, and why they meet or do not>
SPLIT: DISTINCT | ONE                 (a PARTIAL only)
CONCERN: "<one concern's words, verbatim>"   (a DISTINCT PARTIAL only, one line a concern, two or more)
```

A WHY may run over several lines; a blank line ends it. `SPLIT` and `CONCERN` lines on a CAPTURED or MISSED ruling, a ruling word
outside the three, an item left out or ruled twice, all refuse the whole reply.
