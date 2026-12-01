# Tasks - feature 469, flaky and red tests: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 8 boxes, mostly the lane and gate crates: a batch attempt lost to a flake, a tree red under coverage, renumbered T01 to T08 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 469 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `469 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T02 (462 T326) (451 T326) one real test run that ended a pool tree's pre-warm failed in its tests and passed when run again: 2026-11-26 in diagram-backlog-t269, guard/shared's lib.rs touched, l7r-gate rust prewarm started, make rust-test CRATE=rust/gate/crates/land FRESH=1 started 12 s in while the pre-warm built rust/guard - its build Phase green in 4.0 s, its test Phase code 101 after 1.7 s, output not kept; 8 further tries (3 the same recipe) passed; reproduce with the run's output kept, name the failing test, and say whether a killed cargo, the guard's rebuild under the test or the land suite itself is the cause (rust/gate/crates/rustc/src/rustc/prewarm.rs)
      research: rendering
- [ ] T06 (462 T557) tests/hooks/test-l7r-guard.sh's case 'past the limit, a second call mid-build: no wait, no second build, the last good runs' is red under load: wanted [v19 PreToolUse:fast:1], got [v19 PreToolUse:fast:0], 1 of 119 in make hooks-test at load average 33 on 22 cores (2026-11-28T01:46Z, log .git/l7r-hooks-failed/20261128T014621*-l7r-guard.sh-*.log), then 119 of 119 twice alone at load 23; find whether the case's 'mid-build' window is a fixed sleep the build outruns or outlasts under load, and pin it to an event instead
      research: rendering
- [ ] T07 (462 T618) (check first: possibly done by 464 T153 (1b01f8e8a4: lint leaves the builder; BUILDER_LINT=1 only on a lint-repair brief)) lint red on HEAD in rust/gate/crates/reviews/src/reviews/tier_review.rs:254 (clippy many_single_char_names: 6 and 7 bindings, last touched by d4a827d581): every crate built on reviews (claims among them) fails make builder-checks BUILDER_LINT=1, found by T605 2026-11-29
      research: rendering
- [ ] T09 [bugfix] tests/hooks/test-sync-with-main.sh hung 77 minutes inside the correctness tier's check-554 (2026-12-01 17:24-18:41Z, snapshot 9ba1e0ea4e = 463 T069): a fixture's 'git push -q --no-follow-tags origin HEAD:refs/heads/backup/c...' into a local bare repo blocked in git-receive-pack, so staging sat 78 commits ahead of develop and main stopped for over an hour until the session killed the suite. Two fixes: (1) find why the fixture push blocks after T069/T071's sync-with-main.sh changes (a hook in the fixture repo, a lock, or the layout call) and fix it red-first; (2) give every hook suite run by hookrun.sh a bounded wall time (a GUESS knob with its dev/audits entry) that fails the suite with its name, so a hang can never hold a tier again
      research: rendering
- [ ] T10 [bugfix] a hook suite's fixture hung 15+ minutes on ssh inside the correctness tier's check-555 (2026-12-01 ~19:00Z): tests/hooks/test-sync-with-main.sh ran 'git fetch -q origin' against a fixture remote git@example.invalid:/gm-own-remote.git, and /usr/bin/ssh never returned (no ConnectTimeout, no BatchMode), holding the tier until the session killed the ssh. Every hook suite runs git with GIT_SSH_COMMAND='ssh -o BatchMode=yes -o ConnectTimeout=5' (set once in hookrun.sh), and no fixture may name a remote that reaches the network; red-first with an unreachable ssh remote that must fail within seconds
      research: rendering
- [ ] T11 [blocking] [bugfix] tests/hooks/test-sync-with-main.sh's new-layout fixture (line 893, from 463 T071 4ab5accb12) points origin at ssh://git@example.invalid/gm-own-remote.git and then runs sync-in, whose git fetch runs a real ssh with no BatchMode or ConnectTimeout: on 2026-12-01 it hung 18+ min in the correctness tier's check-557 bisect (ssh pid in state R, killed by the session at 21:3xZ), the same hang the round arbiter ruled on for 463 T069; 469 T10's BatchMode/ConnectTimeout must reach this fixture's fetch too (or the fixture must name a missing local path), with its own test that the suite ends within its bound
      research: rendering
- [ ] T12 [bugfix] 469 T10's test-parts.2.sh check 'an unreachable ssh remote fails within 10 s' depends on the network and is red in the correctness tier (check-557, check-557-p16: 3 logs in .git/l7r-hooks-failed/20261201T20*parts.sh.2*), though 192.0.2.1 fails in 5 s from a shell; give hookrun.sh's suites an ssh that fails at once (as 469 T11 did in test-sync-with-main.sh) and test that hermetically, not BatchMode/ConnectTimeout against a real host
      research: rendering
- [ ] T13 [bugfix] the_capped_round_cause (rust/gate/crates/arbiter/src/arbiter/bundle/sections/tests.rs:129) fails under the coverage run in 2 of 3 runs and passes under the plain test run (r113, 2026-12-01); it hides arbiter home.rs:179's coverage
      research: rendering
