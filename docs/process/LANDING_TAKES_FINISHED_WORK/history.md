# LANDING_TAKES_FINISHED_WORK: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "a feature in progress lands only its" (line 51) moved verbatim from `docs/process/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `CONVENTION`; cited by `scripts/sync-with-main.sh`.

Extended by feature 481 T10 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/process/guards/05-guard-table.md` at cdf0f71b88, its relative links rewritten for this directory: the row opening "the box that lands open RETIRED (feature 405 T32, D4; the " (line 9), and a paragraph of its decision. Cited by `rust/guard/shared/src/speckit.rs`, added to its enforcement list.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 18 of `docs/process/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-18: sorted: sync-with-main.sh cites four; the row covers its open-task refusal and its unrelated-history refusal, not UNLANDED_WORK_BACKED_UP or SYNC_IN_LOCK_BOUNDED; each other check it lists is its own script's and cited there.

| guard | what it does | escape |
|---|---|---|
| at push, in `sync-with-main.sh` | the Python checks in ONE process, each self-test once per version of its code (`l7r-gate push-checks`, feature 383): `l7r-gate stamp` (a green gate saw it), `review-gate.sh`, `plan-gate.sh`, `entry-gate.sh` (the record gate: every record check a delta owes answered, feature 311), `claims-gate.sh` (feature 316), `l7r-gate check file-scale`, `l7r-gate check spec-lint` (a spec directory that existed before the push is judged on what the push adds), `l7r-gate check research-pointers`, `l7r-gate record downloads check` (the download list append-only), `make record CHECK=1` (the record builds cleanly), `l7r-gate check conflict --tracked`, `perf_review.py --check` (prints a performance FLAG to mention at landing, never refuses - feature 375 amendment 5), `l7r-gate close-check --push` (a touched feature that reads closed has its report and its carried keys, feature 375; `CLOSE_OK`), the open-task refusal (a `[lands-open]` box only where the tooling or a reviewed plan's `**Lands open**:` put it, feature 375); at push and sync-in, a clone whose history shares no commit with main's; then the record, claims and (on a GATED route) cohort gates SIDE BY SIDE, every refusal reported, each skipping a delta that holds nothing it judges or that it passed already on the same committed content (`push_gates.py`, feature 430 T04) | per script, each with a reason |

## 2026-12-20: the filing's hold-back recorded here (490 T25)

- **Weighed**: `make file-staged`'s hold-back of a feature directory the landing's first pass would refuse (468 T13, its closing arm 477 T34), recorded by no ident (485 T47's fix round 1, filed as 485 T52), as a rule of `COORDINATOR_ONLY_ORCHESTRATES.filings_own_files`, of `SPEC_REVIEWED_BEFORE_BUILD`, or of this decision.
- **Rejected**: `filings_own_files`, which says which of the session's files a filing commits, not which feature's work may stand on `staging`, and holds the coordinator's tree alone; `SPEC_REVIEWED_BEFORE_BUILD`, which covers only one of the hold's reasons (the spec verdict), not an Affects problem or a closing that owes.
- **Taken**: this decision, the hold-back a row of its guard table: as a push lands only a feature's finished work, a filing carries to `staging` only what the landing would take, holding the rest where it was filed. `held.rs` and `held/closing.rs` cite it; `COORDINATOR_ONLY_ORCHESTRATES`'s `untested_by_design` entry for `file_staged/tests/held.rs` names it as the rule's owner.
