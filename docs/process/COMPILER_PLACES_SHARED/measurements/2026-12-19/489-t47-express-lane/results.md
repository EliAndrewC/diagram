# Short builds waiting behind long ones, and why they were told wide (489 T47, 2026-12-19)

Load this file when: you are judging or re-measuring the express lane's telling (`rustc/kept/alone.rs`, `build-slot.sh`'s
`build_slot_tell`) or the lane's own token (`L7R_BUILD_TOKENS_EXPRESS`).

Window: 2026-12-19 01:35Z to 13:35Z, all before the change. Read from the event logs' `Phase` lines and the slots' start marks
(`holds.jsonl`). Output: `out.txt`. Run from a tree's root: `phase.py <scratch> [<from> <to>]` first, then `tell.py`, `cause.py`,
`tokens.py`, `replay.py`, `share.py` and `before.py`, each `<scratch>`.

## Why one-crate builds were told wide

- 1,090 pool-tree test builds were told not alone. 708 of them compiled ONE crate, and waited 332 minutes (`tell.py`).
- 704 of the 708 followed, within the hour, a passing build of the same tree whose path dependencies cover theirs (`cause.py`, which
  does not compare contents). The key was a crate's own: after an edit of one crate every crate above it was told wide, though the
  first one's build had compiled the edited crate for all. Not a changed time with the same content, nor a key lost at a handout.
- 115 test builds had nothing to compile and waited 18 minutes.
- 1,123 dependents' `cargo check` steps never asked the lane: 283 minutes waited, 4.8 s of work at the median, 1,007 under 30 s.
- 362 tool builds ran under 30 s, in every tree, and waited 497 minutes; 121 of them were develop's refresh, 141 minutes.
- 310 lane builds that held their place waited 120 minutes for a first compiler token (`tokens.py`; split by the start marks, approximate).

## One library, two feature sets

A first live run told `rust/gate/crates/lane`'s check alone and it compiled 8 crates. Cargo's unit graph says why (`units.py`,
`roots.py`; nothing compiled): `gate`, `measure` and `mode_a` took `aho-corasick` with `default`, every other root without it, so 36
libraries above it were built twice. Its `default` is `std` and `perf-literal`, which the others asked by name; `rust/Cargo.toml` now
does too, and `gate` and `lane` share every library. The next live run: the same check after `gate`'s compiled 1.
Sets still differ between families: `rust/guard`'s crates (`test-env`), `rust/embed` and `rust/mode_a`. So a key serves one family.

## A replay

`replay.py`: arrivals and service as observed, first in first out, nothing charged for tokens or memory; it tells by the true count of
crates compiled, so its saving is a ceiling. At four wide places the waits fall from 801 to 261 minutes, for jobs under 30 s from 472 to
52. A third lane place gives 256: not earned.

## How many tokens of the lane's own

`share.py`: the same jobs and places, each lane build wanting a first token at its start. The worst case: while any long build runs, every
common token is held to its end, so a lane build starts only on one of the lane's own. 2,136 lane builds:

| the lane's own | waited for a token | waits over 2 s | p90 | longest |
|---|---|---|---|---|
| 0 | 4,067 min | 1,027 | 388.6 s | 1,583 s |
| 1 | 509 min | 1,066 | 41.5 s | 272 s |
| 2 | 64 min | 307 | 4.8 s | 101 s |
| 3 | 2 min | 29 | 0.0 s | 9 s |

At two, 1,215 of the lane builds started beside another, 10% of the window had two running beside a long build and 6% three or more (a
lane build past the two places takes a wide one). TWO adopted: one for each place of the lane. A third would save 62 minutes more at this
worst case and leave the long builds three tokens of the six they had. The waits seen were far under the worst case (120 minutes with none
of their own), so read the steps between the rows, not the rows. NOT CHARGED: the long builds' slowdown with four tokens for six.

## Before, for the after half

Pool trees, `before.py`: 1,648 minutes waited for a slot or token, in 2,531 waits over 9 trees. A test build of nothing or one crate,
its waits in it: 24.9 s at p50 and 105.0 at p90 (944); under `make rust-test` alone 38.9 and 154.0 (89). Told alone 267, of which 2
compiled more than one crate.

## After (497 T05, 2026-12-20)

The lane reached `develop` at 2026-12-19T18:21Z (its first `develop` reflog entry holding 1df6d05b10). Two later changes moved the
same waits: 497 T46 mended the telling (on `develop` 2026-12-20T05:03Z) and 494 T22 retired the places and lent idle tokens (07:06Z).
So two 12-hour windows, each read the same way as the before (`phase.py`, then `before.py`, `tell.py`, `cause.py`, `tokens.py` and
`count.py`). Output: `out-after.txt`. A: 2026-12-19T19:00Z to 12-20T07:00Z, the lane as first built. B: 2026-12-20T04:00Z to 16:00Z,
the busiest 12 hours after it, with T46 and T22 (also 497 T54, T67, T76). Both were busier than the before window.

| | before | A | B |
|---|---|---|---|
| pool-tree builds and checks | 2,480 | 3,232 | 3,407 |
| slot-wait minutes, in waits | 1,648 in 2,531 | 1,939 in 2,590 | 1,100 in 1,876 |
| slot wait a build or check | 39.9 s | 36.0 s | 19.4 s |
| test build of nothing or one crate, wall p50 / p90 | 24.9 / 105.0 s (944) | 24.2 / 106.3 s (1,180) | 14.5 / 70.3 s (1,291) |
| the same under `make rust-test` | 38.9 / 154.0 s (89) | 33.2 / 99.3 s (92) | 25.8 / 72.0 s (130) |
| told alone; of them compiled more than one crate | 267; 2 | 1,378; 0 | 1,830; 1 |
| told nothing; of them compiled something | 0 | 95; 0 of 92 joined | 1,026; 0 of 437 joined |
| one-crate builds told wide, minutes waited | 708, 332 | 545, 451 | 88, 55 |
| LONG BUILDS: told wide, 3+ crates, median / p90 of work | 71.8 / 200.5 s (313) | 58.7 / 166.1 s (320) | 73.2 / 179.3 s (271) |

- In A the lane barely helped: 534 of the 545 one-crate builds told wide followed, within the hour, a passing build covering their
  path dependencies (`cause.py`) - the fault 497 T46 measured and mended (its record, `2026-12-20/497-t46-wide-telling/`).
- In B the slot wait a build is half the before's, and a short test build's p90 a third lower. Which of T46, T22 and the joined steps
  gave how much is not separated.
- The long builds lost nothing measured with four tokens for six: their median work is 1.4 s above the before in B and 13.1 s below in
  A, inside the windows' spread. Under 494 T22 an idle lane token is lent to a running build in any case.
- Token waits (`tokens.py`): A 565 min, B 1,303 min, before 416 - with no places since T22 every wait is a token wait, so this split
  no longer compares. Who still waits for a token is 497 T94.

VERDICT: keep the lane and its two tokens (`L7R_BUILD_TOKENS_EXPRESS` stays 2); the long builds do not lose more than the short ones
gain. NOT MEASURED: the long builds' own time under four tokens apart from the load of each window (no paired run).
