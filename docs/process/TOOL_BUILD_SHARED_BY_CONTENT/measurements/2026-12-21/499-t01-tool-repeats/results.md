# How many tool builds still repeat content already built, the store live (499 T01)

**The question** (`specs/499-lane-builder-followups-7/tasks/01-t01-to-t25.md`, T01). 497 T90 found that 115 of 147 tool builds in trees
standing at a commit made content an earlier build of the night had (`../../2026-12-20/497-t90-tool-store/results.md`), and put in the
tool store (`scripts/hooks/lib/tool-store.sh`). With the store live, how many tool builds still repeat a key already built, why each
does, and how many tool builds run an hour?

**The source.** `~/.cache/l7r-tools/store/asks.log`, one line an ask: time, tree, program, key, and `served`, `waited`, `built`,
`unkept` or `failed`. It runs from the store's start, 2026-12-20T12:16:21Z, to 12-21T16:13:42Z. Since 12-21T15:04Z a line also
names its make target and task; the scripts read the first five fields. A copy was read on 2026-12-21 at 16:16Z, beside
`~/.cache/l7r-build-slots/holds.jsonl` for build seconds. A build is a `built` or `unkept` line. A repeat is a build whose program and
key an earlier line of the log has.

**The windows.** The night of 2026-12-20T22:00Z to 12-21T08:00Z (10 h), and the whole log (27.97 h). Nothing is sampled: every line
of both is read.

## The figures

| | the night, 10 h | the whole log, 27.97 h |
|---|---|---|
| asks | 790 (428 served, 19 waited, 328 built, 2 unkept, 13 failed) | 1,727 (902 served, 32 waited, 751 built, 5 unkept, 37 failed) |
| builds (built + unkept) | 330, **33.0 an hour** | 756, 27.0 an hour |
| repeats | **4 (1.2%)** | **24 (3.2%)**: 23 built, 1 unkept |
| of them, the key's earlier build pruned from the store | 1 | 17, 2,428 s |
| of them, the key's earlier build failed minutes before | 3 | 7, 727 s |

- **Tool builds an hour, against 497 T90.** The night had 421 `tool-build` Hold lines, 42.1 an hour, against T90's 414 over 7.67 h, 54.0
  an hour. The Hold lines count cargo runs: a shared copy's one run builds three programs, and a served ask takes no hold.
- **The night's builds by tree:** builders' 146, the shared copies' 103, promotion's (`land`) 42, validation's (`check`) 24,
  coordinator's 9, other 6. By UTC hour: 22h 25, 23h 36, 00h 22, 01h 26, 02h 38, 03h 41, 04h 46, 05h 41, 06h 28, 07h 27.
- **Pruned (17, 2,428 s).** `tool_store_prune` keeps a program's 12 most recently used builds (`L7R_TOOLS_STORE_KEEP`, a GUESS).
  Each of these keys had been built and kept, but 17 to 72 other keys of its program were kept after it. 15 of the 17 fell in one
  stretch, 12-21T10:54Z to 12:41Z: the validation tree (12) and the shared copies (3) built content of older commits again. The keep
  needed to avoid them:

  | keep | avoided | seconds |
  |---|---|---|
  | 12 (now) | 0 | 0 |
  | 24 | 4 | 124 |
  | 48 | 13 | 1,008 |
  | 73 | 17 | 2,428 |

  Disk: `l7r-gate` is 65 MB a build, so 48 kept is 3.1 GB for it alone, against 0.8 GB at 12. The whole store is 2.3 GB now
  (`sizes.out`).
- **After a failed build (7, 727 s).** A builder tree's build of a key failed. The same tree built the same key cleanly 19 s to 12 min
  later: b4, b3, b6 twice, b7 (after two failures), b1 and b7. The failure was not the content's, since the same content then
  built. The log does not say what failed. These builds are not repeats of a kept build, because the store keeps no failed build.
- **The lines not kept.** 37 `failed`: 22 in promotion's tree, none of their keys asked again (a red change's bisection); 15 in builders'
  trees, 8 later built under the same key (the 7 above), 7 never asked again. 5 `unkept` (b2, coordinator twice, b6 twice): none of their
  keys was asked again, so they cost no repeat. The log does not say which of the two keep tests failed (a `.d` naming a file outside
  the key, or a keyed file moved during the compile).

## How it was got

```
cp ~/.cache/l7r-tools/store/asks.log ~/.cache/l7r-build-slots/holds.jsonl /tmp/499-t01-work/
python3 -I repeats.py asks.log 2026-12-20T22:00:00Z 2026-12-21T08:00:00Z > night.out
python3 -I repeats.py asks.log 2026-12-20T12:16:00Z 2026-12-21T16:14:00Z > all.out
python3 -I secs.py holds.jsonl asks.log > secs.out
python3 -I holds.py holds.jsonl 2026-12-20T22:00:00Z 2026-12-21T08:00:00Z > holds.out
python3 -I notkept.py asks.log > notkept.out
```

`repeats.py` sorts each repeat by cause. "Pruned" means the key's latest earlier line was `built` and at least 12 other keys of its
program were `built` after it. "Never kept before" means no earlier line of the key was `built`. `secs.py` measures a repeat's seconds
from the start of its tree's latest `tool-build` Hold of that program (a shared copy's `l7r-tools` hold) to its `built` line.

## What it does not show

- **The seconds are approximate.** The holds log has a start and no end, so a repeat's seconds run from the latest hold before it,
  which may not be its own compile. Some figures (2 s, 9 s) are short for a full build.
- **"Pruned" counts other keys built after the earlier one, not the store's own last-use order.** A served copy can refresh a build's
  place in that order, so a keep near a row's threshold may avoid fewer repeats than the table says.
- **The night held no validation-tree repeat.** That tree's stretch of repeats came in daytime and may not happen every day.

## The levers

- **The keep, priced and filed as 501 T19** (499 holds its 100-task cap). 17 rebuilds, 2,428 s, over 28 h. A keep of 48 saves 1,008 s
  of them, at about 2.3 GB more disk for `l7r-gate` alone. Pruning by age rather than by count is the other option it weighs.
- **Not filed.** The 7 rebuilds after a failed build (727 s) have no cause in the log. Since 12-21T15:04Z each line names its make
  target and task, so the next reading of the log can tie a failure to its run. The 5 `unkept` lines cost nothing.
