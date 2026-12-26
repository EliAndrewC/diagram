# 499 T57's gate-first trial, read too early (499 T68, 2026-12-21)

The question (`specs/499-lane-builder-followups-7/tasks.md`, T68): a day after 499 T57 lands, what do a builder's `l7r-gate` builds
take (cargo seconds, tokens held, from 499 T55's Phase line) against 2026-12-20's 44,208 s over 208 builds, and what do the test,
lint and pre-warm builds lose? Adopt the trial, or back it out.

## What was read

- **The trial's landing.** `git log -1 --format='%H %cI' b1c93e0f38`: 499 T57 landed on `develop` at **2026-12-21T02:03:12Z**
  (21:03:12 -05:00).
- **The read.** T68 was dispatched at **2026-12-21T02:17:59Z** (`date -u`): **15 minutes** after the landing, not a day.
- **The builds under the trial.** `grep -h 'tool-build' /diagram/.git/l7r-events/499-lane-builder-followups-7.jsonl | tail -n 40`:
  the last builder-tree `l7r-gate` tool build there ended at **2026-12-21T01:45:53Z** (b3, 499 T57's own `guard-messages`).
  `grep -h '"t":"2026-12-21T02' ... | tail -n 5` showed only tool-use events after 02:00Z. **0 builder-tree gate builds** ran
  under the trial when it was read.
- **The switch.** `~/.cache/l7r-build-slots/gate-first` does not exist, so the trial stands at its default (on). The want files
  `token-want-gate` and `token-want-gate-more` were last touched at 01:39:05Z and 01:39:34Z, by T57's own tests before it landed.
- **T55's fields.** The 40 tool-build lines read (2026-12-20T16:04Z to 2026-12-21T01:45Z) carry no recompiled-crates or
  tokens-held field. T55 landed at 00:48Z, and the gate builds after it ran in trees whose scripts predate it.

## What it shows

Nothing about the trial yet: no build has run under it. The before-figures stand as 499 T50 gave them
(`docs/process/CRATE_SPLIT_BY_ITS_USERS/measurements/2026-12-20/499-t50-gate-build-seconds/results.md`): 208 builds, 44,208 s of cargo, median 173 s, 200 of them crowded at
3.5 to 4.8 times T32's rate, a mean 2.9 tokens held at a look in the census.

## Left and filed

| task | what |
|---|---|
| 499 T72 | the trial measured over a full day after T57 lands (`waits: a full day after T57 lands`), the question above unchanged |
| 499 T74 | `[detection]` this builder's scripts over `.git/l7r-events` were refused as the coordinating session's, three times; only one-line `grep \| tail` reads passed |

No lever is priced here, and nothing is decided: the trial stays on until T72 reads its day.
