# Implementation Plan: money research - debt (diagram#50), the care of clothes (diagram#51) (feature 514)

**Spec**: `spec.md` (FAITHFUL, round 2, 5061cdbddd) | **Request**: `request.md` | **Date**: 2026-12-23

## Summary

A research-record feature answering #50 and #51 from one search pass a queue, copied whole into `passes/`. Three page-session queues:
interest and who was in debt (A), collecting and default (B), the care of clothes (C). Each issue's reply follows its own queues (FR-002).
No code, map or canon change.

## Technical Context

- **The passes are leads, not citations**: a write session reads every passage itself before citing it; the passes' arithmetic, matching
  and verdicts are theirs (D2 to D4 name what is tested first).
- **Feature 507's question on borrowing** (diagram#38 Q4) and its question on small trades (#38 Q3) are answered there once; this feature
  names them by file and writes what they do not hold (acceptance scenario 5; D5).
- **Provisional verdicts**: an archive search still owed makes a SILENT provisional (D1).
- **One question for each issue question** (FR-003), and at most one comparative question a queue; one over 20,000 bytes splits along Japan
  and China, or the topics it names.
- **The write cap** (FR-004): a session's questions and new registry keys stay within FR-004's bounds; each brief ranks its own sources.

| Queue | Issue | Questions | Write sessions |
|---|---|---|---|
| A | #50 Q1, Q4 | 2 | S1 |
| B | #50 Q2, Q3 | 2, and one comparative | S2 |
| C | #51 Q1 to Q4 | 4 | S3, S4 |

- **Size**: each brief stays under the 20,000-byte bar with what all share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d7.md`](plan/decisions-01-d1-to-d7.md): D1 the passes and the searches owed; D2 to D4 the queues' matter; D5 the
  searches' hits and what waits on 507; D6 the queues; D7 the implementation check, the replies and the canon.

## Task sections

<!-- plan-archive: T01 to T09 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
