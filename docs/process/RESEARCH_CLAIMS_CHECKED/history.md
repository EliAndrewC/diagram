# RESEARCH_CLAIMS_CHECKED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T12 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/06-guard-table.md` at 4a1c5b85e1, its relative links rewritten for this directory: the row opening "**the code's research claims are checked against the researc" (line 12). Cited by `rust/gate/crates/claims/src/claims.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 14 of `docs/guidance/process/guards/11-old-claude-md.md`. How each came here (part-line: why): 11-14: sorted: claims-gate.sh cites no ident; its decision.md names claims-gate.

| guard | what it does | escape |
|---|---|---|
| `claims-gate.sh` (push) + `test_claims_coverage.py` (gate) | every unit of the hamlet's code and the Mode A procedures carries a `Research:` claim; a claim owed an `impl-drift` check, or a claims-grammar form problem, is refused at the push. **The claims switch** (`docs/settings/switches.json`, feature 445; `make claims-report-only` / `make claims-clean`, each with a REASON, committed) decides the rest. At **`report`** (now - the GM 2026-10-28: "basically ignore claims so long as they are properly marked and show up in the claims report"), every finding - introduced, carried, known or pre-existing - warns, is a row of `make claims-report`, and files no task and no review row; `make claims-carry` refuses. At **`clean`** (the long run: "every time a feature lands, there are no open claims"), an introduced finding and an unfiled carry refuse as before (feature 385 FR-013), and so does every open finding the report lists, DEFERRED ones excepted (`open_findings`) (feature 316: `make claims-owed`, `claims-bundle`, `claims-checked`, `claims-report`; a page edit re-owes only the claims resting on the blocks it changed, the rest go through one `make claims-triage` - feature 318; a claim whose unit only GAINED counter blocks since the merge base's recorded version is cleared mechanically at `claims-owed` and `claims-triage`, "counter-only (feature 446)", bundled nowhere - a counter removed, moved or rewritten, or one reading a constant, is owed as before: `rust/gate/crates/claims/src/claims/commands.rs`, its `.py` syntax trees `scripts/record/claims_counters.py` through `scripts/bundle_door.py`) | `CLAIMS_OK` |
