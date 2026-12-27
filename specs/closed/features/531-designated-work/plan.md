# Implementation Plan: the scheduler works only what the GM designates, and what comes of it

**Spec**: [spec.md](spec.md) | **Date**: 2026-12-27

## Summary

The designation is a second form of the run list, not a mechanism beside it: the same reader, the same confining step, the same ranking. What
is stored is only what was named and whose follow-up each new filing is; who is in the set is worked out at each ranking, so nothing is held
and nothing has to be cleared. T01 is the mode, usable alone; T02 is the status line and the watchdog.

## Rules Check

- **The historical grounding bookends**: N/A, nothing drawn or stated of the world.
- **The GM's setting**: N/A, tooling.
- **Placed right, never repaired**: N/A, no map.

## Decisions

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-27 (feature 375 FR-044) -->
## Tasks

| task | requirements | what will be seen when it is done | after |
|---|---|---|---|
| T01 the mode | FR-001 to FR-011, FR-014 to FR-016 | `make designate WORK="530 503 S2117"` stands, `make builder-next` offers members alone, bare it lists them with why | - |
| T02 the status line and the watchdog | FR-012, FR-013 | the line reads `21 designated queued`, the members' count, and names none; empty trees wake nobody | T01 |
