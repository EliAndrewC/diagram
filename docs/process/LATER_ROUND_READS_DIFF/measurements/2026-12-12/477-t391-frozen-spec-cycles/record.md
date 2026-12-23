# 477 T391: the first three spec-cycles with the ask frozen at their start (477 T389's after)

Measured 2026-12-12 by 477 T391. Clock: UTC, with the container's local time (-05:00) in brackets where 483 T29-T31's before
(477 T389's plan section, RN-187) was read in local time.

## Method

- `cycles.sh` (this directory; its output `cycles.tsv`): each `spec-cycle` transcript naming `REQUEST_AT=` since 2026-12-12
  12:00 local - its prompts (launch and each session message), its one-line replies, and each `spec-amend` and `spec-fidelity`
  agent it dispatched, first and last timestamped record. Two transcripts: `agent-a2c5a79cf796f28ab` (485's first spec, then its
  first plan, one agent resumed by the session) and `agent-a835d6c991776db89` (485's plan amendment for T02's objections).
- The cycle's own reply files, `/diagram/.git/l7r-spec-cycle/485-*` (write times; the first spec's `485-r1-*` were overwritten by
  the amendment's own round 1 at 21:30Z, so its round 1 is read from the transcripts and `git log`).
- `git log` of `specs/485-task-procedures-by-kind/` (commit times) and of its `request.md` (the GM's words moving mid-run).
- Whether a draft took the later words in: each draft commit's added lines searched for the later sections' terms
  (`categor`, `nest`, `blockers first`, `next trial`).

## The three cycles

| cycle | REQUEST_AT | wall (launch or resume to reply) | first draft to reply | rounds | stops (session waits) | request moved mid-run | later-words clause |
|---|---|---|---|---|---|---|---|
| 485 first spec | 05812dfa54 | 18:59:06Z to 19:16:08Z, 17.0 min (19.8 from the first launch at 18:56:17Z) | 19:03:23Z to 19:16:08Z, 12.7 min | 3 (CHANGES REQUIRED 3 items, then 2 items, FAITHFUL) | 1: no **Affects** line, 18:58:38Z to 18:59:06Z, 28 s | once: 43ba5b18dd 19:07:33Z [14:07:33], the GM on nesting procedures under categories | `later words request moved since 05812dfa54, the next amendment's` |
| 485 first plan | 05812dfa54 (the same agent, resumed) | 19:18:32Z to 19:43:27Z, 24.9 min | 19:28:07Z to 19:43:27Z, 15.3 min | 2 (CHANGES REQUIRED 5 items, FAITHFUL) and 1 misrouted dispatch, uncounted | 0 | once: 74e7ff68b1 19:18:50Z [14:18:50], the next trial's blockers first | `later words request moved since 05812dfa54, the next amendment's` |
| 485 plan amendment (T02's three objections) | 023e6fce73 | 21:26:51Z to 21:37:40Z, 10.8 min | 21:30:04Z to 21:37:40Z, 7.6 min | 1 (FAITHFUL) | 2: 21:30:20Z to 21:30:34Z (14 s), 21:31:56Z to 21:32:26Z (31 s) | none | `later words none` |

The judges' own times: first spec 276, 213 and 41 s (8.8 min); first plan 439 and 71 s (8.5 min) plus the misrouted 15 s;
amendment 209 s. One `spec-amend` served every round of a cycle (477 T390): 2,799 s across the first spec and plan, 612 s the
amendment.

## Against 483 T29-T31's before

| | 483 T29-T31 (before) | the three frozen cycles (after) |
|---|---|---|
| rounds | 5, the fifth past the cap, ruled by the arbiter (d3999cfd14) | 3, 2, 1; none past the cap, no arbiter |
| minutes, first draft reply to last reply | 42.5 [07:01:36 to 07:44:03] | 12.7, 15.3, 7.6 |
| minutes a round on that span | 8.5 | 4.2, 7.7, 7.6 |
| request.md moved mid-run | 4 times | once in each of the first two cycles, not in the third |
| the run widened to the later words | yes: round 2's draft carried T32 and T33 | no: no draft carries the later sections' terms; the first plan's draft (bea3db3bcd) names 43ba5b18dd's words "the next amendment's" and keeps them out; plan round 1's judge raised none on them for the same reason |
| a round judged an uncommitted request hunk | yes, round 3 | no: each verdict names the request "as it stood at" its REQUEST_AT |
| later words named to the session | no clause existed | named in both cycles where the request moved, `none` in the third |

## Reading

- The freeze did what T389 built it for: two mid-run moves of the GM's words, neither taken into a draft or a judgment, both named
  in the reply for the next amendment. The GM's 74e7ff68b1 priority reached the plan by the session's resume message
  (19:18:32Z, "the conversion kind built first"), a session ruling, not a read of the live request.
- Rounds and minutes are lower, but three cycles of different size (a first spec, a first plan, a narrow amendment) against one
  amendment of three tasks is no controlled comparison, and 477 T390 (one spec-amend across rounds) landed in the same window;
  what the freeze alone saved is not separable here. No code change follows from these figures.
- Time the freeze did not touch, found here: the first plan's round 2 was dispatched in the cycle's MODE 2 form and the guard
  rewrote it as a spec VERIFY round, carrying the spec's FAITHFUL as its previous verdict; the verify agent returned it unreviewed
  (19:38:49Z to 19:39:04Z) and the cycle re-sent it with `REVIEW_ROUND_OK` at 19:41:43Z, about 3.5 min after the draft
  (0b2e4689b8, 19:38:11Z). The first spec's rounds 2 and 3 were handed the cycle's `STOPPED` reply as the previous verdict and
  called "round 1 of a new pass after FAITHFUL"; the judges set it aside and rebuilt round 1's items from the drafter's
  transcript and the Review history. Filed as 477 T431 (the misroute) and T432 (the preamble).
