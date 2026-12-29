# `builds-outside`: which build folders are on the external drive

Load this file when: you set `builds-outside`, or judge a value of it.

Asked for by the GM on 2026-12-29. Answer the six questions, then the rule under them gives the value. The scripts named are in
`docs/process/BUILD_CACHE_OUTLIVES_CONTAINER/measurements/`, the readings of 2026-12-29 in its `results/2026-12-29T15-28-37Z/`.

| figure | part | command | counts from |
|---|---|---|---|
| tasks landed an hour, in all | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| compiled tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| documentation tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| research tasks landed an hour | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 2 an hour (GUESS) |
| middle minutes of a compiled task, take to hand-in | judged by | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| price of a finished task, in thousands of tokens weighed by price | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 20% (GUESS) |
| reds of a hundred handed in: put out of promotion for a red | must not get worse | `make tasks-landed SINCE=<from> UNTIL=<to>` | 5 (GUESS) |
| waits on the disk, its "io full avg60" and "io full avg300" | explains | `make sampler-report SINCE=<from> UNTIL=<to>` | not measured |

These say only whether a move did harm: a drive's part in them is small, and few looks are sure. The share itself is chosen by the figures
below, read by hand.

## The six questions

1. **Is the same compile slower on one drive?** `bash <scripts>/by-turns.sh`: one crate compiled ten times on each, by turns, under one load.
   *Clearly slower* is 9 or 10 of the 10 rounds and a middle ratio of 1.10 or more (GUESS; by chance alone 9 of 10 comes about once in a
   hundred). At 7 or 8 rounds with that ratio, ask again with `by-turns.sh 20`: clear is then 15 of the 20. Anything else is not slower.
   - 2026-12-29, the write limit on: 16.1 s outside, 23.3 s on the laptop, middle ratio 0.85, outside slower in 3 of 10. Not slower, and
     CANNOT TELL whether it is faster. A smaller crate, 2 rounds: 0.66, slower in none.
   - 2026-12-29, the limit on, a crate that promotion compiles (`by-turns.sh 10 rust/gate/crates/lane_tier`, `results/2026-12-29T16-17-10Z/`): 33.7 s
     outside, 32.1 on the laptop, middle ratio 1.16, outside slower in 5 of 10. Not slower by the line above, and no faster: a move of promotion
     takes writes off the laptop (170 MB a compile) and saves no time.
   - Not measured yet: the hours with the limit off, midnight to 8 AM ET. It is a second run for another day, and the one that could bring trees back.
   - `by-drive.sh <from> <to> builders` reads real builds and proves nothing alone: the trees do different work (1.52, 1.31 and 0.83 in one day).
2. **Do writes wait on the laptop, and is the write limit on?** `bash <scripts>/drive-writes.sh 300`. The host holds the laptop's drive to 60
   MB/s but from midnight to 8 AM ET (the head of `by-drive.sh` has all the hours). A write that waits ten times as long there as outside moves trees outside (GUESS).
   - 2026-12-29, limit on: 62.1 ms on the L7R image (the one file that holds the checkout and the build folders), 19.3 on the laptop's drive
     under it, 1.5 outside. The image was busy 82% of the time, the external drive 8%.
3. **What writes there, and are builders' folders a large part?** The same command's lines by place. Under a tenth (GUESS), a move changes nothing.
   - 2026-12-29, 5 minutes, 8.7 GB asked of the image: 3.4 GB in builders' folders and 3.8 in the tool builds, which this setting does not
     move. Half a gigabyte or so was the trial's own.
   - Since S2854 the tools are compiled on the external drive too, whichever trees this setting names; only `none` brings them back. The 3.8 GB
     counted a program once for each of its links, so it was too high.
   - The shared compiler cache, `~/.cache/karo-sccache` (21 GB), is on the laptop outside the image and no setting moves it. Outside, it would take its writes off
     the laptop, but every tree's build, promotion's too, would hang on a drive that can be unplugged. Left where it is.
4. **How much room has each drive?** `df -h ~/.cache/l7r-cargo-target /ext/builds ~/.cache`. A builder's folder is 1.5 to 6.6 GB. Under 100 GB
   free outside (GUESS), move no more there; under 50 on the image (GUESS), move more out.
   - 2026-12-29: 846 GB free outside, 121 on the image, 44 on the laptop.
5. **How much does each take in a day?** `bash <scripts>/drive-writes.sh`, with no number. It wears a drive out, so between two drives equally
   fast the one written less takes more.
   - 2026-12-29, over 23 days: 1.59 TB a day on the laptop, 0.80 of it by the image. The external drive: 0.16 TB in its first 15 hours.
6. **What stops if the external drive is unplugged?** Read from `rust/guard/shared/lane_facts/src/builds_outside.rs`; not tried with a real unplugging.
   - **At the next hand-out** of a tree: its marker `.karo-drive-present` is missing, or a small file does not read back, so the tree
     gets an empty folder on the laptop at once. The builder works on, at the price of one full rebuild. Back again, the drive takes the
     tree at a later hand-out, with another rebuild.
   - **The shared tools** go on: their programs are on the laptop, and a build of them that loses the drive begins again there (`tool_targets_outside`).
   - **A run under way** fails, and since S2855 is made again on the laptop at once, in an empty folder: a builder's checks, promotion's
     (`check`, `check-develop`) and validation's (`land`). No change is charged. The folder stays on the laptop for an hour.
   - **The coordinator** goes on, since its folder never moves. Large scratch in `/ext/builds/scratch/` is lost.
   - So the price is one full rebuild for each folder outside, all at once. Better before unplugging it: `make tiers SET=builds-outside=none
     REASON="<why>"`, and wait until each tree was handed out or run again.

## The rule

<!-- PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting -->
In this order; the first that holds settles it.

1. The drive is to be unplugged, or a builder's build failed because it went away: `none`, until the cause is known.
2. Under 100 GB free outside: no more trees there.
3. Question 1 says outside is clearly slower, limit on: `none`. Clearly slower with the limit off alone: weigh the hours, eight of the day's 24, against
   questions 2 and 5; the trees stay outside unless what is lost at night is more than what is gained by day.
4. Else every builder tree outside, the shared compiler cache and the coordinator on the laptop: the split the GM proposed on 2026-12-29.
5. Promotion and validation (`check check-develop land`) go outside with them where question 1, asked of a crate they compile, says outside is not
   slower: they fall back by themselves since S2855, and the GM asked for it where it measures better.

By it, on 2026-12-29: `b1 b2 b3 b4 b5 b6 b7 b8 b9`. Over nine builders at once, `b10` and up are used too: name them as well, or they build on the laptop.

## Span

Look after: 24 hours (GUESS), taken by itself, so that both states of the write limit are in it; seldom long enough to be sure.

A moved tree starts empty, so its first build is a full one: leave out the first hour or two (GUESS) after a set.

## Other settings that do affect a trial of it

- `builders`: more at once write more, and more trees past the ninth are used.
- `compiler-places`: more compiles at once write more to both drives.
- `builds-outside-at`: it names the drive itself.

## Past trials

Since 529 T11: `make trials SET=builds-outside`. By hand: the start of 2026-12-28 with `b1 b2 b5` outside (S2737), and the run by turns under question 1.
