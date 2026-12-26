# When the tool store holds staging's tools (501 T73)

2026-12-22. Question: 501 T58 found repairs building tools their tree had not edited, and asked for the tools of staging's new tip to be
in the store before a tree asks. What is in it today, how soon, and which builds would an earlier start have saved?

**Answer.** The store already took `l7r-guard`, `l7r-gate` and `l7r-rust` of most tips (495 T36, 497 T90), but late: the build started at
the next gate call, and a tip that arrived while another was building was left for a later call or never built.

| program | new keys at staging's tips | never kept | tip's move to kept, median | 90th percentile | longest |
|---|---|---|---|---|---|
| `l7r-gate` | 193 | 15 | 1.9 min | 8.5 min | 46.3 min |
| `l7r-rust` | 94 | 6 | 2.6 min | 9.1 min | 33.5 min |
| `l7r-guard` | 96 | 7 | 1.7 min | 9.2 min | 49.0 min |

The medians leave out keys already kept before the tip carried them (20, 12 and 5).

Trees built the gate's programs, `l7r-rust` or the guard 46 times, 168 minutes, from content that was exactly a staging tip's
(`builds.tsv`):

| that tip's shared build | builds | minutes |
|---|---|---|
| never kept | 9 | 35 |
| kept, but after the tree's build began | 14 | 68 |
| logged as kept before the tree's build began | 23 | 65 |

So a start at the move reaches at most the first two rows: 103 minutes in 1.7 days, about 60 a day. It is an upper bound, since a tree
that asks in the first minutes still waits for the shared build. The third row is not explained here. Half of it is the promotion's `check`
tree at content hours old, which the store may since have dropped (it keeps 12 a program).

## The three repairs T58 named

- **r682** (12 minutes): the case this fixes. Staging moved to its tip at 07:56:47Z. No look ran until 08:08, that one took a later tip,
  and the tree built `l7r-gate` from 08:12 to 08:24.
- **r667** (26 minutes): its tree's calls left no line in the store's log until 14:38Z, so its earlier builds never asked the store.
- **r684** (13.7 minutes): the guard it built was no staging tip's, so its own edit was in it. No earlier build could have served it.

## The area programs

`l7r-gate-checks` and its siblings are not added. A tree at the tip runs the kept `l7r-gate`, which answers their commands, and only one
builder's build of one (3.6 minutes) had a tip's key. The coordinator's tree built 19; for 12 of them the tip's `l7r-gate` was kept late
or never, which the earlier start mends.

## The price

The shared builds were 234 in the period, 325 minutes, 1.4 each, waits for a slot left out. Building the 15 `l7r-gate` tips never kept adds
about 21 minutes in 1.7 days. A filing moves staging without moving a tool, and builds nothing.

## Method and limits

`keys.sh` computes the store's own key for each program at each staging tip from 2026-12-20T12:01Z to 2026-12-22T06:20Z whose `rust/`
differs from the tip before (221 of 704 moves in the branch's reflog). `join.py` matches them with the store's `asks.log` and the
`tool-build` lines of `l7r-events/`; `reach.py` writes `builds.tsv` (time, tree, program, minutes, the tip's shared build, minutes from
the tip's move to the build's start). A build with no `tool-build` line within 40 seconds counts 0 minutes. The keys were computed with the
toolchain of 2026-12-22, so a tip from before a toolchain change would show as no match.
