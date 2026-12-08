# DOWNLOAD_COPY_MARKED_BY_GM: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "the GM's copy of the download list" (line 47) moved verbatim from `docs/guidance/process/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `CONVENTION`; cited by `rust/guard/src/guards/download_copy_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 8 of `docs/guidance/process/guards/10-old-claude-md.md`. How each came here (part-line: why): 10-8: cited.

| guard | what it does | escape |
|---|---|---|
| `download_copy_hooks.rs` | a write to the GM's copy of the download list (`academic-sources/TO-DOWNLOAD.md`) is refused with `make download-add` / `make downloads-sync` (feature 313) | `DOWNLOAD_COPY_OK` |
