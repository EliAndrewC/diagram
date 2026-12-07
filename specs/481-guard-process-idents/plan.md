# Implementation Plan: guards carry process idents; docs/guards.md goes away

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-07 | **Spec**: `spec.md`

**Input**: `spec.md` (FAITHFUL at round 2, c850deda45); `request.md`, read whole: "The question", "The proposal he approved", "His approval", "His addition" and "His sequencing change" (all 2026-12-07).

## Summary

The feature starts with its first build commit, the split of `docs/guards.md` (spec FR-014, SC-009; FR-012, SC-007). This plan is drafted in sections, by the coordinating session's instruction (2026-12-07): this amendment is its first section, the split alone, built as one task, T01.

**The second section** (D10 to D23, drafted 2026-12-07 after T01 was handed in at 21ef4242a4, built but not yet landed) is the rest of the build, T02, T04 to T10 and T12 to T18: FR-004's count (T02, D11); the split FR-015 asks for (T04, D15; T03 withdrawn, 477 T110 having split `rust/gate/CLAUDE.md` first); FR-009's move (T05, D17); the idents and citations of FR-001 to FR-003, one task a guard-table part, in order (T06 to T10, T12 to T14; D12 to D14); FR-011's and FR-010's moves (T15, T16; D18, D19); the view and FR-013's route (T17, D20, D21); and the close - the parts' removal, FR-007's index, the pointers' and path lists' last move (T18, D22). D23 holds the whole build's file lists for FR-015 and FR-016 (SC-010, SC-011). The "(Summary)" of D4 is answered by D22, and of D8 by D23.

**The third section** (D24, drafted 2026-12-07) is T11, a `[bugfix]` of T01 the coordinating session filed: the parts' relative links, written for `docs/` and one level off in `docs/guards/`, rewritten, and a check that fails on a link resolving to no file.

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

### Section 2: the rest of the build (T02, T04 to T10, T12 to T18)

Measured in the coordinator tree on 2026-12-07 at cb4248fd16 unless a decision says otherwise, by `wc -c`, `grep -n` and `awk` sums of `length($0)+1` under `LC_ALL=C`, never by reading a large file whole. T01 was handed in at 21ef4242a4 (built in the coordinator tree, not yet landed; its box is ticked at its landing) with D1's 13 parts, their byte counts those D1 lists (`wc -c docs/guards/*`), and `docs/guards.md` gone; `docs/guards.md` had not changed since 5fe69722fb, so a line number below "of the parent" is a line of 21ef4242a4's parent, whose `docs/guards.md` is blob 62663bf8e5 (`git rev-parse 21ef4242a4^:docs/guards.md`). Where T01's landing gives the split another commit id, "21ef4242a4" below means the split's landed commit; its parent's `docs/guards.md` is that same blob. T11 is a `[bugfix]` the coordinating session filed against T01 (the parts' relative links), the third section's (D24).

- **D10 What each step needs of 479, and when (FR-012, SC-007).** 479's ident format and its checker stand in the coordinator tree at cb4248fd16: `docs/process-idents.md` states the format, and `l7r-gate check process-idents`, a phase of `make quick`, reported "4 ident(s), 18 citation(s) in 7 file(s)" there (its run inside `make task-add`, 2026-12-07). A task that writes or checks an ident - T02 (FR-004's recorded count), T06 to T10 and T12 to T14 (FR-001 to FR-003), T15 (FR-011), T16 (FR-010), T17 (FR-006, FR-013) and T18 - is built only in a tree where both stand, as FR-012 asks; this plan states the condition and does not judge it for each build. T04 (FR-015's split) and T05 (FR-009's move) need nothing of 479's. Every ident is checked by `check process-idents` as it stands when the ident is written; where 479 changes its format after an ident of this feature is written, T18 brings each ident to the format as it then stands (FR-012, SC-001). Every task here comes after T01, the first build commit (FR-014), so the feature has started and new 479 work does not hold them (FR-012, the session's reading).

- **D11 The count and its record (FR-004, FR-003, SC-003).** T02 reads the guard table's parts (`docs/guards/01-guard-table.md` to `08-guard-table.md`) and the knob table's (`13-knob-table.md`), each once (D23), and sorts each row of the guard table into the process decisions it enforces, FR-003's grouping: a row serving two decisions comes to both, several rows serving one come to its one ident. Each decision is an ident named by 479's form (`docs/process-idents.md`, "The ident names the decision, not its outcome" and "The ident's form"); where one of the four idents standing under `dev/process/` is already the decision, the row comes to it. 479's `CONCERN_FITS_EXISTING_IDENT` has no procedure yet, so each such judgment is the builder's, recorded in the count's record, as that ident's `decision.md` says. The count is the number of idents the rows come to, the new and the existing told apart. This spec states no expected count, and neither does this plan. The plan's choices, where FR-004 leaves the place to it:
  - The record is `dev/measurements/<the count's date>/481-t02-count/`, outside every ident, since SC-003 has it written before any ident of this feature exists, and the place this repository keeps a dated measurement. Its `count.jsonl` is one JSON line, 479's form for a measurement (`date` and `command`): `date`, `command` (how it was counted, in words: the builder's sorting of each row, since no one command counts decisions), `base` (the commit its parts were read at), and the counts of rows, knobs, idents, new idents and existing idents. Saved under `dev/measurements/`, it is named by an audit register entry or the push refuses it (`check audit-register`, 451 T320): T02 names it in a `dev/audits/` entry or passes it with `AUDIT_ENTRY_OK="<reason>"`, recorded by the tool, whichever that check's message asks.
  - Beside it `groups.tsv`, one line a row: the part, the row's line in the part, the first 60 bytes of its first cell (a GUESS, enough to tell rows apart), the file its citation goes in (D12), its idents, and the task that writes each ident's directory (the first part task holding a row of it, D14); one line a knob: its name, its ident, and `new` where it needs an ident of its own (D18); and one line for each exception of D12, with its class, and for each row D12 marks `runner?`. A TSV and not Markdown: each later step reads its own lines by `grep`, never the whole file (D23).
  - T02 writes no ident directory and no citation, so SC-003's "before the first ident" holds by construction; its commit is the record's.
  T02 does not open a file under `rust/` with the Read tool (it names a row's file from the row and `ls`), so it does not wait on T04 (D15).

- **D12 Where a guard cites its idents (FR-001, SC-001).** A row's citation goes in the file its mechanism cell names first among the citation reader's roots (`rust/gate`, `rust/guard`, `scripts`, the Makefile, `.claude/agents`, `docs`: `docs/process-idents.md`, "The citation, in each kind of file"); a row that says "same script" or "the same hooks" takes the file of the row before it; a row whose mechanism is a JSON knob file cites in the code that reads it (479's table); a row whose mechanism names only files outside the roots (`tests/`, `l7r/`) cites in the file under the roots that runs it, which T02 names. The plan's choice, the simpler route: one line at the file's head, read there and nowhere else (D23) - in a Rust file a `//! PROCESS: <IDENT>, <IDENT>` line in its opening module doc, which no setting takes ("a module's `//!` doc does not count", `docs/process-idents.md`, "Settings and their baseline"), so no setting's citation changes and no baseline line moves until T15 (D18); in a script a `# PROCESS:` line in its header comment; in an agent file an `<!-- PROCESS: ... -->` line after its front matter; in the Makefile a `# PROCESS:` line above the target. A file serving several rows carries one line naming every ident they come to. A guard source under `rust/guard/src/` or `rust/guard/shared/src/` (but its tests), a `scripts/hooks/*.sh` or the root `Makefile` is HELD: `make guard-edit FILE=<file> WHY="<reason>"` before the first edit. Each citation is also a process claim, owed a `process-drift` check (`make claims-owed KIND=process`); those checks are report-only and no landing waits on them (`docs/process-idents.md`, "Process claims"), so the part tasks leave them owed, to the process reviewer's cadence.
  EXCEPTION, for `spec-fidelity` to rule on (its round 1 on this section, 2026-12-07, ruled classes (a) and (b) LEGITIMATE and an open third class, "a row where T02 finds no file under the roots that runs it", NOT LEGITIMATE; that class is gone, and what it caught is (a)'s second case): a row whose guard has no source in this repository cites nowhere, and its text still moves (D13), so SC-001 is read over the other rows. Two classes, and no other (line numbers are of blob 62663bf8e5, at cb4248fd16):
  - (a) A RETIRED row, which comes to an ident whose `ident.json` carries `retired`, `replaced_by` the ident that took its rule or `null` (479's format). First, a row the table marks RETIRED whose guard was deleted: the rows opening "both perf bookends exist (VI) - RETIRED" (line 54) and the two opening "RETIRED (feature 449 T223" (lines 103, 104), whose sources (`perf_ab.py`, the `make perf-gate` phase) are gone. Second, a row every one of whose mechanism files is gone from the tree and whose check has no successor, a retired guard in substance though not marked one: "gone" is shown by `ls` of each file its mechanism cell names, at the base, and `git log --diff-filter=D --oneline -1 -- <file>` naming the commit that deleted it; "no successor" by `grep -rln '<the check's name>'` over the citation reader's roots finding no file that runs it, a hit that is the row's own text in a guard-table part not counted. At cb4248fd16 that is two rows. The row opening "the type check is one-shot pyrefly" (line 96: `TYPECHECK` in the skill Makefile, `[tool.pyrefly]` in its `pyproject.toml`, `tests/tooling/test_typecheck.py`, the test deleted in ad8097a50b, 449 T78; `grep -rln 'TYPECHECK\|test_typecheck'` over the roots finds only the row itself, `docs/guards/05-guard-table.md`, 2026-12-07), which gets an ident with `retired`. And the row opening "a function past **100 statements**" (line 108; `docs/guards/06-guard-table.md` line 8: ruff's `PLR0915` count, run by `scripts/gates/check-function-cap.py`, deleted in ad8097a50b, 449 T78; `grep -rln` over the roots finds, beside the row itself, the path table of `rust/gate/crates/tree/src/checks.rs` and its tests, and the old copy `docs/guards/12-old-claude-md.md`, none of which runs it; the table's `"function-cap"` arm runs nothing, since no caller asks for that check, and is left as it is), found by T02 at 0c3bc66dfb (8e7bba6787, `groups.tsv`), which gets an ident with `retired`. Not of the class: the row opening "the box that lands open RETIRED" (line 95), which the `grep` below finds but whose mechanism (`speckit.rs`, `tick/refusal.rs`) stands, so it cites like any other row; and the rows at lines 105 and 107, which name deleted files but whose checks run from files under the roots (`sync-with-main.sh`; `checks.rs`, for `check file-scale`), so they cite there by the rule above.
  - (b) The one user-level guard outside the repository, a single ruled row and not a class to be added to: the row opening "**IN A CONTAINER, A MISSING PROGRAM IS A REMINDER OF SUDO**" (line 126, `~/.claude/hooks/missing-program-hook.sh`). The harness runs it from `~/.claude/settings.json` and the Makefile runs only its self-test, so no file under the roots runs it.
  - The search that gives the members, which T02 runs again at its base and records in its tick note: `grep -n 'RETIRED'` over `docs/guards/01-guard-table.md` to `08-guard-table.md`, then, for every row, the existence check of (a) over the files its mechanism cell names. A member of (a) is a row these find that meets (a); (b) is its one row. The plan's choice, beside the verdict's search: `grep -n '~/'` over the same parts, for a mechanism outside the repository; any row it finds but (b)'s is checked by the rule above: it cites in its source under the roots where that source stands, and is a `runner?` row only where T02 finds no runner under the roots. At cb4248fd16 the grep finds rows 60, 76, 85 and 116, whose sources stand under the roots, so none is `runner?`.
  - Not an exception: a row whose mechanism still stands but whose runner T02 does not find under the roots. T02 lists it in `groups.tsv` marked `runner?`, and it comes back to the coordinating session for a MODE 1 ruling by `spec-fidelity` before the part task holding it is dispatched; that task cites it as the ruling says.
  T02 names each exception, with its class, in `groups.tsv`. For the same reason SC-002, which looks for a row's text in an ident its guard cites, is read for an exception row against the ident `groups.tsv` names for it (ruled LEGITIMATE for (a) and (b)).

- **D13 What a row moves to (FR-002, FR-003, SC-002).** Each row moves whole and verbatim, both cells, as one line, into the `decision.md` of each ident it comes to, under a heading `## Its guards` opened by the guard table's two header lines (`| rule | mechanism |` and its separator), so a row serving two decisions stands in both. The plan's choice within 479's format, where FR-002 leaves it to the plan: 479 puts "the decision, stated as what it is, and its motivation" in `decision.md` (`docs/process-idents.md`, "The directory and its files"); a row's rule is the decision and its ruling and its why are its motivation, so all three go there, and its other columns with them (FR-002), since the row is whole. `history.md` takes the dated entry 479 asks for each change: which task moved which rows (by their opening words) from which part, at which commit. Verbatim and undivided, so no word is lost and the removal check is a `grep` a line (D16). The one change a moved line takes is a relative link rewritten for its new directory, since a link written for `docs/` (or for `docs/guards/`, after T11) points nowhere from `dev/process/<IDENT>/`. A new ident's `decision.md` opens with `# <IDENT>: <the decision in a line>` and `## The decision`, a statement of what its rows enforce in the builder's words, before `## Its guards`. Its `ident.json`, the plan's choices: `label` `RULED` where a row quotes the GM's ruling with its date (the record of his words named as `check gm-attributions` requires), else `CONVENTION`, the builder's reading of the rows; `values` `[]` until T15; `triggers` one `event`, `{"kind": "event", "case": "a guard citing it misfires, or its escape is used, as make guard-log shows"}`; `enforcement` one `tool` entry for each file citing it; `self_assessment` `{"none": "no self-assessment checklist yet; its guards' firings are recorded by FR-013's route (481 plan D21)"}`.

- **D14 The part tasks, and their order (FR-001 to FR-003, FR-005).** One task for each guard-table part as T01 made them: T06 to T10 for parts `01` to `05`, T12 to T14 for `06` to `08`. Each has three jobs: (1) write or extend the directories of its rows' idents (D13); (2) cite them in its rows' guard sources (D12); (3) move its rows and remove its part (D16). They run in that order, each after the one before it lands: an ident's rows may sit in several parts, so two part tasks may write one `dev/process/<IDENT>/`; the builder writes the directory where `groups.tsv` names its task as the writer, and adds rows and a `history.md` entry to it where not. A part is at most 20,000 bytes of rows, about 11 of the proposal's 86 rows, which one builder reads once. A row added to a part after T02's base (D7's rule) is moved by its part's task: its builder sorts it as T02 would and adds its line to `groups.tsv`, marked `late`. When T14 removes `08-guard-table.md`, the part D7 sends a new guard's row to, it changes D7's line of `docs/guards/CLAUDE.md`: from then a guard written by another feature records its rule in the `decision.md` of the ident it cites, as 479's rule already asks of a new hook.

- **D15 The CLAUDE.md split FR-015 asks for (T04; SC-010).** The harness loads a directory's `CLAUDE.md` whole into an agent's context when the agent reads a file under it: of the first 40 transcripts over 200 KB modified in the ten hours to 2026-12-07 10:50 under `~/.claude/projects/` (`find -mmin -600 -size +200k`), 8, all of builders' trees `b1`, `b2` and `b4`, hold a `Contents of /diagram/.worktrees/b<n>/rust/gate/CLAUDE.md` line, and 2 of them a `.../rust/guard/CLAUDE.md` line too (`grep -o`, 2026-12-07). That "reads whole" covers these loads rests on a measurement, not a reading: 477 T102 counted the `.md` files read from 2026-11-30 to 2026-12-07 15:00Z over every transcript, a folder's `CLAUDE.md` attached as a `nested_memory` when a file under it is read among them (`dev/measurements/2026-12-07/477-t102-md-reads/results.md`, by its `md_reads.py`), and found `rust/guard/CLAUDE.md` (32,840 bytes then) read 535 times by 443 transcripts in that week, 434 of the reads its attachment whole as a `nested_memory` (97 by Bash, 4 by Read: `md_reads.txt`), for 2,704,168 entry tokens (2.70M) over the 535, the third costliest `.md` file read; and `rust/gate/CLAUDE.md` attached 654 times, 14.24M entry tokens over its 955 reads. The coordinating session's words for it, 2026-12-07: "attached whole as a nested_memory to 434 transcripts in a week, 2.70M entry tokens". The tasks from T05 on read files under `rust/guard/` or `rust/gate/` (the guard sources D12 cites in; T15's constants; T17's checker; T18's `overlap.rs`), so each of their builders has those directories' `CLAUDE.md` files whole.
  - `rust/gate/CLAUDE.md` was 115,765 bytes at cb4248fd16, but 477 T110 split it later that day (56b374fe8e) into a 13,340-byte index and one `CLAUDE.md` per crate, each at most 13,880 bytes but `rust/gate/crates/lane/CLAUDE.md` (22,988); no guard row or knob names a file under `rust/gate/crates/lane/` (`grep -o 'rust/gate/crates/[a-z_]*/'` over the parts), so no step loads that one, and FR-015 leaves nothing under `rust/gate/` to split. T03, filed for that split before 56b374fe8e was seen, is withdrawn.
  - `rust/guard/CLAUDE.md`, 33,013 bytes in 151 lines at cb4248fd16, is a `.md` file over 20,000 bytes that more than one step reads whole - attached whole 434 times in the week 477 T102 measured, of 535 reads for 2.70M entry tokens, above - so FR-015 splits it, in T04: after T01 (FR-012: FR-015's splits come after FR-014's) and before T05, the first step that reads it. The division as T04 built it (handed in at e969c6fdda, 2026-12-07, on the file as 0c3bc66dfb held it, unchanged at the commit's parent a7eb94f967: 33,279 bytes in 152 lines, one `#` heading and one 132-line file table, no level-2 heading): by area, three parts named `rust/guard/guide/<NN>-<area>.md`, `<NN>` their order from `01` - `01-crate.md` (the crate's surface, binary and suite tooling: rows 18 and 141-147; 1,733 bytes), `02-shared.md` (the `l7r_shared` crate, `shared/`: rows 19-63; 13,474) and `03-guards.md` (the guards, `src/guards.rs` and `src/guards/`: rows 64-140; 18,168), the index 2,908 - measured by `git cat-file -s e969c6fdda:<path>`, the same at 9c30c1473c, 2026-12-07; T04's commit subject gives its largest part as 18,169 bytes, one byte over that measure, and the figures here stand. Each part opens with a heading and a short note and repeats the table's header and separator; each of the 130 rows stands in exactly one part, in the parent's order within it, the order across parts the areas' (`01-crate.md` holds rows 18 and 141-147 ahead of `02-shared.md`'s 19-63); the parent's lines 1-14 and 148-152 (the preamble and the closing lines) stand in the index - the shape FR-015's (a) to (d) and SC-010 state, amended to it on 2026-12-07. Why by area: one part for each area a reader looks for, as 477 T110 split `rust/gate/CLAUDE.md` into an index and a part for each crate; D1's rule, applied to this file, gives lines 1-80 and 81-152, cutting the guard rows in the middle of their list. This replaces this bullet's text as round 3 found it FAITHFUL (D1's and D2's rule, 2 parts named `<NN>-guard.md`): the coordinating session's brief for T04 told its builder to follow 477 T110's model, "an index plus a part per area", and the builder did; the choice is the session's, not the GM's words and not the builder's. No part and not the index is over 20,000 bytes.
  - The index is the file's own path, the plan's choice, the simpler route: the new `rust/guard/CLAUDE.md` names each part with its line range and byte count in the parent and what it holds, as D4's index does, so the directory the parts sit under has a `CLAUDE.md` index (FR-015), the harness loads the small index in place of the whole, and no pointer moves. The files naming `rust/guard/CLAUDE.md` (FR-008's `grep -rln` with its exclusions, 2026-12-07) are docs, agent files and `kind: adopted` registers, which name the index still; two test files that use the path as sample data (`rust/gate/crates/tree/src/stamp/tests.rs`, `rust/gate/crates/plan/src/plan/lint/deferral/tests.rs`); and dated records under `dev/measurements/`. No tool reads it at a fixed path. As T04 built it, the index (2,908 bytes) keeps the parent's lines 1-14 and 148-152 verbatim beside a table of the parts, each with its rows' lines and bytes in the parent and when to look there. It says where a new line goes: a new row into its area's part, in its place among that area's rows; a part that would pass 20,000 bytes divided again by whole lines (D1), the new part named in the index; a new area a new part. A later task of this feature that adds a row or a passage to the file writes it into a part by that rule, not into the index (T04's report, 2026-12-07): T05's move goes into a new part (D17).
  - The path lists follow the file to its parts, in the split's own task (FR-015): the overlap `class()` reads a `CLAUDE.md` as `registry` by its name, and reads a path under `rust/guard/guide/` as `registry` too, since a task adds its line to its area's part as it added it to the file, with its test; `tooling()` of `scripts/land-tooling.sh` takes `*/CLAUDE.md` and gains `rust/guard/guide/*`. T04 runs the `grep -rln` again and moves any other path list it finds; as built, it moved `.claude/agents/escalation-check.md`'s pointer to the guard list to `guide/03-guards.md`, and left the rest, which name the index.
  - Checks, as T04 ran them (its commit message and report, 2026-12-07), in place of D5's `cmp` of the parent's file against the parts' concatenation, which FR-015's (a) to (d) make fail for this split: the parent's 130 table rows sorted against the parts' rows, equal, no duplicate; each part's rows in the parent's order; the index's lines 1-14 and 148-152 the parent's, verbatim; `wc -c` showing no part and not the index over 20,000 bytes; each part's name found in the index by `grep -F` (3 of 3); each relative link resolving from its own file's directory; and the overlap test, red first, with `rust/guard/guide/03-guards.md` (classed `other` by the old `class()`, `registry` after).
  477 T111, filed from 477 T102's measurement to split the same file after FR-009's move into an index and one `CLAUDE.md` for each of `src/guards/` and `shared/`, is withdrawn as a duplicate of this T04 (the coordinating session's ruling, 2026-12-07; 477's tasks.md at 1ad78edca6): T04 owns the file's split, FR-015's, made before the first step that reads it, by the division above.

- **D16 Removing a part (FR-005).** A part is removed (`git rm`), and its line in `docs/guards/CLAUDE.md` with it, by the task that moves its last lines, once every line of it but the blank ones and the `---` rules stands whole in a file the moves wrote (the idents' `decision.md` and `history.md`, `rust/guard/CLAUDE.md` and its parts under `rust/guard/guide/` (D15, D17), the archive file of D19): for each line, `grep -Fxq` over those files passes, a heading line counted where its words stand as a heading of any level, and each line compared with its links' targets blanked on both sides (`sed -E 's/\]\([^)]*\)/]()/g'`), since D13 rewrites them. The output goes in the tick note. The plan's choice: every move is verbatim (D13, D17 to D19), so one `grep` a line shows FR-005's "every line of it stands where FR-002, FR-009, FR-010 or FR-011 puts it".

- **D17 "Writing a guard" and the guard table's preamble (FR-009, T05).** After T04, T05 moves `09-writing-a-guard.md` (lines 132-215 of the parent, 7,899 bytes) verbatim into a new part of `rust/guard/CLAUDE.md`, `rust/guard/guide/04-writing-a-guard.md`, under its own `## Writing a guard`, and with it the guidance among the lines of `01-guard-table.md` before the guard table's header (lines 1-38 of the parent, 2,892 bytes), placed by what each says (`spec-fidelity`'s round 1 on this section, 2026-12-07):
  - Where, a part and not the index: the coordinating session's direction for this amendment (2026-12-07), after T04's report ("T05, which writes into the index, should add rows to a part, not to the index"). Size does not force it: the index with the move would be about 13,000 bytes, under 20,000. The ground is the GM's addition (2026-12-07): "we should make sure we're not blowing through our token budget by reading and processing any especially large files over and over again" - the index is attached whole to every agent that reads a file under `rust/guard/`, and the move is read by the agent that writes or changes a guard. Which part is the plan's choice, the simpler route: a new one, by the index's own rule that a new area is a new part, since `03-guards.md` (18,168 bytes) and the move (about 10,100) together pass 20,000; T05 names it in the index's table of parts, "look here when" writing or changing a guard, and opens it with a heading and a note as T04's parts are. Its relative links are rewritten for `rust/guard/guide/` (D13). FR-009 states this place (amended 2026-12-07): a part that `rust/guard/CLAUDE.md` names, so the text is no longer attached with every read under `rust/guard/` but read from its part, found through the index.
  - Lines 12-17 (625 bytes, "Reading the rows in the develop branch layout") and 21-38 (1,597 bytes: the test companion, the terse message, the short hook command) go to that part. The plan's choice: they are guidance on writing and reading a guard, as "Writing a guard" is, so they go where FR-009 puts that. EXCEPTION, for `spec-fidelity` to rule on, ruled LEGITIMATE in that round: FR-005 names the places of FR-002, FR-009, FR-010 and FR-011, and these lines are neither a row nor one of the proposal's three parts; the plan reads them as FR-009's.
  - Lines 1-10 (663 bytes: the title, the "split out of `../CLAUDE.md`" note, "Load this file when") describe `docs/guards.md` itself, which is gone, so they go to the archive file (D19), as D18 sends the knob table's heading; in `rust/guard/CLAUDE.md` or its parts they would state a false "Load this file when" and a false "CLAUDE.md keeps the one-row-per-guard table" in a file the harness attaches whole. EXCEPTION, as D18's, ruled LEGITIMATE for D18 in that round. T05 writes the archive file first (D19).
  - Lines 11, 18 and 20 are blank and 19 is a `---` rule, which D16's check passes over.
  The new part then holds about 10,100 bytes of moved text (7,899 + 625 + 1,597, with its heading and note), under 20,000 (`wc -c`), and the index gains one row. The index's own "Reading the rows in the develop branch layout" paragraph is the guard crate's, in other words than lines 12-17 (compared 2026-12-07), and stays. `09-writing-a-guard.md` is removed (D16); the preamble's lines stay in `01-guard-table.md` until T06 removes it, D16's check finding lines 12-17 and 21-38 in `rust/guard/guide/04-writing-a-guard.md` and lines 1-10 in the archive file.

- **D18 The knob table (FR-011, T15).** After T14, T15 moves each row of `13-knob-table.md` (33 knobs at cb4248fd16: its section's 35 lines opening `|`, `git show cb4248fd16:docs/guards.md | sed -n '300,$p' | grep -c '^|'` (the section from its heading at line 300; `13-knob-table.md` at 0c3bc66dfb gives the same 35), less the header and separator; T02 counted 33 at 0c3bc66dfb, 8e7bba6787, where this decision said 34) verbatim into the `decision.md` of the ident `groups.tsv` names for it, under `## Its knobs` opened by the knob table's header lines, with a `history.md` entry; where the knob has a constant, it gives the ident a `values` entry, `{name, value, date, measurement, at: "<file>:<NAME>"}`, which 479's value match compares with the constant's literal, writes `PROCESS: <IDENT>` in the constant's doc comment, and drops its baseline line with `scripts/gates/l7r-gate.sh check process-idents --prune` (`docs/process-idents.md`, "Settings and their baseline"). A knob with no constant (`SHARD_BAR_S` at cb4248fd16) gets its row and no `values` entry. An existing ident's `label` stands; a new ident takes its knob's label, a `MEASURED` one with one `measurements.jsonl` line naming the results its row cites, with its `date` and `command`, as the checker requires. The knob table's heading and the paragraph before its table describe the table itself, which is gone after the move, so they go to the archive file (D19) - the plan's choice; EXCEPTION, for `spec-fidelity` to rule on, as D17's. Which knobs get an ident of their own (FR-011, "the plan names which"): by rule, a knob goes to the ident of the decision it serves, sorted by T02 as a row is; a knob whose decision no ident of this feature covers gets a new ident, which T15 writes, marked `new` in `groups.tsv`. The file a knob sits in does not settle it: only 3 of the 33 knobs' files are named by their full path in a guard row at cb4248fd16 (`rust/guard/shared/src/builder_brief.rs`, `MEASURES_MAX`; `rust/guard/shared/src/builder_queue.rs`, `BUILDERS`; `rust/gate/crates/tree/src/stamp.rs`, `STAMP_KEEP`), so the names are T02's, by this rule.

- **D19 The old copy of the root CLAUDE.md's guard table (FR-010, T16).** After T15, T16 moves `10-old-claude-md.md` to `12-old-claude-md.md` (lines 216-299 of the parent, 49,737 bytes; 67 rows under the header `| guard | what it does | escape |`). Each row goes verbatim to the `history.md` of the ident or idents of the decision it covers (FR-010), as a dated entry headed with where it was (what the root `CLAUDE.md`'s guard table said, moved to `docs/guards.md` on 2026-10-17, 383 amendment 6) and opened by the copy's header lines; a row covering two decisions stands in both. Which decision a row covers (`spec-fidelity`'s round 1 on this section, 2026-12-07):
  - A guard cell naming a file whose `PROCESS:` line (`grep -h 'PROCESS:'`, after T14) names one ident decides it: the row goes to that ident.
  - Otherwise the builder sorts the row as T02 sorts a guard row (D11) and records each such sorting in the tick note: a cell naming only a make target or "the gate" (at cb4248fd16, seven rows: `make work-budget-review`, `make counters-inert`, `make work-budget-bundle`, `make land` twice, `make rust-tooling`, "the gate"), and a cell whose file cites several idents, as `sync-with-main.sh` will (D12), of which the row covers only some ("at push, in `sync-with-main.sh`").
  - Only a row that covers no decision of this feature goes to the archive file, with the section's heading and note, and its subsection "What the root CLAUDE.md said of the guards, as of 2026-12-04" (lines 290-299 of the parent), which covers no one decision. The archive file, which FR-010 has the plan name: `specs/481-guard-process-idents/archive/old-claude-md-guards.md`, where this repository keeps a feature's archived text (`specs/449-rust-codebase/archive/`, `specs/451-time-retro-and-efficiency/archive/`), and a dated record under FR-008's EXCEPTION. T05 writes it first, with the preamble's lines 1-10 (D17); T15 adds the knob table's heading and paragraph (D18), and T16 the rest.

- **D20 The view of what is enforced (FR-006, T17).** The target's name, which FR-006 leaves to the plan: `make guards` (no target of that name stands, `grep -n '^guards:' Makefile`). It runs `l7r-gate check process-idents --view`, which reads the citations with the checker's own reader (`rust/gate/crates/checks/src/checks/process_idents/`, its roots and rules) and each `dev/process/<IDENT>/ident.json` every time it runs, and prints, for each file that cites an ident, a line with the file and its idents, and under it, for each ident, what its `ident.json` gives (FR-006): its `label`, its `values` (the knobs T15 puts there), its `triggers`, its `enforcement`, its `self_assessment`, and its `retired` where it stands, a line each; a `GUESS` or `NONE` citation names no decision and is left out. Nothing is written to a file (FR-006: no copy to drift). The plan's choice, the simpler route: the view prints every citing file, the table's guards among them, not the guards alone, since a list of which files are guards would be a copy to drift. Its test is SC-005's: in a fixture tree, a guard gaining a `PROCESS:` line prints the ident under it on the next run, with no other edit. The root `Makefile` is HELD (`make guard-edit`); `docs/make-targets.html` is `make quick`'s `make-docs` to regenerate. It reads no part, so it goes after T06 (D21), not after the last part task; the `CLAUDE.md` files it loads under `rust/gate/` are 477 T110's, each under 20,000 bytes (D15).

- **D21 FR-013's route, from the guard log to an ident's measurements (T17).** The route uses tools that stand: `make guard-log GUARD=<name> SINCE=<date>` lists a guard's firings by event (`blocked`, `rewrote`, `escaped`, `reminded`), and `make audit`'s second step counts each guard's; their counts for the guards citing an ident are written as one JSON line of that ident's `measurements.jsonl`, with its `date`, its `command` and the counts. The plan's choice, the simpler route (FR-013's "can", not "must"): no new tool; T17 writes the route in `docs/process-idents.md`, a paragraph under "The directory and its files" (edited at that heading, D23), and one line for one ident T06 wrote, SC-008's one line (the spec's GUESS). A `measurements.jsonl` is a named file of 479's directory, refused only where missing under `MEASURED`, so the line stands under any label.

- **D22 The close (FR-005, FR-007, FR-008, SC-004 to SC-006; T18).** After T05 and T14 to T17, T18 has three jobs:
  1. FR-007's index. The plan makes `docs/guards/CLAUDE.md` FR-007's index - the choice FR-005 and FR-007 leave to it, and D4's "(Summary)" answered - rewritten small: what is enforced is `make guards`; a guard's rule, ruling and why are in the `decision.md` of the idents it cites, under `dev/process/<IDENT>/`; writing a guard is `rust/guard/CLAUDE.md`'s; what moved to no decision is the archive file (D19). It names no part, and not the removed file's path (D4). The plan's choice, the simpler route: the index keeps the path every live pointer has named since T01 (D6), so FR-008's move at the close is none, each pointer naming FR-007's index already, and its search shows that.
  2. D6's path lists follow the parts to where their content went (FR-008: "to the parts and then to where their content goes"), the ident directories only (`spec-fidelity`'s round 1 on this section, 2026-12-07): `tooling()`'s `docs/guards/*` becomes `dev/process/*/*`, and the overlap `class()`'s case for a path under `docs/guards/` becomes one for a path in a directory under `dev/process/` (`dev/process/*/*`), its test moved with it; a path there ending `.jsonl` stays `record-log`, the class `class()` tries first. The files directly under `dev/process/`, which hold none of the moved content (`reviewer-notes.md`, `coverage-sources.md`, `coverage.jsonl`), keep their routes and classes; the test asserts `dev/process/reviewer-notes.md` keeps its class. T11's link check (D24) keeps its `docs/guards/`, the directory the index stays in, so it names no file that is gone.
  3. The closing checks, their output in the tick note: `ls docs/guards/` shows `CLAUDE.md` alone (SC-004); `check process-idents` passes and every row of `groups.tsv` but D12's exceptions has its citation in its file (`grep -n 'PROCESS:'`, SC-001); every row of the guard table in 21ef4242a4's parent stands whole in the `decision.md` of an ident its guard cites - for D12's exception rows, the ident `groups.tsv` names - by D16's `grep` over `git show 21ef4242a4^:docs/guards.md` (SC-002); each knob row in an ident and each old-copy passage in a `history.md` or the archive file, the same way (SC-004); FR-008's search, `grep -rlnE "docs/guards(\.md|/[0-9*\"'])"` with its exclusions (the removed file, a part, and the `docs/guards/*` and `"docs/guards/"` of D6's path lists and of T11's link check, D24), finding only the test fixtures and dated records FR-008 leaves (SC-006); and each ident at 479's format as it then stands (D10).

- **D23 The files the build reads, for the token budget (FR-015, FR-016; SC-010, SC-011).** This answers D8's "(Summary)". Each builder runs `wc -c` on a file before it reads one; a file over 20,000 bytes that this list does not name (the tree moved) is read by the route below for its kind, and named in the tick note.
  - The `.md` files a step reads whole (SC-010): the guards split's parts, each read by T02 and again by its own task, each at most 20,000 bytes, so none is FR-015's; `docs/guards/CLAUDE.md` (4,554 bytes at 21ef4242a4); `rust/guard/CLAUDE.md` (33,013), loaded whole by the harness into every builder from T05 on, as it was 434 times in the week 477 T102 measured (535 reads, 2.70M entry tokens, D15) - FR-015's split, T04 (D15) - and after it its index (2,908 bytes as T04 built it) and its three parts by area (1,733, 13,474 and 18,168), with a fourth from T05 (about 10,100, D17), each at most 20,000; the `CLAUDE.md` files under `rust/gate/` as 477 T110 left them, each loaded whole and each under 20,000 but the lane crate's, which no step loads (D15). FR-015 splits `rust/guard/CLAUDE.md` and no other.
  - The `.md` files over 20,000 bytes a step reads in part, so not whole and not split: `docs/process-idents.md` (29,723), read by its sections between `grep -n '^## '` lines - "The ident's form" to "`ident.json`" (lines 31-127, 7,026 bytes) by T02 and the ident tasks, "Settings and their baseline" by T15, "The checker and what is owed" by T17; `specs/481-guard-process-idents/spec.md` (29,790) and this plan, read through `make plan-section T=<task> CITED=1` and the FR lines a section names, by `grep`; `.claude/agents/escalation-check.md` (21,160) and `.claude/agents/round-arbiter.md` (20,728), where a citation may go (D12), at their first 20 lines. A `decision.md` or `history.md` a task extends is appended to, not read. Not read by any step: `dev/process/reviewer-notes.md` (241,162), `docs/worktrees.md` (57,111), `docs/efficiency-tooling.md` (50,276).
  - The files not `.md` over 20,000 bytes a step reads (FR-016, SC-011), with one route for all, the plan's choice from FR-016's: no step reads one whole; each is read at the lines `grep -n` finds and the lines around them - a citation at the file's head (D12), a constant at its `const` line (D18), the Makefile at its target - and the count's record serves every later step in place of a re-read of rows (D11). They are: the guard sources by the spec's own `find` (35): under `rust/guard/shared/src/guards/`: `event_log_hooks.rs`, `event_log_hooks/fields.rs`, `event_log_hooks/filed.rs`, `feature_approval_hooks.rs`, `house_style_hooks.rs`, `set_down_hooks.rs`, `set_down_hooks/idle.rs`; under `rust/guard/src/guards/`: `builder_brief_hooks.rs`, `clone_sync_hooks.rs`, `context_cap_hooks.rs`, `coordinator_hooks.rs`, `escalation_hooks.rs`, `escalation_hooks/owed.rs`, `escalation_hooks/promise.rs`, `finished_run_hooks.rs`, `finished_run_hooks/runs.rs`, `gate_write_hooks.rs`, `gate_write_hooks/inert.rs`, `guard_file_hooks.rs`, `idle_tests_hooks.rs`, `make_only_hooks.rs`, `no_branch_hooks/descent.rs`, `no_poll_hooks.rs`, `phase_source_hooks/search.rs`, `pool_idle_hooks.rs`, `pool_idle_hooks/handover.rs`, `readme_hooks.rs`, `review_round_hooks.rs`, `scratch_sweep_hooks/sweep.rs`, `scratch_sweep_hooks/sweep/cargo.rs`, `scratch_sweep_hooks/sweep/leftovers.rs`, `shell_check_hooks.rs`, `stall_watchdog_hooks/pass.rs`, `static_runs_hooks.rs`, `workflow_hooks.rs`; the other files a guard row or the knob table names by path, or the view's checker, over 20,000 (35, by `grep -oE` of the paths in the parent's lines 39-131 and of the knob table's, tests left out): under `rust/gate/crates/`: `arbiter/src/arbiter/bundle.rs`, `checks/src/checks/process_idents/settings.rs`, `checks/src/checks/spec_lint.rs`, `core/src/record/units.rs`, `land/src/land/cheap.rs`, `measure/src/measure/feature_report.rs`, `owed/src/record/owed.rs`, `owed/src/record/owed/answers.rs`, `pages/src/research_claims.rs`, `plan/src/plan.rs`, `plan/src/plan/approach.rs`, `record/src/record/apply_edits.rs`, `reviews/src/reviews/gm_review.rs`, `reviews/src/reviews/ledger_passes.rs`, `reviews/src/reviews/owed.rs`, `rustc/src/rustc/alive.rs`, `task/src/builder_brief.rs`, `task/src/builder_queue.rs`, `task/src/tick.rs`, `task/src/tick/refusal.rs`, `tree/src/stamp.rs`; under `rust/guard/shared/src/`: `builder_brief.rs`, `builder_pool.rs`, `builder_queue.rs`, `checks/rounds.rs`, `speckit.rs`, `speckit/archive.rs`, `tree.rs`; under `rust/guard/src/`: `suite_tools/deps.rs`, `suite_tools/messages.rs`; under `scripts/`: `gates/l7r-gate.sh`, `gates/review-gate.sh`, `hooks/l7r-guard.sh`, `land-tooling.sh`, `sync-with-main.sh`; and the files the tasks edit beside them: the root `Makefile` (264,626; T17, at its target), `dev/process-citation-baseline.jsonl` (65,268; T15, by `--prune`, never by hand) and `scripts/land-tooling.sh` (23,484; T04, T18, at `tooling()`); and `groups.tsv` (D11), whatever its size, by `grep` of a task's own lines. A test file is not read: a citation changes no behavior (Out of scope), so no test changes but T17's, the overlap test of T04 and T18, and T11's new test (D24), each under 20,000 bytes.

### Section 3: the parts' relative links (T11)

Measured in the coordinator tree on 2026-12-07 at dbe15c065b (T01's parts as 21ef4242a4 made them), by a script over `docs/guards/[0-9]*.md` that takes each `](...)` target but a URL and a bare `#` anchor, drops a `#` and what follows, and tests the path with `os.path.exists` from `docs/guards/` and from `docs/`: 89 relative links in 10 of the 13 parts; none resolves from `docs/guards/`; 78 resolve from `docs/`, the directory they were written for; 11 resolve from neither, dead before the split. Of the 11, six have a command as their target, not a path (`../l7r-gate measure gatecost`, `../l7r-gate check file-scale`, `../l7r-gate check house-style-delta`, `../l7r-gate check research-pointers`, `../scripts/gates/l7r-gate.sh record stale-terms`, `../scripts/gates/l7r-gate.sh record fragment-move`), and five name files feature 449 deleted (`scripts/hooks/lib/hm_arbiter.py`, 46386c5712; `scripts/hooks/lib/hm_approval.py`, 8942a2628f; `scripts/gates/check-function-cap.py` and `l7r/diagram/ci/CLAUDE.md`, ad8097a50b; `l7r/diagram/tools/claims.py`, baee11705f; `git log --diff-filter=D`). `docs/guards/CLAUDE.md`'s lines 10-13 say a part's links were written from `docs/` and that `cat docs/guards/[0-9]*.md` is the old file byte for byte.

- **D24 T11 rewrites link targets only, and a check keeps them resolving.**
  - What changes: in each part, each relative link's target, and nothing else of the line - its link text, the words around it and the line's place in its part stay. A target written for `docs/` takes one more `../` level (`../CLAUDE.md` becomes `../../CLAUDE.md`, `worktrees.md` becomes `../worktrees.md`). The plan's choice: D16's and D22's comparisons blank link targets on both sides, so a line whose target alone changed is still found where it moves (SC-002), and a line with other words changed would be found nowhere. The plan's reading, for `spec-fidelity` to judge: FR-014's "every line ... stands, unchanged" is the split's, judged at its commit against its parent (SC-009), so a later change of a target is not against it; D13 makes the same change when a row moves.
  - The 11 targets dead before the split, the plan's choice, the simpler route that lets the check below pass with no exemption, each fixed here and named in the tick note: a command target becomes the script that runs it, `../../scripts/gates/l7r-gate.sh` (the link text keeps the command); a deleted file's target becomes the file that took its job, found from the commit that deleted it and a `grep` of the name it was ported under, or, where the builder finds none, the nearest directory of the old path that still stands (`../../l7r/diagram/` for `l7r/diagram/ci/CLAUDE.md`).
  - The check. "The split's own test" of the task line has no file: T01's checks (D5) were run by hand and recorded in its commit message, and its one committed test change is the overlap class test (`rust/gate/crates/land/src/land/carry/tests/overlap.rs`, a path's class). So T11 writes it, the plan's choice of place: a check of the documents checks (`rust/gate/crates/checks/src/checks/documents/`, beside `claude_md_quotes.rs`), whose tests read the real tree and which `make rust-test` runs again whenever a file they read changes (that module's header). It reads each `docs/guards/*.md`, the index among them, takes each relative link's target as the script above does, resolves it from the file's own directory, and returns a problem naming the file, its line and the target for each that resolves to no file - a standing directory counts as resolving (the script's `exists`; none of the 78 live targets is a directory, but the fallback above may make one); its real-tree test asserts the list is empty. Red-first: its self-test, on a fixture holding a part under `docs/guards/` with a target written for `docs/`, fails before the check is written and passes once it is, and the real-tree test fails at T11's base before the targets are rewritten. The check covers `docs/guards/` alone, the task line's reach; the moved rows' targets in `dev/process/` and `rust/guard/CLAUDE.md` are D13's, checked by their movers.
  - The index: T11 changes lines 10-13 of `docs/guards/CLAUDE.md` to say a part's links resolve from `docs/guards/`, and that `cat docs/guards/[0-9]*.md` is the old file but for its link targets, the split's commit (21ef4242a4) holding it byte for byte.
  - The order: after T01, in a tree that holds 21ef4242a4; before T05 and T06, the first tasks that move a part's lines, so each mover rewrites a target from `docs/guards/` (D13); in any order with T02 and T04. It needs nothing of 479's (D10).
  - FR-008's path list: the check names `docs/guards/` by path, the directory the index stays in at the close, so no move follows it (D22, item 2); D22's search leaves out its `"docs/guards/"` as it does D6's.

## Review history

- 2026-12-07, round 1: FAITHFUL.
- 2026-12-07, round 1 (sections 2 and 3, T02 onward, on 5208a879da): CHANGES REQUIRED, 4 items (D12 retired-row class, no open class; D17 preamble lines 1-10 archived; D19 rows to their decisions; D22 patterns ident directories only), applied.
- 2026-12-07, round 2 (sections 2 and 3, T02 onward, on 39b7255ee2): CHANGES REQUIRED, 1 item (D12 tilde-grep rows not runner?), applied.
- 2026-12-07, round 3 (sections 2 and 3, T02 onward, on c0b4a72884): FAITHFUL.
- 2026-12-07, round 1 (rust/guard's split as built and T02's items, on 8f5c6bd37f): CHANGES REQUIRED, 2 items (T19 unrequested, withdrawn from feature; D12 class (a) grep hits), applied.
- 2026-12-07, round 2 (rust/guard's split as built and T02's items, on c68b6c1365): CHANGES REQUIRED, 1 item (T20 one ident, departure EXCEPTION), applied.
- 2026-12-07, round 3 (rust/guard's split as built and T02's items, on 57238eb1eb): FAITHFUL.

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

### T05 ("Writing a guard" and the guard table's preamble into a part of `rust/guard/CLAUDE.md`, `rust/guard/guide/04-writing-a-guard.md`, the preamble's lines 1-10 to the archive file: spec FR-009, FR-005, FR-010; plan D16, D17, D19)

- **Approach**: two jobs, one commit. (1) Add `docs/guards/09-writing-a-guard.md` whole, and lines 12-17 and 21-38 of the parent (the guidance of `docs/guards/01-guard-table.md` before its table's header line), to a new part, `rust/guard/guide/04-writing-a-guard.md`, opened by a heading and a note as T04's parts are and named in the index's table of parts (D15, D17), verbatim but for relative links rewritten for `rust/guard/guide/` (D13), "Writing a guard" under its own `## ` heading; and lines 1-10 of the parent (the title, the split-out note, "Load this file when") to the archive file, `specs/481-guard-process-idents/archive/old-claude-md-guards.md`, which T05 writes first (D17, D19). (2) D16's check over part 09, then `git rm` of it and its line in `docs/guards/CLAUDE.md`; part 01 stays for T06. Nothing of 479's is needed (D10).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the move | D16's `grep -Fxq` over every line of part 09 and of part 01's preamble lines 12-17 and 21-38, in `rust/guard/guide/04-writing-a-guard.md`, and of lines 1-10, in the archive file; none of lines 1-10 in `rust/guard/CLAUDE.md` or a part under `rust/guard/guide/`; `wc -c` of `rust/guard/guide/04-writing-a-guard.md` and of `rust/guard/CLAUDE.md` each at most 20,000; the new part named in `rust/guard/CLAUDE.md` (`grep -F`); `docs/guards/09-writing-a-guard.md` absent and not named in `docs/guards/CLAUDE.md` | no engine output changes | none | - |

### T05 Approach (checklist part A)

1. **The goal, in the world.** "Writing a guard" stands in a part of `rust/guard/CLAUDE.md`, `rust/guard/guide/04-writing-a-guard.md`, which the index (attached to every agent that reads a file under `rust/guard/`) names for writing or changing a guard, and its part under `docs/guards/` is gone.
2. **The constraints.** FR-009 ("Writing a guard" to `rust/guard/CLAUDE.md`, into `rust/guard/guide/04-writing-a-guard.md`, a part the index names); FR-005 (its part removed once its lines stand there); FR-010 (the archive file the plan names, for the preamble's lines 1-10); SC-004; plan D16, D17 and D17's two EXCEPTIONS for the preamble, D19.
3. **Where each comes from.** G: the proposal he approved, item 4, "'Writing a guard' to `rust/guard/CLAUDE.md`". O: the parts as T01 made them and T11 left them; the index and its parts as T04 left them (D15).
4. **Do they describe the world here?** The parts are read at the task's base; `wc -c` of the new part and of the index after the move, not the plan's 10,100 bytes, is what is checked.
5. **The order.** After T04 (D15) and T11 (D24), so its part's link targets are written for `docs/guards/`. Before T06, whose part's preamble it places, and T18. In any order with T02.
6. **The exits.** Green: D16's check and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** D16's output and `wc -c` of `rust/guard/guide/04-writing-a-guard.md` and `rust/guard/CLAUDE.md` in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a move (FR-009).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T06 (the idents of the guard table's part 01, `docs/guards/01-guard-table.md`: spec FR-001 to FR-003, FR-005, SC-001, SC-002, FR-012; plan D10 to D14, D16)

- **Approach**: three jobs, one commit (D14). (1) The idents: for each ident `groups.tsv` names for the part's rows (`grep` of its lines for part 01), write its directory where `groups.tsv` names this task its writer, else add to it - `decision.md` (D13: the decision, then `## Its guards` with the rows), a dated `history.md` entry, `ident.json` (D13's fields); a row added since T02's base sorted as T02 would and added to `groups.tsv`, marked `late` (D14). (2) The citations: a `PROCESS:` line at the head of each row's citation file (D12), each HELD file through `make guard-edit` first; D12's exceptions, classes (a) and (b), cite nowhere, and a row `groups.tsv` marks `runner?` cites as its MODE 1 ruling says, the task not dispatched before that ruling stands (D12). (3) The move and removal: each row verbatim into its idents' `decision.md` (D13), D16's check over the part, then `git rm` of the part and its line in `docs/guards/CLAUDE.md`. The part's preamble lines, before its table's header, are found by D16's check where T05 put them: lines 12-17 and 21-38 in `rust/guard/guide/04-writing-a-guard.md`, lines 1-10 in the archive file (D17). 479's format and checker must stand in the tree (D10). A file over 20,000 bytes is read at the lines `grep -n` finds (D23).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the part | `check process-idents` passing over the new idents and citations; each row's citation file showing its `PROCESS:` line (`grep -n`); D16's `grep -Fxq` over every line of the part; the part absent and not named in the index | no engine output changes | none | - |

### T06 Approach (checklist part A)

1. **The goal, in the world.** Each guard of the part's rows names, in its source, the decisions it carries out, and each row's rule, ruling and why stand in those decisions' files; the part is gone.
2. **The constraints.** FR-001 to FR-003 (the citations, the rows' moves, the grouping); FR-005 (the part removed once its lines stand elsewhere); FR-012 (479's format in the tree); SC-001, SC-002; plan D10 to D14, D16, and D12's EXCEPTION.
3. **Where each comes from.** G: the GM's question, 2026-12-07, "should any guard be itself the result of a process decision, and therefore each guard (or in some cases each set of guards) gets a process ident? The latter makes sense to me"; the proposal he approved, items 1 and 2. O: T02's record.
4. **Do they describe the world here?** The part is read at the task's base; a row T02 did not count is sorted here (D14); a citation file is found by `ls` at the base, not taken from the row on trust.
5. **The order.** After T02, T04, T05 and T11 (D24). Before T07.
6. **The exits.** Green: `check process-idents`, D16's check and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every row of the part has its citation (or is one of D12's exceptions) and stands in its idents' `decision.md`, and the part is gone; D16's output in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: citations and a move (FR-001, FR-002).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T07 (the idents of the guard table's part 02, `docs/guards/02-guard-table.md`: spec FR-001 to FR-003, FR-005, SC-001, SC-002, FR-012; plan D10 to D14, D16)

- **Approach**: three jobs, one commit (D14). (1) The idents: for each ident `groups.tsv` names for the part's rows (`grep` of its lines for part 02), write its directory where `groups.tsv` names this task its writer, else add to it - `decision.md` (D13: the decision, then `## Its guards` with the rows), a dated `history.md` entry, `ident.json` (D13's fields); a row added since T02's base sorted as T02 would and added to `groups.tsv`, marked `late` (D14). (2) The citations: a `PROCESS:` line at the head of each row's citation file (D12), each HELD file through `make guard-edit` first; D12's exceptions, classes (a) and (b), cite nowhere, and a row `groups.tsv` marks `runner?` cites as its MODE 1 ruling says, the task not dispatched before that ruling stands (D12). (3) The move and removal: each row verbatim into its idents' `decision.md` (D13), D16's check over the part, then `git rm` of the part and its line in `docs/guards/CLAUDE.md`. 479's format and checker must stand in the tree (D10). A file over 20,000 bytes is read at the lines `grep -n` finds (D23).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the part | `check process-idents` passing over the new idents and citations; each row's citation file showing its `PROCESS:` line (`grep -n`); D16's `grep -Fxq` over every line of the part; the part absent and not named in the index | no engine output changes | none | - |

### T07 Approach (checklist part A)

1. **The goal, in the world.** Each guard of the part's rows names, in its source, the decisions it carries out, and each row's rule, ruling and why stand in those decisions' files; the part is gone.
2. **The constraints.** FR-001 to FR-003 (the citations, the rows' moves, the grouping); FR-005 (the part removed once its lines stand elsewhere); FR-012 (479's format in the tree); SC-001, SC-002; plan D10 to D14, D16, and D12's EXCEPTION.
3. **Where each comes from.** G: the GM's question, 2026-12-07, "should any guard be itself the result of a process decision, and therefore each guard (or in some cases each set of guards) gets a process ident? The latter makes sense to me"; the proposal he approved, items 1 and 2. O: T02's record.
4. **Do they describe the world here?** The part is read at the task's base; a row T02 did not count is sorted here (D14); a citation file is found by `ls` at the base, not taken from the row on trust.
5. **The order.** After T06 lands (D14). Before T08.
6. **The exits.** Green: `check process-idents`, D16's check and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every row of the part has its citation (or is one of D12's exceptions) and stands in its idents' `decision.md`, and the part is gone; D16's output in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: citations and a move (FR-001, FR-002).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T08 (the idents of the guard table's part 03, `docs/guards/03-guard-table.md`: spec FR-001 to FR-003, FR-005, SC-001, SC-002, FR-012; plan D10 to D14, D16)

- **Approach**: three jobs, one commit (D14). (1) The idents: for each ident `groups.tsv` names for the part's rows (`grep` of its lines for part 03), write its directory where `groups.tsv` names this task its writer, else add to it - `decision.md` (D13: the decision, then `## Its guards` with the rows), a dated `history.md` entry, `ident.json` (D13's fields); a row added since T02's base sorted as T02 would and added to `groups.tsv`, marked `late` (D14). (2) The citations: a `PROCESS:` line at the head of each row's citation file (D12), each HELD file through `make guard-edit` first; D12's exceptions, classes (a) and (b), cite nowhere, and a row `groups.tsv` marks `runner?` cites as its MODE 1 ruling says, the task not dispatched before that ruling stands (D12). (3) The move and removal: each row verbatim into its idents' `decision.md` (D13), D16's check over the part, then `git rm` of the part and its line in `docs/guards/CLAUDE.md`. 479's format and checker must stand in the tree (D10). A file over 20,000 bytes is read at the lines `grep -n` finds (D23).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the part | `check process-idents` passing over the new idents and citations; each row's citation file showing its `PROCESS:` line (`grep -n`); D16's `grep -Fxq` over every line of the part; the part absent and not named in the index | no engine output changes | none | - |

### T08 Approach (checklist part A)

1. **The goal, in the world.** Each guard of the part's rows names, in its source, the decisions it carries out, and each row's rule, ruling and why stand in those decisions' files; the part is gone.
2. **The constraints.** FR-001 to FR-003 (the citations, the rows' moves, the grouping); FR-005 (the part removed once its lines stand elsewhere); FR-012 (479's format in the tree); SC-001, SC-002; plan D10 to D14, D16, and D12's EXCEPTION.
3. **Where each comes from.** G: the GM's question, 2026-12-07, "should any guard be itself the result of a process decision, and therefore each guard (or in some cases each set of guards) gets a process ident? The latter makes sense to me"; the proposal he approved, items 1 and 2. O: T02's record.
4. **Do they describe the world here?** The part is read at the task's base; a row T02 did not count is sorted here (D14); a citation file is found by `ls` at the base, not taken from the row on trust.
5. **The order.** After T07 lands (D14). Before T09.
6. **The exits.** Green: `check process-idents`, D16's check and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every row of the part has its citation (or is one of D12's exceptions) and stands in its idents' `decision.md`, and the part is gone; D16's output in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: citations and a move (FR-001, FR-002).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T09 (the idents of the guard table's part 04, `docs/guards/04-guard-table.md`: spec FR-001 to FR-003, FR-005, SC-001, SC-002, FR-012; plan D10 to D14, D16)

- **Approach**: three jobs, one commit (D14). (1) The idents: for each ident `groups.tsv` names for the part's rows (`grep` of its lines for part 04), write its directory where `groups.tsv` names this task its writer, else add to it - `decision.md` (D13: the decision, then `## Its guards` with the rows), a dated `history.md` entry, `ident.json` (D13's fields); a row added since T02's base sorted as T02 would and added to `groups.tsv`, marked `late` (D14). (2) The citations: a `PROCESS:` line at the head of each row's citation file (D12), each HELD file through `make guard-edit` first; D12's exceptions, classes (a) and (b), cite nowhere, and a row `groups.tsv` marks `runner?` cites as its MODE 1 ruling says, the task not dispatched before that ruling stands (D12). (3) The move and removal: each row verbatim into its idents' `decision.md` (D13), D16's check over the part, then `git rm` of the part and its line in `docs/guards/CLAUDE.md`. 479's format and checker must stand in the tree (D10). A file over 20,000 bytes is read at the lines `grep -n` finds (D23).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the part | `check process-idents` passing over the new idents and citations; each row's citation file showing its `PROCESS:` line (`grep -n`); D16's `grep -Fxq` over every line of the part; the part absent and not named in the index | no engine output changes | none | - |

### T09 Approach (checklist part A)

1. **The goal, in the world.** Each guard of the part's rows names, in its source, the decisions it carries out, and each row's rule, ruling and why stand in those decisions' files; the part is gone.
2. **The constraints.** FR-001 to FR-003 (the citations, the rows' moves, the grouping); FR-005 (the part removed once its lines stand elsewhere); FR-012 (479's format in the tree); SC-001, SC-002; plan D10 to D14, D16, and D12's EXCEPTION.
3. **Where each comes from.** G: the GM's question, 2026-12-07, "should any guard be itself the result of a process decision, and therefore each guard (or in some cases each set of guards) gets a process ident? The latter makes sense to me"; the proposal he approved, items 1 and 2. O: T02's record.
4. **Do they describe the world here?** The part is read at the task's base; a row T02 did not count is sorted here (D14); a citation file is found by `ls` at the base, not taken from the row on trust.
5. **The order.** After T08 lands (D14). Before T10.
6. **The exits.** Green: `check process-idents`, D16's check and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every row of the part has its citation (or is one of D12's exceptions) and stands in its idents' `decision.md`, and the part is gone; D16's output in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: citations and a move (FR-001, FR-002).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T10 (the idents of the guard table's part 05, `docs/guards/05-guard-table.md`: spec FR-001 to FR-003, FR-005, SC-001, SC-002, FR-012; plan D10 to D14, D16)

- **Approach**: three jobs, one commit (D14). (1) The idents: for each ident `groups.tsv` names for the part's rows (`grep` of its lines for part 05), write its directory where `groups.tsv` names this task its writer, else add to it - `decision.md` (D13: the decision, then `## Its guards` with the rows), a dated `history.md` entry, `ident.json` (D13's fields); a row added since T02's base sorted as T02 would and added to `groups.tsv`, marked `late` (D14). (2) The citations: a `PROCESS:` line at the head of each row's citation file (D12), each HELD file through `make guard-edit` first; D12's exceptions, classes (a) and (b), cite nowhere, and a row `groups.tsv` marks `runner?` cites as its MODE 1 ruling says, the task not dispatched before that ruling stands (D12). (3) The move and removal: each row verbatim into its idents' `decision.md` (D13), D16's check over the part, then `git rm` of the part and its line in `docs/guards/CLAUDE.md`. 479's format and checker must stand in the tree (D10). A file over 20,000 bytes is read at the lines `grep -n` finds (D23).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the part | `check process-idents` passing over the new idents and citations; each row's citation file showing its `PROCESS:` line (`grep -n`); D16's `grep -Fxq` over every line of the part; the part absent and not named in the index | no engine output changes | none | - |

### T10 Approach (checklist part A)

1. **The goal, in the world.** Each guard of the part's rows names, in its source, the decisions it carries out, and each row's rule, ruling and why stand in those decisions' files; the part is gone.
2. **The constraints.** FR-001 to FR-003 (the citations, the rows' moves, the grouping); FR-005 (the part removed once its lines stand elsewhere); FR-012 (479's format in the tree); SC-001, SC-002; plan D10 to D14, D16, and D12's EXCEPTION.
3. **Where each comes from.** G: the GM's question, 2026-12-07, "should any guard be itself the result of a process decision, and therefore each guard (or in some cases each set of guards) gets a process ident? The latter makes sense to me"; the proposal he approved, items 1 and 2. O: T02's record.
4. **Do they describe the world here?** The part is read at the task's base; a row T02 did not count is sorted here (D14); a citation file is found by `ls` at the base, not taken from the row on trust.
5. **The order.** After T09 lands (D14). Before T12.
6. **The exits.** Green: `check process-idents`, D16's check and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every row of the part has its citation (or is one of D12's exceptions) and stands in its idents' `decision.md`, and the part is gone; D16's output in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: citations and a move (FR-001, FR-002).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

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

### T12 (the idents of the guard table's part 06, `docs/guards/06-guard-table.md`: spec FR-001 to FR-003, FR-005, SC-001, SC-002, FR-012; plan D10 to D14, D16)

- **Approach**: three jobs, one commit (D14). (1) The idents: for each ident `groups.tsv` names for the part's rows (`grep` of its lines for part 06), write its directory where `groups.tsv` names this task its writer, else add to it - `decision.md` (D13: the decision, then `## Its guards` with the rows), a dated `history.md` entry, `ident.json` (D13's fields); a row added since T02's base sorted as T02 would and added to `groups.tsv`, marked `late` (D14). (2) The citations: a `PROCESS:` line at the head of each row's citation file (D12), each HELD file through `make guard-edit` first; D12's exceptions, classes (a) and (b), cite nowhere, and a row `groups.tsv` marks `runner?` cites as its MODE 1 ruling says, the task not dispatched before that ruling stands (D12). (3) The move and removal: each row verbatim into its idents' `decision.md` (D13), D16's check over the part, then `git rm` of the part and its line in `docs/guards/CLAUDE.md`. 479's format and checker must stand in the tree (D10). A file over 20,000 bytes is read at the lines `grep -n` finds (D23).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the part | `check process-idents` passing over the new idents and citations; each row's citation file showing its `PROCESS:` line (`grep -n`); D16's `grep -Fxq` over every line of the part; the part absent and not named in the index | no engine output changes | none | - |

### T12 Approach (checklist part A)

1. **The goal, in the world.** Each guard of the part's rows names, in its source, the decisions it carries out, and each row's rule, ruling and why stand in those decisions' files; the part is gone.
2. **The constraints.** FR-001 to FR-003 (the citations, the rows' moves, the grouping); FR-005 (the part removed once its lines stand elsewhere); FR-012 (479's format in the tree); SC-001, SC-002; plan D10 to D14, D16, and D12's EXCEPTION.
3. **Where each comes from.** G: the GM's question, 2026-12-07, "should any guard be itself the result of a process decision, and therefore each guard (or in some cases each set of guards) gets a process ident? The latter makes sense to me"; the proposal he approved, items 1 and 2. O: T02's record.
4. **Do they describe the world here?** The part is read at the task's base; a row T02 did not count is sorted here (D14); a citation file is found by `ls` at the base, not taken from the row on trust.
5. **The order.** After T10 lands (D14). Before T13.
6. **The exits.** Green: `check process-idents`, D16's check and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every row of the part has its citation (or is one of D12's exceptions) and stands in its idents' `decision.md`, and the part is gone; D16's output in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: citations and a move (FR-001, FR-002).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T13 (the idents of the guard table's part 07, `docs/guards/07-guard-table.md`: spec FR-001 to FR-003, FR-005, SC-001, SC-002, FR-012; plan D10 to D14, D16)

- **Approach**: three jobs, one commit (D14). (1) The idents: for each ident `groups.tsv` names for the part's rows (`grep` of its lines for part 07), write its directory where `groups.tsv` names this task its writer, else add to it - `decision.md` (D13: the decision, then `## Its guards` with the rows), a dated `history.md` entry, `ident.json` (D13's fields); a row added since T02's base sorted as T02 would and added to `groups.tsv`, marked `late` (D14). (2) The citations: a `PROCESS:` line at the head of each row's citation file (D12), each HELD file through `make guard-edit` first; D12's exceptions, classes (a) and (b), cite nowhere, and a row `groups.tsv` marks `runner?` cites as its MODE 1 ruling says, the task not dispatched before that ruling stands (D12). (3) The move and removal: each row verbatim into its idents' `decision.md` (D13), D16's check over the part, then `git rm` of the part and its line in `docs/guards/CLAUDE.md`. 479's format and checker must stand in the tree (D10). A file over 20,000 bytes is read at the lines `grep -n` finds (D23).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the part | `check process-idents` passing over the new idents and citations; each row's citation file showing its `PROCESS:` line (`grep -n`); D16's `grep -Fxq` over every line of the part; the part absent and not named in the index | no engine output changes | none | - |

### T13 Approach (checklist part A)

1. **The goal, in the world.** Each guard of the part's rows names, in its source, the decisions it carries out, and each row's rule, ruling and why stand in those decisions' files; the part is gone.
2. **The constraints.** FR-001 to FR-003 (the citations, the rows' moves, the grouping); FR-005 (the part removed once its lines stand elsewhere); FR-012 (479's format in the tree); SC-001, SC-002; plan D10 to D14, D16, and D12's EXCEPTION.
3. **Where each comes from.** G: the GM's question, 2026-12-07, "should any guard be itself the result of a process decision, and therefore each guard (or in some cases each set of guards) gets a process ident? The latter makes sense to me"; the proposal he approved, items 1 and 2. O: T02's record.
4. **Do they describe the world here?** The part is read at the task's base; a row T02 did not count is sorted here (D14); a citation file is found by `ls` at the base, not taken from the row on trust.
5. **The order.** After T12 lands (D14). Before T14.
6. **The exits.** Green: `check process-idents`, D16's check and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every row of the part has its citation (or is one of D12's exceptions) and stands in its idents' `decision.md`, and the part is gone; D16's output in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: citations and a move (FR-001, FR-002).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T14 (the idents of the guard table's part 08, `docs/guards/08-guard-table.md`: spec FR-001 to FR-003, FR-005, SC-001, SC-002, FR-012; plan D10 to D14, D16)

- **Approach**: three jobs, one commit (D14). (1) The idents: for each ident `groups.tsv` names for the part's rows (`grep` of its lines for part 08), write its directory where `groups.tsv` names this task its writer, else add to it - `decision.md` (D13: the decision, then `## Its guards` with the rows), a dated `history.md` entry, `ident.json` (D13's fields); a row added since T02's base sorted as T02 would and added to `groups.tsv`, marked `late` (D14). (2) The citations: a `PROCESS:` line at the head of each row's citation file (D12), each HELD file through `make guard-edit` first; D12's exceptions, classes (a) and (b), cite nowhere, and a row `groups.tsv` marks `runner?` cites as its MODE 1 ruling says, the task not dispatched before that ruling stands (D12). (3) The move and removal: each row verbatim into its idents' `decision.md` (D13), D16's check over the part, then `git rm` of the part and its line in `docs/guards/CLAUDE.md`. With the part gone, D7's line of `docs/guards/CLAUDE.md` is changed as D14 says: a new guard's rule goes to the `decision.md` of the ident it cites. 479's format and checker must stand in the tree (D10). A file over 20,000 bytes is read at the lines `grep -n` finds (D23).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the part | `check process-idents` passing over the new idents and citations; each row's citation file showing its `PROCESS:` line (`grep -n`); D16's `grep -Fxq` over every line of the part; the part absent and not named in the index | no engine output changes | none | - |

### T14 Approach (checklist part A)

1. **The goal, in the world.** Each guard of the part's rows names, in its source, the decisions it carries out, and each row's rule, ruling and why stand in those decisions' files; the part is gone.
2. **The constraints.** FR-001 to FR-003 (the citations, the rows' moves, the grouping); FR-005 (the part removed once its lines stand elsewhere); FR-012 (479's format in the tree); SC-001, SC-002; plan D10 to D14, D16, and D12's EXCEPTION.
3. **Where each comes from.** G: the GM's question, 2026-12-07, "should any guard be itself the result of a process decision, and therefore each guard (or in some cases each set of guards) gets a process ident? The latter makes sense to me"; the proposal he approved, items 1 and 2. O: T02's record.
4. **Do they describe the world here?** The part is read at the task's base; a row T02 did not count is sorted here (D14); a citation file is found by `ls` at the base, not taken from the row on trust.
5. **The order.** After T13 lands (D14). Before T15.
6. **The exits.** Green: `check process-idents`, D16's check and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every row of the part has its citation (or is one of D12's exceptions) and stands in its idents' `decision.md`, and the part is gone; D16's output in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: citations and a move (FR-001, FR-002).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T15 (the knob table's knobs into the idents of the decisions they serve: spec FR-011, FR-005, FR-012; plan D10, D16, D18)

- **Approach**: three jobs, one commit. (1) Each knob row of `docs/guards/13-knob-table.md` verbatim into the `decision.md` of the ident `groups.tsv` names for it, under `## Its knobs`, with a `history.md` entry; each ident marked `new` written with D13's files. (2) Each knob with a constant: its `values` entry in `ident.json` with its `at` (D18); `PROCESS: <IDENT>` in the constant's doc comment, a HELD file through `make guard-edit` first; its baseline line dropped by `scripts/gates/l7r-gate.sh check process-idents --prune`. (3) The table's heading and the paragraph before it to the archive file (D18, D19); D16's check over part 13, then `git rm` of it and its line in the index. 479's format and checker must stand in the tree (D10).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the knobs | `check process-idents` passing, its value match among it; `grep -n 'PROCESS:'` at each constant; no baseline line left for a cited constant; D16's check over part 13; the part absent | no engine output changes | none | - |

### T15 Approach (checklist part A)

1. **The goal, in the world.** Each tooling knob the table listed stands in the ident of the decision it serves, its value compared with its constant by 479's checker, and the knob table is gone.
2. **The constraints.** FR-011 (the knobs to their idents, a new ident only where none covers the decision); FR-005; FR-012; SC-004; plan D10, D16, D18 and D18's EXCEPTION.
3. **Where each comes from.** G: the proposal he approved, item 4, "the knob table to the knobs' own idents". O: T02's record; the knob table as T01 made it.
4. **Do they describe the world here?** Each knob's value is read from its constant at the task's base, not from the row, before its `values` entry is written; a value that differs is recorded in the tick note.
5. **The order.** After T14 (every row's idents written). Before T16 and T18.
6. **The exits.** Green: `check process-idents`, D16's check and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every knob of part 13 stands in an ident, every constant cites it, and the part is gone; D16's output in the tick note.
10. **Before moving a constant.** No constant's value moves; each gains a citation only, and its ident a `values` entry equal to it.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a move (FR-011).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T16 (the old copy of the root CLAUDE.md's guard table, to its decisions' history: spec FR-010, FR-005, FR-012; plan D10, D11, D16, D19)

- **Approach**: two jobs, one commit. (1) For each row of `docs/guards/10-old-claude-md.md` to `12-old-claude-md.md`, the ident or idents of the decision it covers - the one ident its guard cell's file cites (`grep -h 'PROCESS:'`) where that file cites one, else the builder's sorting as T02 sorts a guard row, each such sorting in the tick note (D19) - and the row verbatim into each one's `history.md` as D19's dated entry; the rows that cover no decision of this feature, the section's heading and note, and the subsection "What the root CLAUDE.md said of the guards, as of 2026-12-04" to `specs/481-guard-process-idents/archive/old-claude-md-guards.md` (D19). (2) D16's check over the three parts, then `git rm` of each and its line in the index. Each part is read once (D23). 479's format and checker must stand in the tree (D10).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the copy | D16's check over every line of parts 10 to 12; the three parts absent; `check process-idents` passing | no engine output changes | none | - |

### T16 Approach (checklist part A)

1. **The goal, in the world.** What the root `CLAUDE.md` once said of each guard stands in the history of the decisions that guard carries out, the rest in the feature's archive, and the copy's parts are gone.
2. **The constraints.** FR-010 (each passage to the `history.md` of the decision it covers, else the archive the plan names); FR-005; FR-012; SC-004; plan D10, D11 (the sorting of a row no single citation decides), D16, D19.
3. **Where each comes from.** G: the proposal he approved, item 4, "the 50 KB copy of the old CLAUDE.md to the `history.md` of the decisions it covers (or an archive)". O: the citations T06 to T14 wrote.
4. **Do they describe the world here?** A single-ident file's ident is read from its citation at the task's base, not from T02's record, since a part task may have sorted a late row; a row the builder sorts is sorted against the idents standing at the base.
5. **The order.** After T15. Before T18.
6. **The exits.** Green: D16's check, `check process-idents` and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Every line of parts 10 to 12 stands in a `history.md` or the archive file, and the parts are gone; D16's output, and each row the builder sorted with its idents, in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a move (FR-010).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T17 (the view of what is enforced, and FR-013's route: spec FR-006, FR-013, SC-005, SC-008, FR-012; plan D10, D20, D21)

- **Approach**: three jobs, one commit. (1) `l7r-gate check process-idents --view` in `rust/gate/crates/checks/src/checks/process_idents/`, reading the citations with the checker's own reader and each `ident.json` on every run, and its test, SC-005's (D20). (2) `make guards` in the root `Makefile` (HELD: `make guard-edit FILE=Makefile` first), its `##` line saying what it prints. (3) FR-013's route as a paragraph of `docs/process-idents.md` (D21), and one `measurements.jsonl` line for an ident T06 wrote, from `make guard-log` for its guards, with its `date` and `command` (SC-008). 479's format and checker must stand in the tree (D10).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the view | its test: a fixture guard gaining a `PROCESS:` line shows the ident on the next run with no other edit; `make guards` printing the idents T06 wrote; `check process-idents` passing with the new `measurements.jsonl` line | no engine output changes | none | - |

### T17 Approach (checklist part A)

1. **The goal, in the world.** What is enforced is printed from the guards' citations and the idents' files each time it is asked, so it cannot drift; and a decision's measurements take its guards' firings by a route that is written down and used once.
2. **The constraints.** FR-006 (a make target, printed on demand, not committed); FR-013 (the route possible, not required of every ident); FR-012; SC-005, SC-008; plan D10, D20, D21.
3. **Where each comes from.** G: the proposal he approved, item 3, "'What is enforced' is a view generated by a make target from the guards' `PROCESS:` citations and each `ident.json`, so it cannot drift", and item 5, "each decision's `measurements.jsonl` can take its guards' firings and escapes from `make audit` and `make guard-log`".
4. **Do they describe the world here?** The reader is the checker's as it stands at the task's base, so the view reads what `check process-idents` reads.
5. **The order.** After T06 (D21). Before T18. In any order with T07 to T16.
6. **The exits.** Green: the view's test, `make guards` and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The test, `make guards`'s first lines and the measurement line in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new view (FR-006) and a recorded route (FR-013).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T18 (the close - FR-007's index, the path lists' last move and the closing checks: spec FR-005, FR-007, FR-008, SC-001, SC-002, SC-004, SC-005, SC-006, FR-012; plan D10, D22)

- **Approach**: three jobs, one commit (D22). (1) `docs/guards/CLAUDE.md` rewritten as FR-007's small index: `make guards`, the idents' `decision.md`, `rust/guard/CLAUDE.md` for writing a guard, the archive file; naming no part and not the removed file's path. (2) `tooling()`'s `docs/guards/*` to `dev/process/*/*`; the overlap `class()`'s case for `docs/guards/` to the ident directories, `dev/process/*/*`, its test moved; the files directly under `dev/process/` keep their routes and classes (D22). (3) D22's closing checks, and each ident brought to 479's format as it then stands (D10).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the close | D22's checks: `ls docs/guards/` showing `CLAUDE.md` alone; `check process-idents` passing and each counted row's citation found; SC-002's `grep` over the parent's rows; FR-008's search finding only test fixtures and dated records; the overlap test with a path in an ident directory under `dev/process/`, and `dev/process/reviewer-notes.md` keeping its class | no engine output changes | none | - |

### T18 Approach (checklist part A)

1. **The goal, in the world.** `docs/guards.md` and every part of its split are gone; what is enforced is a printed view a small index points at; every guard cites its decisions; no live pointer or tool's path list names a file that is gone.
2. **The constraints.** FR-005 (no part remains), FR-007 (the index), FR-008 (pointers and path lists), FR-012; SC-001, SC-002, SC-004 to SC-006; plan D10, D22.
3. **Where each comes from.** G: the GM's question, 2026-12-07, "guards.md goes away completely"; the proposal he approved, item 3, "a small index file points at it". O: FR-008's search run again at the task's base.
4. **Do they describe the world here?** Every check is run at the task's base, over the tree as the earlier tasks left it.
5. **The order.** Last: after T05 and T14 to T17.
6. **The exits.** Green: D22's checks, the overlap test and `make quick` passing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** D22's checks' output in the tick note.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: the close of a move (FR-005, FR-007, FR-008).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - nothing is adopted or declined on a measurement here.

### T20 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T20 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T21 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T21 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

