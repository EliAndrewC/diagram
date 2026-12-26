# 461 T242: D12's load band, restated net of the gates - and why no restatement of it holds

Load this file when: you are weighing D12's likeness test (plan D12, `LIKE_LOAD_BAND`), or rerunning 461 T31's after figures or
T83's part 2 over a later window.

Measured 2026-11-30 at about 11:20Z by the 461 T242 builder in diagram-backlog-t270 (at develop 22a0b96ac6), from the clone's
sources under `/diagram/.clones/diagram-backlog/.git`. The reference is the night, 2026-11-27 04:30Z to 14:29Z
(`dev/measurements/2026-11-27/461-t01-night-tokens/ref-0430-1429.json`: 3.19 trees held, median load 14.1 on 22 cores).

## The verdict

Both routes the brief named were built and run (`after-figures.py scan --net`). Neither gives a LIKE window that holds up:

- **Net of the gates (the route chosen).** The load compared is the median over samples taken while no gate ran, in both windows.
  It passes 3 window starts, 2026-11-29T20:56Z to 21:16Z (first LIKE: 20:56Z-04:56Z, net load 10.6 against the night's net 10.8).
  But the pass is an artifact of the pad. With pad 0 the first LIKE start is 19:26Z. With pad 120 s it is 20:56Z. With pad 600 s
  no window passes. The net median of a window swings from 3.1 to 27.2 between starts 20:26Z and 22:06Z.
- **Widened by the tiers' share (gross / net).** It passes 1 start at pad 120 s (21:26Z) and 8 at pad 0 (19:26Z to 20:36Z). It
  fails the same way.
- **Why: load no longer measures the work offered, because the machine runs at its build-slot ceiling.** The test only flips
  because few gate-free samples are left, and they are bimodal (below).

**So T198 and T202 were not rerun.** Running them over 20:56Z-04:56Z would carry a LIKE verdict that a 2-minute knob turns over.
That is T31's caveat under a new name. The load band cannot be restated into a working likeness condition by netting the tiers
out. The remaining choice is filed (CANDIDATES in the report): take load out of D12's likeness and report it beside the figures,
or test a saturation figure in its place.

## The figures

**Median load by trees held**, gross and net of the gates (pad 120 s; `output-nettable-1926-1016.txt`). The reference's own
gates, the `make land` runs in the clone, are netted out as well:

| trees | night gross (n) | night net (n) | 2026-11-29 19:26Z-11-30 10:16Z gross (n) | net (n) |
|---|---|---|---|---|
| 1 | 6.9 (399) | 4.1 (222) | 18.1 (465) | 7.9 (87) |
| 2 | 8.7 (193) | 10.1 (95) | 20.8 (970) | 5.5 (169) |
| 3 | 12.5 (1319) | 10.2 (667) | 26.0 (1388) | 28.2 (170) |
| 4 | 18.2 (1647) | 23.3 (367) | 30.4 (1158) | 27.5 (72) |

- At 1 and 2 trees, netting the gates brings the load back to the night's. At the night's own trees (3 and 4) it does not:
  gate-free load is 28.2 against 10.2. The tiers explain the rise only where the machine has spare slots.
- Share of samples taken while a gate ran: the night 62%, the after window 81%.
- **Build-slot waits** (Phase `slot-wait` rows): 672 min in the 14.8 h after window (429 min builders', 244 min the gates')
  against 16.5 min in the night's 10 h (14.3 builders', 2.2 gates'). That is about 30 times the rate.
- Other containers' CPU (the sampler's `others`, from 2026-11-30T07:55Z): 0.29-0.35 cores median. Negligible.
- The idle correctness-tier runner adds nothing: at 0 trees with the runner alive and no run, load is 0.6 against 0.3 stopped
  (`t242` scratch split, not kept).

The slot scheduler (`dev/audits/build-slot.md`) admits compiling cargo calls up to a ceiling. While demand exceeds it, the load
sits near the ceiling whoever runs. When a gate leaves a slot, a waiting builder takes it. So load net of the gates measures what
fills the freed slots, not the builders' work. Under the three tiers, demand is above the ceiling most of the time.

## What was run

From the tree's root, `R=dev/measurements/2026-11-29/461-t31-after`, `N=dev/measurements/2026-11-27/461-t01-night-tokens`,
`O=dev/measurements/2026-11-30/461-t242-net-load`:

    python3 -I $R/after-figures.py like $N/ref-0430-1429.json 2026-11-29T08:46:00Z 2026-11-29T16:46:00Z | diff - <(head -2 $R/output-like.txt)   # T31's line unchanged
    python3 -I $R/after-figures.py scan $N/ref-0430-1429.json 2026-11-29T08:46:00Z --net > $O/output-scan-net-from-0846.txt      # pad 120
    LIKE_NET_PAD=0   python3 -I $R/after-figures.py scan $N/ref-0430-1429.json 2026-11-29T08:46:00Z --net > $O/output-scan-net-pad0.txt
    LIKE_NET_PAD=600 python3 -I $R/after-figures.py scan $N/ref-0430-1429.json 2026-11-29T08:46:00Z --net > $O/output-scan-net-pad600.txt
    python3 -I $R/after-figures.py nettable $N/ref-0430-1429.json 2026-11-29T19:26:00Z 2026-11-30T10:16:00Z > $O/output-nettable-1926-1016.txt

The slot-wait minutes are a one-off sum over the event log's `slot-wait` Phase rows in each window (the gate's when its clone is
a `-check` or `-land` tree or its make is `land`, `done` or `check-tier`).

### The script, extended in place

`$R/after-figures.py` (its earlier subcommands unchanged):

- **`--net` on `scan`.** The gates' spans are read from the event log's Phase rows: every non-wait step of `land`, `done`,
  `check-tier`, `cohort-landing` or `land-tooling`, and every non-wait step in a `-check` or `-land` tree. Each span is widened by
  `LIKE_NET_PAD` seconds (GUESS, 120) for load1's decay, and the spans are merged. The load compared is the median of the samples
  outside them, in the window and in the reference alike. Each line also prints the gross load, the share (gross / net) and the
  widened route's verdict.
- **`nettable REF W0 W1`.** Median load by trees held, gross and net, the reference beside the window (the table above).

The lane log's `run` rows (`l7r-lane/lane.jsonl`, end time and minutes) were tried first as the tiers' spans. They give the same
picture (3 trees with no tier run: 24.9, n=486), but they miss the tiers' builds outside a run. The Phase rows cover both.
