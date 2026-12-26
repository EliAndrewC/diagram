# 484 T01: what is done to each docs/ and dev/ path, and why (the one-page table)

Read at the pass's commit e78b1eefbb (pool tree b1; untracked and ignored paths in `/diagram`). 2,141 paths, every one under a row
(`paths.tsv`: 2,095 tracked, 46 ignored). Evidence columns: files, bytes, last change, references by kind (c code, s specs, d docs/dev,
o other; `refs.tsv`), a tool writing it (D3's GUESS test), and the peek. Over-bar .md: 45 (`over-bar.tsv`). No GM yes is waited for
(spec US1 scenario 7): T03 makes these moves; the GM reviews the result with this table.

**The layout (US2): dev/ dissolves into one docs/ tree nested by kind.** `docs/guidance/` (read to know how to work: `process/`,
`engine/`, `maps/`, `research/`); `docs/process/` (the process decisions: ident folders, the audit register, the two process
files - 483's starting place, FR-008); `docs/records/` (records something reviewed cites, tools append to); `docs/settings/` (files a
tool reads as its inputs: switches, policies, baselines); `docs/generated/` (artifacts a tool rebuilds). `docs/gm-rulings.md` stays at
docs/'s top (FR-010 names it). A log nothing reviewed cites goes to the records store `<git common dir>/l7r-records/`, carried to the
tooling-state repository, as 462 T595 moved bypass-log, perf-log and run-log. No row gave a compelling reason to keep dev/.

| path (files) | action | to | evidence |
|---|---|---|---|
| dev/process (319) | move | docs/process/ | 107 ident folders + coverage ledger; c40 s22 d20; written by the self-assessment run; 2 over bar; 45 files quote the GM (483's) |
| dev/audits (140) | move | docs/process/audits/ | decision entries (132 adopted, 8 declined); c62 s120; read by checks/audit_register.rs; 2 over bar |
| docs/process-decisions.md, docs/process-idents.md | move | docs/process/ | the decisions with their reasoning; c37/c11; 159,035 and 31,635 bytes, both over bar (T05 splits); 42 GM-quote lines in the first |
| dev/measurements, 5 units an ident folder cites (43 files) | move | their ident folder | 479-t39-reviewer-calibration, 461-t92-t148, land-test-time, ctxcap, 472-t01-close (`measurements-units.tsv`) |
| dev/measurements, the other 144 units (1,132 files) | move | docs/records/measurements/ | 142 named by a decision entry (the push's audit register), 1 by code, 1 by specs only, none uncited; c127; 7 over bar |
| dev/session-records (108) | move | docs/records/session-records/ | one session's records, 2026-11-25; cited s6 d1, no code; 13 over bar |
| dev/work-budget (127) | move | docs/records/work-budget/ | run JSON, 2026-10-28 to 11-22; read by speckit_todo/work_budget_view.rs; s20 |
| dev/review-ledger.md, review-ledger-r0.json | move | docs/records/ | 4,133,637 bytes, appended daily (c71 s75 o12); T04 rolls it over by month; r0 read by reviews/census.rs |
| dev/ deferred-reviews, measurement-ruled-out, claims-section-words, claims-triage-skips, claims-refingerprint, work-budget-changes (.jsonl) | move | docs/records/ | append logs a tool writes and reads (c2 to c9 each); last changes 11-17 to 12-07 |
| dev/guard-messages.tsv | move | docs/records/ | verdict store of make guard-messages; c18 s29 |
| dev/phase-1-close.md, phase-2-close.md, timings.md | move | docs/records/ | records of 449's phases and a FROZEN timings ledger (its producer gone, still cited s5); no code |
| dev/history-rewrite-301.md | move | docs/records/ | 600,782 bytes, old-to-new commit ids, read by land/parity.rs; over bar (T05: split by id prefix) |
| docs/records/ (3) | keep | docs/records/ | describe the l7r-records stores; run-log.md no whole-path ref but linked by its 2 siblings; perf-log.md says nothing writes now (kept: cited c2) |
| dev/rust-gate (95) | move | l7r-records store | run JSON 2026-10-31 to 11-06, written by cohort/src/cohort.rs (`RUST_LOG`); only specs and dev cite it (s13 d27); its writer changes |
| dev/idle-log (18) | move | l7r-records store | 16 run JSON 2026-08-28 to 09-04 + CLAUDE.md; written by idle_tests_hooks.rs, listed by rustc/kept.rs; CLAUDE.md becomes docs/records/idle-log.md |
| dev/placement-stages (46, ignored) | deleted | - | untracked, `/diagram` only, 2026-10-31, 8.28 MB; nothing but .gitignore names it; the tracked copy is placement-stages-frozen; its .gitignore line (100) dropped by T12; the directory deleted from `/diagram` by the coordinating session, 2026-12-08 about 10:40Z (484 T19): before the delete it compared the 44 regular files `ls` listed against the tracked placement-stages-frozen, 43 identical and hamlet-placement.html an older copy (2026-10-31 against 2026-11-07); the other 2 of the 46 entries were not compared and cannot be now (484 T21) |
| .gitignore `dev/perf-raw/` (line 142) | delete | - | names no path that exists |
| dev/placement-stages-frozen (44) | move | docs/generated/ | PNG stages + HTML, 2026-11-07; Makefile reads it |
| docs/make-targets.html, dev/work-budget.md, dev/claims-index.json, dev/claims-pages.json | move | docs/generated/ (make-targets stays where make docs writes it if T03 finds a reader pinned) | rebuilt by make docs, make work-budget and the claims index; claims-index 2,368,365 bytes, c32 s143 |
| dev/ switches.json, builder-policy.txt, ratchets.json, coverage-exempt.json, known-seeds.txt, step-back.json, work-budget.json, claims-deferred.json, claims-ports.json, gm-attribution-baseline.jsonl, process-citation-baseline.jsonl | move | docs/settings/ | inputs a tool reads (switches c60 o18; builder-policy, the GM's, read by policy.rs); none over bar |
| dev/ cache, decisions, diagnostics, gate, interactive-page, lessons, loop, performance, placement, pool, test-cost, rust-tooling (.md) | move | docs/guidance/engine/ | engine development guidance, each a "Load this file when"; named from l7r/diagram/CLAUDE.md; lessons, performance, placement over bar (T05) |
| dev/modals.md, modals-particular.md | move | docs/guidance/maps/ | the modal checks' contract (c17, read by .claude/agents/modal-*.md); 18 GM-quote lines in modals.md (T06) |
| docs/ usage, buildings, building-programs, package-boundary (.md) | move | docs/guidance/maps/ | Mode A/B drawing guidance; buildings and building-programs 130,707 and 115,050 bytes (T05) |
| docs/migration-plan.md | move (T13, T14) | docs/guidance/maps/ | was DOUBTFUL: its status table was Python-era (hamletgen/). Decided by its evidence, 2026-12-08: still the plan the conversions follow (named by l7r/diagram/CLAUDE.md, the settlement-review agent and 4 audit rules), so kept; its status table brought up to date from rust/phases/src/driver/plan.rs (3 archetypes ported, 2 with no builder) and moved with the drawing guidance |
| docs/ research-doctrine, research-record-rules (.md) | move | docs/guidance/research/ | 73,617 and 68,258 bytes (T05); 19 and 33 GM-quote lines (T06) |
| docs/ approach-checklist, performance-checklist, measurement, efficiency-tooling, iteration-loop, reviews, spec-kit-and-reviews, worktrees, container, diff-run, work-budget-rubric, switches (.md); docs/guards/ | move | docs/guidance/process/ | how the work is run; 8 of them over bar (T05); spec-kit-and-reviews 18 GM-quote lines (T06) |
| docs/gm-rulings.md | keep | docs/ | FR-010's home for rulings no feature recorded; 21,052 bytes, over bar (T05) |
| docs/session-clones.md | delete | - | a 787-byte pointer to worktrees.md kept "while the guards' messages still name this file"; 3 code files still name it (pages/runner/work.rs, pair_hooks/tests.rs); T03 repoints them first |
| dev/measurements/2026-12-08/484-t01-inventory (this record) | move | docs/records/measurements/ | as the other measurements |

Appended .md repository-wide (US1 scenario 1, D3's writer test on append markers, metadata only): 48 basenames in `appended-md.tsv`,
a GUESS listing - review-ledger.md and docs/process-decisions.md sure; tasks-done.md, plan-done.md, request.md and the like are the
roll-over tasks' list for T04.

## The per-file audit (484 T29, 2026-12-08)

The GM, 2026-12-08: `specs/484-docs-dev-cleanup/request.md`, "One process folder, and a per-file audit (2026-12-08)" T01 judged the folders as
groups; T29 gave every docs/ path, or every unit of a folder of many similar files, its own row in `per-file.tsv` (617 rows over
all 2,002 tracked docs/ paths at d040d8064b; the command is `t29-audit.sh`, metadata and `git grep` only). The test: a path stays
where code, the Makefile, an agent or a reviewed doc names it, an OPEN task's line cites it, or a tool reads or writes it; a
citation from a closed task, the review ledger, another measurement or 484's own moved.md is history and keeps nothing. Git
history keeps every deleted file.

| group (rows) | kept | deleted | why |
|---|---|---|---|
| docs/records/session-records/c6fd72d1 (108 files) | 9 | 99 | the 2026-11-25 hand-over records: 5 cited by open 452 tasks (T18-T20, T22, T26-T28; their stale `dev/` paths repointed), 4 named as a rule's source by code or an agent (needed.md, reclassify.md, impl-5.txt, modal-research-reply-1.txt); the rest, cargo-tree-owed-bundle.txt among them, cited only by closed tasks and old measurements |
| docs/generated (48 files) | 48 | 0 | each named by the Makefile, code or a guidance doc; the 43 PNGs loaded by hamlet-placement.html |
| docs/process/audits (141 entries) | 141 | 0 | read by `l7r-gate check audit-register` and `make audits` (133 adopted, 8 declined); review-cycle-agents.md's `covers:` line for the deleted `review/reply.rs` (468 T35) dropped |
| docs/records/measurements (146 units, 1,149 files) | 146 | 0 | each named by a live file, most by a decision in process-decisions.md, the others by an audit entry, code or an open task |
| docs/records/work-budget (127 runs, one row) | 127 | 0 | read by the cohort's work-budget view |
| docs/process/<IDENT> (104 folders, one row each) | 104 | 0 | read by `l7r-gate check process-idents`; a retired ident keeps its record |
| the rest (69 files) | 68 | 1 | rust-gate.md (nothing writes its store since 444 T39) named by nothing live; run-log.md kept, linked by bypass-log.md (its month-folder reason and the GM's words are there); phase-1-close.md and phase-2-close.md kept as 449 FR-010's records |
