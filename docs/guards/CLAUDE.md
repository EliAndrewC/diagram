# `docs/guards/` - the guards' record, in parts (feature 481)

**Load this file when:** a guard blocked or rewrote a command and its message did not settle the question, you are adding or
changing a guard, or you are auditing what the guards cost (`make audit`). Read only the part you need: `grep -n` across
`docs/guards/[0-9]*.md` for a guard's name or a row's opening words, then read that part. Writing a guard, and the guidance the
record gave before its guard table, is in [`rust/guard/guide/04-writing-a-guard.md`](../../rust/guard/guide/04-writing-a-guard.md)
(481 T05).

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

**A new guard's row until then (plan D7).** It goes after the guard table's last row, in the part that holds it
(`08-guard-table.md`). Where that takes the part over 20,000 bytes, divide the part again by the same rule, name its new part
`08a-guard-table.md` (it sorts after `08-`), and add it to the table below.

## The tables' columns

- The guard table (parts 01 to 08): `| rule | mechanism |`, its header at line 39 of part 01.
- The old root CLAUDE.md's guard table (parts 10 to 12): `| guard | what it does | escape |`, its header at line 5 of part 10.
- The knob table (part 13): `| knob (where) | value | label | the data that retunes it |`, its header at line 10 of part 13.

## The parts

Lines and bytes are those of the file the parts were split from. "First row" and "last row" are the opening words of the
first cell of the part's first and last table row, enough to find each by `grep -F`.

| part | section | lines | bytes | first row | last row |
|---|---|---|---|---|---|
| `01-guard-table.md` | the title, the record's preface and the guard table's header | 1-59 | 19,677 | `rule` (the header) | a repeated EXPENSIVE MEASUREMENT with nothing changed between |
| `02-guard-table.md` | the guard table, rows | 60-67 | 18,417 | what a guard actually COSTS is a total, not an impression | **A SPEC-FIDELITY ROUND AFTER THE FIRST READS THE DIFF, BY THE TOOLING'S HAND** |
| `03-guard-table.md` | the guard table, rows | 68-78 | 19,587 | **AN AD-HOC AGENT NAMES ITS MODEL, OR IS REFUSED** | a TARGET THAT GETS SLOWER FAILS |
| `04-guard-table.md` | the guard table, rows | 79-86 | 19,469 | a write that would LAND in the mirror through the shell's directory is MOVED | every hook event is a line of the feature's EVENT LOG |
| `05-guard-table.md` | the guard table, rows | 87-100 | 19,143 | DECIDE, THEN FREEZE | THE THIN COORDINATOR, HELD BY A GUARD |
| `06-guard-table.md` | the guard table, rows | 101-112 | 18,557 | THE LANDING REFUSES AT ONCE WHAT ITS CLAIMS WAIT CANNOT CURE | **the code's research claims are checked against the research, and stay checked** |
| `07-guard-table.md` | the guard table, rows | 113-122 | 18,797 | **a plan's decisions are reviewed before its tasks are ticked** | **the archive is read before the web** |
| `08-guard-table.md` | the guard table, its last rows | 123-131 | 4,468 | **A POINTER TO THE RESEARCH NAMES ITS FRAGMENT** | **IN A CONTAINER, A MISSING PROGRAM IS A REMINDER OF SUDO** |
| `10-old-claude-md.md` | `## The guard table of the root CLAUDE.md, in full` and its header | 216-254 | 19,395 | `guard` (the header) | the deferral form |
| `11-old-claude-md.md` | the old root guard table, rows | 255-269 | 16,429 | the context-cap guard | `cohort-gate.sh` (push, GATED route only) |
| `12-old-claude-md.md` | the old root guard table's last rows, then `### What the root CLAUDE.md said of the guards, as of 2026-12-04` | 270-299 | 13,913 | `record_edit_hooks.rs` (T011, T86) | the gate |
| `13-knob-table.md` | `## The knob table (451 plan D14)` | 300-343 | 6,525 | `knob (where)` (the header) | `STAMP_KEEP` |
