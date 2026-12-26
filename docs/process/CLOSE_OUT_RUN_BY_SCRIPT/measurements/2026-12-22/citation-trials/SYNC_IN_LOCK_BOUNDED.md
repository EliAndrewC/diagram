# Conversion trial 16: SYNC_IN_LOCK_BOUNDED (500 T50), 2026-12-22

Sources: `/diagram/.git/l7r-handoffs/500-T50-sources.md`, `/diagram/.git/l7r-close-out/500-T50-*.md`. Tokens: `make spent TRANSCRIPT=<file>` (in = fresh, cached = cache read, out = output).

## Wall clock

2026-12-22T07:56:52Z (the second builder's brief) to 13:28Z = 331 min. Of these the close-out stood idle 179.5 min (no line in its running step from 09:02:12Z to 12:01:46Z, and almost no commit on any branch: the whole host, cause not known) and held its filings 7.5 min at the coordinator's ask (12:27Z to 12:35Z): about 144 working min.
The first builder's 155.5 min (05:18:42Z to 07:54:12Z) came before that brief and are in no figure above.

## Tokens

Builders (the two transcripts holding "BUILDER-BRIEF 500 T50 ", under `~/.claude/projects/-diagram--worktrees-light2/`; the first stopped at the context cap):

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 5f3fd200, the first | 80 | 305,933 | 19,597,714 | 63,017 | 19,966,664 |
| 3735d2cd, the second | 18 | 57,469 | 970,435 | 7,572 | 1,035,476 |

Close-out dispatches (the workflow's 53 and the session's one round-arbiter), by agent type:

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 37 | 103 | 225,362 | 734,776 | 39,843 | 999,981 |
| fix-reader | 1 | 10 | 127,798 | 663,037 | 13,830 | 804,665 |
| round-arbiter | 1 | 17 | 33,007 | 541,897 | 5,621 | 580,525 |
| verdict-apply | 4 | 25 | 98,800 | 405,434 | 15,839 | 520,073 |
| process-drift | 3 | 9 | 104,516 | 119,100 | 11,179 | 234,795 |
| process-format | 5 | 10 | 129,748 | 32,414 | 19,174 | 181,336 |
| claims-triage | 3 | 6 | 56,463 | 17,281 | 3,766 | 77,510 |
| total | 54 | 180 | 775,694 | 2,513,939 | 109,252 | 3,398,885 |

Stages that fell back to general-purpose (485 T145): none.
Builders plus close-out dispatches = 24,401,025 tokens in 278 turns (98 builder, 180 close-out). The main session ran the last steps by hand; its turns and tokens not measured.

## Sites

28 citations (`refs.json`), one of them added by the close-out for `diverged_checkout_stops`. Found and left uncited (from the source notes):
- Root CLAUDE.md line 106 (`sync-in` starts every piece of work): carried by docs/process/worktrees/part-3.md.
- docs/guidance/engine/cache.md: descriptive.
- setup-dev-env.sh --git-config and `make git-settings`: they set the settings and check none at a run.

Missed by the conversion, found by format run 1: the stop on a commit made by hand in the main checkout, now the rule `diverged_checkout_stops`.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 11 (scope_and_reason 4, no_duplication 2, reasons_sourced 2, decisions_weighed, behavior_named, rules_testable 1 each) |
| format2 | 4 (decisions_weighed, no_duplication, task_share_thresholds, quantities_stated 1 each) |
| format3 | 0 |
| format-close, first | 2 (decisions_weighed, no_duplication), not applied: the workflow was stopped for the filing hold |
| format-close, second, on the text 500 T84 changed | 3 (terse_card, decisions_weighed, no_duplication), applied; closed by `ask:SYNC_IN_LOCK_BOUNDED-format` (accept) |

Facts: run 1, 6 findings completed. process-drift: run 1 28 claims, 26 IN-STEP and 2 DRIFTED (500 T91, T92 filed); run 2, on T84's text, 3 claims, 1 DRIFTED (500 T70, filed by the builder); after staging was taken again 2 claims, the same 1 DRIFTED.
