# The efficiency tooling, in one picture

**Load this file when:** you need the full verification and iteration rules (`make quick`, `make done`, the closing step,
`make task-time`, work budgets, coverage), or why a make target, cache or refusal costs what it does.

Everything this repository does, at the tool level, to stop a session paying five minutes for an
answer worth four seconds. Written 2026-08-30 at the GM's request, because the machinery was spread
across `CLAUDE.md`'s guard table, [`iteration-loop.md`](iteration-loop.md) and
[`docs/guidance/engine/loop.md`](../guidance/engine/loop.md) and had never been laid out as one thing.

**The project goal it serves** (GM 2026-08-25, constitution v2.3.0): *"iterations are expensive in
terms of wall clock time. And if me asking for a simple change results in half an hour of work being
done when it should have only taken five minutes, then that limits the number of changes that I can
make in a single day."* A transcript profile put **78% of wall time in model turn latency**, not tool
execution - so the number of sequential turns is the cost, not the speed of any one command.

**And several sessions at once** (GM 2026-09-07): *"I would like to get our tooling back to the point where multiple
sessions can simply be doing their work and rely on make done running in a reasonably short period of time and without
consuming so many resources that it will overload the available RAM and CPU and other shared resources."* Gate memory,
gate time and cross-session interference are first-class goals when proposing work, argued with measurements, not
impressions (`l7r-gate lock` is the host-wide gate lock).

## Parts

This file is split by its own headings into 4 parts, each within the 20,000-byte bar (484 T35); a section is read in the part that holds it:

- [part-1.md](efficiency-tooling/part-1.md): 0. The cost ladder everything else protects; 1. The expensive thing skips itself; 2. Run less of what is left
- [part-2.md](efficiency-tooling/part-2.md): 3. The command is refused, corrected, or answered before it runs; 4. The Makefile's own refusals; 5. Take the cost off the critical path
- [part-3.md](efficiency-tooling/part-3.md): 6. The records that make all of this auditable; 7. The caches, and what invalidates them; 8. What all of this is worth, and how to tell; 9. The verification and iteration rules, as ruled; `make record` - the record's pages are derived (feature 258)
- [part-4.md](efficiency-tooling/part-4.md): The glossary is one file per word (feature 259); Verification and iteration, from the root CLAUDE.md, in full
