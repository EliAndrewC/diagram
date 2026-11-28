# The three branches priced (461 T126, 2026-11-28)

T126 is a DESIGN: the plan for FR-012 / US7 / SC-008 (plan.md D16 to D25). This record holds the figures the design was priced
from, with the commands that give them. No source file was changed and nothing was built or run but the four read-only scripts
beside this file (`python3 -I`).

| script | reads | output |
|---|---|---|
| `spec-overlap.py <tree>` | the same log, each commit's paths under `specs/` and the review ledger | `spec-overlap.out` |
| `overlap.py <tree>` | `git log --first-parent --no-merges origin/main` since the lane's first hand-in (2026-11-27T19:41Z), each commit's paths | `overlap.out` |
| `revert-replay.py <tree> <K>` | the same log; for each change with a code path, `git merge-tree --write-tree --merge-base=<c> <the Kth later change with a code path> <c>^` | `revert-replay.out` |
| `lane-counts.py <common git dir>` | `l7r-lane/lane.jsonl` and `builder-pool.log` as they stood at 2026-11-28T17:18Z | `lane-counts.out` |

## 1. How often a revert of one change would meet a later change (D21's dependents)

D21 ejects a failing change from `staging` by a revert commit; a later hand-in whose hunks overlap the reverted ones is reverted
with it. The reach of that rule is bounded above by how often two changes close together share a FILE (a shared file is not a
shared hunk, so the hunk rate is lower; it was not measured, because it needs each pair's patches replayed).

Of the 286 commits on `origin/main` since 2026-11-27T19:41Z (first-parent, no merges; `origin/main` at 3a02076f82), 130 touch a path outside `specs/`, the
review ledger, `dev/measurements/` and the generated make-targets page. Of those 130:

| a change shares such a file with one of the next | changes | share |
|---|---|---|
| 1 | 14 | 11% |
| 3 | 39 | 30% |
| 5 | 47 | 36% |
| 10 | 57 | 44% |

Unit: commits. Read: with three or so hand-ins behind a failing one when it is ejected, about three ejections in ten could pull
a later hand-in's file into the revert at the most; the tool's re-apply of that later hand-in (D21 step 3) is what keeps it from
becoming a second repair. The spec files are left out of the count because D21's revert leaves them in place.

## 1b. The same, were the revert to cover the whole commit (why D21's revert leaves the record in place)

`spec-overlap.py`, the same read over the paths section 1 leaves out: of the 130 changes with a code path, 78 also touch a file
under `specs/` or the review ledger, and

| a change shares a `specs/` or ledger file with one of the next | changes | share |
|---|---|---|
| 1 | 48 | 37% |
| 3 | 68 | 52% |
| 5 | 75 | 58% |

Unit: commits. Read: a hand-in of a feature adds to that feature's `tasks.md`, `plan.md`, review record and the ledger where the
next one does, so a whole-commit revert would meet a later hand-in in about half of all ejections (68 of 130), against three in
ten for the code alone (39 of 130) - and each change it meets is reverted with it.

## 1c. The revert replayed (the ground of D21 step 3's kept record)

Sections 1 and 1b count FILES shared, not stops of a revert. `revert-replay.py <tree> <K>` replays the revert itself: for each
change c with a code path, the revert of c is tried at the Kth later change with a code path, with no checkout - `git
merge-tree --write-tree --name-only --merge-base=<c> <that later commit> <c>^`, the merge `git revert` makes (c the base, the
later commit one side, c's parent the other). `origin/main` at 3a02076f82, since 2026-11-27T19:41Z, run as `python3 -I
revert-replay.py <tree> 1`, `... 3` and `... 5`. The record is `specs/` and `dev/review-ledger.md`.

| K | reverts tried | stopped | on a code path | on a `specs/` or ledger path | on the record alone |
|---|---|---|---|---|---|
| 1 | 129 | 24 | 6 | 20 | 18 |
| 3 | 127 | 50 | 22 | 38 | 28 |
| 5 | 125 | 57 | 31 | 48 | 26 |

Unit: reverts (one a change). Read: at the third later change a revert of the whole commit stops in 50 of 127; with the record
put back as the tip has it only the 22 that stop on a code path remain; the other 28 stop on the record alone, and each such stop
would revert a later hand-in that failed nothing. Not measured: how many of those later hand-ins the tool's carry back would put
back clean.

## 2. What the lane did under the `origin` setting so far (the baseline US7's counts are compared with)

From `lane-counts.out`, the lane's log from 2026-11-28T02:06Z to 17:18Z:

| figure | value | unit |
|---|---|---|
| batches formed | 27 | batches |
| changes in them | 56 (mean 2.07, largest 6) | changes |
| gate runs | 49, of them green 11 | runs |
| a green run's length | 1.5 to 45.2, median 9.7 | minutes |
| ejections | 30: unplaced 9, red 9, conflict 6, refusal 3, arbiter 2, inferred 1 | changes |
| hand-ins on the pool's log | 126 (2026-11-27T19:41Z to 2026-11-28T17:14Z) | `done` lines with `handed_in` |

Six of the 30 ejections were carry conflicts the lane met AFTER a hand-in: the "returned later" side of US7's conflict count,
under the `origin` setting. The other side - conflicts a builder met at its hand-in - has no line on either log today (the
pool's log has no event for a hand-in stopped on a conflict: its events are take, release, done, brief, prewarm, lane, builds-on,
adopt, landed, make, discard), so D23 adds one.

## 3. What was read, not measured

- The tiers' expected times are the spec's (FR-012: nine lane gates since 15:00Z, each step's wall time inside its gate's span);
  they were not re-measured here.
- A pool tree's checkout is 319 MB without its git directory (`du -sh --exclude=.git` of this tree, 2026-11-28): the size of
  the correctness tier's new tree before its build cache.
- A bare round trip to origin took 0.17 s (`git ls-remote origin refs/heads/main`, one run in this tree, 2026-11-28): the floor
  of D16's backup push, whose own seconds T145 measures. R2's 7.01 to 14.27 s is the push route's checks, not the network.
- `git --version` is 2.53.0 (`git bisect --first-parent` needs 2.29).
- The build slots are two wide and one small, machine-wide, first come first served (`rust/gate/crates/rustc/src/rustc/slot.rs`,
  read 2026-11-28).

## Levers priced and filed

Each is a task of feature 461, filed from this tree; the plan's "The build, split" (D25) lists them with what each waits on.

| task | builds (plan decision) |
|---|---|
| T130 | the knob record and every reader of the base (D19, D17) |
| T131 | the two branches and the taking of main (D16, D18) |
| T132 | the no-branch guard's refusal (D16) |
| T133 | the hand-in onto `staging`, and the `hand-in-conflict` line under both settings (D17) |
| T134 | the builder's start base (D18) |
| T135 | the correctness tier's tree and runner (D20) |
| T136 | ejection by a revert, and "ejected" asked before "landed" (D21) |
| T137 | a red at the correctness tier: placed, or bisected by prefix (D21) |
| T138 | the lane's snapshot batch (D22) |
| T139 | a red under a snapshot batch (D22) |
| T140 | the staged setting's integrate repairs (D18, D21) |
| T141 | `make tier-counts` (D23) |
| T142 | the switch, its two end-to-end tests and the documents (D24) |
| T145 | the backup push of `staging` and `develop`, only when work is stuck (D16) |
