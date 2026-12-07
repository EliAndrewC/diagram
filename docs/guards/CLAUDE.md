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
A new tooling knob (481 T15 removed the knob table, part 13) cites the ident of the decision it serves by `PROCESS:` at its
constant, its value a `values` entry of that ident's `ident.json` and its row under `## Its knobs` in its `decision.md`, as
`docs/process-idents.md` ("Settings and their baseline") asks.

## The tables' columns

- The guard table (no part left: 481 T06 to T14 moved its rows, T14 removing the last part, 08): `| rule | mechanism |`, its header at line 39 of part 01, which 481 T06 removed; the header now opens `## Its guards` in each ident's `decision.md` under `dev/process/`.
- The old root CLAUDE.md's guard table (no part left: 481 T16 moved each row to the `history.md` of the idents of the decision it covers, and the rows covering none, with its heading, its note and its subsection "What the root CLAUDE.md said of the guards, as of 2026-12-04", to `specs/481-guard-process-idents/archive/old-claude-md-guards.md`): `| guard | what it does | escape |`, its header at line 5 of part 10, which 481 T16 removed.
- The knob table (no part left: 481 T15 moved its rows and removed part 13): `| knob (where) | value | label | the data that retunes it |`, its header at line 10 of part 13; the header now opens `## Its knobs` in the `decision.md` of each ident a knob serves, under `dev/process/`.

## The parts

Lines and bytes are those of the file the parts were split from. "First row" and "last row" are the opening words of the
first cell of the part's first and last table row, enough to find each by `grep -F`.

No part is left: 481 T16 removed parts 10 to 12, and T15 part 13, the last. The parts stand in git history, at the commit before each removal.
