# The builder pre-review trial, part 1: the baseline before the switch (477 T289, 2026-12-09)

Load this file when: reading or re-measuring the builder pre-review trial (candidate ident BUILDER_PRE_REVIEW; 477 T290 the
switch, its check-ins after 2 days or 25 landed tasks and after 7 days or 100), or comparing a later window against this one.

The GM's proposal: `specs/477-lane-builder-followups/request.md`, "The GM, 2026-12-09 ~11:0Z" (turn on the pre-review for builders,
measure it before, after a couple of days or some tasks, and much later). This directory holds the BEFORE figures, with
`review-tier` at `develop-to-main` (its default, unchanged through the whole window: `make tiers`). It is self-contained, so it moves
into the ident's `measurements/results/<timestamp>/` by a rename once feature 483's layout settles.

## The command

    UNTIL=2026-12-09T13:30:00Z HOURS=168 N=60 OUT=<dir> bash docs/process/BUILDER_PRE_REVIEW/measurements/2026-12-09/477-t289-builder-pre-review-baseline/baseline.sh

Run from any tree of the repository; read-only; 7 min 04 s wall on 2026-12-09 (most of it one jq and one `l7r-gate measure spent`
start for each of the 1,074 builder transcripts). A check-in reruns it unchanged with its own `UNTIL` (and `HOURS=48` for a
two-day check-in). `results.txt` is its output for this baseline; the tables beside it are its `OUT` files:
`changes-w7.tsv` and `changes-n60.tsv` (a row a landed change: landing time, batch, commit, feature and tasks from its subject,
builder-filed boxes, findings, findings carried), `builders-w7.tsv` (a row a builder transcript: start, feature, tasks, kind, wall
minutes, total / fresh / cache-read / output tokens, path), `tasks-w7.tsv` and `tasks-n60.tsv` (a row a task: its builders summed).
477 T296 ported the script to `l7r-gate measure pre-review`, `make pre-review-figures` (a repeat analysis is a command, not a
script): rerun on 2026-12-09 at 16:10Z with this `UNTIL`, it printed every figure above but the fix builders' sums (11,391 minutes
and 3,867.6 M tokens, transcripts written since; every median and p90 the same) in 16.7 s; its tables are named `-window` and
`-last` where these say `-w7` and `-n60`.

## The windows

- **W7**: the 168 h of 2026-12-02T13:30Z to 2026-12-09T13:30Z.
- **N60**: the last 60 changes landed on main before 2026-12-09T13:30Z (landed 2026-12-08T22:28Z to 12-09T12:38Z), naming 61
  tasks. The task line's "last 60 landed tasks" is read as the last 60 landed changes: a change is the unit the lane lands and
  the tier review reads, and a hand-in is one change for its task(s).

A change is a commit in a lane `landed` event's `landed` list (`<git common dir>/l7r-lane/lane.jsonl`): it reached main.

## The five figures

| figure | W7 | N60 | unit |
|---|---|---|---|
| (1) follow-up tasks filed a landed change | **0.62** (470 over 762) | **0.55** (33 over 60) | task boxes a change |
| - of them builder-filed boxes | 0.46 (354); 0.33 (253 over 759) without the 3 changes adding more than 10 | 0.32 (19) | boxes a change |
| - of them tier-review findings carried as tasks | 0.15 (116) | 0.23 (14) | findings a change |
| (2) tier-review findings a landed change | **0.28** (215 over 762) | **0.30** (18 over 60) | findings a change |
| - a reviewed change (landed or not) | 0.320 (281 over 877 distinct changes, 213 batch reviews) | - | findings a change |
| (3) landing throughput | **4.53** (762 changes / 168 h) | **4.16** (59 / 14.16 h, first to last landing) | changes reaching main an hour |
| (4) builder wall time a task | median **10.6**, mean 13.37, p90 27.2 (923 tasks) | median **10.9**, mean 13.35, p90 24.7 (60 tasks) | minutes |
| (5) builder tokens a task | median **3.23 M**, mean 4.50 M, p90 9.99 M | median **2.82 M**, mean 4.10 M, p90 8.55 M | tokens (input + cache creation + cache read + output) |

Medians of (1) and (2) are 0 in both windows (p90 1): most changes draw neither a finding nor a follow-up.

Beside them, from the same run:

- Findings by class over W7: edge 171, prose 61, scope 30, redo 13, interface 6. A dependent had to change in 17 of 281 (6.0%),
  the wrong case had occurred in 89 of 281 - the numbers `docs/process/audits/review-tier.md`'s falsifier reads.
- Lane batches over W7: 272, of which 129 landed nothing; 2,418.5 batch minutes.
- Builders started in W7, by kind (a transcript each): fix 954 (wall median 9.8 min, tokens median 2.90 M), fixup 61 (10.9 min,
  1.73 M), measurement 22 (10.3 min, 4.20 M), closing-half 20 (10.7 min, 2.17 M), build-half 17 (19.0 min, 7.15 M). A task's
  figure sums its builders (a handoff, a build half and its closing half); a fix-up builder is a batch's, not a task's, and is left
  out of the per-task rows.
- `make tier-counts SINCE=168h` over the same week (`tier-counts-168h.txt`): 930 hand-ins to develop (median 6.0 min), 895 develop
  to main (median 69.5 min), hand-in to main median 83.3 min, 75 conflicts met at hand-in. Its counts are a task's, not a change's,
  so they do not match (3)'s 762. It took 15 min 30 s wall and 1.55 GB resident (477 T297).

## How each figure is read

1. **Follow-ups filed**: (a) builder-filed: the new `- [ ] T<n>` lines a landed change adds to any `specs/*/tasks.md`
   (`git show -U0`), which is what `make task-add` writes in the builder's tree; (b) carried: the findings of
   `l7r-lane/findings.jsonl` whose `commit` is the change and that have a `deferred` line (a task filed for it, 468 T165's carry).
   The three changes adding over 10 boxes are planned decompositions (476 T01's 70, 463 T032's 14, T033's 17), shown both ways.
2. **Findings**: the `finding` lines whose `commit` is the change; and over W7 every finding against the distinct changes the
   `reviewed` lines read.
3. **Throughput**: 468 T165's deciding metric (`docs/process/process-decisions/part-10.md`, "A tier review's edge finding is carried
   as a task"): changes landed by the lane an hour.
4. **Wall time**: a builder transcript's last timestamp less its first (a builder is any transcript under
   `~/.claude/projects/-diagram*/` whose first user prompt carries a `BUILDER-BRIEF <feature> T<n> KIND=<kind>` line, its start in
   the window); it holds the builder's own foreground checks and hand-in.
5. **Tokens**: `l7r-gate measure spent` (`make spent`'s fold) over each builder transcript.

## What the records cannot give, and why

- **Follow-ups the session files from a builder's report** (its CANDIDATES marked NOT filed, its FOR THE SESSION line) land in the
  session's own filing commits, not in the builder's change, so (1a) does not count them: no record ties such a filing to the
  change that found it. (1a) is a floor.
- **A builder's nested agents** (a builder's own `measure-reader` or consult dispatch) are not summed into its tokens; most briefs
  forbid them, so the gap is small, but it was not measured.
- **Lane repairs** (`BUILDER-BRIEF main r<n>`, the builders of 48 repairs among the transcripts written in W7, their briefs naming no task) are left out of (4) and (5):
  they are no task's.
- **(4) and (5) move slightly between runs** while a builder that started before `UNTIL` is still writing its transcript: two runs
  about 20 minutes apart differed by 0.06% in the summed tokens and 0.03% in the summed minutes. A check-in run well after its
  `UNTIL` is stable.

## What else changed in the window (for reading the after-figures)

The builder count went to 5 on 2026-12-04 (`make tiers`: `builders`), ticks moved to develop on 2026-12-08 (477 request.md, "a task's
box ticks when it reaches develop"), and 468 T165's carry of `edge` findings began 2026-12-05. 468 T165's own before-figure, 1.43
changes an hour over 2026-11-28 to 12-05, is a different week under a different pool and is not this trial's baseline.
