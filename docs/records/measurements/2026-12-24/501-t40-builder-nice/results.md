# Does the builders' lower CPU priority speed promotion's checks? (501 T40, 2026-12-24)

501 T37 makes a builder's builds and tests yield the CPU to promotion's and the landing's. The question: did promotion's checks get
faster at 8 builders, what did the builders pay, and is the setting right? The setting, `L7R_BUILDER_NICE`, landed at 10; the task line
says 5. No source was changed.

## The answer

**Keep it, and try 15.** At 8 builders and like machine load, a promotion build of the same crates takes 35% less time than before, and a
builder's build takes about the same. Half of T37 does nothing in this container, so promotion gets 3 times a builder's share of a core,
where T37 intended 9. A niceness of 15 gives the 9. 522 T48 makes that change and compares again.

| build seconds, same crates, 8 builders before and after | at like load | 90% range | load not allowed for |
|---|---|---|---|
| promotion's | -35% | -42% to -27% | -12% |
| the builders' (`make builder-checks`) | +4% | -17% to +30% | +49% |
| promotion's against the builders' | -38% | -51% to -21% | - |

- **What waits.** Each build blocks the run it is in: promotion's run for one, the builder for the other. How long the next tasks waited on
  promotion was not measured.
- **How sure.** The 8-builder window before T37 is 4.4 hours, not the day the task asked for: the count was cut to 6 that afternoon. It
  holds 211 promotion builds and 49 builders' builds.
- **Against a longer before** (35 hours at 4 to 8 builders) promotion's builds are 7% faster, which the noise covers (-15% to +2%), and the
  builders' 22% slower (+8% to +38%). Promotion still gains on the builders, by 24% (11% to 35%). So the size of the gain is unsure and
  its direction is not.
- **Not only T37.** Other changes landed in the same days. One that slowed or sped both kinds of build alike drops out of the last row
  of the table, not out of the first two.

## Half of T37 does nothing here

T37 lowers two numbers: the process's niceness, and the niceness of its session's autogroup. The kernel uses autogroups only for
processes in the root control group. A container's are in a group of its own.

Two processes spinning on one core, each its own session (`share.py`):

| the second process | the first's CPU time to the second's |
|---|---|
| the same | 1.0 |
| autogroup at 10 | 1.0 |
| process at 10 (the host's processes stand at 5) | 3.0 to 3.1 |
| both at 10, as T37 sets them | 3.0 to 3.1 |
| process at 15 | 9.3 |
| process at 19 | 22 |

The setting does reach the builders: on 2026-12-24 at 06:25Z every cargo, rustc and linker in a builder's tree stood at 10, and
promotion's own run at 5.

## Promotion's runs, whole

These do not compare the priority: a run's length follows how many crates its changes touch, and promotion was stuck before T37, so its
runs held 60 to 73 crates.

| window (UTC) | builders set | runs | median min | 90th percentile | load |
|---|---|---|---|---|---|
| before: 12-20 15:00 to 12-21 15:31 | 6 | 127 | 2.2 | 26.3 | 37 |
| before: 12-21 15:31 to 19:56 | 8 | 3 | 64.3 | - | 50 |
| before: 12-21 19:56 to 12-22 02:12 | 6, then 4 | 18 | 3.6 | 34.6 | 53 |
| after: 12-22 03:13 to 19:52 | 8 | 87 | 3.4 | 19.0 | 72 |
| after: 12-22 19:52 to 12-23 04:41 | 9 | 57 | 2.2 | 22.6 | 83 |
| after: 12-23 04:41 to 12-24 00:39 | 6 | 138 | 3.6 | 14.3 | 73 |

- **Runs of 60 crates or more** at 8 builders: 64 and 73 minutes before; 20, 28, 41 and 111 after. Too few to rest on.
- **The 182-minute run** (check-3555) is not one: the samples stop for 179.5 of its minutes, so the machine was asleep.
- **Waiting for a build slot** fell from 29% of promotion's run minutes to 2% at 8 builders. T37's other half, which hands a waiting
  promotion build the next free compiler, is one cause; how much of it was not measured.
- **Load still slows promotion.** Its build time rises with load as steeply after T37 as before (exponent 0.67 against 0.62), so a larger
  share has room to help.

## How it was measured

- **Builds.** Each `build` line of the event logs, less the slot waits inside it: `check-tier` for promotion, `builder-checks` for the
  builders. Green builds of 2 seconds or more that compiled a crate.
- **Like load.** Each build is set beside builds of the same crates with the same number compiled, the load average allowed for by a least
  squares fit of log seconds. The ranges come from 400 redraws of the crates.
- **Before and after.** T37 reached develop at 2026-12-22 02:12Z.
- **Load is partly the setting's own doing**: a builder's build held back stands in the queue longer and raises it. So the truth for
  promotion lies between the "at like load" and "load not allowed for" columns.
- **Tests were read and not used**: which tests a run picks changed between the windows, so the same crate's test time does not compare.
- **A hole.** The sampler has no reading through check-3491 (72.6 minutes, 12-21 23:21Z on), so the longer before's load is a guess there.
- **To run it again**: `python3 load.py`, then `windows.py`, `gaps.py`, `raw.py` and `detail.py`; `share.py <core>` alone. The windows are
  set in `windows.py`. Their output is in `output.txt`.
