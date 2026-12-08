# SESSION_WRITES_IN_OWN_TREE: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T09 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/04-guard-table.md` at 36af3c77ed, its relative links rewritten for this directory: the row opening "a write that would LAND in the mirror through the shell's di" (line 1). Cited by `rust/guard/src/guards/main_tree_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 25 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-25: cited.

| guard | what it does | escape |
|---|---|---|
| the main-tree guard (`rust/guard/src/guards/main_tree_hooks.rs`) | a write that would land in the mirror is moved to the clone; one naming it is refused | `MAIN_TREE_OK` |
