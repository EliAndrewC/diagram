# The GM's goal for how development runs - his words, 2026-11-26 (the talk before the port resumes) - part 1 of 15

Part 1 of [reviewer-notes.md](../reviewer-notes.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T34).

## What prompted it

The session had recorded, as decided under his standing pre-approval, that a builder's closing step also runs coverage on its
own crates. He asked why; the decision had been made on the count of batch gates that failed, where the goal is task
throughput; it was reversed the same night (`docs/process/process-decisions.md`, "Two tiers of checking", "REVERSED the same night").

<!-- item: RN-001 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-26.md`, "RN-001: What prompted it", from "Okay, glad that that's already been fixed, but I".

## His second message, the same evening (2026-11-26, about 01:00 UTC on the 27th)

<!-- item: RN-002 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-26.md`, "RN-002: His second message, the same evening (2026-11-26, about 01:00 UTC on the 27th)", from "Okay, thanks. I will want some number breakdowns on".

Reading note (the session's, not his): in the second paragraph "because it was good decisions" reads, from what follows, as
"because it was NOT making good decisions" - dictation.

## What the session found when it looked for the earlier version (2026-11-27)
<!-- item: RN-003 -->

It is still in the code, switched off: the HOURLY STEP-BACK of feature 383 (`specs/383-tooling-caches-and-hourly-step-back/`),
suspended by his words of 2026-10-21 - "let's suspend but not remove the hourly step-back arbitur for now" (405 amendment 4,
T43). `docs/settings/step-back.json` holds `"state": "off"`; `make step-back`, `make step-back-on` and `make step-back-off` are in the
Makefile; the code is `rust/gate/crates/measure_session/src/measure/stepback_bundle.rs` (660 lines, builds the hour's bundle for the
round arbiter) and `rust/gate/crates/review_owed/src/reviews/checkpoint.rs` (554 lines, the hour coming due and the switch).
Whether any of it is kept or removed is his to decide; nothing was changed.

## His third message (2026-11-27, about 02:00 UTC), after the tree-idle measurement

The session had answered his alarm at the second tier's 123 blocking minutes with a measurement (the pool trees idle 23% of
the window, `docs/records/measurements/2026-11-27/tree-idle/results.md`), a fix (451 T394) and a re-measurement target of "under 10%
idle, a guess".

<!-- item: RN-004 -->
The GM's words: `specs/503-top-level-tidy/rulings-2026-11-27/part-1.md`, "RN-004: His third message (2026-11-27, about 02:00 UTC), after the tree-idle measurement", from "Yeah, I feel like we can probably capture a".
