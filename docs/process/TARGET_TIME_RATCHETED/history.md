## 2026-08-30: a slower target fails (feature 171)

- **Weighed**: how to notice a target that slows in small steps, after `make done` went from 35 s to 148 s at the median in three
  days: a fixed limit, a bar that follows recent runs, or a pinned baseline with a ceiling over it (171's spec, FR-001 to FR-010; the
  GM's words, 171's `request.md`).
- **Taken**: `slower_fails`, `baseline_pinned`, `ceiling_derived` and `target_is_a_row`, for `why.md`'s reasons. `quick_on_the_run`
  at the GM's 15 s, its baseline 11 s.
- **Taken**: `done_on_the_median`, 171's D2, ratified by the GM on the condition that it ends at the 35 s baseline. Of the last 25
  green runs, 7 were at or over the 201 s ceiling. The first baseline was 155 s (D1), ratified to be pinned again once real runs
  existed.
- **Rejected**: a fixed limit. One set on 2026-08-24, at about 350 s, would still have passed at 135 s, four times the best.
- **Rejected**: a bar following a rolling median. Twenty small steps carry it upward with them.
- **Rejected**: leaving `make done` unarmed until its speed settled. An unarmed target is how the slowdown went unseen.
- **Rejected**: a review ladder for a moved baseline, as the performance checks had. The written reason was judged enough.
- **Reopens**: 5 or more of the last 50 landed tasks stopped by a ceiling with nothing found slower (a GUESS).

## 2026-08-31: `make done` pinned at 310 s (feature 174)

- **Weighed**: whether 155 s still measured the target, once the gate's test phase ran the full suite on both its branches.
- **Taken**: `baseline_pinned` moved to 310 s, the cleaner of two runs measured, 310 s and 622 s, both sharing the host with
  other test runs.
- **Rejected**: leaving the row unarmed until an idle run existed. A loose bar was judged better than none.
- **Reopens**: a run on an idle host.

## 2026-09-06: `make done` pinned at 400 s (feature 192)

- **Weighed**: the gate red on its own median, and the cause known: maps were drawn twice, so a cold run took about 800 s
  and a warm one about 400 s (191's research, R7).
- **Taken**: `baseline_pinned` moved to 400 s, the warm cost, on the GM's word (192's `request.md`), with the second drawing removed.
- **Rejected**: 385 s, pinned the same day from a fresh median and put back. A baseline moved to chase a measurement, its cause
  unknown, is what the rule forbids.
- **Reopens**: a warm cost materially other than 400 s, which goes to the GM.

## 2026-09-06: warm and cold runs judged apart (feature 196)

- **Weighed**: a median of 522 s against a 520 s ceiling, over runs of both cache states (196's spec, FR-001 to FR-004; the GM's words,
  196's `request.md`).
- **Taken**: `warm_and_cold_apart`, the cold baseline 549 s, the session's number and not the GM's: the median of 522, 544, 549, 610 and
  651 s, the 549 inferred.
- **Rejected**: passing a run whose state has too few runs. None of the 507 runs on record carried a state, so the check would have been
  off for hours to over a week.
- **Rejected**: counting a run of unknown state as warm in the medians. It would mix cold runs into the warm median.
- **Rejected**: pinning a fresh median once more, one of the three ways put to the GM.
- **Reopens**: a fuller sample of cold runs that moves 549 s materially.

## 2026-09-07: short enough for several sessions at once (joined by 516 T84)

- **Weighed**: whether holding `make done` at its baseline is enough, when several sessions rely on it at once. The GM asked for a run
  short enough for that: `specs/503-top-level-tidy/rulings-2026-09-07.md`, "Several sessions at once rely on make done finishing fast".
- **Taken**: `short_for_many`. The other half of his words, no overload of the machine, is `MEMORY_BOUGHT_WITH_TIME`'s. That a change
  is argued with measurements is the session's wording, from `docs/process/efficiency-tooling.md`, not his.
- **Reopens**: the GM naming a time for it, or the sessions moved to machines of their own.

## 2026-09-07: incremental runs left out (feature 207)

- **Weighed**: what the ceiling means once the gate runs only the tests a change reaches (207's spec, FR-012).
- **Taken**: `full_runs_only`.
- **Reopens**: no full run among the last 50 landed tasks. This is met today: see the last entry.

## 2026-10-27: `make quick` judged net of the host's load (feature 440)

- **Weighed**: `make quick` failing at 15 s on a loaded host (440's spec, FR-007; approved by the GM, 440's `request.md`).
- **Taken**: `quick_net_of_load`, the ceiling and the baseline unchanged. The loop was pinned at 0.12 s.
- **Reopens**: the loop and a test suite slowing by clearly different factors under one load.

## 2026-11-09: the check rewritten in Rust (449 T75)

- **Weighed**: a median of one cache state had never reached the check, because the old command line dropped the state. The rewrite passes
  it, by the ruling `ask:449-T75-gatecost-class`, so such a median could now refuse.
- **Taken**: `class_median_warns`.
- **Taken**: `quick_net_of_load`'s loop pinned again, at 0.116 s for 300,000,000 steps, because the Rust loop is about 100 times
  faster than the old one. The length was chosen to take the old loop's time.
- **Rejected**: reproducing the empty median. It would write a known fault into new code.
- **Reopens**: a ruling of the GM's that these medians refuse.

## 2026-12-07: the decision gets its own directory

- **Weighed**: a guard table row that held three of feature 440's changes: the landing stopped early on a claims refusal, `make quick`
  judged net of load, and a rewritten line spared by the stale-terms search (481 T12).
- **Taken**: `quick_net_of_load` alone is this decision's. The other two are `docs/process/CLAIMS_REFUSAL_ROUTED_EARLY/`'s and
  `docs/process/STALE_TERMS_SEARCHED/`'s, and neither is stated here.
- **Reopens**: either of those two decisions retired, or found not to state its rule.

## 2026-12-24: the rules named, and the code found to judge nothing (526 T51)

- **Weighed**: whether the card states what was decided or what the code does. `make quick`'s call to the check was deleted with its
  Python tests (449 T78), and `make done` has marked every run incremental since the same day (449 T70). No source weighs either
  as a change to this decision.
- **Taken**: every rule as decided. The two dead calls are filed as 526 T68, and the missing cap in `ceiling_derived` as 526 T71.
- **Rejected**: calling the decision retired. No ruling drops it, and `docs/process/performance-checklist.md` says the GM's ruling of
  2026-08-30 stands beside his later one that timings are no gate on performance work.
- **Reopens**: the GM ruling that a make target's time refuses nothing either.
- **Measurements**:
  - `measurements/results/2026-12-24T20-50-00Z/`: since the last recorded verdict, 2026-11-10T05:25:55Z, all 665 green `make done`
    runs were incremental, so none was judged. Of 5,959 green `make quick` runs, 822 took 15 s or more, raw. In all the check had
    recorded 395 passes and 42 refusals.
