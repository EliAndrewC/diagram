# Tasks - feature 481, guards carry process idents; docs/guards.md goes away

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-07); `spec.md` (FAITHFUL, round 2, c850deda45); `plan.md`, whose first section (D1 to D9) T01 builds and whose second (D10 to D23) T02, T04 to T10 and T12 to T18 build, and whose third (D24) T11 builds, a `[bugfix]` of T01 the coordinating session filed.

**The order** (spec FR-012, FR-014; plan D9): T01, the split of `docs/guards.md`, is the feature's first build commit and goes before every other task; it is made on 2026-12-07 while the session's record of that date serves, or else after 479 closes. The rest (plan D10, D14, D15, D17 to D22, D24): T02, T04 and T11 after T01, in any order (T03 withdrawn: 477 T110 split `rust/gate/CLAUDE.md`, plan D15); T05 after T04 and T11; T06 after T02, T04, T05 and T11; then T07, T08, T09, T10, T12, T13 and T14 in that order, each after the one before it lands, since they share ident directories (D14); T15 after T14; T16 after T15; T17 after T06; T18 last, after T05 and T14 to T17. A task that writes or checks an ident (T02, T06 to T10, T12 to T18) is built only where 479's ident format and checker stand in its tree (D10).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 the split of docs/guards.md into parts of at most 20,000 bytes under docs/guards/ with a docs/guards/CLAUDE.md index, the file removed, its live pointers and the tools' path lists moved in the same commit - the feature's first build commit (spec FR-014, SC-009, FR-008; plan D1 to D9); its files include rust/guard/src/guards/builder_confine_hooks/background.rs and rust/guard/shared/src/tree/program.rs (HELD)
      research: rendering
- [ ] T02 the count of the process idents the guard table's rows and the knob table's knobs come to, each sorted into the decisions it enforces and recorded with its date and command under dev/measurements/ before any ident of this feature is written (spec FR-004, SC-003; plan D10, D11)
      research: rendering
- [x] T03 the split of rust/gate/CLAUDE.md, which the harness loads whole into every agent that reads a file under rust/gate/, into parts of at most 20,000 bytes under rust/gate/guide/ with rust/gate/CLAUDE.md as their index, its path lists following in the same task (spec FR-015, SC-010; plan D15) Withdrawn 2026-12-07: 477 T110 (56b374fe8e, 2026-12-07) split rust/gate/CLAUDE.md into a 13,340-byte index and one CLAUDE.md per crate before any step of 481 reads it, so FR-015 has no split of it left (plan D15)
      research: rendering
- [ ] T04 the split of rust/guard/CLAUDE.md, which the harness loads whole into every agent that reads a file under rust/guard/, by area over line ranges into parts of at most 20,000 bytes under rust/guard/guide/ (01-crate.md, 02-shared.md, 03-guards.md), each with a heading, a short note and the table's header, with rust/guard/CLAUDE.md as their index holding the parent's preamble and closing lines verbatim, its path lists following in the same task (spec FR-015, SC-010; plan D15)
      research: rendering
- [ ] T05 Writing a guard and the guard table's preamble moved verbatim into a part of rust/guard/CLAUDE.md, rust/guard/guide/04-writing-a-guard.md, its line in the index, the preamble's lines that describe docs/guards.md itself (its lines 1-10) to the feature's archive file, the part that held Writing a guard removed (spec FR-009, FR-005, FR-010; plan D16, D17, D19)
      research: rendering
- [ ] T06 the idents of the guard table's part 01 (docs/guards/01-guard-table.md): each ident's directory written or extended, each row's guard citing it with PROCESS:, each row moved verbatim into its decision.md with a history.md entry, the part removed (spec FR-001 to FR-003, FR-005, SC-001, SC-002; plan D11 to D14, D16); its files include HELD guard sources
      research: rendering
- [ ] T07 the idents of the guard table's part 02 (docs/guards/02-guard-table.md): each ident's directory written or extended, each row's guard citing it with PROCESS:, each row moved verbatim into its decision.md with a history.md entry, the part removed (spec FR-001 to FR-003, FR-005, SC-001, SC-002; plan D11 to D14, D16); its files include HELD guard sources
      research: rendering
- [ ] T08 the idents of the guard table's part 03 (docs/guards/03-guard-table.md): each ident's directory written or extended, each row's guard citing it with PROCESS:, each row moved verbatim into its decision.md with a history.md entry, the part removed (spec FR-001 to FR-003, FR-005, SC-001, SC-002; plan D11 to D14, D16); its files include HELD guard sources
      research: rendering
- [ ] T09 the idents of the guard table's part 04 (docs/guards/04-guard-table.md): each ident's directory written or extended, each row's guard citing it with PROCESS:, each row moved verbatim into its decision.md with a history.md entry, the part removed (spec FR-001 to FR-003, FR-005, SC-001, SC-002; plan D11 to D14, D16); its files include HELD guard sources
      research: rendering
- [ ] T10 the idents of the guard table's part 05 (docs/guards/05-guard-table.md): each ident's directory written or extended, each row's guard citing it with PROCESS:, each row moved verbatim into its decision.md with a history.md entry, the part removed (spec FR-001 to FR-003, FR-005, SC-001, SC-002; plan D11 to D14, D16); its files include HELD guard sources
      research: rendering
- [ ] T11 [bugfix] 481 T01 (21ef4242a4) moved docs/guards.md's text into docs/guards/NN-*.md unchanged, so its relative links now resolve from docs/guards/ and point nowhere (a link written for docs/ - e.g. ](process-decisions.md) or ](../rust/...) - is one level off); rewrite each relative link in docs/guards/*.md for its new directory, and make the split's own test fail on a link that resolves to no file, red-first
      research: rendering
- [ ] T12 the idents of the guard table's part 06 (docs/guards/06-guard-table.md): each ident's directory written or extended, each row's guard citing it with PROCESS:, each row moved verbatim into its decision.md with a history.md entry, the part removed (spec FR-001 to FR-003, FR-005, SC-001, SC-002; plan D11 to D14, D16); its files include HELD guard sources
      research: rendering
- [ ] T13 the idents of the guard table's part 07 (docs/guards/07-guard-table.md): each ident's directory written or extended, each row's guard citing it with PROCESS:, each row moved verbatim into its decision.md with a history.md entry, the part removed (spec FR-001 to FR-003, FR-005, SC-001, SC-002; plan D11 to D14, D16); its files include HELD guard sources
      research: rendering
- [ ] T14 the idents of the guard table's part 08 (docs/guards/08-guard-table.md): each ident's directory written or extended, each row's guard citing it with PROCESS:, each row moved verbatim into its decision.md with a history.md entry, the part removed (spec FR-001 to FR-003, FR-005, SC-001, SC-002; plan D11 to D14, D16); its files include HELD guard sources
      research: rendering
- [ ] T15 the knob table's knobs moved into the idents of the decisions they serve - each row verbatim into decision.md, its value in ident.json, its constant citing the ident and its baseline row pruned - and the knob table's part removed (spec FR-011, FR-005; plan D16, D18); its files include HELD guard sources
      research: rendering
- [ ] T16 the copy of the old root CLAUDE.md's guard table moved, each row to the history.md of the idents of the decision it covers and the rows covering none to the feature's archive file, and its parts removed (spec FR-010, FR-005; plan D11, D16, D19)
      research: rendering
- [ ] T17 the view of what is enforced, make guards, printed on demand from the PROCESS: citations and each ident.json, and FR-013's route from make guard-log to an ident's measurements.jsonl with its first line (spec FR-006, FR-013, SC-005, SC-008; plan D20, D21); its files include the root Makefile (HELD)
      research: rendering
- [ ] T18 the close: docs/guards/CLAUDE.md made FR-007's index naming make guards and no part, the tools' path lists moved from the parts to the ident directories under dev/process/, and the closing checks (spec FR-005, FR-007, FR-008, SC-001, SC-002, SC-004, SC-006; plan D22)
      research: rendering
- [x] T19 the retired Python function cap's leftover: rust/gate/crates/tree/src/checks.rs line 19 maps paths to the check "function-cap" (scripts/gates/check-function-cap.py, deleted in ad8097a50b, 449 T78), which no file under the roots runs (grep -rln at 0c3bc66dfb, 481 T02); remove the arm with the row's retirement (guard part 06 row 8, T12) Withdrawn 2026-12-07: unrequested, spec-fidelity round 1 on 8f5c6bd37f: the GM asked for ident citations and docs/guards.md's removal, not gate code changes; the checks.rs function-cap arm runs nothing (no caller asks for it), so no wrong outcome and no defect (constitution XIV), and its removal would change checks/tests.rs against D23
      research: rendering
- [ ] T20 the tier review of batch lane-281: finding f354 (edge, on 8e7bba6787, 481 T02; carried, not fixed in place, 468 T165) - 481 T02's sort contradicts the grouping the GM approved, which spec FR-003 quotes: "the coordinator-edit, make-only and builder-tree guards all serve 'who may write where'". `groups.tsv` gives those rows three idents: 01:48 `EVERYTHING_RUNS_THROUGH_MAKE`, 05:14 `COORDINATOR_ONLY_ORCHESTRATES` and 04:4 `BUILDER_TREES_FROM_POOL`. Plan D11 says each such judgment is recorded in the count's record, and the record gives no reason for the departure. Fix: before T06, T09 or T10 writes those idents, the three rows come to one "who may write where" ident. Each may also keep its narrower ident, as FR-003 allows ("one guard can serve two"). Recount `count.jsonl`. A builder who finds the three are not one decision does not record that and proceed; it brings the departure to the coordinating session as an EXCEPTION for `spec-fidelity` to rule on.
      research: rendering
- [ ] T21 the tier review of batch lane-281: finding f355 (edge, on e969c6fdda, 481 T04; carried, not fixed in place, 468 T165) - T04 moved rust/guard's file-table rows into `rust/guard/guide/NN-*.md`. T117's `changed::notes()` (in T04's base) leaves only a file named `CLAUDE.md` out of a crate's inputs. So a row edit in a guide part now moves rust/guard's kept test, lint, cover and dead keys and its `make rust-changed` pick, which is the cost T117 measured and fixed. FR-015 and D15 ask the split's own task to move the path lists that follow the file. Fix: have `notes()` treat `rust/guard/guide/*.md` as notes too, red-first with a guide-row edit that leaves rust/guard's kept green standing.
      research: rendering
