# Performance: the two shapes this engine keeps growing

**Load this file when:** A gen or a check got slow (or "hangs"), you are about to optimize one, or `make work-budget-review` refused a push.

The short always-on version of each rule is in the engine index, [`l7r/diagram/CLAUDE.md`](../../../l7r/diagram/CLAUDE.md);
what a TEST costs is [`test-cost.md`](test-cost.md). The per-feature measurements are in each feature's spec; this file
keeps the doctrine, the shapes to look for, and the levers already withdrawn.

## Parts

This file is split by its own headings into 3 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](performance/part-1.md): Maps may change for speed - an optimization is never held to identical output; Time traded for memory, deliberately - read before speeding up a render or the tests (2026-10-04/05); Shape one: a per-candidate scan of geometry that does not change during the scan; Shape one, found again in the lane router (feature 138, 2026-08-28)
- What was parts 2 and 3: `docs/process/performance-checklist.md`, "Shapes to look for", `docs/process/OVERLAP_SCAN_INDEXED_ONCE/` and
  `docs/process/TIME_THE_GOAL_COUNT_THE_GATE/`.
