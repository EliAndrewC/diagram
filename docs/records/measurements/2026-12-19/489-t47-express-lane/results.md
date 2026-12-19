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

NOT MEASURED: the after. Only a window after this is on `develop` can give it.
