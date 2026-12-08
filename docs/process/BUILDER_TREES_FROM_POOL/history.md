# BUILDER_TREES_FROM_POOL: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T09 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/04-guard-table.md` at 36af3c77ed, its relative links rewritten for this directory: the row opening "a builder's worktree comes from the pool and nothing else (f" (line 4). Cited by `rust/guard/src/guards/builder_pool_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 27 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-27: cited, both: the row states both.

| guard | what it does | escape |
|---|---|---|
| `builder_pool_hooks.rs` | a worktree made by hand under `/diagram/.worktrees/`; a pool tree or its build cache removed by hand | `BUILDER_TREE_OK` |
