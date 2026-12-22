# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 3 of 15

Part 3 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## His ninth message (2026-11-27, the afternoon after): the reviewer TUNES ITS OWN DEPTH AND FREQUENCY - and a long run of constant tweaks is a red flag to escalate

<!-- item: RN-010 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-2.md`, "RN-010: His ninth message (2026-11-27, the afternoon after): the reviewer TUNES ITS OWN DEPTH AND FREQUENCY - and a long run of constant tweaks is a red flag to escalate", from "I haven't looked into what you're actually talking about".

What the session knows today that bears on it (2026-11-27; a starting point, not a design): the review agents' own yield is
partly measured - `make review-cost` and `docs/records/review-ledger/` give each pass's cost, `make tool-yield` how often a check changed
something - but nothing tunes a check's frequency from its yield, and nothing counts how many process changes a window made or
reversed. The reversal tripwire (a block an earlier version had and a later dropped coming back, root CLAUDE.md) is the nearest
thing to "changes it then has to back out", per plan section, not across the process. The case that prompted the message: the
day's landing refusals for figures with no date-and-method label and knobs with no audit entry, which mechanical checks find only
at landing because nothing runs them where the work is written.

## His tenth message (2026-11-27, the afternoon after): the SIZE LIMITS as tunable knobs - files, functions, documents - reviewed eventually, without rethinking everything every time

<!-- item: RN-011 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-2.md`, "RN-011: His tenth message (2026-11-27, the afternoon after): the SIZE LIMITS as tunable knobs - files, functions, documents - reviewed eventually, without rethinking everything every time", from "Speaking of token efficiency, a good example of a".

What the session found of today's limits (2026-11-27, a quick read, not a survey): a source file past 1,000 lines is refused
(`rust/gate/crates/checks/src/checks/file_scale.rs`, `MAX_LINES`, escape `FILE_SIZE_OK:` with a 40-character reason; a directory
past 5,000 files too), by LINES; the function cap did NOT go away in the port - clippy's `too_many_lines` at 100 lines
(`clippy.toml`, feature 444 T17), and builders met it twice that day (451 T512's and T521's test functions); a research question's
prose past 20,000 BYTES needs a ruled exception (`research/size-limits.json`, the `size-exception` agent). Where the CLAUDE.md and
other documentation caps are enforced was not found in this read. So the limits measure in different units (lines for code, bytes
for research prose), as the GM supposed.

## His eleventh message (2026-11-27, the afternoon after): INFORMAL RESEARCH on best practice before a tweak - structured, recorded where it is found again, never the formal record's rigor

<!-- item: RN-012 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-2.md`, "RN-012: His eleventh message (2026-11-27, the afternoon after): INFORMAL RESEARCH on best practice before a tweak - structured, recorded where it is found again, never the formal record's rigor", from "Okay, so looking a little bit more at these".

What exists today that bears on it (2026-11-27; a starting point, not a design): the batching guard he means is
`rust/guard/tree_rules/src/guards/batching_hooks` (T020) - a run of single bare reads is refused, the turn told to send the calls it already
knows in parallel; its effect on turns or tokens has not been measured. Informal research of this kind has so far been kept ad hoc:
the orchestrator notes beside this file (`port-talk-orchestrator-research.md`, 2026-11-26, and `port-talk-orchestrator-update.md`,
2026-11-27, each dated, its sources and a confidence note) and feature 461's `research.md` R1 (the reuse decision); and
`docs/process/process-decisions.md` keeps each process decision with its numbers and what would reopen it - but there is no known index of
which process questions were researched when, which is what he asks for.
