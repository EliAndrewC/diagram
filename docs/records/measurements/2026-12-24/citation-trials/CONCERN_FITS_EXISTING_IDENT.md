# Conversion: CONCERN_FITS_EXISTING_IDENT (519 T87), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/519-T87-sources.md`, `/diagram/.git/l7r-close-out/519-T87-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output. The task's line gives no trial number, so this is "Conversion".

## Wall clock

2026-12-24T05:13:26Z to 2026-12-24""T06:00Z = 48 min. Main-session turns: 1 (this workflow).

## Tokens

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| builder (fix round, the one transcript headed BUILDER-BRIEF 519 T87) | 1 | 25 | 126,609 | 2,575,730 | 21,366 | 2,723,705 |
| close-out-runner | 15 | 31 | 47,403 | 181,335 | 10,674 | 239,412 |
| verdict-apply | 3 | 17 | 37,177 | 188,015 | 6,170 | 231,362 |
| process-format | 3 | 6 | 71,301 | 28,043 | 10,580 | 109,924 |
| fix-reader | 1 | 7 | 17,643 | 70,373 | 3,030 | 91,046 |
| process-drift | 1 | 4 | 14,777 | 40,690 | 2,915 | 58,382 |
| claims-triage | 1 | 2 | 8,658 | 5,907 | 989 | 15,554 |
| total, close-out | 24 | 67 | 196,959 | 514,363 | 34,358 | 745,680 |
| total, with builder | 25 | 92 | 323,568 | 3,090,093 | 55,724 | 3,469,385 |

This figures dispatch is not counted. Stages that fell back to general-purpose: none. No other transcript headed "BUILDER-BRIEF 519 T87 "
was found, so the first build is not in the builder's row.

## Sites

From the source notes. Cited: `docs/process/process-idents/part-1.md` (the rule's first bullet, existing_ident_used; the `event`
trigger, first_case_writes_procedure) and `docs/process/conversion-sites.md` (session_judges). Found and left uncited:

- ident.json's trigger: no comment form;
- `docs/process/procedures/process-decision-conversion.md` line 98: outside a conversion's scope;
- the root `CLAUDE.md` line 58: carried by part-1.md.

Duplicates: none. Fault noted, not filed (519 is at its cap): cases have come and no procedure was written.

## Verdicts' findings per run

The saved verdicts, `/diagram/.git/l7r-close-out/519-T87-format*.md`.

| verdict | process-format findings |
|---|---|
| format1 | 4 (no_always_true 1, old_rules_kept 1, reasons_sourced 1, rules_testable 1) |
| format2 | 2 (decisions_weighed 1, reasons_sourced 1) |
| format3 | 0 |
