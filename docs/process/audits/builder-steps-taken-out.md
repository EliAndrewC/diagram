---
kind: adopted
title: five steps taken out of a builder's work, each asked later or already done by a tool
for: a builder spends its time on its task, not on a step that caught next to nothing or that the hand-in, the promotion or the develop-to-main gate does again
measured: 2026-12-23
first-audit: the promotions turned red in the three days after the coordinator's tool holds it, against the three days before, by the script below
measurement: F516/measurements/2026-12-23/516-t19-builder-steps/results.md
command: python3 -I F516/measurements/2026-12-23/516-t19-builder-steps/promotions.py <from> <to>
falsifier: more promotions red over a crate that does not compile, or over a missing or stale refs.json, than the time saved pays for
threshold: more than 3 such reds in three days (GUESS)
cost: a caller broken in a crate the promotion's own delta does not hold is met at the develop-to-main gate, not before staging
cadence-days: 3
last-audited: 2026-12-27
---

The GM, 2026-12-23 (`F516/request/01-2026-12-23-a-hand-in-confirms-it-does.md`, "2026-12-23: a step
added to every builder for a fault seen once; the checklist it must pass (RN-242)"): is a step costly
for no reason, or done by the builder when promotion or validation could do it more easily. Minutes are
waits included, over the 24 h to 16:00Z.

| step | minutes a day | where its fault is caught now |
|---|---|---|
| `make claims-triage` | 207 | the hand-in writes the session an owed line (497 T59); the lane holds the change out of its batch while a claim is owed |
| `make process-refs` | 160 | `check process-idents --delta` in `make builder-checks` writes a missing or stale `refs.json`; the hand-in writes it again on `staging`'s tip (486 T10) |
| `make tiers` | 81 | nothing to catch: the brief's STOP POINT line says the review tier |
| `check --dependents` in `make builder-checks` | 166 | the promotion compiles a crate its delta holds; the develop-to-main gate builds every crate (`test --dependents`, which compiled some of them in the builder, went the same day: [builder-dependents-tests.md](builder-dependents-tests.md), 516 T03) |
| the hand-in's compile of two changes side by side (501 T42) | 184 | the promotion where its delta holds the crate that uses the moved name, else the develop-to-main gate |

`make rust-changed`, the promotion's Rust tests, leaves out a crate that is only built on a changed one (the GM, 2026-11-29, in
[check-tier-checks.md](check-tier-checks.md)), so for the last two rows the promotion alone is not the whole answer.
Plain `l7r-gate rust check` stays: `test --reaching` compiles a builder's own crate with it where none of its tests reaches the change. A
builder's edit of a crate that `l7r-rust` builds on runs develop's kept build of it (489 T66), so whether `l7r-rust` still compiles over
that edit is now known in the builder's tree only where one of its tests reaches the edit.

**The first audit, 2026-12-27 (S1199): the limit was passed, and the steps stay out.** In the three days after the coordinator's tool held
the change (2026-12-23T22:07Z to 2026-12-26T22:07Z) 7 of 464 promotions were red over a crate that does not compile, from 4 faults, against
1 of 327, from 1 fault, in the three days before. None was red over a `refs.json`, before or after. The limit, 3, was a guess.

- **Why they stay out**: the falsifier asks whether such reds cost more than the time saved. The 7 promotions ran the machine for 105
  minutes and held `develop` for up to 112 minutes at a time, while the builders went on. The two steps that looked for such faults held builders
  about 350 minutes a day.
- **Three of the 4 faults** were two changes to one crate, each right alone, the kind the hand-in's compile looked for. The promotion's
  delta holds such a crate, so it met each before `develop` moved.
- **The fourth**, and a fifth no promotion was red for (repair r731), broke a crate built on the changed one. Since S1991 (715398230c,
  2026-12-26T18:08Z) the promotion also tests the crates that name what a change altered.
- **Not explained**: reds of every kind rose from 25 of 327 to 80 of 464, and 73 of the 80 are not compile faults.
- **What would bring a step back**: a fault of either kind that reaches `develop` past the promotion, or compile reds that hold `develop`
  longer in three days than the steps held builders.

Counts, causes and what they do not show:
`docs/process/CHECK_RUN_AT_LATEST_STAGE/measurements/2026-12-27/s1199-promotions-after/results.md`.
