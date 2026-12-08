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
