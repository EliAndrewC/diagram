# Do builds go faster for promotion with the builders at niceness 15 than at 10? (S1954, 2026-12-27)

S1329 set `L7R_BUILDER_NICE` from 10 to 15 on trial. The question: do the builders lose more than promotion gains? If so, it goes back to 10.

## The answer

**Cannot tell, so 15 stays on trial.** Only 7.0 hours at 15 had 12 builders at work, not the day the task asks for: from 2026-12-27 at about
02:40Z almost nothing was compiled for 13 hours, and after that far fewer builders were at work. Against 10, promotion's compiles moved
-1.0% beside the builders', and the truth may lie anywhere from -15.7% to +22.0% (`make how-sure MATTERS=10%`, hour by hour).

No gain for promotion showed. No loss for the builders showed either.

| compile seconds, 15 against 10 | middle hour | anywhere from (19 in 20) | hours at 10, at 15 |
|---|---|---|---|
| promotion's | +12.5 (94.4 to 106.9) | -34.0 to +32.4 | 11, 8 |
| the builders' | +10.9 (97.2 to 108.1) | -11.9 to +20.5 | 11, 8 |
| promotion's over the builders' | -1.0 (99.8 to 98.8) | -15.7 to +22.0 | 11, 8 |

100 is a compile at the mean of its own kind. An hour at either end of a window is a part of one.

- **Two other readings disagree.** At like load, single compiles put promotion 16% slower at 15 (+2% to +28%, whole hours redrawn) and the
  builders 1% faster (-10% to +11%). Whole builds of the same crates put promotion 42% faster, on 9 kinds of build and 22 builds (-70% to
  +24%), and the builders 24% faster (-38% to -7%). None of these is rested on.
- **Hours differ more than the settings do.** With the setting at 10 throughout, promotion's hours ran from 81 to 131.
- **What would settle it**: about 40 hours a side. A longer before and after would also take in whatever else lands meanwhile, so S2243
  has the builders take 10 and 15 by turns, and S2245 reads it.
- **What waits**: each compile blocks the run it is in. How long tasks waited on promotion was not measured.

## The two sides

| | hours (UTC) | builders at work | load | compilers |
|---|---|---|---|---|
| at 10 | 12-26 05:00 to 08:00, 10:00 to 12:00, 14:00 to 19:24 | 12.7 | 49.2 | 8.3 |
| at 15 | 12-26 19:30 to 12-27 02:30 | 12.9 | 51.9 | 7.5 |

Both sides had 12 builders set and 10 compiler places (from 12-26 04:59:50Z). Develop's kept tools first held S1329 in the build begun at
19:24:20Z. Other work landed between and during them, the shared compiler cache's filling by promotion (S1947) and its size (S2033) among it.

## How it was measured

- **A compile** is one program or test program of a green `check-tier` or `builder-checks` build that took a second or more, set beside
  others of the same crate, kind, profile and features. Promotion's were 902 at 10 and 1,056 at 15, the builders' 1,813 and 730; of these
  730, 1,001, 1,455 and 718 are of a kind seen on both sides. Libraries are left out, because before S2005 a library served by the compiler cache was not marked as served.
- **501 T40's scripts** match whole builds. Here that leaves promotion 9 kinds of build, too few, so the single compiles were added.
- **The compiler cache is not the cause.** Each run starts a server of its own, and a compile runs in the run's own process
  (`rust/gate/crates/rustc/src/rustc/shared.rs`), so no compile of promotion's takes a builder's niceness.
- **To run it again**: `python3 -B compare.py`, then `python3 -B hours.py <directory>` and `make how-sure MATTERS=10% LESS=1 BEFORE=<file>
  AFTER=<file>` on the files it writes. The windows are at the top of `compare.py`. The output is in `output.txt`.
