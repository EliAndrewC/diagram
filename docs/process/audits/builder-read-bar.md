---
kind: adopted
title: the bar over which a builder's whole read of a file is refused
for: a pool builder's Read with no offset or limit, or a cat whose output reaches the call, of a file over the knob builder-read-bar's bytes is refused before it runs, naming the file's bytes and lines and the ranged read (grep -n, then sed -n) - read from the clone's docs/settings/switches.json by l7r_lane::tiers::read_bar in rust/guard/session/src/guards/builder_confine_hooks/whole.rs (499 T20); set by make tiers SET=builder-read-bar=<bytes> REASON=
measured: 2026-12-20
measurement: 499 T16's estimate over 502 builder sessions 2026-12-17 to 12-20 (docs/records/measurements/2026-12-20/499-t16-context-cut/results.md): a whole read refused over 8,000 bytes, half the cut read back, keeps 67 of 97 capped sessions under the 300k cap and saves 6.5% of all tokens spent; at 12,000 bytes, 43 and 4.2%
first-audit: after a week live, 499 T15's measure.py and T16's estimate.py over the week's builder sessions, counting the part reads that follow each refusal
command: make guard-log GUARD=builder-confine; make tiers
falsifier: the capped share of builder sessions not lower than T15's before it, or the part reads after a refusal costing more tokens than the whole reads they replaced
threshold: either one over the week (GUESS)
cost: a refusal and a ranged read where a builder needed the whole file; one stat of each file a whole read names
last-audited: never
cadence-days: 30
covers: builder-read-bar
covers: BUILDER_READ_BAR
---

The bar's 8,000 bytes is T16's own row, the one its winner names; the half read back is a bound, not a measurement, which the
first audit replaces. A file the builder's brief orders read whole (its `Read first` and `REPORT` lines) is read whole; a file it names elsewhere is a working read and stays refused: T16's cut (b) shows those reads are
not where the context goes.
