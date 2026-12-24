# Conversion: CONTAINER_MISSING_PROGRAM_SUDO (519 T90), 2026-12-24

Trial 13 (500 T04), as the task's line names it. Sources: `/diagram/.git/l7r-handoffs/519-T90-sources.md`,
`/diagram/.git/l7r-close-out/519-T90-*`. Tokens: `make spent` on each transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T05:49:21Z to 2026-12-24T08:11Z = 142 min.

## Tokens

The builder's session is a top-level transcript of the `light5` tree, not a subagent one. The fix round is the workflow's own
`builder` dispatch, briefed as 522 T40.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 53c400d2 | 30 | 152,580 | 3,812,109 | 27,755 | 3,992,444 |
| fix round 1 (ae9212d8) | 7 | 51,144 | 208,335 | 4,887 | 264,366 |

Close-out dispatches, by agent type, in the one workflow run (`wf_51c9e0ee-f3a`); this figures step is counted only as far as it
had run when measured. General-purpose stand-ins: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 15 | 39 | 77,366 | 354,343 | 17,044 | 448,753 |
| verdict-apply | 2 | 10 | 19,492 | 115,265 | 5,681 | 140,438 |
| fix-reader | 1 | 4 | 24,463 | 64,524 | 2,930 | 91,917 |
| process-drift | 1 | 3 | 33,715 | 51,537 | 1,621 | 86,873 |
| process-format | 2 | 4 | 37,253 | 26,783 | 8,260 | 72,296 |
| claims-triage | 1 | 2 | 3,416 | 10,378 | 846 | 14,640 |
| total | 22 | 62 | 195,705 | 622,830 | 36,382 | 854,917 |

Builder and fix round plus close-out dispatches = 5,111,727 tokens in 99 calls. Main-session turns: 1 (this workflow).

## Sites

2 citations (`refs.json`): `Makefile` (`hooks-test`, `self_test`) and `docs/process/container.md` (`sudo_reminder`). Found and
left uncited (the source notes): `~/.claude/hooks/missing-program-hook.sh` and `~/.claude/settings.json` (outside the repository);
`scripts/container/setup-dev-env.sh` lines 9 and 243 (setup steps, no rule of this decision); `tests/hooks/test-parts.2.sh` and
`.3.sh` (tests of `hooks-test`'s log and stamp, no rule of this decision).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 4 (decisions_weighed, no_duplication, old_rules_kept, rules_testable) |
| format2 | 0 |
| format-close | none owed (the bundle step printed `NONE`) |

`facts1` (`fix-reader`) completed format1's `decisions_weighed` finding from the code. process-drift: run 1, 2 claims, 0 DRIFTED.
The process claims triage named 2 claims TOUCHES, both of `UNCOMMITTED_WORK_NOT_DISCARDED`, none of this ident.
