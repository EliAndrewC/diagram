# `/diagram` iteration timings - a dated ledger

> **FROZEN 2026-09-06 (feature 193). This record is kept; its PRODUCER is gone.**
> Every block below was measured by the `l7r.diagram.tools.timings` module, which was retired with
> the seven unused diagnostics - no session had a recorded run of it, and it cost 295 lines of tool
> plus 215 of test against every gate. The numbers here remain the measured record and are still
> cited as authoritative; what changed is that nothing appends to them. **A future measurement needs
> a new tool** - the retired one walked the pool via `poolmaps.bundles()` and timed each stage of the
> generation loop, so that is the shape to rebuild, not this file to edit.

**Load this file when:** you are about to do performance work, you want to know what a loop costs
before choosing one, or you suspect something got slower.

Iteration cost is the main thing standing between this project and correctness. A 15-second loop
gets iterated in; a 4-minute loop gets guessed around, and guess-and-check is what turns a simple
request into a multi-hour slog. So the numbers are tracked rather than remembered.

Nothing appends here any more (the frozen note above): never rewrite or prune a block - the trend is the product.
The live trend was `make perf-report` over `.git/l7r-records/perf-log/`, retired with the Python engine it timed (feature 444 T39; its name left the Makefile with 449 T223); the gate's own costs are `make audit`, the Rust stages' counted work `make work-budget`.

---

## Parts

This file is split by its own headings into 3 parts, each within the 20,000-byte bar (484 T38); a section is read in the part that holds it:

- [part-1.md](timings/part-1.md): How to read it; What the first breakdown showed (2026-08-15); What we are watching
- [part-2.md](timings/part-2.md): Ledger
- [part-3.md](timings/part-3.md): 2026-08-25 - feature 131: first gate in the diagram repository (hand-recorded, not timings.py); 2026-08-25 - feature 130 (CodeBuild merge gate): the local baseline (hand-recorded, not timings.py); 2026-08-29 - feature 158, the hamlet-tier test-cost pass
