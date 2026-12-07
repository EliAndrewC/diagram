# `docs/guards/` - the guards' record, in parts (feature 481)

**Load this file when:** a guard blocked or rewrote a command and its message did not settle the question, you are adding or
changing a guard, or you are auditing what the guards cost (`make audit`). Read only the part you need: `grep -n` across
`docs/guards/[0-9]*.md` for a name or a row's opening words, then read that part. A guard's rule, ruling and why no longer
stand here: each stands in the `decision.md` of the ident its source cites by `PROCESS:` (`dev/process/<IDENT>/`, 481 T06 to
T14). Writing a guard, and the guidance the record gave before its guard table, is in
[`rust/guard/guide/04-writing-a-guard.md`](../../rust/guard/guide/04-writing-a-guard.md) (481 T05).

**What the parts are.** The file these parts were split from (the guards' record, at the split commit's parent) was 202,276
bytes in 343 lines, too large to read whole. Feature 481 T01 (plan D1 to D3) divided it at each level-2 heading, then by whole
lines up to 20,000 bytes, into the parts below: every line unchanged, in exactly one part, in order, so
`cat docs/guards/[0-9]*.md` is the old file but for its link targets (the split's commit, 21ef4242a4, holds it byte
for byte). A part adds no heading or table header of its own: a table's header and separator lines stand only in the part
that holds them, and its other parts are rows alone (their columns are named below).
A relative link inside a part resolves from `docs/guards/` (481 T11 rewrote each one written for `docs/`), so `../../CLAUDE.md`
there means the root `CLAUDE.md` and `../worktrees.md` means `docs/worktrees.md`; `make rust-test` fails on one that resolves to
no file (`rust/gate/crates/checks/src/checks/documents/guard_part_links.rs`).

**A working step.** The parts serve feature 481 only until its later steps: each part is removed once its lines stand where
FR-002, FR-009, FR-010 or FR-011 of `specs/481-guard-process-idents/spec.md` put them (FR-005).

**A new guard's row (plan D14).** No part of the guard table is left for it (481 T14 removed the last, `08-guard-table.md`): a guard
written by another feature records its rule in the `decision.md` of the ident it cites, under `## Its guards`, opened by the
table's header `| rule | mechanism |`, with a dated `history.md` entry, as `docs/process-idents.md` ("The rule") asks of a new hook.

## The tables' columns

- The guard table (no part left: 481 T06 to T14 moved its rows, T14 removing the last part, 08): `| rule | mechanism |`, its header at line 39 of part 01, which 481 T06 removed; the header now opens `## Its guards` in each ident's `decision.md` under `dev/process/`.
- The old root CLAUDE.md's guard table (parts 10 to 12): `| guard | what it does | escape |`, its header at line 5 of part 10.
- The knob table (part 13): `| knob (where) | value | label | the data that retunes it |`, its header at line 10 of part 13.

## The parts

Lines and bytes are those of the file the parts were split from. "First row" and "last row" are the opening words of the
first cell of the part's first and last table row, enough to find each by `grep -F`.

| part | section | lines | bytes | first row | last row |
|---|---|---|---|---|---|
| `10-old-claude-md.md` | `## The guard table of the root CLAUDE.md, in full` and its header | 216-254 | 19,395 | `guard` (the header) | the deferral form |
| `11-old-claude-md.md` | the old root guard table, rows | 255-269 | 16,429 | the context-cap guard | `cohort-gate.sh` (push, GATED route only) |
| `12-old-claude-md.md` | the old root guard table's last rows, then `### What the root CLAUDE.md said of the guards, as of 2026-12-04` | 270-299 | 13,913 | `record_edit_hooks.rs` (T011, T86) | the gate |
| `13-knob-table.md` | `## The knob table (451 plan D14)` | 300-343 | 6,525 | `knob (where)` (the header) | `STAMP_KEEP` |
