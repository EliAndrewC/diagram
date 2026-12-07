# Implementation Plan: guards carry process idents; docs/guards.md goes away

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-07 | **Spec**: `spec.md`

**Input**: `spec.md` (FAITHFUL at round 2, c850deda45); `request.md`, read whole: "The question", "The proposal he approved", "His approval", "His addition" and "His sequencing change" (all 2026-12-07).

## Summary

The feature starts with its first build commit, the split of `docs/guards.md` (spec FR-014, SC-009; FR-012, SC-007). This plan is drafted in sections, by the coordinating session's instruction (2026-12-07): this amendment is its first section, the split alone, built as one task, T01.

**Owed, not drafted**: the plan's later sections - FR-004's count, the idents and citations (FR-001 to FR-003), the view and its index (FR-006, FR-007), the three parts' moves (FR-009 to FR-011), the parts' removal and the index's fate at the close (FR-005, FR-007), the pointers' move from the split's index to FR-007's index at the close (FR-008), the measurements (FR-013), and the whole build's file lists for FR-015 and FR-016 (SC-010, SC-011) - and their tasks, T02 onward, are a separate later amendment. They are owed, not open questions of this section, and nothing decided here waits on them.

## Decisions

Each decision the spec leaves to the plan, with its why. A number no measurement backs is labeled GUESS. Where the simpler route was taken, the decision says so.

### Section 1: the split of docs/guards.md (T01)

Measured in the coordinator tree on 2026-12-07 at c2dc0834c2 (`docs/guards.md` last changed by 5fe69722fb), through its headings and byte counts only - `grep -n '^#'`, and `awk` sums of `length($0)+1` over line ranges under `LC_ALL=C` - never read whole: 202,276 bytes in 343 lines. Its sections, each from its level-2 heading (or line 1) to the next: the title and the guard table, lines 1-131, 138,115 bytes; "Writing a guard", 132-215, 7,899; "The guard table of the root CLAUDE.md, in full", 216-299, 49,737, its subsection "What the root CLAUDE.md said of the guards, as of 2026-12-04" (290-299, 530) among them; "The knob table (451 plan D14)", 300-343, 6,525. Its longest line is a table row of 6,925 bytes, so every line fits in a part.

- **D1 The division: at each level-2 heading, then by whole lines up to 20,000 bytes.** A part begins at line 1 and at every line that opens with `## `; within a section, lines go into the current part in order until the next line would take it over 20,000 bytes (FR-014's GUESS), and that line begins a new part. A part breaks only between lines, and every table row is one line, so no row is cut. The plan's choice, the simpler route: the spec leaves the division to the plan (FR-014: "by its sections, by the decision groups of FR-003, or another way"); the decision groups are known only from FR-004's count, which comes after the split (FR-004), so the split cannot follow them, and the sections alone leave two of them over 20,000 bytes. Applied at 5fe69722fb, the rule gives 13 parts: 1-59 (19,677 bytes), 60-67 (18,417), 68-78 (19,587), 79-86 (19,469), 87-100 (19,143), 101-112 (18,557), 113-122 (18,797), 123-131 (4,468), 132-215 (7,899), 216-254 (19,395), 255-269 (16,429), 270-299 (13,913), 300-343 (6,525). `docs/guards.md` is in the overlap REGISTRY of the files "every task adds an entry to" (`rust/gate/crates/land/src/land/carry/overlap.rs`) and may change before T01 is built; SC-009 is judged against the split commit's parent, so the builder applies the rule to that parent, and the parts above are a measurement, not a target.

- **D2 The parts are pure slices: no line repeated, none added.** Each part holds its lines exactly as the parent held them and nothing else: no heading, note or table header is added, and a table's header and separator lines stand only in the part that holds them (FR-014: every line "in exactly one part"). So the guard table's parts after its first (parts 2 to 8 at 5fe69722fb) and the old copy's after its first (parts 11 and 12) are rows with no header line; the index names each table's columns (D4). The plan's choice: the parts are a working step read by agents, not pages rendered for a reader (FR-005), and a repeated header would break "exactly one part"; two parts sit within 420 bytes of the cap (part 1, 19,677; part 3, 19,587), so no room is kept for added lines either.

- **D3 The parts' names.** `docs/guards/<NN>-<section>.md`, `<NN>` two digits giving the parts' order from 01, `<section>` one of `guard-table` (the title and the guard table), `writing-a-guard`, `old-claude-md` (the copy of what the root CLAUDE.md said of the guards as of 2026-12-04) and `knob-table`. At 5fe69722fb: `01-guard-table.md` to `08-guard-table.md`, `09-writing-a-guard.md`, `10-old-claude-md.md` to `12-old-claude-md.md`, `13-knob-table.md`. The plan's choice: the order in the names makes `cat docs/guards/[0-9]*.md` the concatenation D5 checks, and the section in the name tells the later steps of FR-009 to FR-011 which parts they take.

- **D4 The index, `docs/guards/CLAUDE.md`.** Its path is FR-014's. It names every part (SC-009) with what it holds: its section, its line range and byte count in the split commit's parent, and, for a part of a table, the opening words of its first and last row's first cell, enough to find each by `grep`; and it names each table's columns once (D2). It says the parts are a working step of feature 481, each removed once its lines stand where FR-002, FR-009, FR-010 or FR-011 put them (FR-005), and where a new guard's row goes until then (D7). The builder writes it from each part's line ranges and a `grep`/`cut` of its first and last rows, not by reading a part whole (D8). It does not write the removed file's path - FR-008's search would find it there (SC-006) - and calls it the file the parts were split from, by the split commit's parent. Whether it becomes FR-007's index is left to the later sections (Summary); the spec sets no size for it.

- **D5 How the split is checked (SC-009).** In the split's commit: `git show HEAD^:docs/guards.md | cmp - <(cat docs/guards/[0-9]*.md)` passes; `wc -c docs/guards/[0-9]*.md` shows no part over 20,000 bytes; each part's file name is found in `docs/guards/CLAUDE.md` by `grep -F`; and `docs/guards.md` is absent from the commit (`git cat-file -e HEAD:docs/guards.md` fails). The builder runs the four before the hand-in and puts their output in the tick note. The plan's choice: since the parts are pure slices (D2), the one `cmp` settles SC-009's every line, unchanged, in exactly one part and in its order at once.

- **D6 The pointers and the tools' path lists move in the split's commit.** FR-014 (the session's ruling) puts a tool's fixed path in the split's own task; FR-008 says that between the split and the close a pointer names `docs/guards/CLAUDE.md`, and that no live pointer names a file that is gone. The plan's choice: since the split's commit removes `docs/guards.md` (FR-005), its live pointers move in that same commit, so no commit leaves one naming a file that is gone. FR-008's search, run again for this plan (`grep -rln 'docs/guards\.md' --exclude-dir=specs --exclude-dir=target --exclude-dir=.git .`, coordinator tree, 2026-12-07, at c2dc0834c2), finds the same 44 files FR-008 lists, and the same search for `guards\.md` without `docs/` finds no other; `docs/guards.md` names no file of its own split, so no line of a part needs a change. In T01, by FR-008's classes:
  - live pointers, each `docs/guards.md` replaced by `docs/guards/CLAUDE.md`: the root `CLAUDE.md` (one), `scripts/CLAUDE.md` (one), `docs/worktrees.md` (two), `dev/loop.md` (one), `.claude/agents/escalation-check.md` (one); the comments in `scripts/land-tooling.sh` (its header), `rust/guard/src/guards/builder_confine_hooks/background.rs` (one) and `rust/guard/shared/src/tree/program.rs` (one), the last two HELD (`make guard-edit`); and the five `kind: adopted` registers under `dev/audits/` (39), whose `covers:` lines then name the index as where the rule lives now (FR-008);
  - tools' path lists, to the parts: `tooling()` in `scripts/land-tooling.sh` and its refusal message name `docs/guards/*` where they named `docs/guards.md` (its `*/CLAUDE.md` already takes the index); the REGISTRY of `rust/gate/crates/land/src/land/carry/overlap.rs` drops `docs/guards.md` (nine entries to eight) and its `class()` reads a path under `docs/guards/` as `registry`, since REGISTRY matches whole paths and the parts' names follow D1; its test `rust/gate/crates/land/src/land/carry/tests/overlap.rs` asserts a part's path in place of `docs/guards.md`;
  - left as they stand: the test fixtures (sample data, not pointers, FR-008) and the dated records (FR-008's EXCEPTION).
  T01's own landing does not run `tooling()` over the removed path: a hand-in goes by land-tooling's route only when it is `[blocking]` and all its files are under `tests/` or `scripts/` (`rust/gate/crates/land/src/land/hand_in/direct.rs`), and T01 is neither, so it lands by the queue and `tooling()` loses `docs/guards.md` outright.

- **D7 A new guard's row between the split and the close.** The spec does not say where a guard written by another feature in that time records its row. The plan's choice, the simpler route: the row goes after the guard table's last row, in the part that holds it (`08-guard-table.md` at 5fe69722fb), and the index says so (D4). Where that takes the part over 20,000 bytes, the part is divided again by D1's rule, its new part named `<NN>a-<section>.md` (which sorts after `<NN>-`) and named in the index.

- **D8 What T01 reads, for the token budget (FR-014, FR-016), for this section's step alone.** T01 does not read `docs/guards.md` whole: it divides the file by a script over line byte counts (D1), checks it by `cmp` (D5), and takes the index's row words by `grep` and `cut` (D4). The other files T01 edits that are over 20,000 bytes, by `wc -c` at c2dc0834c2 - `docs/worktrees.md` (57,111), `rust/guard/shared/src/tree/program.rs` (36,188), `scripts/land-tooling.sh` (23,484) and `.claude/agents/escalation-check.md` (21,160) - are each edited at the lines `grep -n 'docs/guards\.md'` finds, and read only around them. The whole build's lists that FR-015 and FR-016 ask of the plan (SC-010, SC-011) are owed with the later sections (Summary).

- **D9 When T01 is built (FR-012, SC-007).** T01's commit is the feature's first build commit. It is made on 2026-12-07 only while the coordinating session's record of that date (FR-012) still serves - no 479 work that can go ahead without the GM has arisen since it - which the session confirms when it dispatches T01; otherwise T01 waits for 479 to close. This plan states the condition and does not judge whether it holds. T01 needs nothing of 479's ident format or checker (FR-012).

## Review history

- 2026-12-07, round 1: FAITHFUL.

## Task sections

### T01 (the split of `docs/guards.md`, the feature's first build commit: spec FR-014, SC-009, FR-005, FR-008, FR-012; plan D1 to D9)

- **Approach**: three jobs, one commit. (1) The split: a script divides the split commit's parent `docs/guards.md` by D1's rule into `docs/guards/<NN>-<section>.md` (D3), each part a pure slice (D2), and `git rm`s `docs/guards.md`; 13 parts at 5fe69722fb, recomputed on the parent. (2) The index `docs/guards/CLAUDE.md` (D4): every part with its section, line range, byte count and first and last row words, each table's columns, the parts' place as a working step, and D7's rule for a new guard's row. (3) The pointers and the tools' path lists (D6): the live pointers to `docs/guards/CLAUDE.md`; `tooling()` and its refusal message to `docs/guards/*`; the overlap REGISTRY's entry dropped, `class()` reading `docs/guards/` as `registry`, and its test moved; `rust/guard/src/guards/builder_confine_hooks/background.rs` and `rust/guard/shared/src/tree/program.rs` are HELD (`make guard-edit`). No file is read whole that is over 20,000 bytes (D8).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the split | D5's four checks: `cmp` of the parent against the parts' concatenation, no part over 20,000 bytes, every part named in the index, `docs/guards.md` absent; the overlap test with a part's path; FR-008's search finding only test fixtures and dated records | no engine output changes | none | - |

### T01 Approach (checklist part A)

1. **The goal, in the world.** No agent reads `docs/guards.md` whole again: its lines stand, unchanged and in order, in parts under `docs/guards/` of at most 20,000 bytes, found through `docs/guards/CLAUDE.md`, and no live pointer or tool's path list names the removed file.
2. **The constraints.** FR-014, SC-009 (the split, its checks, its tools' paths in the same task); FR-005 (the file removed in the split's commit); FR-008 (pointers name the index, tools' lists follow to the parts; fixtures and dated records left); FR-012, SC-007 (the first build commit, and when); plan D1 to D9.
3. **Where each comes from.** G: the GM 2026-12-07, "doing the guard work might require splitting up guards.md first"; his question's shape, "many files within a docs/guards/ directory with a small docs/guards/CLAUDE.md serving as an index". O: the plan's measurements at c2dc0834c2 (202,276 bytes, 343 lines, 13 parts by D1's rule at 5fe69722fb; FR-008's search, 44 files).
4. **Do they describe the world here?** D1's rule is run on the split commit's parent, and FR-008's search run again, at the build; the parts and the files moved are what they find, not the plan's counts.
5. **The order.** The feature's first build commit, before every other task (FR-014); made on 2026-12-07 while the session's record of that date serves, else after 479 closes (D9). It needs nothing of 479's format or checker.
6. **The exits.** Green: D5's four checks, the overlap test and `make quick` pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** D5's four checks' output in the tick note; FR-008's search finds only the test fixtures and dated records FR-008 leaves.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a file split and its pointers moved (FR-014).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - a split by a stated rule; nothing is adopted or declined on a measurement here.

