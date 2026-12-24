# The worktrees and the stop-work procedure: the full spec - part 4 of 5

Part 4 of [worktrees.md](../worktrees.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The tree rules in full (continued)

### Name the tree in the command

<!-- PROCESS: SESSION_WRITES_IN_OWN_TREE.reads_unheld -->
- **`git -C <abs-path> ...` for every git call.** No `cd` at all, and - the part that actually matters - the tree is named IN THE COMMAND TEXT, so a mislabeled section header cannot survive a re-read of what you ran.
- **One tree per command.** If you want `/diagram` and a worktree side by side, that is two `git -C` calls, not one `cd` and a header.

Note what this is and is not for: actually WRITING in `/diagram` is already caught (the Makefile's `guard`, the main-tree guard (`rust/guard/tree_rules/src/guards/main_tree_hooks.rs`)). This rule prevents the quieter failure those guards cannot see - a read-only diagnostic that confidently reports the wrong tree, which is worse than an error because it looks like an answer.

**A hook was priced and DECLINED (GM 2026-08-17: "I can't think of a better enforcement mechanism either").** A `PreToolUse` hook is this project's usual answer to a recurring mistake, and it does not fit this one. A hook precise enough to catch the motivating case would have to demand `git -C` on EVERY git call - it fired on a command with one legitimate `cd` and no second path, so nothing structural marked it as wrong - and a hook that fires on nearly every correct command trains sessions to pattern-match past it, which degrades the guards that matter. The narrow alternative (fire only when ONE command contains both a `cd` to a path outside the trees AND the trees' directory) is near-zero noise but would have caught neither instance, since neither named two trees. So this rule is deliberately unenforced and rests on habit; the cost is that it will be broken again. **Reopen only with a mechanism that would catch a single-`cd` command whose section header names the other tree** - that is the shape to beat, and neither candidate above does.

### No feature branches

<!-- PROCESS: NO_LOCAL_BRANCHES.hand_branch_refused -->
<!-- PROCESS: NO_LOCAL_BRANCHES.escape_with_reason -->
<!-- PROCESS: NO_LOCAL_BRANCHES.task_branch_by_handout -->
**NO FEATURE BRANCHES** (GM 2026-07-27). Isolation already comes from the session's own tree; a branch on top of it is a second axis that buys nothing and broke the stop-work procedure for a whole session. [`rust/guard/tree_rules/src/guards/no_branch_hooks.rs`](../../../rust/guard/tree_rules/src/guards/no_branch_hooks.rs) blocks a hand-rolled `git checkout -b` (escape hatch: `NO_BRANCH_OK` in the command, with a reason). The tools' own branches are not a session's: `staging` and `develop` (below) and a builder's `task/<feature>-<tasks>`, which only the handout's own command makes (463 D5). The tools still need to know which feature is active: **`export SPECIFY_FEATURE=NNN-slug`**, which the gate reads ahead of `.tooling/feature.json` (`rust/gate/crates/ci/src/ci/features.rs`, `active_feature`). **Export `SPECIFY_FEATURE_DIRECTORY` alongside it** - `export SPECIFY_FEATURE_DIRECTORY=specs/NNN-slug`. The exports alone are NOT enough and the difference is silent: the arbiter's and the plan's tools read `.tooling/feature.json` and no export, so with a stale pointer present they work on a PEER's feature while every log line looks right. `make claim` prints both exports and writes the pointer; `make use-feature F=<number>` points it at a feature already claimed.

### The three branches and the switch

**`staging` and `develop` are the tools' branches, not a session's** (feature 461 plan D16 to D24; the switch 464 T05). `make
tiers-init` makes both at `origin/main`; from then on only the tools move them, forward and by compare-and-swap
(`rust/gate/crates/land_base/src/branches.rs`'s `advance`): a hand-in at `hand-in-base` `staged` commits onto `staging`'s tip,
PROMOTION moves `staging` onto `develop`: the correctness tier (`make lane-start` starts it beside the lane) takes main into
`staging`, runs its checks (`check-tier-checks`) and moves `develop` on green; VALIDATION moves `develop` onto main: the lane
freezes `develop`'s tip as one batch, runs its checks (the gate, the review) and lands it on main. "Land" and "check" stay generic
(a hand-in, a promotion and a validation each land; each stage has its checks; `docs/process/process-decisions.md`, "The two stages are
PROMOTION and VALIDATION"; the GM's words: `specs/503-top-level-tidy/rulings-2026-12-05/part-2.md`); no command, knob or code name changes. A
session never commits on either; "No feature branches" above is unchanged, and the no-branch guard never sees these two because
no session creates them by hand.

**At `staged` the coordinator files onto `staging`, never main** (464 T61; the GM 2026-11-29, evening: "Why not file tasks in
develop?"): `make file-staged MSG="<subject>" [FILES="<new paths>"]` in the coordinator's tree commits its delta and brings HEAD
under `staging` by the swap (a fast-forward, or a merge by the taking of main's rules), so `make builder-brief`, `make
builder-next` and the scheduling policy, which read `develop`'s `tasks.md` and `plan.md` there, offer the task once the
correctness tier promotes it, and `make builder-tree` refuses only over commits `staging` lacks; the no-branch guard refuses a
session's push to main (`git push ...:main`, `sync-with-main.sh done|push`, `make land-tooling`) naming it, `MAIN_PUSH_OK` its
escape. A hand `make tick` is refused there too, nothing written, in a tree whose checked-out branch is `main` (464 T69; on
2026-11-29 c5e9c576da ticked 23 landed tasks on main under `staged`), naming `git checkout --detach refs/heads/staging` and `make
file-staged`; a landing's own ticks (`make land`, the lane's direct route) are never asked. It reads the branch checked out,
not HEAD's position: the coordinator's tree is normally detached with its own commits beside a `staging` a hand-in moved, so a
detached HEAD at main's tip is not refused.

**A builder's hand-in stands on its task branch** (463 D5, the switch's `hand-in-ref` at `branch` since 2026-12-05, 463 T159):
`make builder-done` commits on `task/<feature>-<tasks>`, the hand-in, the correctness tier and the lane read the branch, and the
carry deletes it when the work is in the history it was carried onto or returned as a repair. `make tiers
SET=hand-in-ref=done-ref REASON="<why>"` is the rollback to the private done refs that stood before (history: until 2026-12-05 a
hand-in was kept under a private ref per task); the reader of both stays, so nothing in flight at a switch is dropped.

**A batch ended by `make lane-end` keeps its fix-up** (464 T69): one that arrived on `refs/l7r/batch/<id>` is carried onto
`staging` before the ref is deleted - its delta alone (`git merge-tree --merge-base=<fix>^`), committed on the tip and moved by
the swap, no work tree touched, and the `owed` line names the commit. Where it cannot be (dropped by a run, a base other than
`staged`, no `staging`, a conflict, lost swaps) the batch still ends, the commit is kept at `refs/l7r/fixup-ended/<id>` and the
`owed` line says why and to carry it onto `staging` by hand, then `make file-staged`. No done line is written for the carry, so
no landing ticks the batch's tasks for it.

**The tools build from develop under `staged`** (464 T62; the GM 2026-11-29, evening: "I also think that tooling probably should
come from develop"): a hook's guard, the coordinator's own `l7r-gate` and `l7r-rust`, and the lane's and the correctness tier's
runners run one build of `develop`'s tip (`scripts/hooks/lib/tool-source.sh`; a build that fails to compile, `l7r-guard
--self-check` or `l7r-gate --version` is kept off and the last good one stays in use); a builder's, check or lane tree's own
make, and every test of a tool, still build their own tree, but where its tool sources are a kept build's it runs that build (461
T213). A tree at `develop`'s tip that edited no tool waits for that build in place of its own (489 T67), and any tree copies a tool another has
built from the same content (497 T90, `tool-store.sh`). No shared build is made of `staging`'s tip (taken out 2026-12-23,
`docs/process/audits/build-slot/part-8.md`): a tree there that is no builder's builds the one tool it runs. The coordinator's tree does so
too, but a brief or a filing there runs the newest kept build its HEAD holds and says so (497 T30). `~/.cache/l7r-tools/on` names the tree they come from, the
coordinator's since the layout cutover (463 step 8, its parked-pending marker releasing the session clone's hold, 463 T147). The
accepted trade: a tooling bug that passes the self-check and the correctness tier reaches every session in minutes, mended by a
revert on develop in minutes.

**A build of `develop`'s tools that fails opens one repair** (the GM, 2026-12-23: "I don't even think we need to do the quick compile
check in the promotion. I think that as long as the act of a failing tool build after promotion notifies something, which then creates
a, like, critical blocker task to fix things, then that's probably okay. Unless this happens so often that it becomes an issue of,
like, throughput efficiency. ... because this is only the, the develop branch and not main, then I think that's okay. And we can do the
higher level of enforcement in validation to go to main."). A builder and a promotion test the changed crates alone, so a change that
stops another crate from compiling is first met here. Promotion's runner looks at the tools' files at every poll, beside its loop, and
where `develop`'s tip failed for its code writes one `owed` line, which wakes the session, and files one `integrate` repair `why`
`develop`, batch `tools-<tip>`, handed out before every other pick. A later failing tip joins it; one that builds closes it unless a
builder holds it. A build killed or out of disk or memory, its linker included, opens nothing: it is built again after ten minutes. The rules are the
head comment of `rust/gate/crates/lane_dispatch/src/dispatch/run/tools_red.rs`.

- **How often it happens**: `grep '"tools-red"' /diagram/.git/l7r-lane/lane.jsonl | grep -vc '"closed"'` counts the failing tips, and
  `grep -c '"batch":"tools-' /diagram/.git/l7r-lane/repairs.jsonl` the repairs, each line with its `utc`.
- **Before it**: no build of `develop` failed among the 1,417 begun from 2026-12-17T18:18Z to 2026-12-24T01:00Z (`so it is kept off` in
  `~/.cache/l7r-tools/build.log`), while builders and promotions still built the tools themselves.
- **Reopened** by failures often enough to cost throughput: the compile check in the promotion is then weighed again.

**The switch sets both bases at once** - where a builder's tree starts (`start-base`) and where its hand-in lands
(`hand-in-base`) - and commits `docs/settings/switches.json` once:

- `make tiers-staged REASON="<why>"`: `hand-in-base` `staged`, then `start-base` `develop` (the set refuses `develop` beside an
  `origin` hand-in base). REFUSED, nothing written, while any ground does not stand, every one named with its fix: `origin/main`
  fetched, both branches made (`make tiers-init`) and holding `origin/main` as last fetched, the correctness tier's tree in the pool
  (`scripts/gates/l7r-gate.sh builder-tree check`), the lane's tree in the pool with its launcher (`make builder-tree-adopt`), and no
  `make lane-hold` standing.
- `make tiers-origin REASON="<why>"`: `start-base` `origin`, then `hand-in-base` `origin`; it refuses nothing of the branches or
  the runners.
- A knob already at its value is left and said; both already set is refused (exit 2), so `make` makes no empty commit. Each knob
  set writes its own `knob` line on the lane's log, as `make tiers SET=` does. After either way the command names each runner
  that is not running, with `make lane-start`: the switch starts neither.

**What is in flight at the switch lands, each way** (the lane crate's `lane_snapshot/src/run/tests/switch.rs`, end to end on a scratch
world). To `staged`: a tree handed out at `origin/main` hands in onto `staging`'s tip; a batch open at the switch is resumed and
lands as an `origin` batch, and the lane lands every hand-in made at `origin` before it takes `develop`'s snapshot. Back to
`origin`: a tree handed out at `develop` hands in onto `staging` all the same, since its work may rest on code main lacks (the
hand-in reads its tree's registry start, 461 plan D18 and D24's row; a tree handed out at `origin/main` after the switch hands in
there); an open snapshot batch is resumed and lands; then the lane batches every hand-in still waiting - those on
`staging` the correctness tier has not run among them, gated by the lane's own full gate - and the correctness tier takes main into `staging` and moves `develop` until all three hold the same
hand-ins. `staging` and `develop` are left standing; `make tiers-staged` later finds them holding main.

---
