# 481-guard-process-idents - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-07 -->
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

<!-- plan-archive: archived 2026-12-07 -->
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

<!-- plan-archive: archived 2026-12-07 -->
### T11 (the parts' relative links, one level off since T01 moved them from `docs/` to `docs/guards/` - 89 links, none resolving, 2026-12-07: spec FR-014, SC-009, FR-008; plan D2, D13, D16, D24)

- **Approach**: two jobs, one commit, red-first (D24). (1) The check: a check of `rust/gate/crates/checks/src/checks/documents/` that resolves each relative link target of each `docs/guards/*.md` from the file's own directory and names each that resolves to no file (a standing directory resolves, D24), with its self-test on a fixture part holding a target written for `docs/`, and its real-tree test asserting no problem; both fail first, the real-tree one at the base on the 89 targets the plan measured at dbe15c065b (re-measured at the base). (2) The targets: in each part, each relative link's target rewritten for `docs/guards/`, nothing else of its line changed; the 11 dead before the split repointed by D24's rule (a command to `scripts/gates/l7r-gate.sh`, a file 449 deleted to its successor or the nearest standing directory), each named in the tick note; lines 10-13 of `docs/guards/CLAUDE.md` changed as D24 says. The rewrite is a script over the targets, not an edit of each part read whole; each part is under 20,000 bytes (D23). Nothing of 479's is needed (D10).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the links | the new check's self-test and real-tree test, red then green; `make rust-test CRATE=rust/gate/crates/checks`; D16's comparison of each part with `git show 21ef4242a4:docs/guards/<part>`, link targets blanked, finding every line | no engine output changes | none | - |

### T11 Approach (checklist part A)

1. **The goal, in the world.** An agent that follows a link in a part of the split reaches the file it names, and a link that resolves to no file fails a test before it lands.
2. **The constraints.** FR-014 and SC-009 (the split's lines unchanged, judged at its commit; D24's reading); FR-008 (a tool's path list names no file that is gone); D2 (the parts are pure slices at the split), D13 and D16 (link targets blanked in every comparison), D24.
3. **Where each comes from.** O: D24's measurement at dbe15c065b, 89 relative links in 10 parts, none resolving from `docs/guards/`, 11 dead from `docs/` as well; the task line the coordinating session filed (a317102c75), "rewrite each relative link in docs/guards/*.md for its new directory, and make the split's own test fail on a link that resolves to no file, red-first".
4. **Do they describe the world here?** The script is run again at the task's base; a part changed since (D7's new rows) is measured with the rest, and the counts in the tick note are the base's.
5. **The order.** After T01 (its tree holds 21ef4242a4). Before T05 and T06, the first tasks that move a part's lines (D24). In any order with T02 and T04.
6. **The exits.** Green: the check's tests and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The real-tree test passing with no problem listed; the script's count of targets resolving from `docs/guards/` equal to its count of targets, in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: a reader of a part who follows any of its 89 relative links reaches no file, since T01 moved the lines one directory down and left the targets as written for `docs/` (D2); no check caught it, because none resolves a part's links.

**Found and left?**
- The 11 targets dead before the split (D24: six commands written as link targets, five files feature 449 deleted), which the new check fails on: fixed here, by D24's rule. observed 2026-12-07, method: the script of D24 over every `](...)` target of `docs/guards/[0-9]*.md`, each tested from `docs/` and from `docs/guards/`.

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

<!-- plan-archive: archived 2026-12-07 -->
### Section 3: the parts' relative links (T11)

Measured in the coordinator tree on 2026-12-07 at dbe15c065b (T01's parts as 21ef4242a4 made them), by a script over `docs/guards/[0-9]*.md` that takes each `](...)` target but a URL and a bare `#` anchor, drops a `#` and what follows, and tests the path with `os.path.exists` from `docs/guards/` and from `docs/`: 89 relative links in 10 of the 13 parts; none resolves from `docs/guards/`; 78 resolve from `docs/`, the directory they were written for; 11 resolve from neither, dead before the split. Of the 11, six have a command as their target, not a path (`../l7r-gate measure gatecost`, `../l7r-gate check file-scale`, `../l7r-gate check house-style-delta`, `../l7r-gate check research-pointers`, `../scripts/gates/l7r-gate.sh record stale-terms`, `../scripts/gates/l7r-gate.sh record fragment-move`), and five name files feature 449 deleted (`scripts/hooks/lib/hm_arbiter.py`, 46386c5712; `scripts/hooks/lib/hm_approval.py`, 8942a2628f; `scripts/gates/check-function-cap.py` and `l7r/diagram/ci/CLAUDE.md`, ad8097a50b; `l7r/diagram/tools/claims.py`, baee11705f; `git log --diff-filter=D`). `docs/guards/CLAUDE.md`'s lines 10-13 say a part's links were written from `docs/` and that `cat docs/guards/[0-9]*.md` is the old file byte for byte.

- **D24 T11 rewrites link targets only, and a check keeps them resolving.**
  - What changes: in each part, each relative link's target, and nothing else of the line - its link text, the words around it and the line's place in its part stay. A target written for `docs/` takes one more `../` level (`../CLAUDE.md` becomes `../../CLAUDE.md`, `worktrees.md` becomes `../worktrees.md`). The plan's choice: D16's and D22's comparisons blank link targets on both sides, so a line whose target alone changed is still found where it moves (SC-002), and a line with other words changed would be found nowhere. The plan's reading, for `spec-fidelity` to judge: FR-014's "every line ... stands, unchanged" is the split's, judged at its commit against its parent (SC-009), so a later change of a target is not against it; D13 makes the same change when a row moves.
  - The 11 targets dead before the split, the plan's choice, the simpler route that lets the check below pass with no exemption, each fixed here and named in the tick note: a command target becomes the script that runs it, `../../scripts/gates/l7r-gate.sh` (the link text keeps the command); a deleted file's target becomes the file that took its job, found from the commit that deleted it and a `grep` of the name it was ported under, or, where the builder finds none, the nearest directory of the old path that still stands (`../../l7r/diagram/` for `l7r/diagram/ci/CLAUDE.md`).
  - The check. "The split's own test" of the task line has no file: T01's checks (D5) were run by hand and recorded in its commit message, and its one committed test change is the overlap class test (`rust/gate/crates/land/src/land/carry/tests/overlap.rs`, a path's class). So T11 writes it, the plan's choice of place: a check of the documents checks (`rust/gate/crates/checks/src/checks/documents/`, beside `claude_md_quotes.rs`), whose tests read the real tree and which `make rust-test` runs again whenever a file they read changes (that module's header). It reads each `docs/guards/*.md`, the index among them, takes each relative link's target as the script above does, resolves it from the file's own directory, and returns a problem naming the file, its line and the target for each that resolves to no file - a standing directory counts as resolving (the script's `exists`; none of the 78 live targets is a directory, but the fallback above may make one); its real-tree test asserts the list is empty. Red-first: its self-test, on a fixture holding a part under `docs/guards/` with a target written for `docs/`, fails before the check is written and passes once it is, and the real-tree test fails at T11's base before the targets are rewritten. The check covers `docs/guards/` alone, the task line's reach; the moved rows' targets in `dev/process/` and `rust/guard/CLAUDE.md` are D13's, checked by their movers.
  - The index: T11 changes lines 10-13 of `docs/guards/CLAUDE.md` to say a part's links resolve from `docs/guards/`, and that `cat docs/guards/[0-9]*.md` is the old file but for its link targets, the split's commit (21ef4242a4) holding it byte for byte.
  - The order: after T01, in a tree that holds 21ef4242a4; before T05 and T06, the first tasks that move a part's lines, so each mover rewrites a target from `docs/guards/` (D13); in any order with T02 and T04. It needs nothing of 479's (D10).
  - FR-008's path list: the check names `docs/guards/` by path, the directory the index stays in at the close, so no move follows it (D22, item 2); D22's search leaves out its `"docs/guards/"` as it does D6's.

<!-- plan-archive: archived 2026-12-07 -->
### T04 (the split of `rust/guard/CLAUDE.md`, which the harness loads whole into every builder that reads a file under `rust/guard/`: spec FR-015, SC-010, FR-012; plan D15, D23)

- **Approach**: three jobs, one commit. (1) The split: a script divides the parent's `rust/guard/CLAUDE.md` table by area, over line ranges, into `rust/guard/guide/<NN>-<area>.md` - as built at e969c6fdda, `01-crate.md`, `02-shared.md` and `03-guards.md` (D15; FR-015's (a) to (d)): each part opens with a heading and a short note and repeats the table's header and separator, its rows a pure slice of the parent's, every row once. (2) The index, at `rust/guard/CLAUDE.md`: the parent's preamble and closing lines verbatim, beside a table of the parts with each part's rows' lines and bytes in the parent and when to look there, and where a new line goes (D15). (3) The path lists: the overlap `class()` (`rust/gate/crates/land/src/land/carry/overlap.rs`) reads a path under `rust/guard/guide/` as `registry`, with its test; `tooling()` of `scripts/land-tooling.sh` gains `rust/guard/guide/*`; FR-008's `grep -rln 'rust/guard/CLAUDE\.md'` run again and any other path list it finds moved. The file is not read whole: the script works over the parent's line ranges for each area, and the index's words come from each part's first and last lines by `sed -n`. Nothing of 479's is needed (D10).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the split | D15's checks: the parent's table rows sorted against the parts' rows, equal, no duplicate; each part's rows in the parent's order; the index's preamble and closing lines the parent's, verbatim; no part and not the index over 20,000 bytes; every part named in the index; every relative link resolving; the overlap test with a path under `rust/guard/guide/` | no engine output changes | none | - |

### T04 Approach (checklist part A)

1. **The goal, in the world.** A builder that reads a file under `rust/guard/` loads a small index, not the whole file; every row of the old file's table stands unchanged in the part for its area, in the old file's order within it, found through the index, and its preamble and closing lines stand in the index.
2. **The constraints.** FR-015, its (a) to (d), and SC-010 (the split, its checks, the tools' paths in the same task); FR-012 (after FR-014's split); plan D15, and D1's rule for a part that would later pass 20,000 bytes.
3. **Where each comes from.** G: the GM 2026-12-07, "same with any other .md file we need to read a lot". O: 477 T102's measurement, `rust/guard/CLAUDE.md` attached whole 434 times from 2026-11-30 to 2026-12-07, of 535 reads for 2.70M entry tokens (`dev/measurements/2026-12-07/477-t102-md-reads/`, D15); D15's count of the harness's loads in the builders' transcripts; and `wc -c`. S: the shape by area, the coordinating session's brief for T04 (2026-12-07), "an index plus a part per area", FR-015's (a) to (d).
4. **Do they describe the world here?** The areas and their line ranges are read on the split commit's parent (0c3bc66dfb), so the parts are what the parent gives, not the plan's counts.
5. **The order.** After T01 (FR-012). Before T05, which adds a part and its line in the index (D17), and T06 (D15). In any order with T02.
6. **The exits.** Green: D15's checks, the overlap test and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** D15's checks' output in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a file split (FR-015).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

<!-- plan-archive: archived 2026-12-07 -->
### T02 (the count of the idents the guard table's rows come to, the first measurement: spec FR-004, FR-003, SC-003, FR-012; plan D10, D11, D12, D14, D23)

- **Approach**: two jobs, one commit. (1) Read `docs/guards/01-guard-table.md` to `08-guard-table.md` and `13-knob-table.md`, each once, and sort each row and each knob into the process decisions it enforces (D11), naming each row's citation file, each exception with its class and each `runner?` row (D12, its search run again and recorded in the tick note) and the part task that writes each ident's directory (D14). (2) Write the record, `dev/measurements/<date>/481-t02-count/count.jsonl` and `groups.tsv` (D11), and name it as `check audit-register` asks. No ident directory and no citation is written. 479's format and checker must stand in the tree (D10). No file under `rust/` is opened with the Read tool (D11); `docs/process-idents.md` is read at its sections (D23).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the count | `count.jsonl` one line with `date`, `command`, `base` and the counts; `groups.tsv` a line for every row of parts 01 to 08 and every knob of part 13; `git diff --stat` naming no path under `dev/process/` | no engine output changes | none | - |

### T02 Approach (checklist part A)

1. **The goal, in the world.** The decisions the guard table enforces are known and counted before any is written: each row and each knob has its idents, and the count stands with its date and how it was taken.
2. **The constraints.** FR-004, FR-003, SC-003 (the count, the grouping, before any ident); FR-012 (479's format in the tree); plan D10 to D12, D14, D23.
3. **Where each comes from.** G: the GM's question, 2026-12-07, "each guard (or in some cases each set of guards) gets a process ident"; the proposal he approved, item 2, "counting them is the first measurement". O: the parts as T01 made them (21ef4242a4).
4. **Do they describe the world here?** The parts are read at the task's base, a row added since T01 counted with the rest; the base is the record's `base`.
5. **The order.** After T01. Before every part task (T06 to T10, T12 to T14), T15 and T16, which read its record. In any order with T04 and T05.
6. **The exits.** Green: the record's two files written and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `groups.tsv` holds a line for every row and knob of the parts at the base (`grep -c` of each part's rows against its lines), and `count.jsonl` the count; D12's search and each exception's evidence (`ls`, `git log --diff-filter=D`, the successor `grep`) in the tick note, and each `runner?` row named there for the session's MODE 1 ruling.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a measurement (FR-004).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - the count is recorded (D11), and nothing is adopted or declined on it; its file under `dev/measurements/` is named as `check audit-register` asks (D11).

<!-- plan-archive: T04 to T04 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
