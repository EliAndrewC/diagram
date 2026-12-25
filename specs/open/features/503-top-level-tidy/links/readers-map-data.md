### {T} (the readers of `l7r/diagram/`, and the link's end)

- **Serves**: FR-027, FR-011, FR-003.
- **What changes**: each live reference names `map-data/`: Rust, where the path is held once in the base crate instead of in many strings; scripts, tests,
  documents, agent files, `.gitignore`, `.gitattributes`; the Makefile last, after T55. `pool/CLAUDE.md` and `tests/CLAUDE.md` point at `map-data/CLAUDE.md`.
  In any order, a crate at a time. Last the link, `l7r/` with it, and what the earlier task taught of the old path.
- **An open feature's branch**: the commit message names each open feature whose tasks name `l7r/`, found by `git grep`.
- **Done**: `git grep` finds the old path only in records of the past, and `l7r` is gone from the tree and from `/diagram` (SC-001, SC-002).

### {T} Approach (checklist part A)

1. **The goal, in the world.** Nothing live names `l7r/diagram/`, and the root no longer shows `l7r`.
2. **The constraints.** FR-027: the link goes last. FR-003: records of the past are not rewritten.
3. **Where each comes from.** G: his words of 10:15, and of 2026-12-25, 5:41 PM. O: `git grep` for the old path.
4. **Do they describe the world here?** The sites are listed again by `git grep` when the task starts, since they change daily.
5. **The order.** After T57, and after T55 for the Makefile.
6. **The exits.** Green: `make builder-checks` and `make static` pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** A path put together from pieces: the readers' tests, run once with the link away.
8. **The budget.** One landing a task.
9. **Done, measured.** SC-001 and SC-002 for this folder.
10. **Before moving a constant.** N/A: no constant moves.
11. **Before fitting things into room.** N/A: nothing is fitted into room.
