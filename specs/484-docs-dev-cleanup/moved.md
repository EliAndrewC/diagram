# 484: what moved where, for 483's pilot

Written by 484 T10 (T03's first split, the inventory's table `dev/measurements/2026-12-08/484-t01-inventory/table.md`). 483 starts
at `docs/process/`. Every reference outside the history files (specs/, `dev/review-ledger.md`, `dev/measurements/`,
`dev/session-records/`) was changed in the same commit.

| was | is now |
|---|---|
| `dev/process/` (107 ident folders, `coverage.jsonl`, `coverage-sources.md`, `reviewer-notes.md`) | `docs/process/` |
| `dev/audits/` (140 entries) | `docs/process/audits/` |
| `docs/process-decisions.md` | `docs/process/process-decisions.md` |
| `docs/process-idents.md` | `docs/process/process-idents.md` |
| `dev/measurements/2026-11-25/ctxcap` | `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-11-25/ctxcap` |
| `dev/measurements/2026-12-01/472-t01-close` | `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-01/472-t01-close` |
| `dev/measurements/2026-11-27/land-test-time` | `docs/process/COMPILER_RUNS_SUPERVISED/measurements/2026-11-27/land-test-time` |
| `dev/measurements/2026-11-29/461-t92-t148` | `docs/process/COORDINATOR_ONLY_ORCHESTRATES/measurements/2026-11-29/461-t92-t148` (also cited by `WHO_MAY_WRITE_WHERE`, which points here) |
| `dev/measurements/2026-12-07/479-t39-reviewer-calibration` | `docs/process/REVIEWER_CALIBRATION/measurements/2026-12-07/479-t39-reviewer-calibration` |

An ident's directory may now hold `measurements/<YYYY-MM-DD>/<unit>/`, the units its decision cites (`check process-idents`,
`docs/process/process-idents.md`'s file table). `dev/process-citation-baseline.jsonl` stays in `dev/` (a setting; T13 moves it).

Written by 484 T11 (T03's second split): the records something reviewed cites, or a tool appends to, moved to `docs/records/`.
Every reference outside the history files (specs/, `docs/records/review-ledger.md`, `docs/records/measurements/`,
`docs/records/session-records/`, and the measurement units T10 moved under `docs/process/<IDENT>/measurements/`) was changed in the
same commit.

| was | is now |
|---|---|
| `dev/measurements/` (the other 146 units, `484-t01-inventory` among them) | `docs/records/measurements/` |
| `dev/session-records/` | `docs/records/session-records/` |
| `dev/work-budget/` (the run JSON) | `docs/records/work-budget/` |
| `dev/review-ledger.md`, `dev/review-ledger-r0.json` | `docs/records/` |
| `dev/` `deferred-reviews`, `measurement-ruled-out`, `claims-section-words`, `claims-triage-skips`, `claims-refingerprint`, `work-budget-changes` (`.jsonl`) | `docs/records/` |
| `dev/guard-messages.tsv` | `docs/records/guard-messages.tsv` |
| `dev/phase-1-close.md`, `dev/phase-2-close.md`, `dev/timings.md` | `docs/records/` |
| `dev/history-rewrite-301.md` | `docs/records/history-rewrite-301.md` |

The tick's landed-note refusal exempts `docs/records/` as it exempts `dev/` and `docs/process/`; `check rust-tooling` skips all of
`docs/` since T10.

T12 (T03's third split) moved two logs out of the repository into the run records' store, as 462 T595 moved the bypass, run, perf
and cohort logs (`make records-move` copied every record; git history keeps the files), and deleted three things nothing used:

| was | is now |
|---|---|
| `dev/rust-gate/` (95 records) | `<git common dir>/l7r-records/rust-gate/` (`l7r_shared::records::RUST_GATE`); its note `docs/records/rust-gate.md` |
| `dev/idle-log/` (17 records) | `<git common dir>/l7r-records/idle-log/` (`l7r_shared::records::IDLE`) |
| `dev/idle-log/CLAUDE.md` | `docs/records/idle-log.md` |
| `docs/session-clones.md` (the pointer to `docs/worktrees.md`) | deleted |
| `.gitignore`'s `dev/placement-stages/` and `dev/perf-raw/` | deleted (the tracked copy is `dev/placement-stages-frozen/`) |
| `/diagram/dev/placement-stages/` (46 untracked entries, 8.28 MB) | deleted by the coordinating session, 2026-12-08 about 10:40Z (484 T19): T12 dropped its `.gitignore` line only; before the delete it compared the 44 regular files `ls` listed against the tracked `dev/placement-stages-frozen/`, 43 identical and `hamlet-placement.html` an older copy (2026-10-31 against 2026-11-07); the other 2 of the 46 entries were not compared and cannot be now (484 T22) |

T13 (T03's last split) moved the rest of dev/ and the guidance of docs/ into one tree nested by kind; dev/ is gone. Every reference
outside the history files was changed in the same commit (relative links recomputed from each file's new place).

| was | is now |
|---|---|
| `dev/` cache, decisions, diagnostics, gate, interactive-page, lessons, loop, performance, placement, pool, test-cost, rust-tooling (`.md`) | `docs/guidance/engine/` |
| `dev/modals.md`, `dev/modals-particular.md`; `docs/` usage, buildings, building-programs, package-boundary, migration-plan (`.md`) | `docs/guidance/maps/` |
| `docs/research-doctrine.md`, `docs/research-record-rules.md` | `docs/guidance/research/` |
| `docs/` approach-checklist, performance-checklist, measurement, efficiency-tooling, iteration-loop, reviews, spec-kit-and-reviews, worktrees, container, diff-run, work-budget-rubric, switches (`.md`) | `docs/guidance/process/` |
| `docs/guards/` | `docs/guidance/process/guards/` |
| `dev/` switches.json, builder-policy.txt, ratchets.json, coverage-exempt.json, known-seeds.txt, step-back.json, work-budget.json, claims-deferred.json, claims-ports.json, gm-attribution-baseline.jsonl, process-citation-baseline.jsonl; md_size's baseline (not yet written) | `docs/settings/` |
| `dev/placement-stages-frozen/`, `dev/work-budget.md`, `dev/claims-index.json`, `dev/claims-pages.json`, `docs/make-targets.html` | `docs/generated/` |

`docs/migration-plan.md` (DOUBTFUL in the table, 484 T14) was decided by its evidence: its status table brought up to date from the
Rust driver and the file moved with the drawing guidance (the table's row says why).

T28 (the GM, 2026-12-08: "I don't like having a docs/process folder and then a docs/guidance/process folder as separate things")
folded the process guidance into the one process folder, flat beside `process-decisions.md` and `process-idents.md`; no name
collided with an ident folder or a file already there (`check process-idents` reads only directories of an ident's form, so
`guards/` beside `audits/` is skipped as before). Every reference outside the history files was changed in the same commit
(relative links recomputed from each file's new place).

| was | is now |
|---|---|
| `docs/guidance/process/` approach-checklist, container, diff-run, efficiency-tooling, iteration-loop, measurement, performance-checklist, reviews, spec-kit-and-reviews, switches, work-budget-rubric, worktrees (`.md`) | `docs/process/` |
| `docs/guidance/process/guards/` | `docs/process/guards/` |
