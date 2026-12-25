# Implementation Plan: money research - martial training (diagram#59), arts and learning (diagram#60), writing and printing (diagram#61) (feature 520)

**Spec**: `spec.md` | **Request**: `request.md` | **Date**: 2026-12-23

## Summary

A research-record feature answering #59, #60 and #61 in three page-session queues, one an issue: martial training and sword care (A), arts
and learning (B), writing and printing (C). Each queue searches first, writes in two sessions, then checks. Each issue's reply follows its
own queue (FR-002). No code, map or canon change.

## Technical Context

- **The search is each queue's own first session** (D1): its passes stand in `passes/` before a write session starts. They are leads, not
  citations: a write session reads every passage itself before citing it.
- **What the record and other features' trees hold** is named by file, and this feature writes what they do not (acceptance scenario 5; D5).
- **Provisional verdicts**: an archive search still owed makes a SILENT provisional (D1).
- **One question for each issue question** (FR-003), and at most one comparative question a queue; one over 20,000 bytes splits along Japan
  and China, or the things it names.
- **The write cap** (FR-004): a session's questions and new registry keys stay within FR-004's bounds; each pass ranks its own sources.

| Queue | Issue | Search | Write sessions | Check |
|---|---|---|---|---|
| A | #59 | P1 | S1 (Q1, Q2), S2 (Q3, Q4) | C1 |
| B | #60 | P2 | S3 (Q1, Q2), S4 (Q3, Q4) | C2 |
| C | #61 | P3 | S5 (Q1, Q2), S6 (Q3, Q4) | C3 |

- **Size**: each brief stays under the 20,000-byte bar with what all share in `briefs/shared.md`.

## Performance bookends

N/A: no generator change.

## Constitution Check

- I-XI: N/A. XII: the question tasks are `research: physical` with their five boxes. XIII: `make record CHECK=1` stays green. XVI: built as
  the spec's FRs.

## Decisions

- [`plan/decisions-01-d1-to-d7.md`](plan/decisions-01-d1-to-d7.md): D1 the search sessions and the archive searches owed; D2 to D4 the
  queues' matter; D5 the searches' hits and what waits on other features; D6 the queues; D7 the implementation check, the replies and the
  canon.

## Task sections

<!-- plan-archive: T01 to T10 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
