# QUOTE_CHECK_SETTLED_BY_OTHER_FIX: another check's fix outside a quotation owes no quote-check pass

## The decision

A fix another check made that leaves a footnote's link, quoted passages and claim sentences unchanged settles its quote-check, at `make apply-edits` or declared and verified for a hand fix, so a footnote is not checked again for an edit that cannot have moved it. The GM, 2026-10-19, on question 0251's six quote-check passes. The record of his words: `specs/399-record-check-rounds-by-kind-of-edit/request.md`. The row's other half, a quote-check fix that keeps failing, is `ROUND_ARBITER_RULES_AT_TRIPWIRE`'s.

## Its guards

| rule | mechanism |
|---|---|
| A QUOTE-CHECK FIX THAT KEEPS FAILING GOES TO THE ARBITER, AND ANOTHER CHECK'S FIX OUTSIDE A QUOTATION OWES NO PASS (feature 399; the GM 2026-10-19 on 0251's six passes): a footnote quote-check flagged in two rounds, changed between them, is held at its next dispatch with the unit's round trigger, counted per footnote so neither a hand fix nor a landing on main resets it; another check's fix that leaves a note's link, quoted passages and claim sentences unchanged settles quote-check - at `make apply-edits` for its EDIT blocks, or declared for a hand fix (`make record-checked CHECK=quote-check Q= NOTES= FIXED_BY="<check>: <finding>"`, verified, refused when the quotation or claim moved) | `rust/guard/shared/check_rounds/src/checks/fixloop.rs`, `rust/gate/crates/record/src/record/apply_edits.rs`, `rust/gate/crates/owed/src/record/owed/answers.rs` (`fixed_answer`), `rust/gate/crates/core/src/record/units.rs` (`quotation_key`); `tests/tooling/test_hm_checks.py`, `test_apply_edits.py` |
