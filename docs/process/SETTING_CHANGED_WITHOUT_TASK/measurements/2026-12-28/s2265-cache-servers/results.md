# The compiler cache's servers and the process slots they hold (S2265, 2026-12-28)

Load this file when: you change how the compiler cache's server is started or ended (`rust/gate/crates/rustc/src/rustc/cache_servers.rs`), or ask
what fills the process slots.

## Who holds them

`servers.sh` lists the servers standing, `samples.py` reads the sampler's samples by day.

- **Most servers standing had no run.** At 2026-12-28T04:22Z, 7 of 10, each 23 to 29 minutes old; the four of them left at 04:24Z had lost the
  directory of their socket. A run ended by a signal removes its directories and exits, and stops no server.
- **They were what crossed the line of 1,433 slots.** From 2026-12-26 to 2026-12-28T04:39Z, 375 samples were over it, and 9 would be without these servers.
- **What the threads do**: 332 of 347 had never run (04:33Z). A server used 0.3 to 0.5 s of processor time in a build that used 250 to 430 s.

## What limits the threads

| tried | threads of a server |
|---|---|
| as it was, 22 cores | 46 |
| `TOKIO_WORKER_THREADS=2` | 46 |
| started on 4 cores | 22 |

The program that asks the cache and compiles has 2 to 5 threads, whatever that variable says (`client.py`). One was seen with 32, once, by `ps`.

## Whether a build takes longer

`trial.sh`: 39 libraries built from an empty target directory, in pairs, the order turned; each build is a line of `trial.txt`. Other
builders were at work throughout (load 32 to 123 on 22 cores).

| the server | the cache | pairs | seconds, few cores | seconds, all cores | few less all, pair by pair |
|---|---|---|---|---|---|
| left on its 4 cores | has all | 5 | 33.8 | 34.9 | 8.6, -3.5, 3.3, -6.4, -7.5 |
| left on its 4 cores | has none | 6 | 86.5 | 80.1 | 8.7, 21.7, -6.8, 3.7, 5.7, 5.0 |
| given all once started | has none | 6 | 89.7 | 91.1 | 1.4, -8.8, -1.5, -21.8, -9.3, 31.2 |

Left on four cores it was slower in 5 of 6 pairs where everything had to be stored, so it is given every core once it has started. So
built, no difference is seen; the pairs scatter by up to 31 s, so one of a few seconds would not be. Builds the cache has whole were
timed only with the server left on its four cores.

## What else holds slots for nothing

`sort` has 24 threads, and headless Chromium 12 a process: S2242. `claude` had 373 threads in 25 processes, 59 of which had never run, so
it is work and not waste.
