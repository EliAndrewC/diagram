# Plan bytes builders read after `make plan-section` (451 T501): four days against 451 T499's baseline

Task 472 T05 (filed as 451 T503, then 462 T503). Asked: rerun `dev/measurements/2026-11-27/plan-reads/plan-reads.py` on builder
transcripts dated after 451 T501 landed (`e9f3d98c52`, 2026-11-27 12:42:49Z), plan-section's own output counted as plan bytes,
against T499's 3.68 MB / median 30,377 bytes a builder.

## Method

The analysis of `plan-reads.py` (451 T499), run from a scratch adaptation (not committed: the brief's rule is that a repeat
analysis becomes a `measure` subcommand, filed as 472 T24, never a copied script). Builders are subagent transcripts under
`/home/agent/.claude/projects/-diagram*/` whose first prompt has a `BUILDER-BRIEF <feature> T<n>` line, grouped by the UTC day of
their first timestamp; this task's own builder is left out. Three changes to T499's method, each stated in the outputs' headers:

1. A plan path is `plan.md`, `plan-done.md` or a file under `archive/plan-done/` (451's plan-done moved there on 2026-11-28).
2. A Bash naming `plan-section` is its own shape (`plan-section`, or `plan-section + plan file` when the command also names a
   plan file); a Grep TOOL call on a plan path counts (none occurred).
3. **Line-matched bytes**, beside T499's whole-output bytes. T499 counted a call's WHOLE output, an upper bound when one Bash also
   ran something else. After T501 that bound is loose: the brief block says "Read scripts/container/builder-brief.md first", and
   most builders chain `cat scripts/container/builder-brief.md` (about 29 KB) with `make plan-section` in one call, so its whole
   output is mostly not plan. Line-matched bytes count only the lines of a result found in a plan file: the union of every
   `specs/*/plan.md`, `plan-done.md` and `archive/plan-done/*` at develop `dcb9025ec9` and every line added or removed in them by
   `git log --all --since=2026-11-20 -p` in the clone (361,178 lines, 64,828 distinct). A line counts when it is 20 characters or
   longer and found (after stripping a `grep -n` or Read line-number prefix), or shorter or blank and inside a matched run;
   plan-section's `==> T<n> (plan...)` headers count. Spot check: a 14,343-byte `plan-section` call on 2026-12-01 that printed
   "T88: no section of its own" and then 14 KB of `migration.md` matched 0 bytes; a 20,489-byte pure plan-section call matched
   19,710. A section written in a tree whose commit never reached the clone would be missed (an undercount; none observed).

The baseline is re-measured the same way on the builders that started before T501 landed (2026-11-26 and 2026-11-27 before
12:42:49Z, 115 builders): its whole-output figures reproduce T499's (median 30,443 against 30,377; sum 3,743,612 against
3,683,572 - one more builder, T499 ran mid-day).

Run (scratch): `BEFORE=2026-11-27T12:42:49Z DAYS=2026-11-26,2026-11-27 python3 -I 472-t05-plan-reads.py` for the baseline,
`DAY=<day> python3 -I 472-t05-plan-reads.py` for each day after. Outputs, every builder's row: `out-<day>.txt`,
`out-baseline.txt`. Bytes are UTF-8 bytes of tool-result text; tokens are an ESTIMATE at about 4 bytes a token.

## Result

| window | builders | whole-output mean | whole-output median | line-matched mean | line-matched median | line-matched p90 | line-matched sum | share of tool results (line-matched) |
|---|---|---|---|---|---|---|---|---|
| baseline (11-26, 11-27 before T501) | 115 | 32,553 | 30,443 | 21,634 | 19,241 | 37,871 | 2,487,873 | 9.9% |
| 2026-11-28 | 126 | 25,299 | 20,530 | 12,109 | 9,602 | 27,911 | 1,525,733 | 6.1% |
| 2026-11-29 | 143 | 7,100 | 2,724 | 1,963 | 0 | 4,237 | 280,757 | 1.4% |
| 2026-11-30 | 150 | 3,618 | 170 | 1,140 | 0 | 4,234 | 170,937 | 0.9% |
| 2026-12-01 | 249 | 11,355 | 6,068 | 2,371 | 0 | 5,691 | 590,280 | 1.9% |

**The day measured is 2026-12-01** (the latest whole UTC day, the most builders): plan bytes a builder fell from a mean of 21,634
to 2,371 line-matched (minus 89%; about 5,400 to 590 tokens, ESTIMATE), the median from 19,241 to 0 (129 of 249 builders read no
plan line at all), and the day's sum from 2.49 MB on 115 builders to 0.59 MB on 249. On T499's own whole-output method the
median fell from 30,443 to 6,068 and the day's sum from 3.74 MB to 2.83 MB, but that figure is mostly `builder-brief.md` chained
into the plan-section call (2.24 MB of plan-section whole output held 0.25 MB of plan lines).

2026-11-28 is higher than the days after it: its builders were feature 461's, whose briefs still quoted plan line ranges and whose
plan.md was read by grep and sed (grep 217 KB, sed 158 KB, Read 197 KB line-matched that day).

Shapes, 2026-12-01, line-matched (whole-output beside):

| shape | calls | whole-output bytes | line-matched bytes | share of line-matched |
|---|---|---|---|---|
| plan-section | 290 | 2,236,434 | 248,085 | 42.0% |
| Read with offset/limit | 24 | 192,125 | 192,117 | 32.5% |
| grep | 88 | 216,550 | 77,463 | 13.1% |
| sed range | 19 | 106,729 | 67,011 | 11.4% |
| plan-section + plan file | 9 | 12,945 | 5,604 | 0.9% |

The largest builder, 463 T001 (133,997 whole, 113,171 line-matched), Read `specs/463-develop-branch-layout/plan.md` twice at
35,513 bytes each; direct reads (Read, grep, sed) are still 337 KB of the day's 590 KB, from a few builders.

## A side figure: the brief rules file

`scripts/container/builder-brief.md` is now 29,736 bytes. On 2026-12-01, 247 of 249 builders read it (321 calls), and the
lines of its current text in those results came to 2,616,860 bytes (mean 10,509, median 2,004, max 57,609; a lower bound: the
file changed during the day and a changed line does not match) - 4.4 times the plan bytes that day. Output:
`out-brief-reads-2026-12-01.txt` (scratch `472-t05-brief-reads.py`, the same transcripts, any call whose command or path names
the file).

## Levers priced and filed

- **The rules file read by every builder** (filed: 472 T22): split `builder-brief.md` so a builder reads its kind's part. If a
  builder needs a third of it (GUESS), about 1.7 MB a day of builder context (2/3 of 2.6 MB, about 430,000 tokens a day, ESTIMATE),
  7 KB a builder.
- **Residual direct plan reads** (filed: 472 T23): a builder's Read, grep or sed of a plan file, where the brief says plan-section
  only. At most 337 KB a day (1.4 KB a builder mean, about 85,000 tokens a day, ESTIMATE), concentrated in a few builders.
- **This analysis as a `measure` subcommand** (filed: 472 T24): it is the third copy (plan-reads.py, t536-builder-reads.py, this
  task's scratch script); the line-matched count is the new part.
