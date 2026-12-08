# Performance: the two shapes this engine keeps growing

**Load this file when:** A gen or a check got slow (or "hangs"), you are about to optimize one, or `make work-budget-review` refused a push.

The short always-on version of each rule is in the engine index, [`l7r/diagram/CLAUDE.md`](../../../l7r/diagram/CLAUDE.md);
what a TEST costs is [`test-cost.md`](test-cost.md). The per-feature measurements are in each feature's spec; this file
keeps the doctrine, the shapes to look for, and the levers already withdrawn.

## Parts

This file is split by its own headings into 3 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](performance/part-1.md): Maps may change for speed - an optimization is never held to identical output; Time traded for memory, deliberately - read before speeding up a render or the tests (2026-10-04/05); Shape one: a per-candidate scan of geometry that does not change during the scan; Shape one, found again in the lane router (feature 138, 2026-08-28)
- [part-2.md](performance/part-2.md): When a check is slow, INDEX it - do not coarsen it; Time is the goal, calls the measure (feature 435, 2026-10-27); The call counts are watched; the timing bands are information only (feature 427 T03, 2026-10-26); The three bands: information only (feature 129, 2026-08-25; a flag from feature 375 amendment 5 until feature 427); The same shape, a third time: the ring itself (feature 145, 2026-08-28); The third shape: the index that exists, beside the scan that does not use it (feature 218, 2026-09-08)
- [part-3.md](performance/part-3.md): Shapes the later passes found - what to look for next (features 276-314); Judge the addition, build once, index the scan (feature 387, 2026-10-18); Memory: what the gate's RAM is, and the rules it left (features 208, 210, 2026-09-13 profile); Levers measured and withdrawn - do not re-try
