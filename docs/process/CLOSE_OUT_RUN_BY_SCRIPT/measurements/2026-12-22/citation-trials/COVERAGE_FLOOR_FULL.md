# Conversion trial 20: COVERAGE_FLOOR_FULL (500 T61), 2026-12-22

Sources: `/diagram/.git/l7r-handoffs/500-T61-sources.md`, `/diagram/.git/l7r-close-out/500-T61-*.md`. Tokens: `make spent TRANSCRIPT=<file>` (in = fresh, cached = cache read, out = output).

## Wall clock

2026-12-22T06:32:57Z (the second builder's brief) to 13:04Z = 391 min. Of these the close-out's session stood idle 179.5 min (its transcript holds no line from 09:02:10Z to 12:01:43Z; cause not known) and held its filings about 16 min at the coordinator's ask (12:19Z to 12:35Z): about 195 working min.
The first builder's 47.8 min (05:45:14Z to 06:33:04Z) came before that brief and are in no figure above.

## Tokens

Builders (the two transcripts whose task head opens "BUILDER-BRIEF 500 T61 ", under `~/.claude/projects/-diagram--worktrees-light6/`; the first stopped at the context cap):

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| ad7ac0a5, the first | 46 | 305,649 | 10,409,787 | 50,540 | 10,765,976 |
| c5515c79, the second | 42 | 196,851 | 6,655,075 | 38,609 | 6,890,535 |

Close-out dispatches (46 transcripts whose task head opens "CLOSE-OUT 500 T61 COVERAGE_FLOOR_FULL", and the session's 2 round-arbiter dispatches), by agent type:

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| verdict-apply | 6 | 52 | 166,796 | 1,102,532 | 22,943 | 1,292,271 |
| close-out-runner | 30 | 75 | 167,239 | 498,488 | 31,589 | 697,316 |
| fix-reader | 2 | 12 | 103,048 | 261,048 | 9,600 | 373,696 |
| process-format | 5 | 11 | 163,567 | 81,557 | 16,704 | 261,828 |
| process-drift | 2 | 6 | 134,125 | 100,417 | 10,985 | 245,527 |
| round-arbiter | 2 | 8 | 60,902 | 123,470 | 4,434 | 188,806 |
| claims-triage | 1 | 2 | 30,678 | 5,701 | 2,670 | 39,049 |
| total | 48 | 166 | 826,355 | 2,173,213 | 98,925 | 3,098,493 |

Stages that fell back to general-purpose (485 T145): none.
Builders plus close-out dispatches = 20,755,004 tokens in 254 turns (88 builder, 166 close-out). The main session ran the last steps by hand; its turns and tokens not measured.

## Sites

29 citations (`refs.json`), each a claim process-drift judged. Found and left uncited (from the source notes):
- docs/settings/coverage-exempt.json: no comment form. Root CLAUDE.md line 93: carried by rust-code.md.
- .tooling/templates/plan-template.md and phase-checklist.md: copied into each feature's plan, the comment would go with them.
- rust-tooling.md, efficiency-tooling part-1 and part-4, gate.md, process-decisions/part-2.md: descriptive, or stale Python (500 T72).

Cited to the ident alone, no rule naming the behavior: rustc/src/rustc/assertline.rs, checks/documents/docs_mechanism.rs (500 T75).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 12 (reasons_sourced 5, no_duplication 3, task_share_thresholds, quantities_stated, history_on_change, rules_testable 1 each) |
| format2 | 1 (reasons_sourced) |
| format3 | 0 |
| format-close, first | 1 (reasons_sourced) |
| format-close, second, on the text 500 T84 changed | 1 (behavior_named), applied; closed by `ask:COVERAGE_FLOOR_FULL-format` (accept) |

Facts: run 1, 3 findings completed; run 2, 1. process-drift: run 1 29 claims, 24 IN-STEP and 5 DRIFTED (500 T72 twice, T86, T88 filed); run 2 7 claims, 5 IN-STEP and 2 DRIFTED (500 T86, known; assertline.rs, effect none, 500 T75's). The scope refusal of docs/records/review-ledger/2026-12-50.md waived by `ask:500-T61-close-scope`.
