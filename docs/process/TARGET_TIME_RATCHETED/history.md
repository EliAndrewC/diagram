# TARGET_TIME_RATCHETED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T08 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/03-guard-table.md` at cb60627bad, its relative links rewritten for this directory: the row opening "a TARGET THAT GETS SLOWER FAILS (GM 2026-08-30, on `make don" (line 11). Cited by `rust/gate/crates/tree/src/measure/ratchet.rs`.

Extended by feature 481 T12 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/guidance/process/guards/06-guard-table.md` at 4a1c5b85e1, its relative links rewritten for this directory: the row opening "THE LANDING REFUSES AT ONCE WHAT ITS CLAIMS WAIT CANNOT CURE" (line 1), and a paragraph of its decision. Cited by `rust/gate/crates/tree/src/measure/ratchet.rs` (`slowdown`), already on its enforcement list.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 19 of `docs/guidance/process/guards/12-old-claude-md.md`. How each came here (part-line: why): 12-19: sorted: "the gate" names no file; the checks it states.

| guard | what it does | escape |
|---|---|---|
| the gate | the PREFLIGHT first (`make preflight`: the derived files, the record, its pointers, `make quick`, the changed engine lines a quick test runs; feature 375), the 100% floor, the 1,000-line bar, the 100-statement function cap (`check-function-cap.py`, first in `static` and `quick` and at the push - feature 370), `ratchet.py` (a target that gets slower fails), `rust/gate/crates/checks/src/checks/documents/agent_models.rs` (the pinned tiers, and `omitClaudeMd` on every agent file but the one the test names) | `FILE_SIZE_OK` in the file, `PREFLIGHT_OK`; no green when the tree moved during the run |
