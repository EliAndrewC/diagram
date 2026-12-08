# The worktrees and the stop-work procedure: the full spec

*Project reference, split out of [`../CLAUDE.md`](../../CLAUDE.md) so it is loaded on demand rather than in every session's context. CLAUDE.md keeps the short always-on version of these rules and points here for the full spec.*

**Load this file when:** starting or resuming work in a tree, hitting a clone-sync, main-tree or builder-pool hook block, resolving a push conflict, or anything about render-sync, `staging`, `develop`, task branches, or the tiers switch (`make tiers-staged`, `make tiers-origin`). CLAUDE.md carries the short version that covers the normal path. Renamed from `docs/session-clones.md` by 463 T164; the pointer at the old name was deleted by 484 T12 once no guard's message named it.

---

## Parts

This file is split by its own headings into 5 parts, each within the 20,000-byte bar (484 T05); a section is read in the part that holds it:

- [part-1.md](worktrees/part-1.md): The layout
- [part-2.md](worktrees/part-2.md): The stop-work procedure and render-sync
- [part-3.md](worktrees/part-3.md): Concurrent sessions: coordinating spec-kit feature numbers; The tree rules in full
- [part-4.md](worktrees/part-4.md): The tree rules in full (continued)
- [part-5.md](worktrees/part-5.md): History: the session clone (to 463's cutover, 2026-12-02)
