# Conversion: SPEC_REVIEWED_BEFORE_BUILD (519 T56), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/519-T56-sources.md`, `/diagram/.git/l7r-close-out/519-T56-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T03:27:44Z to 2026-12-24T04:39Z = 71 min. It is elapsed time. Main-session turns: 1 (this workflow).

## Tokens

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| builder | 1 | 25 | 199,545 | 3,718,888 | 30,266 | 3,948,699 |
| close-out-runner | 31 | 75 | 131,741 | 496,749 | 28,082 | 656,572 |
| verdict-apply | 5 | 25 | 61,497 | 289,371 | 9,295 | 360,163 |
| process-drift | 3 | 9 | 101,352 | 105,619 | 11,981 | 218,952 |
| fix-reader | 2 | 7 | 64,531 | 93,434 | 3,953 | 161,918 |
| process-format | 4 | 8 | 92,740 | 35,453 | 12,479 | 140,672 |
| round-arbiter | 1 | 4 | 21,190 | 48,605 | 2,146 | 71,941 |
| claims-triage | 3 | 6 | 34,034 | 17,842 | 2,762 | 54,638 |
| total, close-out | 49 | 134 | 507,085 | 1,087,073 | 70,698 | 1,664,856 |
| total, with builder | 50 | 159 | 706,630 | 4,805,961 | 100,964 | 5,613,555 |

The builder was a light builder's own session, not a `subagents/` transcript: no subagent's task head opens
`BUILDER-BRIEF 519 T56 `, so its row is `make spent` on the session transcript that opens so
(`~/.claude/projects/-diagram--worktrees-light4/28965de5-bfca-4f99-a196-eb137dae5828.jsonl`). This figures dispatch is not
counted. Stages that fell back to general-purpose: none.

## Sites

From the source notes. Found and left uncited:

- `file_staged/held.rs`: `LANDING_TAKES_FINISHED_WORK.filing_holds_back`'s;
- `ci/features.rs`: asks `spec_verdict`, `SPEC_VERDICT_READ_ONCE`'s;
- `land_run` `cheap.rs`: runs the list of push gates early, deciding nothing of this;
- the root `CLAUDE.md` line 65: carried in `docs/process/feature-work/part-1.md`;
- `.claude/agents/spec-amend.md`: the drafter.

A fault of the code was filed: 519 T66.

## Verdicts' findings per run

The saved verdicts, `/diagram/.git/l7r-close-out/519-T56-format*.md`; a name saved again holds its latest run.

| verdict | process-format findings |
|---|---|
| format1 | 7 (no_duplication 5, decisions_weighed 1, reasons_sourced 1) |
| format2 | 1 (decisions_weighed) |
| format3 | 0 |
| format-close | 4 (decisions_weighed, no_duplication, history_on_change, rules_testable); the round arbiter ruled accept, `SPEC_REVIEWED_BEFORE_BUILD-format-close` |
| format-close-new | 4 (decisions_weighed, no_duplication, history_on_change, rules_testable) |
