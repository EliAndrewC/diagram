---
kind: adopted
title: the bar over which one call's file reads by a builder are refused, all its reads together
for: a pool builder's call whose reads of files (a Read, whole or by its offset and limit; what each cat, nl, sed, head and tail of a Bash command prints) together pass the knob builder-read-bar's bytes is refused before it runs, naming each file's bytes and the ranged read (grep -n, then sed -n) - read from the clone's .settings/switches.toml by l7r_lane::tiers::read_bar in rust/guard/builders/src/guards/builder_confine_hooks/whole.rs (499 T20 each whole file alone, 501 T84 the call's reads together); set by make tiers SET=builder-read-bar=<bytes> REASON=
measured: 2026-12-22
measurement: 499 T16's estimate over 502 builder sessions 2026-12-17 to 12-20 (docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-20/499-t16-context-cut/results.md): a whole read refused over 8,000 bytes, half the cut read back, keeps 67 of 97 capped sessions under the 300k cap and saves 6.5% of all tokens spent; at 12,000 bytes, 43 and 4.2%. 501 T80's over 646 sessions 2026-12-19 to 12-22 (docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-22/501-t80-context-cap-causes/results.md): one call's reads held to 8,000 bytes takes 72,000 tokens off a capped session's peak at the median, 36,000 with half read back, and 14 or 5 of 54 stops finish under the cap
first-audit: done 2026-12-25 (S1048), 2.75 days after the sum went live, by 501 T80's measure.py and analyze.py over the opus-5-6 builder sessions started before the sum landed and those after it (its trial; opus-5-5 ones left out, since that model puts fewer reads in a call), 491's test rewrites apart, counting the reads that follow each refusal and the calls that split one read into several
command: make builder-context SINCE=<the last audit>; make guard-log GUARD=builder-confine; make tiers
falsifier: the capped share of opus-5-6 builder sessions not lower after the sum than before it, or the reads after a refusal costing more tokens than the reads they replaced
threshold: either one over the week (GUESS)
cost: a refusal and a ranged read where a builder needed all it asked for; one stat of each file a call reads, and a read of it up to the range's end
last-audited: 2026-12-25
cadence-days: 30
covers: builder-read-bar
covers: BUILDER_READ_BAR
---

<!-- PROCESS: BUILDER_CONTEXT_CAP.call_reads_barred -->

One call's reads count together since 501 T84: judged file by file, the bar let through several `cat`s and `sed` ranges in one call,
84,000 of the 173,000 tokens of reads a session in the 24 capped sessions started 2026-12-21 on, and a range as long as the file.
Two calls sent together are two calls, each with its own bar: the estimate cuts each result, so a builder that splits a
read instead of narrowing it saves nothing, which the first audit counts.

The bar's first 8,000 bytes is T16's own row, the one its winner names; the half read back is a bound, not a measurement, which the
first audit replaces. A file the builder's brief orders read whole (its `Read first` and `REPORT` lines) is read whole; a file it names elsewhere is a working read and stays refused: T16's cut (b) shows those reads are
not where the context goes.

FIRST AUDIT, 2026-12-25 (S1048; `docs/process/BUILDER_CONTEXT_CAP/measurements/2026-12-25/s1048-read-bar-week/results.md`): KEPT at 8,000 bytes, neither half
of the falsifier met. Opus-5-6 builder sessions past the cap, 491's rewrites left out, were 47 of 184 (25.5%) before the sum and 77 of 954
(8.1%) after it. The tasks changed over the same days, so the bar's own part in that is not known. The reads after a refusal came to 5,738
tokens against the 6,479 they replaced: 89% is read back, where the estimate supposed half. With the refusal's text and the commands
typed for it the two are about even, so what the bar saves can only be in the reads builders narrow before they ask. The sum had been live
2.75 days, not a week; the next audit, 30 days on, reads a longer stretch. Filed: S1506 (the builder rules' own `common-end.md` refused in
274 sessions) and S1508 (this measurement as one `measure` subcommand).
SINCE 2026-12-28 (S2538) the bar is 16,000 bytes, and 24,000 while the builder's context is under a third of its cap (S2211, then three
times 8,000); why, with the figures, is in `docs/process/BUILDER_CONTEXT_CAP/history.md`.

SINCE 2026-12-29 (S1508) the next audit is one command, `make builder-context SINCE=<ISO UTC> [UNTIL=<ISO UTC>]`: the capped share by bar,
model and tree, and the bytes read of the same files after each refusal. A bar moved since is first given a row of `BARS` in
`rust/gate/crates/measure_session/src/measure/builder_context.rs`; till then its builders stand under the bar before it, whose last column
shows the new figure.

<!-- PROCESS: GUARD_FIRINGS_LOGGED.refusals_budgeted -->
Its refusals are held to their own budget, 1.2 turns with a read refused a builder, not to the 10 a day a guard is held to (S2246).
