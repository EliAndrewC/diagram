# Conversion: FINISHED_RUN_REPORTED (522 T02), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T02-sources.md`, `/diagram/.git/l7r-close-out/522-T02-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T07:38:05Z to 2026-12-24T09:21Z = 103 min. The first builder session (84d78976, `light1`, 06:45Z to 07:22Z) ran
before this start and is in the tokens, not the minutes.

## Tokens

Each builder session is a top-level transcript of its tree (`light1`, `light4`), not a subagent one.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 84d78976 | 34 | 188,896 | 5,070,847 | 33,864 | 5,293,607 |
| c008d6b4 | 15 | 76,219 | 1,004,643 | 9,013 | 1,089,875 |

Close-out dispatches, by agent type; this figures step is counted only as far as it had run when measured. General-purpose
stand-ins: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 24 | 58 | 121,521 | 431,351 | 25,604 | 578,476 |
| fix-reader | 2 | 10 | 76,933 | 265,406 | 7,337 | 349,676 |
| verdict-apply | 4 | 19 | 42,511 | 230,447 | 7,506 | 280,464 |
| process-format | 4 | 8 | 84,323 | 54,147 | 13,239 | 151,709 |
| process-drift | 1 | 4 | 25,095 | 48,471 | 2,439 | 76,005 |
| claims-triage | 1 | 2 | 3,570 | 10,532 | 1,131 | 15,233 |
| total | 36 | 101 | 353,953 | 1,040,354 | 57,256 | 1,451,563 |

Builder plus close-out dispatches = 7,835,045 tokens in 150 calls. Main-session turns: 1 (this workflow).

## Sites

6 citations (`refs.json`: `logs.rs` 1, `finished_run_hooks.rs` 4, `finished-run-hooks.sh` 1). Found and left uncited (the source
notes): `.claude/settings.json`, which registers the hook (no comment form); no doc instructs on the rule. The guide rows in
`rust/guard/guide/03-guards.md` and `06-guards-more.md` are left for the later retirement. No missed site is recorded.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 5 (no_duplication, old_rules_kept 2, reasons_sourced, scope_and_reason) |
| format2 | 1 (no_duplication) |
| format3 | 0 |
| format-close | 2 (decisions_weighed, no_duplication), both listed as on new ground |

process-drift: run 1, 6 claims, 2 DRIFTED, whose code faults are filed as 522 T52 and T53.
