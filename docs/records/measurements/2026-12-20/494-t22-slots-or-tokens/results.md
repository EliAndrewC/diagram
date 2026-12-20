# Build slots, or the compiler limit alone (494 T22, 2026-12-20)

Load this file when: you are judging or re-measuring the token policy (`rust/gate/crates/rustc/src/rustc/slot/policy.rs`) or the pool's shares.

Window: 2026-12-19T18:21Z to 12-20T04:25Z, 3,756 builds and 3,435 samples from the event logs and the memory sampler. Run from a tree's
root: `extract.py <out.json> <from> <to>`, then `memory.py <out.json>` and `policies.py <out.json> [t46]`. Output: `out.txt`.

## The answer

The places are not needed, and they were not the limit either. A build holds its first compiler token to its end, so the four tokens
wide builds share are four wide builds at once, with places or without. Taking the places away and changing nothing else gave no gain in
the replay. The waste was the other four tokens, kept for short builds and the critical path and idle most of the time. So: no
places, the same eight compilers, and the idle tokens lent to whatever is building until someone entitled to them asks.

## The replay

Nine hours, with 497 T46's telling applied (one-crate builds told short), minutes summed over the long builds. The range is over three
guesses at how many compilers one build can use (2, 4, 6).

| policy | long builds wait | asked to done | short builds wait |
|---|---|---|---|
| today: 4 places, tokens 2 critical + 2 short + 4 common | 879 to 1,225 | 2,302 to 2,670 | 19 to 20 |
| no places, nothing else changed | 879 to 1,236 | 2,307 to 2,687 | 21 to 25 |
| a fifth place and a ninth token | 182 to 207 | 1,249 to 1,349 | 4 to 5 |
| 4 places, idle tokens lent | 91 to 122 | 647 to 960 | 0 |
| **no places, idle tokens lent (built)** | 91 to 121 | 646 to 960 | 0 to 1 |
| the same, a short build's token given to the long ones | 58 to 68 | 631 to 930 | 1 to 4 |
| no places, lent, a ninth token | 43 to 51 | 542 to 881 | 0 |

- The short lane does not become the queue when T46 sends it 907 more builds.
- Serving short builds first changed nothing measurable here: their own two tokens already do it. It is built, since it costs one look.
- Three places with lending were slower than four at every width, so fewer builds at once did not finish sooner in the replay.

## How far to trust it

- With T46's telling the replay's long builds wait 879 to 1,225 min today, beside 1,048 observed for the same builds. Without it, it gives
  2,946 to 4,282 beside 1,609, so THE MINUTES ARE NOT A FORECAST. The order of the policies was the same in both.
- GUESSES: the compilers a build can use; no slowdown charged for cores or memory; arrivals as observed, though a builder that waits less
  asks again sooner; a lent token given back at once, where in truth it waits for the running rustc to end.
- Left out: 18:21Z to 19:25Z and 20:40Z to 21:20Z, when 497 T12's stuck launchers held tokens.

## Memory

- Compilers inside the pool did not cause either peak. At 8 rustc the container's own memory was 5.30 GiB at p90 and 6.25 at most (285 samples); each rustc
  adds about 0.18.
- 9.85 GiB (20:56:50Z) was 18 rustc at once, ten past the pool, beside an `l7r-gate measure tool-yield` of 2.06 GiB. What ran past the pool
  is NOT KNOWN; it fell in the stuck-launcher spell. It came again from 02:30:42Z to 02:33:18Z, 12 to 16 rustc, 6.15 GiB.
- 9.87 GiB (03:52:52Z) was a builder's own 3.69 GiB python3, with 3 rustc.
- The price of lending: seven or more compilers run for more of the time. The ceiling of eight stands.

## What would take it back

`echo places > ~/.cache/l7r-build-slots/policy` brings the four places back for every build started after it; `rm` of the file undoes that.

- A memguard kill, or a sample over 9 GiB, with 7 or 8 rustc live and nothing else over 1 GiB.
- The promotion's builds waiting longer for their first token than before: 151 min of slot wait in the 9 h above.
- Builders' waits for a slot or token not under 130 minutes an hour, the figure before the express lane, over the first 8 h live. (499 T54: the 130 had no recorded
  method; the bar is that figure by `extract.py`, 185.9, in `docs/process/audits/build-slot/part-3.md`.)

NOT MEASURED: the after. Only a window with this on `develop` can give it.
