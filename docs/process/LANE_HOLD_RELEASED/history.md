# LANE_HOLD_RELEASED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T09 (spec FR-001 to FR-003; plan D13, D14), label `CONVENTION`. Moved verbatim from `docs/guidance/process/guards/04-guard-table.md` at 36af3c77ed, its relative links rewritten for this directory: the row opening "a free pool tree is not left idle, and the builders' queue i" (line 6). Cited by `rust/guard/src/guards/pool_idle_hooks.rs` and `rust/guard/src/guards/clone_sync_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 24 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-24: cited (one ident: D19 lets the citation decide).

| guard | what it does | escape |
|---|---|---|
| `clone_sync_hooks.rs` | forbidden names, name-routing, a live claim (but the session's own dispatcher's: `L7R_DISPATCHER`, the parent a `--fork-session` job resumed, or the session whose record's `parkedJobId` is a `claude bg-spare` job's `jobId`, 451 T62), a stale clean HEAD (synced in), a stray mirror commit | - |
