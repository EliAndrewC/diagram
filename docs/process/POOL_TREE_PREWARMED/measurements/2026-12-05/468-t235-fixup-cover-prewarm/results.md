# 468 T235: 468 T229's fix-up coverage pre-warm on the first fix-ups after it landed

Measured 2026-12-06 ~03:00Z (2026-12-05 local) by the T235 builder in `/diagram/.worktrees/b1`. Nothing was built or run but
reads of logs.

## Method

- **Fix-ups:** the pool log (`/diagram/.git/builder-pool.log`) `brief` lines of kind `fixup` from 2026-12-05T00:00Z. A fix-up's
  window runs from its brief to its tree's next `release` line. A repair briefed more than once is counted by its first brief.
- **Builds:** the event logs' (`/diagram/.git/l7r-events/*.jsonl`) `Phase` lines in each window, by clone:
  - every `make crate-checks` `cover-build` line (crates, compiled, `t1 - t0` seconds, exit code);
  - every pre-warm build (`make prewarm`, step `prewarm`).
- **The first coverage run:** the window's first `cover-build` line, plus the lines that follow it within 2 s (one run's
  families, e.g. the guard family then the gate family). Their crates, compiled counts and seconds are summed.
- **Scripts:** `fixups.sh` produces `fixups.txt`. `first_run.sh < fixups.txt` produces `first_runs.txt`. `lead_minutes.txt`
  holds the minutes from each brief to its first coverage build, from the awk in this file's last section.
- **Pre-warm logs:** each tree's `prewarm.log` and `prewarm.log.1`, in its git directory (`/diagram/.git/worktrees/<tree>/`),
  saved as `prewarm_logs.txt`.
- **T229's landing:** lane-220's carry, pool log `moot` r264, 2026-12-06T01:08:52Z. 468 T239, the coverage pre-warm's own base,
  landed with lane-221 at 02:17:46Z.

## The fix-ups after T229 (2 so far)

| repair | tree | brief | pre-warm builds before the builder's first run | its log | first coverage run |
|---|---|---|---|---|---|
| r267 (lane-221) | b1 | 01:46:49Z | 5 test builds (guard/shared, browser, embed, core, guard), cut at 01:48:48Z by the builder's `lint-fix` | rotated away (see below) | `rust/guard/shared`, 1 compiled, 62 s |
| r268 (470 T153) | b3 | 02:34:53Z | 3 test builds (browser, embed, core), cut by the builder's `rust-test` (02:37:53Z) | "35 crate(s) whose coverage build moved since 454d97c622 (no coverage base kept ...)", then "30 crate(s) left to it, 35 coverage build(s) with them, and 76 lint pass(es) with them" | `rust/gate/crates/task`, 12 compiled, 89 s |

- **'its coverage build is warm' lines:** 0 in every pre-warm log in the pool.
- **r267:** warm because b1's coverage directory was already warm. Fix-ups r231, r242 and r245 had each built `guard/shared`'s
  coverage build in b1 earlier that day. Its 62 s is `guard/shared`'s own compile: that crate's reruns at 1 compiled took
  21-104 s all day.
- **r268:** cold, like the 23 cold runs below.
- **r267's `prewarm.log` is lost.** Two later handouts of b1 overwrote it: r266 (02:18Z, now `.1`) and 470 T156 (02:27Z). The
  pool log's `prewarm` line does not say whether `--cover` was asked, so no record shows whether r267's pre-warm asked its
  coverage builds. Filed as 468 T255.

**Verdict:** T229 as built warmed 0 coverage builds in 2 of 2 fix-ups.

## Why it warms nothing

1. **The pre-warm is cut short as soon as the builder runs anything.** Its queue is every moved crate's test build, then their
   coverage builds, then lint. A fix-up builder's first `rust-test` or `lint-fix` came 2.0 and 3.0 min after these two handouts. At
   that point the pre-warm hands the rest of its queue to that run ("has the build from here"). A test or lint run never builds
   coverage, so the coverage builds are dropped, not done.
2. **The coverage builds wait behind 34-35 test builds.** The count is taken from the stuck test base 454d97c622 (468 T237), or
   from no coverage base at all. A fix-up's `crate-checks` covers only the 1-3 crates the gate found red.

## The baseline: 2026-12-05, before T229

From `first_runs.txt`: 29 fix-ups had a green first coverage run (r252 ran none; r262's first was red, exit 101).

- **First coverage run:** median 114 s (26-330 s).
- **Cold runs (10 or more crates compiled):** 23 of the 29, 3,206 s in all. Each compiled 10-58 crates in 45-330 s.
- **Warm reruns of a gate crate** (1-2 compiled, not the guard family; repeated windows de-duplicated by hand from
  `fixups.txt`): median about 14 s (1-46 s).

The task line's "11 cold ones, 20-38 crates, 218-432 s" came from transcripts, a whole `crate-checks` each. The Phase-line
figures here are the coverage build alone, so they are smaller.

## The lever, priced (filed as 468 T254)

- **The time there is:** from handout to the first coverage build, a median 7.8 min (1.3-41.9 min, 32 fix-ups;
  `lead_minutes.txt`). Every one of the 23 cold first runs took less than its own fix-up's lead, so a pre-warm that is not cut
  short has time to finish the red crates' coverage builds. It would share the CPU with the builder's own runs.
- **The fix:**
  - keep warming coverage builds (they have their own cover directory) after a test or lint run starts, stopping only when a
    coverage run starts;
  - ask the gate's red crates' coverage builds first.
- **Saving:** up to 3,206 s minus about 30 warm lines at ~14 s, roughly 46 min of fix-up critical path a day at 2026-12-05's
  rate (29 fix-ups).
  - It is a ceiling: `guard/shared`'s own compile (60-104 s) stays whatever is warmed.
  - The pre-warm's builds compete with the builder's own runs.

## What was not measured

- Only 2 fix-ups have run since T229 landed. r268 was still open at the time of measuring; its later runs (02:51Z and 02:54Z)
  compiled 0.
- A further sample would change nothing while (1) above holds: both pre-warms here were cut short within 2-5 min of their
  handouts. So T235 is closed and the measurement moves to T254's landing.

## Reproduce

```
docs/process/POOL_TREE_PREWARMED/measurements/2026-12-05/468-t235-fixup-cover-prewarm/fixups.sh 2026-12-05T00:00 > fixups.txt
docs/process/POOL_TREE_PREWARMED/measurements/2026-12-05/468-t235-fixup-cover-prewarm/first_run.sh < fixups.txt > first_runs.txt
awk -F'\t' '/^r[0-9]+\t/{if(seen[$1]++){skip=1;next} skip=0; st=substr($3,12,8); rep=$1; got=0; next} skip{next}
  $1=="  cover-build" && !got {got=1; split(st,a,":"); split($2,b,":"); d=(b[1]*3600+b[2]*60+b[3])-(a[1]*3600+a[2]*60+a[3]);
  if(d<0)d+=86400; printf "%s %.1f\n", rep, d/60}' fixups.txt > lead_minutes.txt
```
