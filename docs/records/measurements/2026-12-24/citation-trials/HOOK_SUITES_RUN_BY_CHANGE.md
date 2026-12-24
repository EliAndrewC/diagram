# Conversion: HOOK_SUITES_RUN_BY_CHANGE (522 T66), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T66-sources.md`, `/diagram/.git/l7r-close-out/522-T66-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T11:10:38Z to 2026-12-24T12:30:31Z = 80 min.

## Tokens

The builder's session is a top-level transcript of the `light6` tree (7a0651bd), not a subagent's. No fix-round builder has a
transcript of its own.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 7a0651bd (conversion) | 35 | 223,468 | 5,928,110 | 41,129 | 6,192,707 |

Close-out dispatches, by agent type; this figures step is counted only as far as it had run when measured. General-purpose
stand-ins: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 3 | 14 | 178,653 | 676,228 | 15,545 | 870,426 |
| close-out-runner | 33 | 79 | 187,449 | 637,648 | 40,397 | 865,494 |
| verdict-apply | 6 | 31 | 119,232 | 464,150 | 17,564 | 600,946 |
| process-drift | 3 | 9 | 128,817 | 149,620 | 11,433 | 289,870 |
| process-format | 4 | 8 | 117,216 | 41,765 | 23,242 | 182,223 |
| round-arbiter | 1 | 4 | 14,010 | 40,760 | 2,755 | 57,525 |
| claims-triage | 2 | 4 | 15,829 | 14,610 | 1,737 | 32,176 |
| total | 52 | 149 | 761,206 | 2,024,781 | 112,673 | 2,898,660 |

Builder plus close-out dispatches = 9,091,367 tokens in 184 calls. Main-session turns: 1 (this workflow).

## Sites

Found and left uncited (the source notes):

- `rust/guard/shared/lane/src/tiers/built_in.json`: the file has no comment form.
- not this ident's: the suite timeout (469 T09, no ident), the keeps across a fix-up (`CHECKS_RERUN_ONLY_WHAT_CHANGED`), the
  gate's skip of the whole hooks-test (468 T208; 516 T82 adds it).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 16 (terse_card 2, decisions_weighed 2, no_duplication 2, quantities_stated 1, reasons_sourced 4, rules_testable 1, scope_and_reason 4) |
| format2 | 4 (reasons_sourced 2, why_no_ids 2) |
| format3 | 0 |
| format-close | 6 (decisions_weighed, behavior_named 2, no_duplication, history_on_change, scope_and_reason; `format-close-new` holds the same findings); arbiter ruling: accept |

process-drift: run 1, 12 claims, 2 DRIFTED; run 2, 1 claim, 0 DRIFTED; run 3, 3 claims, 1 DRIFTED (known, 523 T76).
