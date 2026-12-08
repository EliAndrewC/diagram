# REVIEW_OWED_ON_OCCASION: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T06 (plan D12 to D14): the guard table's row(s) "a spec is reviewed before implementation (XVI);" (line 52) moved verbatim from `docs/guards/01-guard-table.md`, read at 9794f093a7, into `decision.md`, their relative links rewritten for this directory; label `CONVENTION`; cited by `scripts/gates/review-gate.sh`.

Extended by feature 481 T07 (spec FR-001 to FR-003; plan D13, D14) beside T06's entry, the label raised from `CONVENTION` to `RULED` for the GM's ruling of 2026-10-01 the new row records. Moved verbatim from `docs/guards/02-guard-table.md` at a0ef067578, its relative links rewritten for this directory: the row opening "the gate and the independent settlement-review run TOGETHER,", and its decision paragraph. Cited by `rust/guard/src/guards/pair_hooks.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 8 of `docs/guards/11-old-claude-md.md`; line 9 of `docs/guards/11-old-claude-md.md`. How each came here (part-line: why): 11-8: sorted: pair_hooks.rs cites six; the row covers five of them, not PORT_DEFERRED_REVIEWS_RECORDED, and its decide-first rule is CHECKS_DECIDE_THEN_FREEZE, cited by pair_hooks/review.rs; 11-9: sorted: the Stop branch and hm_dropped.py cite no ident; a refused check dispatch sent again or recorded dropped is the owed review held.

| guard | what it does | escape |
|---|---|---|
| the pair-hooks guard (`rust/guard/src/guards/pair_hooks.rs`) + `l7r-gate reviews` (`rust/gate/crates/reviews/src/reviews/`, 449 T89) | the review checks a delta owes (its occasions) dispatched on a green gate, one unit per agent, two rounds per unit - past them the round arbiter rules (feature 375); none before the active task's decisions carry a verdict (decide first); a `glyph-check` only when DUE - on the feature's hour, every owed glyph unit together, or at landing (375 amendment 9, the GM 2026-10-12); never asked at a gate's start or a turn's end - the feature's HOURLY CHECKPOINT holds `make tick` until `make step-back`'s round-arbiter ruling is recorded and every owed unit dispatched, no escape (feature 383); SUSPENDED by the GM 2026-10-21 while `dev/step-back.json` reads `off` (`make step-back-off` / `step-back-on REASON=`, feature 405 T43): the hour then comes due for nothing and its units at the landing | `PAIR_OK` (never on a RED paired gate, whose verdict `reviews prereq verdict` records NOT-REVIEWABLE: that dispatch is refused naming `make review-paired-gate UNIT=<unit>` and `make verify T=<task(s)>` (451 T164), escaped only by `GATE_RED_OK`; the 449 arbiter's fix on round:building-review\|building-review--county-magistracy-example@3, after two reviews of 687 s and 558 s were thrown away so on 2026-11-22), `DECIDE_OK`, `ARBITER_OK`, `GLYPH_DUE_OK`, `GATE_RED_OK` |
| the pair-hooks guard at Stop + `hm_dropped.py` | a turn does not end while an Agent dispatch a guard refused since the last turn end it passed is neither sent again (same agent type, same bundle) nor recorded dropped; each named, with both commands (feature 385 T22, the round arbiter's fix on hour:385-approach-checklist@11: a refused impl-drift was never re-sent and the session idled 5 h) | `make dispatch-dropped TYPE= BUNDLE= WHY=` |
