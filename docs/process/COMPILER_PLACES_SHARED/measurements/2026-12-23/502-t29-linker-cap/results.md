# A cap on the linkers running at once, tried before it was built (502 T29, 2026-12-23)

Load this file when: you think of limiting how many linkers run at once, or you are fitting the memory the container holds with no compiler
running (`BASE_MIB` in `rust/guard/shared/base/src/mem_limit.rs`).

**The answer.** No cap is built. The task keeps one only if builds are no slower, and nothing here shows that: the links replayed alone were no
faster under any cap, and in the real builds no two links ever ran together, so a cap had nothing to hold back. `BASE_MIB` stays too: today's
fit is far above it, and raising it would lower the token count.

Everything ran on the machine as it was, six builders at work, load 24 to 115. The times are noisy; read them as "no gain seen", not as a price.

## How often linkers overlap

`sample.sh` looked once a second at every tree's `rust-lld`, 20:49:44Z to 21:06:48Z (`live.txt`, 970 looks; this task's own first build was
one of the builds running):

- none open in 852 looks, one in 108, two in 7, three in 3;
- a linker held 45 MiB of its own on the mean, and 129 MiB of file pages (its inputs, which the kernel can drop and read again).

The burst of 2026-12-22 in the task line, six or seven open in one build, did not come again in that window.

## The links alone

`replay.py` ran 19 kept links of 12 large gate crates' test build again (4.5 GiB of inputs), eight wanted at once as eight tokens would allow,
with the cap on how many ran. Cold: their inputs dropped from the page cache first. `replay.txt`, stopped by hand in its fifth round, so 4 or 5
runs each; the shim that kept the inputs is `cc.sh`.

| cap | cold, median s (range) | warm, median s (range) | host io full, cold / warm | own memory at the peak, cold / warm | file pages, cold / warm |
|---|---|---|---|---|---|
| none | 6.7 (4.3-30.6) | 6.7 (2.7-9.7) | 6% / 5% | 679 / 651 MiB | 1,119 / 1,306 MiB |
| 4 | 8.8 (5.0-17.4) | 7.0 (3.4-8.7) | 17% / 2% | 519 / 568 | 830 / 898 |
| 3 | 9.6 (4.9-31.7) | 8.9 (3.4-16.6) | 22% / 14% | 501 / 516 | 767 / 786 |
| 2 | 16.0 (9.8-21.8) | 6.9 (5.7-9.2) | 25% / 6% | 316 / 339 | 521 / 540 |

A cap of 2 saves about a third of a GiB of the linkers' own memory, only while eight want to link at once.

## The builds

`builds.sh` deleted the 12 crates' test binaries and had cargo make them again (`cargo test --no-run`) on the machine's own tokens, once for
each cap, cold and warm (`builds.txt`). Stopped after the first round: the memory guard had killed another session's program and asked for less load.

| cap | cold, s | warm, s |
|---|---|---|
| none | 180.2 (load 106) | 71.9, 51.3 |
| 4 | 53.5 | 63.4 |
| 3 | 72.0 | 53.4 |
| 2 | 74.6 | 55.2 |

In all nine no link waited for a place and at most one ran at a time (`waited_s`, `wanted_max`), so the differences are the machine's, not the
cap's. The links were 8 to 17 s of each build but the first (58.5 s). A build in which several links do overlap was not measured.

## Why a cap can cost

A rustc keeps its compiler token while its linker runs, so the tokens already bound the linkers, at eight or nine. A link held back by a cap
keeps its token idle meanwhile, one compile fewer for every tree.

## The memory with no compiler running

`fit.py` (`fit.txt`): least squares of the sampler's `shared.used` on its rustc count, GiB. 502 T26, the waiting tools' memory, was whole on
`develop` at 11:54Z on 2026-12-23; whether every running tool was already the new build was not checked.

| samples | n | with no rustc | each rustc |
|---|---|---|---|
| 2026-12-15 | 7,717 | 3.97 | 0.258 |
| 2026-12-18 | 8,148 | 2.12 | 0.402 |
| 2026-12-22 | 5,510 | 5.44 | 0.207 |
| 2026-12-23 before 11:54Z | 2,744 | 6.75 | 0.267 |
| 2026-12-23 from 12:30Z | 2,444 | 7.31 | 0.105 |

- `BASE_MIB` is 3.83 GiB. Since T26 only 25 samples had no rustc, median 6.93, so the 7.31 is mostly the line drawn past its data.
- At the 10 GiB limit eight tokens fit only under a base of 5.12 GiB. The fitted figure would leave one, and the task rules out lowering the count.
- The base moves by 5 GiB between days, so it is what else runs in the container, not a constant of the builds.
