### {T} (the dead scripts, a deletion alone)

- **Serves**: FR-013, FR-002. **Kind**: `docs/tooling`, for a tree that compiles nothing; not held for low priority (FR-001).
- **What goes**, each with the places its section of the reviews lists (`sorting/scripts-a.md`, `sorting/scripts-b.md`), asked again by `git grep` first:
  `records-move.sh`, `one-gate.sh`, `inline-census.sh` (with `tests/hooks/census-guard-inputs.txt`), `pull-queue.sh`, `layout_carry.sh`. That is
  the file, its target, its name in the rosters, its suite or the part of one, its fixture and stubs, its row in a list and in `scripts/CLAUDE.md`.
- **The reason**, on the hand-in's line `Deletion safe:`: why each is dead, as the reviews have it, and what the search showed.
- **Not lost**: `one-gate.sh`'s reason, a comment at `review-tree.sh`'s step 1 as the review says; any other reason a script's comments alone hold.
- **What is left**: a script whose removal needs code rewritten is taken out of the hand-in and named in T60's section.
- **Done**: each verdict's line says it was carried out; `make static` passes.
