# 470 T69: the handout line's REFUSE_FRAC on the samples after 470 T48 (measured 2026-12-02)

The question: 470 T25 set `REFUSE_FRAC` at 0.6 and 470 T40/T41 priced the line on samples that held the workspace coverage
build's bursts, which 470 T48 (landed 10:44:43Z) then held to the wide slots. With both runners idle the line is 4.19 GiB, and
it refused a third builder at 4.76 GiB. What is the largest `REFUSE_FRAC` whose line keeps the post-T48 peaks under memguard's
9.3 GB?

## Method

```
cd /diagram/.git && python3 -I <tree>/dev/measurements/2026-12-02/470-t69-refuse-frac/price.py \
  l7r-events/samples/mem-samples.1.jsonl l7r-events/samples/mem-samples.jsonl 2026-12-02T10:45 2026-12-02T21:30
```

The output is `out.txt`: 3,544 samples, one every 10 s, 2026-12-02T10:45Z to 21:14Z. The figure is `shared.used`, the shared
slice's anon + kernel in GiB (the handout's and memguard's reading; 470 T40 matched the two). Each sample's own
`mem_use.reserve` gives its line: 10 GiB x f less that reserve. No memguard kill fell in the window (the last,
`~/.claude/memwatch/events/282`, was 08:43:19Z).

## The peaks by trees held

| held | samples | p50 / p99 / max GiB | over 8.6 |
|---|---|---|---|
| 1 | 363 | 4.09 / 6.79 / 7.41 | 0 |
| 2 | 1,081 | 4.06 / 6.69 / **7.82** | 0 |
| 3 | 1,012 | 3.94 / 6.23 / 7.32 | 0 |
| 4 | 864 | 4.07 / 6.42 / 6.80 | 0 |
| 5 | 155 | 3.55 / 5.55 / 5.61 | 0 |
| 6 | 53 | 5.14 / 6.56 / 6.56 | 0 |

The highest sample is 7.82 GiB (16:57:34Z, 2 held, 14 rustc). The peak is not monotone in the count, as 470 T40 found. The
medians' slope over the count is 0.11 GiB a tree; one more tree is priced at 0.30, 470 T40's upper figure.

## The rise from each reading

A handout at a reading meets what follows it. For every sample, the rise is the peak of the next 900 s less its reading:

| reading GiB | samples | rise p50 / p99 / max | band top + max rise + one tree |
|---|---|---|---|
| 3.0-3.5 | 655 | 2.24 / 4.08 / 4.43 | 8.23 |
| 3.5-4.0 | 829 | 2.11 / 4.03 / 4.29 | 8.59 |
| 4.0-4.5 | 654 | 1.76 / 3.66 / 3.81 | 8.61 |
| 4.5-5.0 | 492 | 1.56 / 3.12 / 3.31 | 8.61 |
| 5.0-5.5 | 349 | 1.30 / 2.67 / 2.80 | 8.60 |
| 5.5-6.0 | 168 | 0.84 / 2.28 / 2.30 | 8.60 |
| 6.0-6.5 | 75 | 0.24 / 1.78 / 1.78 | 8.58 |
| 6.5-7.0 | 40 | 0.02 / 0.86 / 0.86 | 8.16 |
| 7.0-7.5 | 7 | 0.00 / 0.80 / 0.80 | 8.60 |

The last column is the bound by hand: the band's top, plus its max rise, plus 0.30. `out.txt`'s item 5 prints the observed
sum instead, a reading plus its own rise plus 0.30, and that is 8.12 in every band. The rise shrinks as the reading grows, since the slots bound the compiles: from every band the worst is 8.61 GiB, 0.69
under 9.3.

## REFUSE_FRAC priced

| f | line, both idle | samples open to a handout | 180 s past the line | line with no reserve |
|---|---|---|---|---|
| 0.60 | 4.20 | 77.5% | 0.4% | 6.00 |
| 0.65 | 4.70 | 89.3% | 0.0% | 6.50 |
| **0.70** | **5.20** | **95.3%** | **0.0%** | **7.00** |
| 0.75 | 5.70 | 98.4% | 0.0% | 7.50 |

(The table's "line, both idle" takes the reserve as 1.80; `RESERVE_BYTES` twice is 1.81 GiB, so the code's line is 5.19.)

Two rules were priced and set aside:

- **A handout's observed next peak** (`out.txt` item 3, "worst after a handout"): 8.12 GiB at every f. It cannot tell the
  values apart, because no sample above about 4 GiB was followed by the window's highest peak.
- **The worst rise moved to the line** (item 3, "shifted"; item 4): it puts the 4.50 GiB rise that followed a 3.3 GiB reading on
  top of the line, which the band table shows never happens. It refuses even 0.6 (9.35).

## What was decided

`REFUSE_FRAC` goes to 0.7. At that value the line runs from 5.19 GiB (both runners idle) to 7.00 (both holding their reserve).
Every band up to 7.0 GiB has 40 or more samples, and from each the worst is under 8.61. At 0.75 the line would reach the 7.0-7.5
band, which has 7 samples. The entry is "The handout's memory line moves to 0.7 of the cap" in `docs/process-decisions.md`.
