# Conversion: ARCHIVE_READ_BEFORE_WEB (502 T61), 2026-12-22 to 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/502-T61-sources.md`, `/diagram/.git/l7r-close-out/502-T61-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-22T22:36:13Z to 2026-12-24T02:49Z = 1693 min. It is elapsed time, idle time between the close-out's runs included.
Main-session turns: 1 (this workflow).

## Tokens

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| builder | 1 | 48 | 204,022 | 7,464,874 | 43,196 | 7,712,092 |
| verdict-apply | 8 | 73 | 331,552 | 1,288,646 | 37,056 | 1,657,254 |
| close-out-runner | 55 | 128 | 237,198 | 850,558 | 48,760 | 1,136,516 |
| fix-reader | 3 | 11 | 114,397 | 307,337 | 11,898 | 433,632 |
| process-drift | 3 | 10 | 133,576 | 220,218 | 14,742 | 368,536 |
| process-format | 8 | 15 | 168,005 | 73,582 | 20,109 | 261,696 |
| claims-triage | 4 | 8 | 50,369 | 22,138 | 2,672 | 75,179 |
| round-arbiter | 1 | 4 | 21,287 | 42,984 | 2,433 | 66,704 |
| total, close-out | 82 | 249 | 1,056,384 | 2,805,463 | 137,670 | 3,999,517 |
| total, with builder | 83 | 297 | 1,260,406 | 10,270,337 | 180,866 | 11,711,609 |

This figures dispatch is not counted. Stages that fell back to general-purpose: none.

## Sites

From the source notes. Found and left uncited:

- the Makefile's `research-search` and `archive-find`: commands the rule names, deciding nothing;
- the root `CLAUDE.md`: its full text is `research/downloads.md`, which is cited.

`rust/guard/guide/03-guards.md` line 57 is a guide row, noted as one to retire with its cluster. Duplicates: none found.

## Verdicts' findings per run

The saved verdicts, `/diagram/.git/l7r-close-out/502-T61-format*.md`; a name saved again holds its latest run.

| verdict | process-format findings |
|---|---|
| format1 | 8 (no_duplication 3, scope_and_reason 3, decisions_weighed 1, quantities_stated 1) |
| format2 | 4 (why_no_ids 3, decisions_weighed 1) |
| format3 | 2 (no_duplication, task_share_thresholds) |
| format3-new | 2 (no_duplication, task_share_thresholds) |
| format-close | 1 (old_rules_kept); accepted by the round arbiter, `ARCHIVE_READ_BEFORE_WEB-format-close` |
| format-close-new | 0 |
