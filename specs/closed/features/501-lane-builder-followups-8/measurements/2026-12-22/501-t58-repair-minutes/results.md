# Where a lane repair's minutes go (501 T58)

**The question** (`specs/501-lane-builder-followups-8/tasks.md`, T58; the GM, 2026-12-21, asked why a builder fixing two tests takes 30-60
minutes). A repair's minutes, from its first brief to its hand-in or its moot answer, split by phase, with the largest costs and a cure for each.

Measured 2026-12-22 (UTC). No code was changed.

## The short answer

- **The editing is minutes, as the GM expected.** The model's own time is a median of 1.2 to 1.8 minutes a repair.
- **About a third of the time no builder was working on the repair.** 1,183 of 3,698 minutes over the 102 single repairs since 12-14
  passed before a builder's first turn, between two builders or after the last one. The median is under a minute: seven repairs hold 1,073
  of the minutes (r509 508, r673 235, r521 117, r672 63, r690 56, r576 55, r578 39).
- **The rest is mostly compiling and waiting to compile.** In the 21 repairs handed in since 12-20 (median 30.8 minutes), compiling a crate
  took 176 minutes of 1,113, waiting for a build slot 146, building the project's own tools 90 and checking dependent crates 37.
- **16 of the 102 ended with nothing to build** (443 minutes, 267 of them already counted above as having no builder).
- **The plan review is not a large cost.** 65 reviews whose wait can be read took a median of 0.6 minutes, 2.7 at most.

## The phases

Single repairs (kinds `fix` and `integrate`; a batch's `fixup` is apart in `cons-out.txt`) that ended in a hand-in. Minutes are totals; a
second counts once, under the first of these that holds: slot wait, tool build, coverage, lint, compile, dependents, test, then the
call or the model.

| phase | 12-14 to 12-19, 65 repairs | share | 12-20 on, 21 repairs | share | median, 12-20 on |
|---|---|---|---|---|---|
| no builder, between two | 512 | 24% | 185 | 17% | 0.0 |
| launch: brief to first turn | 58 | 3% | 154 | 14% | 0.5 |
| slot wait | 374 | 17% | 146 | 13% | 2.5 |
| compile | 337 | 16% | 176 | 16% | 5.3 |
| tool build | 187 | 9% | 90 | 8% | 4.1 |
| dependents' check | 55 | 3% | 37 | 3% | 1.5 |
| test | 97 | 5% | 32 | 3% | 0.8 |
| checks, the rest | 98 | 5% | 103 | 9% | 2.9 |
| coverage and lint | 95 | 4% | 10 | 1% | 0.0 |
| reads, edits, waits, other | 121 | 6% | 69 | 6% | 1.7 |
| the model | 102 | 5% | 62 | 6% | 1.8 |
| plan section's tools and review | 80 | 4% | 17 | 2% | 0.7 |
| hand-in, the rest | 25 | 1% | 32 | 3% | 0.6 |
| **all** | **2,142**, median 18.5 | | **1,113**, median 30.8 | | |

`repairs.tsv` has a row for each repair.

## The largest costs and their cures

1. **No builder on the repair.** What the logs say of the seven:
   - r690: briefed by the runner at 00:46:42Z, with no builder start in the lane's log. The runner was killed at about 00:56. A hand brief at
     01:42:12Z ended it 7 minutes later.
   - r509: its builder reported a hand-in at 01:01Z, but the repair stayed open. The lane said so once, 521 minutes after filing.
   - r672: its builder reached the context cap; the next brief came 51 minutes after the runner recorded its end.
   - r673: its second builder was refused at the hand-in, and staging's later ejections were stacked on the same repair.
   - r521 and r578: the builder found nothing it could hand in and left the closing to the session.
   - r576: briefed six times; the cause was not traced.
   - **Cure:** a repair that has been briefed and has no live builder is started again, or wakes the session, within minutes.
2. **Nothing to build (16 repairs).** Since 12-20 there were seven. r669, r685, r688 and r689 were already mended on staging, r664 and
   r665 were answered in a minute, and r690 was a test that fails under load. r688 spent 23 minutes compiling five crates to see its
   tests pass. The nine before 12-20 were not read one by one. **Cure:** the lane runs a repair's red tests on staging's tip before it
   briefs, and closes the repair where they pass.
3. **The project's tools built before the repair had edited anything.** 316 of the 534 minutes of tool builds since 12-14 came before the
   repair's first edit to `rust/`. The tool store (497 T90, live since 12-20T12:16Z) cut this, but it only holds what some tree has
   already built: since then 44 of 82 minutes, 38 of them in r667 (26) and r682 (12). r684's 13.7 minutes building the guard, its first
   try stopped at the 600 s limit, are counted as after an edit. **Cure:** build the tools of staging's new tip into the store as the tip
   moves, before a repair asks.
4. **Slot waits and compiles.** They follow the machine's load and the number of builders. 499 T83 and 501 T37 act on them, and 501 T40
   measures T37.

## The two cures the task line suggested

- **No review round for a test-only fix: not worth a rule.** 8 of the 86 repairs handed in changed tests alone. Their reviews took 5 minutes
  in all, outside the checks running beside them.
- **Checks scoped to the failing tests' crates: nothing to gain on a test-only fix, and a trade for the rest.** Outside the crates the red
  named, the 3 test-only repairs that name one compiled for 1 minute. The 40 code repairs that name one compiled for 332 minutes, about 8
  each. That is an upper bound on the saving: it includes crates the repair itself changed. The rest is the check that a changed crate's
  callers still compile (477 T281); dropping it would move such a red to the gate, where it costs another repair.
- **"The trees' build caches are already warm" is only partly so.** A repair's first test build took a median of 2.75 minutes since 12-20
  and up to 7.5. r687 compiled for 6.9 minutes to test a one-line change to a document.

## Method and limits

- **Population.** Every repair in `builder-pool.log` with a brief and an end since 2026-12-01: 549. A builder's transcript was found for 219.
  Few before 12-14 have one (24 of 170 single repairs handed in), so the figures above start at 12-14, where all 102 single repairs have one.
- **Phases** come from the `Phase` lines of `l7r-events/*.jsonl` for the repair's tree and time; calls and model time from the transcripts.
  A repair's `launch` includes the brief's own tool build (r654: 18.6 minutes). The table counts a second once; cure 3's tool-build
  minutes are summed build by build, slot waits and overlaps included.
- **The review** is read from its dispatch to the end of its last `make wait-reply`. 34 of 99 dispatches have no such call and are left out;
  r683's builder, for one, waited by running its checks. Writing the plan section is in the model's time.
- **"Before the first edit"** is read from the transcript's calls by pattern. A tree handed over with an ejected change already applied
  counts as unedited until the builder's own edit, so some of the 316 minutes are builds of that change, not of staging's tip.
- **Not covered:** the promotion minutes a repair costs after its hand-in, and what each change waited for.
- **To run again:** `list.py`, `tr.py`, `phase.py`, then `cons.py`, `deep2.py`, `tip.py` and `rev.py`, in `/tmp/501-t58-w/` (the scripts
  name that path).
