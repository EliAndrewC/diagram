# Conversion: UNCOMMITTED_WORK_NOT_DISCARDED (519 T54), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/519-T54-sources.md`, `/diagram/.git/l7r-close-out/519-T54-*.md`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T03:20:08Z to 2026-12-24T04:58:51Z = 99 min.

## Tokens

The first builder's session is a top-level transcript of the `light2` tree (96f1aae4). The format fix round was briefed as 519
T70 (adad91fb), so its head does not open with T54's brief; it is counted here as this conversion's fix round.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 96f1aae4 (conversion) | 26 | 158,366 | 3,240,173 | 28,737 | 3,427,276 |
| adad91fb (fix round, 519 T70) | 12 | 69,504 | 545,936 | 8,954 | 624,394 |
| total | 38 | 227,870 | 3,786,109 | 37,691 | 4,051,670 |

Close-out dispatches, by agent type; this figures step is counted only as far as it had run when measured. General-purpose
stand-ins: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 36 | 85 | 189,603 | 670,742 | 39,670 | 900,015 |
| verdict-apply | 5 | 25 | 85,556 | 358,778 | 13,599 | 457,933 |
| fix-reader | 2 | 10 | 75,240 | 251,807 | 11,040 | 338,087 |
| process-drift | 3 | 9 | 68,199 | 115,951 | 12,391 | 196,541 |
| process-format | 4 | 8 | 95,456 | 47,607 | 19,106 | 162,169 |
| round-arbiter | 2 | 8 | 39,455 | 101,274 | 5,046 | 145,775 |
| claims-triage | 3 | 6 | 25,779 | 26,933 | 3,059 | 55,771 |
| total | 55 | 151 | 579,288 | 1,573,092 | 103,911 | 2,256,291 |

Builder plus close-out dispatches = 6,307,961 tokens in 189 calls. Main-session turns: 1 (this workflow).

## Sites

14 citations (`refs.json`). Found and left uncited (the source notes), each because it is no site of a rule:
`rust/gate/crates/land_hand_in/src/hand_in/already_built.rs:101` (a message quoting the escape for a put-back; it decides nothing
of the rule) and `docs/process/audits/guards-git-safety.md` (a descriptive register). The notes also name the guide row for the
retirement, `rust/guard/guide/03-guards.md:48`. Missed sites found later by a check or a review: none in the close-out's records.

## Duplicates

`escape_with_reason`'s floor and form are `GUARD_ESCAPE_STATES_REASON`'s (unconverted): pointed at, not restated. The capped list of
files is `GUARD_MESSAGE_TERSE.list_capped`'s.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 13 |
| format2 | 2 |
| format3 | 0 |
| format-close | 4 (behavior_named, no_duplication, reasons_sourced, scope_and_reason); `accept` by the round arbiter |

process-drift: run 1, 14 claims, 7 DRIFTED; run 2, 3 claims, 0 DRIFTED; run 3, 5 claims, 4 DRIFTED (three marked known: 519 T89,
519 T62, 509 T49), after which the round arbiter ruled
`continue`: one correction of the fourth claim's text, unless the finding showed the guard letting a discard through. It did, so the
fault was filed as 519 T96 and the text left as it was, with no further check.

## Changes the procedure needs

None named by the source notes.
