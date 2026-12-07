# Tasks - feature 481, guards carry process idents; docs/guards.md goes away

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-07); `spec.md` (FAITHFUL, round 2, c850deda45); `plan.md`, whose first section (D1 to D9) T01 builds and whose second (D10 to D23) T02, T04 to T10 and T12 to T18 build, and whose third (D24) T11 builds, a `[bugfix]` of T01 the coordinating session filed.

**The order** (spec FR-012, FR-014; plan D9): T01, the split of `docs/guards.md`, is the feature's first build commit and goes before every other task; it is made on 2026-12-07 while the session's record of that date serves, or else after 479 closes. The rest (plan D10, D14, D15, D17 to D22, D24): T02, T04 and T11 after T01, in any order (T03 withdrawn: 477 T110 split `rust/gate/CLAUDE.md`, plan D15); T05 after T04 and T11; T06 after T02, T04, T05 and T11; then T07, T08, T09, T10, T12, T13 and T14 in that order, each after the one before it lands, since they share ident directories (D14); T15 after T14; T16 after T15; T17 after T06; T18 last, after T05 and T14 to T17. A task that writes or checks an ident (T02, T06 to T10, T12 to T18) is built only where 479's ident format and checker stand in its tree (D10).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T15 the knob table's knobs moved into the idents of the decisions they serve - each row verbatim into decision.md, its value in ident.json, its constant citing the ident and its baseline row pruned - and the knob table's part removed (spec FR-011, FR-005; plan D16, D18); its files include HELD guard sources
      research: rendering
- [ ] T16 the copy of the old root CLAUDE.md's guard table moved, each row to the history.md of the idents of the decision it covers and the rows covering none to the feature's archive file, and its parts removed (spec FR-010, FR-005; plan D11, D16, D19)
      research: rendering
- [ ] T17 the view of what is enforced, make guards, printed on demand from the PROCESS: citations and each ident.json, and FR-013's route from make guard-log to an ident's measurements.jsonl with its first line (spec FR-006, FR-013, SC-005, SC-008; plan D20, D21); its files include the root Makefile (HELD)
      research: rendering
- [ ] T18 the close: docs/guards/CLAUDE.md made FR-007's index naming make guards and no part, the tools' path lists moved from the parts to the ident directories under dev/process/, and the closing checks (spec FR-005, FR-007, FR-008, SC-001, SC-002, SC-004, SC-006; plan D22)
      research: rendering
      folded in: the root CLAUDE.md's 'What is enforced' section (near line 112) still says 'The table, with each guard's rule and ruling: docs/guards/CLAUDE.md'; once the parts are gone point it at make guards and dev/process/<IDENT>/decision.md (481 T14's report)
- [ ] T21 the tier review of batch lane-281: finding f355 (edge, on e969c6fdda, 481 T04; carried, not fixed in place, 468 T165) - T04 moved rust/guard's file-table rows into `rust/guard/guide/NN-*.md`. T117's `changed::notes()` (in T04's base) leaves only a file named `CLAUDE.md` out of a crate's inputs. So a row edit in a guide part now moves rust/guard's kept test, lint, cover and dead keys and its `make rust-changed` pick, which is the cost T117 measured and fixed. FR-015 and D15 ask the split's own task to move the path lists that follow the file. Fix: have `notes()` treat `rust/guard/guide/*.md` as notes too, red-first with a guide-row edit that leaves rust/guard's kept green standing.
      research: rendering
- [ ] T22 no-branch-hooks' main-push refusal (rust/guard/src/guards/no_branch_hooks/main_push.rs) renders unreviewed in its suite: make guard-messages SUITE=no-branch-hooks red on key ff8983905809d86d (387 characters, budget 1800), reviewed in neither develop's nor staging's dev/guard-messages.tsv; its rendered text carries the suite world's /tmp path, so 476 T11's new test world (8aa545bc24) may have changed the stored wording rather than the message - found by 481 T06, whose only edit to the guard is a comment line; bundle it for message-check or mask the path
      research: rendering
- [ ] T07a T07's rebuild (repair r341) extends T06's dev/process/REVIEW_OWED_ON_OCCASION (5ab596eac1), never creates it: add row 02-3, T07's history entry, pair_hooks.rs in its enforcement list, and the RULED label on specs/294-settlement-review-rethink/request.md as T07 found (folded into T07 late, b1 held T07: kept open at its tick, 477 T37)
      research: rendering
- [ ] T23 the tier review of batch lane-286: finding f362 (edge, on 1ed2927389, 481 T10; carried, not fixed in place, 468 T165) - The citation file the record names no longer matches the tree. Row 05:11's `cite_in` in `dev/measurements/2026-12-07/481-t02-count/groups.tsv` still reads `scripts/gates/review-gate.sh` for all three of its idents. The commit instead cites SYNC_IN_LOCK_BOUNDED in `scripts/sync-with-main.sh` and STALE_TERMS_SEARCHED in `rust/gate/crates/record/src/record/stale_terms.rs`. `review-gate.sh` carries only SPEC_VERDICT_READ_ONCE. groups.tsv was not changed. Plan D11 makes groups.tsv the record later steps read by grep, and T18's closing check (plan D22, SC-001) is "every row of groups.tsv but D12's exceptions has its citation in its file". That check will report these two idents as uncited. Splitting the citation is faithful to the GM's item 1, so leave the citations where they are. Fix: update row 05:11's `cite_in` and note to name where each ident is cited (or one line per ident). T08's rows 03:10 left the same gap and need the same fix.
      research: rendering
- [ ] T24 the tier review of batch lane-286: finding f363 (edge, on ebda9acf90, 481 T12; carried, not fixed in place, 468 T165) - Same gap as above, on four rows. groups.tsv still names files the commit did not cite in:
      research: rendering
- [ ] T25 after T15 lands, the old root guard table's rows T16 sorted before T15's knob idents stood copied verbatim into their history.md (FR-010): the context-cap row (part 11 line 1) and the scratch-sweep row (part 12 line 6), now in specs/481-guard-process-idents/archive/old-claude-md-guards.md, to BUILDER_CONTEXT_CAP and DISK_SWEPT_BY_AGE; the static-runs row (11-3, in EXPENSIVE_RUN_NOT_REPEATED) also to STATIC_RUNS_PER_TASK and the set-down row (10-13) also to SESSION_SET_DOWN_CHECKED, each as T16's dated entry (481 T16 ran beside T15)
      research: rendering
- [ ] T26 dev/process/MEASURED_MAX_BUILDERS/decision.md's guard row (moved verbatim by 481 T09) says the coordinating session's Stop holds while fewer than L7R_BUILDERS trees '(3, a GUESS knob)' are held, but rust/guard/shared/src/builder_queue.rs BUILDERS is 4 (its values entry and knob row, 481 T15, say 4): the row's figure is stale since 461's interim move to 4 - correct it in a dated history.md entry, the verbatim move done
      research: rendering
- [ ] T27 scripts/gates/l7r-gate.sh check process-idents --prune re-serializes the baseline's 4 checklist lines compactly ({"kind":"checklist",...} for {"kind": "checklist", ...}) though docs/process-idents.md ('Settings and their baseline') says its --prune keeps them as they stand (seen on 481 T15's prune, dev/process-citation-baseline.jsonl; the check stays green): keep their text, or say the rewrite in the doc
      research: rendering
