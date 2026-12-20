# 499-lane-builder-followups-7 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-20 -->
### T09 (the sampler stepped 6 -> 5 three times on 2026-12-20 on process slots past 0.5 of pids.max while memory had room)

- **Approach**: measured, documents only (a light tree). Every sampler sample from 2026-12-15T01:32Z to 12-20T14:31Z (44,408,
  `mem-samples*.jsonl`, jq over `pids.current`, `held`, `pid_top`) and the sampler log's steps: the full load (6 to 8 trees held)
  peaks at 1,261 of 2,048, 99th 773 to 822; every pass of 1,024 is a `bash`/`git` burst gone in 20 to 40 s, measured 2026-12-20 (jq over the sampler samples); the largest rise
  between two samples is 548; `pids.events` max read 0 at 14:31Z, the container up since 12-17 13:15Z. Half is not right: the line
  answers bursts already over and costs a builder 10 minutes each, measured 2026-12-20 (jq over the sampler samples). The record sets `DOWN_FRAC` 0.7 (1,434 = one largest burst
  under the limit, no sample past it); `REFUSE_FRAC` 0.75 stays. Saved: `docs/records/measurements/2026-12-20/499-t09-pids-line/results.md`,
  named in `docs/process/audits/builder-count-auto.md`'s process-slots paragraph. The constant's change is code: filed as T11.

### T09 Approach (checklist part A)

1. **The goal, in the world.** The builder count steps down on process slots only when a fork could really fail, not on a burst
   of seconds.
2. **The constraints.** 463 T108's process-slot steps and handout refusal (`docs/process/audits/builder-count-auto.md`); the
   task line's "set the line where a fork would really fail, or explain why half is right".
3. **Where each comes from.** G: the task line. O: the sampler's samples and log, 2026-12-15 to 12-20.
4. **Do they describe the world here?** Yes: read from this container's own samples (jq over the five files) and its cgroup's
   `pids.max`, `pids.current`, `pids.events` at 14:31Z, measured 2026-12-20 (cat of the cgroup files).
5. **The order.** Before T11, which sets the constant this record names.
6. **The exits.** Green: the record saved and named by its audit entry. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The record's tables: peak 1,261, largest rise 548, line 0.7 (1,434) that no sample passed, measured 2026-12-20 (jq over the sampler samples).
10. **Before moving a constant.** `DOWN_FRAC` 0.5 GUESS (463 T108, "two builders' fan-outs of room"); this record replaces the
    guess with a measured line, moved by T11.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No map change; the defect is the builder lost 10 minutes three times on 2026-12-20 for a burst already
    over, measured 2026-12-20 (the sampler log's steps 05:52:55Z, 10:47:00Z, 14:15:05Z).

**Found and left?**

- `DOWN_FRAC` at 0.5 steps a builder down for transient bursts (three times on 2026-12-20). Not fixed here: a code change, and a
  light tree compiles nothing. Filed as T11; lands before none.

**Performance work?** yes - a measurement of where the builders' loop loses builder-minutes (a `[perf]` measurement task).

**Decided by a measurement?** Adopted for T11 to build: `DOWN_FRAC` 0.7, `REFUSE_FRAC` 0.75 kept, recorded in
`docs/process/audits/builder-count-auto.md` naming `docs/records/measurements/2026-12-20/499-t09-pids-line/results.md`.

### T09 Filing checklist (in place of the plan review)

1. **Every figure the line names.** 3 step-downs on 2026-12-20 at 1080, 1025 and 1163 of 2048 processes, measured 2026-12-20 (the sampler log)
2. **The population and the share sampled.** every step line of make sampler-report since 2026-12-17
3. **What it must run before.** 6 -> 5 three times on 2026-12-20, line 0.5 of pids.max
4. **What is left and where filed.** The constant's change, filed as T11.

