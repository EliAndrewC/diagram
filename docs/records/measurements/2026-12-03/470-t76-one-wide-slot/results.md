# 470 T76: the workspace coverage build fits one wide slot at -j 10 (measured 2026-12-03)

The question (470 T76): since 470 T48, a coverage build of 10 or more crates (`cover.rs` `build()`) runs at `-j 10` and holds
BOTH wide slots (`slot::around_every`) for 46-542 s a build. With no other wide holder beside it, T51 measured it at 1.95 GiB at
most, under a wide slot's 2.0. Can it hold one wide slot beside another wide holder? The priced sum 4.5 + 1.95 + 2.0 + 1.42 =
9.87 GiB is past memguard's 9.3, so the task asked for pricing on observed sums first.

**The answer.** Yes. At -j 10 the workspace build behaves like the other wide holders. It now takes ONE wide slot, and the new
knob `L7R_COVER_EVERY_SLOT=1` gives back T48's hold of both.

## Observed sums (the event logs and the sampler, 2026-12-01T02:37Z to 2026-12-03T00:12Z)

`pairs-history.txt` comes from `470-t76-pairs.py` run over `make holder-peaks AT=`'s per-sample listing. Each row is the shared
`used` GiB of samples, grouped by the wide-slot holders live at that sample:

| era | live wide holders | samples | p50 | p90 | max |
|---|---|---|---|---|---|
| after T48 (-j 10) | two, neither a workspace build | 2,271 | 4.26 | 5.53 | 7.82 |
| after T48 (-j 10) | a workspace build alone | 275 | 4.96 | 6.29 | 7.32 |
| before T48 (-j 22) | two, neither a workspace build | 3,712 | 4.16 | 5.98 | 8.33 |
| before T48 (-j 22) | a workspace build + one other | 170 | 5.96 | 8.17 | 9.78 |

`make holder-peaks FROM=2026-12-02T10:44` (`holder-peaks.txt`, 17 lane builds and 2 builder builds after T48) gives the build's
added GiB. NO-WIDE (no other wide holder beside it; the small lane and unslotted runs may be): p50 1.63, max 3.29 for the lane,
2.94 for builders. ALONE: 1.63 (n = 1). The least-squares mean of a live workspace build is 1.43 GiB, beside 0.45 for a tool build
and 0.62 for a coverage build of 1-9 crates. No sample reached 8.0 GiB.

So the -j 10 build alone tops out at 7.32 GiB shared, and two ordinary wide holders top out at 7.82. Before T48, the -j 22 build
beside one other wide holder reached 9.78. Going from -j 22 to -j 10 cut the build's own peak from 4.85-5.23 GiB (T45) to at
most 3.29, which takes about 1.6-1.9 GiB off those co-occurrences.

## The live run (`470-t76-run.sh`, `run1-samples.txt`, `pairs-run1.txt`)

A cold coverage build of all 29 gate crates (48 compiled; the heaviest shape, with every crate built from nothing) ran from the
b3 pool tree as `L7R_COVER_WIDE_CRATES=0 CARGO_BUILD_JOBS=10 l7r-gate.sh rust cover --crate ...`. That is one wide slot at -j 10,
which the code before this task could not express through its knobs. The run was 00:12:56Z to 00:24:54Z (718 s, under load).

The script's own second holder (a guard test build from the same tree) waited on the tree's run lock, so it never ran beside the
build. Other trees' wide holders took the second slot instead, chiefly a `l7r-gate` tool build from b4 (an ALONE p90 among the
highest of any wide kind). In 67 of the 69 samples the workspace build ran with another wide holder: p50 5.48, p90 7.06, max 7.70
GiB shared, with 24 rustc. The base before the run was 4.53. No memguard kill fell. A watchdog that would kill the build past
8.5 GiB never fired.

Two more runs, one after a touch of `core` and one after a comment added to every gate crate's `lib.rs` (both reverted), were
owed only 3-5 crates by the kept results (12-35 s builds), so they were not workspace builds and are not counted.

## What the both-slot hold cost (`waits.txt`, `470-t76-waits.py`)

From 2026-12-02T11:00:52Z to 2026-12-03T00:12Z, 20 workspace builds held both slots for 49.6 minutes in all. Other trees'
`slot-wait` time inside those spans came to 177.3 minutes, out of 1,007.4 minutes of slot waits in the window. In other words,
18% of all waiting fell into 6% of the time.

## Decided

The workspace build takes one wide slot, keeping `-j 10` (`cover.rs` `EVERY_SLOT`, default 0). The two-slot hold stays
available as `L7R_COVER_EVERY_SLOT=1`.

Declined:

- **Keep the hold.** It costs the waits above. The only case where it prices past the kill is a sum of every holder's MAXIMUM
  (7.32 + 3.21 = 10.5). That same sum already prices any two wide holders past the kill (3.3 + 3.21 + 3.37 + 1.42 = 11.3), and
  in 2,271 such samples the observed peak was 7.82.
- **Delete `take_every` / `around_every`.** They are kept as the knob's path, so the hold can come back without code if a kill
  falls.

**Reopens** if a memguard kill falls, or a sample passes 8.6 GiB, while a workspace build and another wide holder are live: set
`L7R_COVER_EVERY_SLOT=1` and re-measure. 470 T69's handout line (`REFUSE_FRAC` 0.7) named this very change as its own reopening.
Its re-read is filed as 470 T82.
