# Conversion: FILE_LINE_CAP (522 T01), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T01-sources.md`, `/diagram/.git/l7r-close-out/522-T01-*.md`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T06:10:08Z to 2026-12-24T08:03:48Z = 114 min.

## Tokens

The builder's session is a top-level transcript of the `light1` tree (c09faab0), not a subagent's. No fix round was briefed to a
builder: the fixes were the close-out's `verdict-apply` dispatches.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| c09faab0 (conversion) | 31 | 181,090 | 4,600,888 | 28,509 | 4,810,487 |

Close-out dispatches, by agent type; this figures step is counted only as far as it had run when measured. General-purpose
stand-ins: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 28 | 70 | 136,293 | 563,404 | 27,656 | 727,353 |
| verdict-apply | 4 | 18 | 42,170 | 212,904 | 7,537 | 262,611 |
| process-drift | 3 | 9 | 72,929 | 114,856 | 11,053 | 198,838 |
| process-format | 3 | 6 | 73,507 | 34,118 | 10,539 | 118,164 |
| fix-reader | 2 | 6 | 31,847 | 75,109 | 2,624 | 109,580 |
| claims-triage | 3 | 6 | 13,053 | 31,050 | 1,730 | 45,833 |
| total | 43 | 115 | 369,799 | 1,031,441 | 61,139 | 1,462,379 |

Builder plus close-out dispatches = 6,272,866 tokens in 146 calls. Main-session turns: 1 (this workflow).

## Sites

18 citations (`refs.json`). Found and left uncited (the source notes):

- `rust/gate/crates/owed/src/record/owed/tests.rs`, `checks/CLAUDE.md`, `rust-tooling.md`: descriptive or a test.
- 174 T11, 405 T57, T130 and other splits under the bar: work done, no rule changed. 449 T65, T78 (the port, the Python arm gone):
  no ruling narrowed the rule; 496 T28 widened the reading again.
- `make process-history-gaps` lists 13 tasks its citing files name (430 T04, 449 T93, 451 T233, T259, T414, 462 T581, 468 T17,
  T18, T29, T225, 479 T03, T05, T33): none changed a rule here; they changed the push's or `make static`'s runner, or another
  check.

The notes also keep the `file_scale.rs` header's citation bare: it covers the directory ceiling, which no rule names (522 T39).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 6 |
| format2 | 0 |
| format-close | 2 (old_rules_kept, scope_and_reason), both on `every_language_read` |

process-drift: run 1, 18 claims, 1 DRIFTED; run 2, 3 claims, 0 DRIFTED; run 3, 3 claims, 1 DRIFTED (`wanted` reads the `#!`
line only of a name with no extension; the text stands and the code fault is filed as 522 T85).
