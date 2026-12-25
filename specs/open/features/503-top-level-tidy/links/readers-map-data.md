### {T} (the readers of `l7r/diagram/`, and the link's end)

- **Serves**: FR-027, FR-011, FR-003.
- **What changes**: each live reference names `map-data/`: Rust, where the path is held once in the base crate instead of in many strings; scripts, tests,
  documents, agent files, `.gitignore`, `.gitattributes`; the Makefile last, after T55. `pool/CLAUDE.md` and `tests/CLAUDE.md` point at `map-data/CLAUDE.md`.
  In any order, a crate at a time. Last the link, `l7r/` with it, and what the earlier task taught of the old path.
- **An open feature's branch**: the commit message names each open feature whose tasks name `l7r/`, found by `git grep`.
- **Done**: `git grep` finds the old path only in records of the past, and `l7r` is gone from the tree and from `/diagram` (SC-001, SC-002).
