# Feature 463 - the migration's record

Begun by step 1 (unit U1, task T001); each later step appends its section before it lands (plan, "Project Structure"). Every
figure carries its date and method. Step 1 was taken in the pool tree `/diagram/.clones/diagram-backlog-b1`, detached at
`develop`'s tip `03fb2111d8` (its HEAD unedited while the baselines ran), on 2026-12-01.

## Step 1 - the baseline and the inventory

### The precondition (FR-008, SC-006)

A hand-in has passed `staging`, `develop` and `main`: the hand-in `7409c9b13b` (358 T08 T15) was the correctness tier's snapshot
`check-479` at 12:06:56Z, its run green (`code` 0) at 12:07:43Z and `develop` moved at 12:07:44Z; the lane's batch `lane-66`
(mode `snapshot`) opened at 12:18:39Z and landed it on `main` at 13:17:15Z, 2 runs, 1.8 minutes (observed 2026-12-01, method:
the rows `snapshot`, `run`, `moved`, `batch` and `landed` of `/diagram/.clones/diagram-backlog/.git/l7r-lane/lane.jsonl` naming
`7409c9b13b`, `check-479` and `lane-66`; and `git merge-base --is-ancestor 7409c9b13b origin/main` true in the clone).

### The XIII baselines

Taken in the pool tree above, a detached worktree of the clone, at `03fb2111d8` with no tracked file edited (this record, the one
new file, untracked while they ran), 2026-12-01 15:09Z to 15:25Z, the machine at load 29 to 36 (T001's builder's reading; its
method is recorded neither here nor in the builder's report) on 22 cores (observed 2026-12-01, method: `nproc`):

- `make rust-test`: exit 0, "test clean on 35 crate(s)"; 34 `test result` lines, 6,001 passed, 0 failed, 0 ignored
  (`rust/guard/shared` 786, `rust/mode_a` 362, ...); about 11 minutes, part of it waiting on a build slot (observed 2026-12-01,
  method: the run's log summed by `grep -oE 'test result: ok\. [0-9]+ passed; [0-9]+ failed; [0-9]+ ignored'`, and its
  start and end times).
- `make hooks-test HOOKS_ALL=1`: exit 0, "66 guard suites green, 0 unchanged since they last went green"; 417 guard
  wordings each reviewed or baselined; the slowest suites `sync-with-main.sh` 126.3 s, `entry-gate.sh` 92.6 s,
  `l7r-gate.sh.2` 90.1 s; about 5 minutes (observed 2026-12-01, method: the run's summary lines). The suites print no case
  counts, so the suite count is the baseline each later step is held to.

### FR-004's four commands, re-run

Each run at the top of the tree above, at `03fb2111d8`, exactly as the plan's "FR-004's list" writes it (observed 2026-12-01,
method: the command, `| wc -l`; each list compared with the same command run against `1f2cc74959`, the plan's commit, by `diff`):

| command | at `1f2cc74959` (the plan) | at `03fb2111d8` (step 1) | the difference |
|---|---|---|---|
| the wide census | 681 | 681 | none |
| the narrow census | 437 | 438 | `rust/gate/crates/lane/src/lane.rs` added |
| the code files | 147 | 148 | `rust/gate/crates/lane/src/lane.rs` added |
| the git calls | 85 | 84 | `rust/gate/crates/lane/src/lane.rs` gone |

The one file that moved is `lane/src/lane.rs`: 468 T09 (`c21c8157f3`) made its `common_dir` call `runner::clone_of::of` (T28's
file) in place of its own `git rev-parse --git-common-dir`, so it left the git calls and, by the name `clone_of`, entered the
narrow census and the code files (observed 2026-12-01, method: `git grep -n` of the code-file pattern in that file - its lines
182, 186 and 188 - and `git log -3` of it).

**Every hit in no unit, with its unit or its reason.** Of the 148 code files, 147 are a unit's file of steps 2 to 4 (the parse
of the plan's unit lines G1 to G8, H1 to H15, T1 to T28 and S1 to S6, observed 2026-12-01, method: a script over `plan.md`'s
step 2 to 4 bullets, each file compared with the list). The one in no unit:

- `rust/gate/crates/lane/src/lane.rs` - **no unit; its reason is the plan's first reason for the git calls**, kept: it reads an
  entry of the git common directory itself, never the directory's parent. `common_dir` returns git's common directory (through
  `clone_of::of`, whose own derivation T28 moves), and `clone_or` hands that directory, unchanged, to the lane's verbs as their
  home (`l7r-lane/` under it); it takes no `.parent()` (observed 2026-12-01, method: `grep -n 'parent()'` over the file, no
  hit, and its lines 32, 187 to 197 and 247 read). In both shapes the answer is the shared common directory, the clone's `.git`
  today and `/diagram/.git` after step 8. So no unit of steps 2 to 4 gains a file, and the plan's step lists stand unedited; its
  "FR-004's list" counted `lane.rs` among the 47 git calls, restated by T39 to this record's counts (84 git calls, 46 with a
  reason, 37 in a unit, 1 a document; 148 code files, `lane.rs` the one in no unit, its reason kept).

Of the 84 git-call files, 37 are a unit's file, `scripts/container/builder-report-format.md` is step 10's (D11), and the other
46 are each named in the plan's two reasons, all found (observed 2026-12-01, method: each git-call file not in a unit matched
against the paths the plan's reason bullets name; none unmatched). The narrow census's 438 and the wide census's 681 are the
documents' and the tests' as well as the code's: their code is the 148 above; their documents are classed below; their tests
are recounted by unit below.

**The tests, recounted by unit.** 252 test and fixture files hold the old shape (observed 2026-12-01, method: the code-file
pattern over `rust/**/*.rs`, `scripts/**`, `Makefile` and `tests/**`, keeping only the paths the code-file command's test filter
drops, `| sort -u | wc -l`; the plan's "about 230" was the Rust and script paths alone). Each is given the unit of the file it
tests (a `tests.rs`, `tests/` or `_tests.rs` beside a unit's file, a `tests/hooks/test-<guard>.sh` by its guard's file), 177 of
them (method: a script walking each test path up to the nearest unit's file):

G1 2, G3 5, G4 2, G5 5, G6 3, G7 3, G8 4, H1 4, H2 3, H3 4, H4 4, H5 2, H6 4, H7 7, H8 3, H9 5, H10 5, H11 4, H12 4, H13 4, H14
4, H15 2, S2 1, S3 2, S4 1, T1 1, T2 1, T3 2, T4 2, T6 1, T7 10, T8 8, T9 7, T10 11, T12 2, T13 2, T14 2, T15 5, T16 7, T18 4,
T19 2, T20 2, T21 2, T22 2, T23 6, T24 4, T25 1, T26 2, T27 1, T28 3.

Each goes with its unit's step-11 twin (R-G1 to R-S6). The other 75 test files test no unit's file; each, by the tokens it
holds (method: `git grep -h -o` of the pattern in each, grouped):

- **44 build a scratch world's own `.git` or a linked worktree of it** (`join(".git")` or "linked worktree" alone): a scratch
  repository's directory, the same in both shapes; no unit.
- **19 hold an old-shape path as a string**: 13 Rust suites (`archive/src/manifest`, `author/src/trial`,
  `cohort/src/speckit_todo`, `downloads/src/record/downloads`, `measure/src/measure/guard_log`, `owed/src/record/owed`,
  `uncited/src/testkit.rs`, `shared/src/guards/house_style_hooks`, `arbiter/src/arbiter/tests/home.rs`,
  `archive/src/testkit.rs`, `bundle/src/record/helpers`, `lane/src/attribute/tests.rs`,
  `guard/src/guards/make_only_hooks/tests.rs`), each a path the code under test takes as its argument, no unit; and 6 files of
  `tests/` (`test-claims-file-hooks.sh`, `test-gate-hooks.sh`, `test-make-only-hooks.sh`, the 3 `tests/tooling/fixtures/brief_load/`
  files): step 11's R-X units, recounted there.
- **6 make or read a done ref** (`refs/l7r/done`): `lane/src/hold/tests.rs`, `lane/src/lane/tests.rs`, `lane/src/wake/tests.rs`,
  `task/src/tick/refusal/tests.rs`, `task/src/builder_brief/tests.rs`, `shared/src/lane_hold/tests.rs` - step 9's (D5): done
  refs stay read while any stands, so they hold until step 11.
- **2 name the clone in a doc comment of a dated measurement** (`plan/src/plan/tests/parse.rs`, `plan/tests/shared.rs`):
  history, kept.
- **4 are dated records of past sessions** (`tests/hooks/fixtures/bash-parse-corpus-2026-09.json`,
  `command-window-2026-09-13.json`, `guard-refusals-2026-09.json`, `main-tree-refusals-2026-09.json`): history, kept, as step
  11 says.

Step 11's own count stands: the code-file pattern finds 27 suites in `tests/hooks/*.sh`, 3 files in `tests/tooling` and 4 in
`tests/hooks/fixtures/` (observed 2026-12-01, method: `git grep -l` of the pattern over each, `| wc -l`); 22 of the 27 suites
are also a unit's guard suite above, and 5 are no unit's (`test-claims-file-hooks.sh`, `test-gate-hooks.sh`,
`test-make-only-hooks.sh`, `test-parts.3.sh`, `test-review-gate.sh`).

### The inventory (FR-007)

**The clone's git directory**, `/diagram/.clones/diagram-backlog/.git`: 316 entries, 35 of them with a namesake in
`/diagram/.git` (13 git's own, 22 the tools'), and 3 of `/diagram/.git`'s with none in the clone (`branches`, `filter-repo`,
`sync-with-main.lock`) (observed 2026-12-01 about 15:10Z, method: `ls` of each, `comm` of the two, `du -sk` per entry, the
newest file's mtime under each entry). Each entry's rule, by the plan's three ("FR-007's four places"): a file written in the
last 2 days is live; an older one is live where code names it (method: `git grep -l -F <entry>` over `rust`, `scripts` and the
`Makefile`, tests left out), else dead. GUESS: the 2-day line, a knob step 8 may move; an entry it misclasses as dead stays in
the parked clone, read back by step 8's restore.

- **git's own - stays; its refs carried by place 4, its worktrees by place 2** (14, 347 MB): `COMMIT_EDITMSG`, `FETCH_HEAD`,
  `HEAD`, `ORIG_HEAD`, `config`, `description`, `hooks/`, `index`, `info/`, `logs/`, `objects/`, `packed-refs`, `refs/`,
  `worktrees/` (the first thirteen with namesakes).
- **place 1, the lane's log - copied, rows and SHA-256 equal, the old renamed `l7r-lane.moved-463`** (1, 17 MB): `l7r-lane/`
  (`lane.jsonl` 3,602 rows, `repairs.jsonl` 108, `findings.jsonl` 184, `attempts/` 787 files, `reviews/`, `read-mark`,
  `backup-push.json` and four locks; observed 2026-12-01, method: `wc -l`, `ls | wc -l`).
- **place 2, the pool - the registry rewritten for `/diagram/.worktrees` at step 8** (1): `builder-pool.json` (8 trees: b1 to
  b3, t269 to t271 held by tasks; `-land` and `-check` reserved; observed 2026-12-01, method: `cat`).
- **append-only, both copies written - merged** (2, 252 MB): `l7r-events/`, `tool-usage.jsonl` (each newest today in both).
- **append-only, the clone's copy live and `/diagram`'s dead - merged, the clone's rows appended** (3, 17 MB):
  `check-passes.jsonl`, `check-replies/`, `l7r-said/` (`/diagram`'s newest 5.0, 6.7 and 8.2 days old).
- **append-only, the clone's only - moved in** (21, 57 MB): `builder-pool.log`, `l7r-events-dispatches/`, `l7r-handoffs/`,
  `l7r-hooks-failed/`, `l7r-owed.jsonl`, `l7r-promises.jsonl`, `l7r-records/`, `l7r-reports/`, `sync-done.log`,
  `task-starts.jsonl`, `tooling-state.log`; and, written rarely but named by code, `dropped-dispatches.jsonl`,
  `l7r-guard-permits.jsonl`, `land-cohort.log`, `land-fresh.log`, `land-tooling-steps.jsonl`, `land-tooling.jsonl`,
  `land-tooling.log`, `set-downs.jsonl`, `tool-build.log`, `verify-gate.log`.
- **state, written by the clone, with a namesake - moved in, `/diagram`'s renamed `<name>.pre-463` and kept** (13, 52 MB):
  `arbiter-owed.json`, `checkpoint-admitted`, `checks-open.json`, `escalation-state.json`, `gate-green-hooks`, `hooks-test/`,
  `l7r-agent-prompts/`, `pairing-state.json`, `semantic-id-cache-2.json`; and, written rarely but named by code,
  `finished-run.seen`, `gate-phases`, `gate-stats-start.json`, `pairing-key`.
- **state, the clone's only - moved in** (40, 484 MB): `arbiter-fix-landing.json`, `claims-in-flight/`, `gate-green-browser`,
  `gate-green-diagram`, `gate-green-page`, `glyph-clock.json`, `idle-listed/`, `l7r-builders-auto.json`, `l7r-census/`,
  `l7r-coordinator-permit.json`, `l7r-lists/`, `push-gates/`, `review-round/`, `review-rounds.json`, `review-snapshot/`,
  `rust-checks/`, `sync-with-main.stamp`, `task-ids.txt`, `task-marks/`, `tooling-state.git/`,
  `work-budget-review/`; and, written rarely but named by code, `approach-owed.json`, `claims-page-blobs.json`,
  `closing-checks/`, `gate-baseline/`, `gate-failures`, `gate-preflight-red`, `gate-tree.json`,
  `last-gate`, `last-run-record`, `modal-batches.json`, `page-sessions/`, `plan-index/`, `plan-seen/`,
  `quote-verbatim/`, `record-checks/`, `review-dispositions/`, `review-trees/`, `review-verdicts/`, `rust-tests/`.
- **per-tree state, the clone's only - moved to the coordinator's OWN git directory, `/diagram/.git/worktrees/coordinator/`**
  (3): `claims-searched.json` - its reader, `silent::kept_at`, asks `layout::own_git_dir` of the tree, never the common
  directory, since its keys are claims every tree shares (463 T82); `maps-state.json` and `verification-state.json` - their
  readers, `pool/src/maps.rs` and `tree/src/state.rs` `state_file`, ask the same, since each is a tree's own last run (a
  builder's `make maps` would set the coordinator's scope, a builder's green gate vouch for the coordinator's content; moved
  into `/diagram/.git`, the coordinator's first `make maps` would run reference-first and its last green gate be forgotten,
  once each: 463 T91). The destination is `own_git_dir` of the registry's coordinator tree, `Layout::home_of`'s answer for
  every `layout::TREE_RECORDS` name.
- **the tooling-state branch - carried at step 8, after `tooling-state.git/` is moved in and the registry names the coordinator's
  tree** (463 T87): in the new layout `scripts/state-sync.sh` pushes the branch `coordinator` (the basename of `l7r-gate layout
  coordinator`), not `diagram` (the checkout's directory, a session name the root CLAUDE.md forbids). Before the first push from
  the new layout, start it at the clone's branch in the moved mirror: `git --git-dir=/diagram/.git/tooling-state.git branch
  coordinator diagram-backlog` (refused where `coordinator` already stands). The first push then commits on top of it and
  creates the remote's `coordinator` with the clone's whole history beneath, a fast-forward. Where the remote's `coordinator`
  already stands (a push ran before the carry), that push is refused, fetches the branch, merges both and pushes a merge commit
  (state-sync.sh's own path). Never a force push or a rewrite. The old branch `diagram-backlog` stays as it stood, readable by
  `make state-restore FROM=diagram-backlog`. Pinned by `tests/hooks/test-state-sync.sh` case 19. Step 10's
  `dev/audits/tooling-state.md` says so (its "a branch a clone" line and `FROM=<clone>`).
- **the shared tools' `on` - moved by step 8's cutover, through its parked-pending marker** (463 T147): `~/.cache/l7r-tools/on`
  names the clone the account's one build of develop comes from (464 T62, `scripts/hooks/lib/tool-source.sh`). The marker the
  cutover writes in the clone's `.git` releases the clone's hold, so the coordinator's first gate call takes `on` (`tools_holds`:
  a parked clone, or one whose registry names no coordinator, never holds it against the registry's switch home); until a build of
  the new layout's develop passes, every tree runs its own tools (`tools_use`, the good build's `clone` stamp), never a build
  from before the cutover, which knows no new layout. Before T147 `on` stayed on the parked clone for ~11 h (2026-12-02 19:50Z to
  2026-12-03 06:38Z) and was moved by hand. Step 8's rollback does not move it back (the coordinator's tree still stands and
  holds it): there `on` is moved aside by hand, as on 2026-12-03.
- **a cache - not moved, rebuilt on first use** (1, 84 MB): `l7r-cache/` (a namesake in `/diagram/.git`).
- **a credential - set per worktree by S4, never copied into a tracked file** (1): `github-credentials`. None of step 4's
  scripts writes it, and `/diagram/.git` has none today (observed 2026-12-01, method: `test -f`; the clone's and its pool trees'
  stand, mode 600). **Step 8's cutover puts it there** (463 T86), before the first push from the new layout: `install -m 600
  /diagram/.clones/diagram-backlog/.git/github-credentials /diagram/.git/github-credentials` where the clone has a non-empty one
  and `/diagram/.git` none (`test -s` and `test -f`, its text never read, printed or logged; never `git add`ed - `.git` is
  untracked). From there every tree finds it: `scripts/git-askpass-token.sh`, with no `GITHUB_TOKEN`, answers from the tree's own
  git directory's file, else from `$(l7r-gate.sh layout common)/github-credentials` (T86); the pool's trees made at step 8 get
  their copy from `builder_tree/credentials.rs`, which reads the common directory. Not moved before step 8.
- **a lock or pid - not moved; its writer makes it anew** (21): `arbiter-owed.json.lock`, `checks-open.lock`, `gate.lock`,
  `l7r-refresh.lock`, `l7r-sampler.pid`, `land-alone.lock`, `land-fresh.lock`, `review-tree.lock`, `tooling-state.lock`, and 12
  `task-add-<feature>.lock`.
- **dead - left, parked with the clone at step 12** (195, 19 MB): 183 logs - 58 `verify-gate-<epoch>.log`, 18
  `t<n>-land.log`, 11 `cohort*.log`, 10 `merge-*.log`, 8 `verify6*`/`verify7*`, 8 `quick-*.log`, 7 `done-*.log`, 6
  `land-tooling<n>.log`, 4 `gate-t01*.log` and 53 others, each of a dated session run, the newest 2.1 days old - and 12 states:
  `ci-verdict`, `lost-found/`, `perf-ab/`, `probe-baselines/`, `quick-pool-stamp`, `semantic-dumps/`, `semantic-id-cache.json`
  (a namesake, 44 days old there), `t241-parked-note.patch`, `t241-parked.patch`, `t259-bundle.patch`, `t31-parked/`,
  `t31-parked2/` (the last two, and `t122-land.log`, named only as examples in the disk audit's code).
- **classed since, and the cutover's ground** (463 T130, 2026-12-02): `l7r-spec-cycle/` (the spec-cycle agent's replies) and
  `l7r-static-failed/` (`static-run.sh`'s kept failure logs) moved in; `l7r-filing/` (`task_add/in_flight.rs`'s marks of a filing
  in flight) left, as a lock is; any other `.log` left as the dead bucket's dated session logs. The cutover refuses while an entry
  in no class was written since this inventory (2026-12-01T15:10Z), naming it (`builder_tree/layout/cutover/unclassed.rs`); one
  in no class and unwritten since is this inventory's dead (`stray-l7r-guard-permits.jsonl`, 2026-11-21, read by nothing).

**The hand-ins in flight** (place 4): 23 refs under `refs/l7r` - 12 `done`, 5 `base`, 2 `fixup-ended`, 1 each `batch`,
`hand-in`, `held`, `kept` - and the branches `staging` `691d6d7d45`, `develop` `456b4ef356`, `main` `c5e9c576da` (observed
2026-12-01 about 15:15Z, method: `git for-each-ref refs/l7r refs/heads` in the clone; the plan's 11 done refs were the same
day's earlier count).

**The pool's trees** (place 2): 10 worktrees of the clone - the clone, `-b1` to `-b3`, `-t269` to `-t271`, `-check`, `-land`,
and `-review` (`eee909ad1d`, last written 2026-11-25, in no registry entry: a review tree, step 12 parks it with the rest)
(observed 2026-12-01, method: `git worktree list`, the registry).

**`/diagram/.clones/`'s own entries** (observed 2026-12-01, method: `ls -la`, `du -sh`, and `git grep -l -F <entry>` over `rust`,
`scripts`, `Makefile` and `.claude` for its readers). Each moves to `/diagram/.worktrees/` in the step that moves its last
reader (D1), else stays with `.clones/` until step 12:

- `.render-sync.log` (720 KB), `.render-sync.running`, `.render-sync.status` - read by `sync-with-main.sh` (S3) and
  `measure/maps_moved.rs` (T15): moved with S3's render-sync step; live (written 10:10 that day).
- `.session-clones/` (5.3 MB, 2,869 claim files) - the claim map, read by `shared/session.rs` (G1), `tree/verdict.rs` (G3),
  `event_log_hooks.rs` (G5), `clone_sync_hooks.rs` (H2), `pages/runner/work.rs` (T18): kept until R0 (step 11) deletes the
  routing, then parked; D3 reads the registry first.
- `.sync.lock` - read by `sync-with-main.sh` (S3) and `land/backup.rs` (in no unit: it reads the common directory's entries);
  moved with S3.
- `.tools/` (15 MB; session scripts and briefs, newest 2026-09-29) - named by `measure/fix_yield.rs`, `tool_yield.rs`,
  `record/sources.rs`, `research/tools/memo.rs`, `task/builder_tree/park.rs`: moved with the last of those; a record, kept.
- `.ritual.lock` (2026-08-25) - read by nothing: dead, left.
- `RESEARCH-CLAIMS.md` (196 KB) and its `.lock` (an empty `flock` file) - read by `pages/research_claims.rs` (T18) and
  `reviews/ledger_passes/trace.rs` (T21), both through `l7r_shared::layout::claims_sheet` since 463 T92 (the `Makefile` only
  named it in a usage example, gone with T92): **moved by step 8's switch, not with T18** (463 T102). The resolver answers
  `/diagram/.worktrees/RESEARCH-CLAIMS.md` for every tree of `/diagram/.git` the moment that registry names the coordinator's
  tree (`Layout::shape`), so the sheet must stand there before that write and take no line in the old place after its copy:
  unmoved, it reads as empty and every live claim is gone at once. One item of step 8's carry list (463 T99, beside the
  tooling-state carry, the credential install and the origin check), run inside the cutover's pause, by ONE command from the
  clone (no `L7R_CLAIMS_SHEET`, so it resolves the old sheet) - the claims-file guard refuses any hand copy or move of the
  sheet, with no escape, so this is the only way (463 T104):
  `make research-claims-move TO=/diagram/.worktrees THEN="<place 2's registry write, its coordinator entry>"`
  (`l7r-gate research-claims move`, `pages/research_claims/moving.rs`). It runs, in this order:
  1. Hold the old lock, waiting at most 2 s (`HOLD_WAIT_S`): still held, a claim is mid-write and the move refuses (rerun
     once it is free); a last line with no newline (an append cut off) refuses too. Steps 2 and 3 run inside the hold, so a
     claim that slipped the pause waits instead of landing in the old sheet after the copy.
  2. Copy: the directory made, the sheet written to `/diagram/.worktrees/RESEARCH-CLAIMS.md.moving`, synced and renamed onto
     `RESEARCH-CLAIMS.md` (one rename, so no reader sees a part-written sheet), an empty `RESEARCH-CLAIMS.md.lock` made beside
     it, and the copy read back and compared byte for byte; a difference raises before the switch runs. A copy already there
     that differs is refused (it may hold claims made at the new place); an equal one is reused.
  3. Switch: `THEN`, run by `sh -c` still inside the hold. From here every tree reads the new sheet, whose bytes equal the
     old. A writer that waited on the old lock gets it only after step 4, so its append fails on the sealed sheet; rerun, it
     resolves the new one. A failed switch refuses with the old sheet live and unsealed and the equal copy left in place:
     fix it and rerun.
  4. Seal: the old sheet made read-only (`a-w`), then the lock released. It stays until step 12 parks `.clones/`: the
     parked clone (its own common directory, the Clone shape) and a path in no repository (`claims_sheet`'s fallback) still
     resolve to it, and a write there now fails loudly instead of landing in a sheet no tree reads. A rerun over a sealed
     sheet and an equal copy says it is already moved.
  5. Check, from the coordinator's tree: `make research-claims Q="<questions with live claims>"` names the claims it named from
     the clone before step 1.

  The live claims' owner (463 T105, decided 2026-12-02): a claim's owner is its tree's directory name, so after the switch the
  coordinator claims as `coordinator` while the clone's live claims would stay `diagram-backlog`'s and refuse it as another
  session's. The move changes their owner itself: `REOWN=diagram-backlog=coordinator` on `make research-claims-move` writes, under
  the same hold and before the copy, one release line (`released by diagram-backlog: reowned to coordinator at the claims sheet's
  move`) and one reclaim line (`coordinator`, the same feature, questions and status) for each (feature, status) of the clone's
  live claims, so both sheets carry them and the coordinator holds them from its first claim. Chosen over an owner map in the
  claim path (`diagram-backlog` read as `coordinator`): the sheet records the change itself, no reader needs a rule, and no alias
  outlives the parked clone. A rerun writes nothing (no live claim of `diagram-backlog` is left); a copy that a failed switch
  left equal to the sheet before the lines is replaced. Pinned by `research_claims/moving/tests.rs`'s two `a_reown_` tests.
- `RESEARCH-PEER-CHECKS.log` (32 KB, 2026-09-29) - read by nothing: dead, left.

**Every cache's size** (`~/.cache/l7r-cargo-target/`, observed 2026-12-01 about 15:15Z, method: `du -s --block-size=1G` per
directory): `diagram-backlog-t269` 21 GB, `-t270` 17, `-b1` 15, `-land` 15, `-t271` 15, `-check` 13, `-b3` 12, `-b2` 10,
`diagram-backlog` 4, `diagram` 3, `wt` 3, `wt64` 2, `dev-tip` 1, `diagram-backlog-land-tooling` 1, `diagram-backlog-tooling`
1, `wt66` 1: 134 GB in all. Seven (`diagram`, `wt`, `wt64`, `wt66`, `dev-tip`, the two `-tooling`) are no tree of the pool's;
the sweep's dead-tree rule takes them. The clone's own cache is 4 GB against 104 GB on 2026-11-27 (461 plan D1).

**The disk**: 199 GB free of 461 GB (55% used) on `/diagram`'s volume, the same device as `/` (observed 2026-12-01, method:
`df -h /diagram /home/agent/.cache`).

**The census documents, each classed** (the 60 files of the wide census that are neither code, test, fixture nor setting,
observed 2026-12-01, method: the wide census's list less `.rs`, `.sh`, the `Makefile`, test and fixture paths and the settings
files; each hit line read by field):

- **Current** - restated by step 10: `CLAUDE.md`; `docs/` `container.md`, `diff-run.md`, `efficiency-tooling.md`, `guards.md`,
  `iteration-loop.md`, `make-targets.html`, `process-decisions.md`, `research-doctrine.md`, `reviews.md`, `session-clones.md`,
  `spec-kit-and-reviews.md`, `records/perf-log.md` (its `<utc>-<label>-<clone>` file name rule); `l7r/diagram/CLAUDE.md`,
  `rust/gate/CLAUDE.md`, `rust/guard/CLAUDE.md`, `scripts/CLAUDE.md`; `scripts/container/` `builder-brief.md`,
  `builder-report-format.md`, `page-session-rules.md`; `.claude/agents/` (8) and `.claude/skills/speckit-specify/SKILL.md`;
  `.specify/memory/constitution.md`; `dev/` `cache.md`, `loop.md`; and the audits whose rule names the clone or a done ref -
  `dev/audits/builder-done.md` (falsifier, cost), `hand-in-base.md` (for, covers), `plan-review-merge-driver.md` (for),
  `tooling-state.md` (`FROM=<clone>`; the branch is `coordinator` in the new layout, the clone's carried onto it at
  step 8, 463 T87), `unfinished-carry-over.md`.
- **Current, right in both shapes** - their hits are `$(git rev-parse --git-common-dir)/...` commands or the name
  `sync-with-main.sh`, which stays: `dev/audits/backup-push.md`, `builder-count-auto.md`, `hand-in-tries.md`,
  `lane-end-carry-tries.md`, `spawn-tries.md`, `started-task-mark-per-tree.md`, `take-main-tries.md`; no unit.
- **History** - kept, each hit a dated measurement or a record: `dev/audits/` `build-slot.md`, `builder-count.md`,
  `builder-prewarm.md`, `compile-noop-threshold.md`, `declined-build-levers.md`, `declined-shallow-clones.md` (declined
  options, kept with their numbers), `disk-budget.md`, `landing-first-pass-push-table.md`, `memory-sampler.md` (its command
  line names `make sampler`, which stays), `review-tree.md`, `task-progress.md`, `under-load.md`; `dev/review-ledger.md` (338
  hit rows, each a dated pass), `dev/timings.md` (`/diagram/.clones/aws`, a dated run), `dev/gate.md` (a past bug's account);
  `docs/gm-rulings.md` (a ruling's words). So step 10's D13 restates `dev/review-ledger.md` and `dev/timings.md` only where a
  row's text is not a dated record, and takes no `docs/gm-rulings.md`; D14 onward takes the 5 current audits (two units).

### The other clones (D8)

- **`/diagram/.clones/diagram-research`** - clean (`git status --porcelain` empty; 53 ignored files, pool renders and caches),
  on `main` at `6514ef010a` (2026-11-25 00:33, "454: C4 handoff correction to S4's lines"), no stash, no other local ref. Its
  `origin/main` was fetched today (`FETCH_HEAD` 2026-12-01 10:06 local, by the escalation check). 34 commits are on no ref of
  `origin` (`main`, `develop`, `staging` and each `backup/*`: `git rev-list --count <ref>..HEAD` 34 or more for every one): 30
  non-merge commits, 2026-11-24 21:10 to 2026-11-25 00:33, and 4 merges of `main` into the clone (sync-ins). `git cherry
  origin/main HEAD` marks all 30 `+` and none `-`, and none of their 30 subjects is on `main` since 2026-11-20; together they
  change 97 files, +1,952 -20 lines (research archive 26, `l7r/diagram` 25, research sources 23, research questions 13, spec 454
  6) (observed 2026-12-01, method: those commands in that clone). The escalation check's "4 already on main under other ids"
  were the 4 merges, which `git cherry` does not list; **the 30 non-merge commits are found nowhere else**. Finding: work found
  nowhere else. It was drafted as a question for the GM (Open questions, Q1); the escalation check of 2026-12-01 cut it as not
  his (the record silent on where such work is kept, and a route that loses nothing open), and the session told him so. **The
  session's route, the algorithmically easier one** (the rule of the GM 2026-10-25: where the record is silent, take the easier
  route and say which): keep them on a named ref, `archive/diagram-research` at `6514ef010a` (its 34 commits since `2ec64a1e48`,
  the merge base), pushed to `origin` before that clone is parked (step 12; T37, held by its queue line until step 10's T177
  to T179 landed, steps 12 and 13 running before step 11 since 2026-12-05). Its cost: one more branch on `origin`, carrying 97
  files' changes no tree checks out. Priced against it: parking the clone unpushed loses the 30 commits with the clone;
  carrying them onto `main` is an engine-code landing (25 files of `l7r/diagram`) through the gate, a feature of its own, which
  the push leaves open to a later choice. **Pushed 2026-12-05 (T37)**: the row of the archive table below.
- **The archive pushes of 2026-12-05 (T37, T187)** - each a new branch on `origin`, pushed unforced from the clone that holds
  the commit (`git -C <clone> push origin <sha>:refs/heads/archive/<name>`), then fetched into `/diagram` as
  `refs/remotes/origin/archive/*` alone, the remote-tracking refs `make layout-check STEP=park` reads for `origin` (park.rs, its
  module doc). The research clone's git directory holds no `github-credentials` file, so its push read `/diagram/.git`'s through
  a get-only helper given on the command line; nothing was written into either clone but the remote-tracking refs its own push
  sets. The stashes were pushed as their stash commits, each carrying its index commit and base as parents (none has an
  untracked-files parent), so `git stash apply <sha>` restores each from the branch; the clone's stash list is untouched.

  | ref on `origin` | commit | what it holds |
  |---|---|---|
  | `archive/diagram-research` | `6514ef010a` | `/diagram/.clones/diagram-research`'s `main`: the 30 non-merge commits found nowhere else and 4 sync-in merges, above (T37) |
  | `archive/diagram-backlog-b3a5937115` | `b3a5937115` | `refs/l7r/done/470-T59` of `/diagram/.clones/diagram-backlog`: 470 T59's build half, 2026-12-02 ("make coordinator-handover and the handover-at Stop rule"), superseded on `main` by `a9104c663a` (T187) |
  | `archive/diagram-backlog-5a0d9118fa` | `5a0d9118fa` | that clone's `stash@{0}` (`refs/stash`), 2026-11-23: "T184/T193 uncommitted 451 plan edits" (T187) |
  | `archive/diagram-backlog-eee909ad1d` | `eee909ad1d` | the HEAD of `/diagram/.clones/diagram-backlog-review`, 2026-11-25: the old review tree's gate run record (green) (T187) |
  | `archive/diagram-backlog-b095056a7c` | `b095056a7c` | that clone's `stash@{1}`, 2026-11-03: "T26 the field clipped to the reeds' reach - measured worse (948 against 919 at 40), kept for the record" (T187) |
  | `archive/diagram-backlog-f3890e9148` | `f3890e9148` | that clone's `stash@{2}`, 2026-10-28: "405 amendment 12 (moot if 405 closes)" (T187) |

  After them `make layout-check STEP=park` stood 6 of 6, its last line "every commit of the clone and its old trees is
  reachable from a ref of /diagram (49 tips)"; before them, 5 of 6, three tips unreached (`b3a5937115`, `5a0d9118fa`,
  `eee909ad1d`) (observed 2026-12-05, method: `make layout-check STEP=park` before and after, `git ls-remote origin
  'refs/heads/archive/*'`). The check counts `refs/stash` alone of the stash list, so `stash@{1}` and `stash@{2}` reached it
  only as the clone's own `refs/remotes/origin/archive/*` once pushed.
- **The check names only the cutover clone** (463 T190, from lane-199's tier review, f256): `make layout-check STEP=park`
  (`park.rs`) reads the clone the cutover moved out of, `diagram-backlog`, and lists every other clone of `.clones/` as "left
  standing", so its 6 of 6 above did not reach `diagram-research`, whose push T37's clause asked it to show reachable; the
  `ls-remote` above proves the push, not that clone's every tip. **Checked by hand instead, by the check's own method**: each
  tip - each ref (`git for-each-ref`), each stash entry (`git log -g refs/stash`) and the HEAD - of the clone, then `git -C
  /diagram rev-list --count <tip> --not --glob='refs/*'`, 0 for each, the object first found in `/diagram`
  (`git cat-file -e`). Both other clones stand clean (`git status --porcelain` empty), with no stash and no other worktree, and
  every tip reachable: `diagram-research` 11 of 11 (its `main` at `6514ef010a` through `/diagram`'s
  `refs/remotes/origin/archive/diagram-research`), `diagram-backlog-pages` 7 of 7 (observed 2026-12-05, from
  `/diagram/.worktrees/b1`, method: those commands). Step 12's unit V3 (T191) parks both by hand in its job (2)(c), no command
  parking a clone but the cutover's, and re-runs this check on each first.
- **`/diagram/.clones/diagram-backlog-pages`** - clean (71 ignored files, renders and caches), on `main` at `b6b6dc4a0`
  (2026-10-25 14:20), no stash, no other local ref. Its 19 commits not on its `backlog/main` (2026-10-25 12:59 to 14:20) are
  every one in the session clone's objects and an ancestor of its `origin/main` (observed 2026-12-01, method: `git cat-file -e`
  and `git merge-base --is-ancestor <commit> origin/main` in the session clone, 19 of 19). Finding: all its work is on `origin`;
  by D8 it is parked at step 12, its role moved to `/diagram/.worktrees/pages` (S5, S6, step 7).
- No queue clone (`<clone>-<n>`) stands (observed 2026-12-01, method: `ls -d /diagram/.clones/*/`: the session clone, its 10
  pool and role trees, the two clones above).

## Owed by steps 7 and 8 - the remote and the credential every tree pushes with (463 T88)

Written before either step's section, so the step that writes its tasks finds them; each is a line of that step's list.

**Step 8's precondition list gains: `/diagram`'s origin is GitHub over HTTPS.** In the new layout every tree is a worktree of
`/diagram`'s repository and reads its one config, so `sync-with-main.sh` and `land-tooling.sh` (which fetch, pull and push
`origin` by name, and read `refs/remotes/origin/*`) work from a tree only while that remote reaches GitHub. The check, run at the
cutover before the pause: `test "$(git -C /diagram ls-remote --get-url origin)" = https://github.com/EliAndrewC/diagram`. It
asks the URL after the `url.<base>.insteadOf` rewrites, so the GM's SSH remote passes in the container, whose environment
(`~/.claude/settings.json`) rewrites `ssh://git@github.com/` and `git@github.com:` to `https://github.com/`. Observed
2026-12-01 (method: `git -C /diagram remote get-url origin`, `ls-remote --get-url origin`, `config remote.origin.url`):
`https://github.com/EliAndrewC/diagram` all three, so the check passes today and nothing is set now. Where it fails, the cutover
stops there: a GitHub SSH form is the GM's own remote (his ruling of 2026-10-03, recorded at `ensure_github_origin` in
`sync-with-main.sh`: the mirror's origin is never re-pointed) and is named to him; any other URL (a local mirror path) is wrong
for every user, and the cutover sets `git -C /diagram remote set-url origin https://github.com/EliAndrewC/diagram`, says so, and
runs the check again. Not chosen: fetching and pushing by URL in the two scripts. Their dozen `origin` fetches, pulls and pushes (the backup's
`--prune` and `--force-with-lease` among them) would each need a refspec writing `refs/remotes/origin/*`, which the guards, the
lane and `refuse_unrelated_history` read; a fetch by URL with no refspec leaves those stale. The precondition is one line and changes no script.

**Step 7's tree-making gains: each tree it makes gets the credential file, mode 600.** A bare `git push` - the backup push, a
session's own - authenticates through the container's credential helper (`~/.claude/settings.json`, outside this repository), which
reads only `$(git rev-parse --absolute-git-dir)/github-credentials`: in a worktree `/diagram/.git/worktrees/<name>`, never the
common directory. `scripts/git-askpass-token.sh` falls back to the common directory's file (463 T86), but that serves only a push
made through `GIT_ASKPASS`, and `builder_tree/credentials.rs` copies from the common directory, which holds no file until step 8.
So step 7 copies it into every tree it makes (the coordinator's, the pool's, the role trees), from the one file standing then:

    src=/diagram/.clones/diagram-backlog/.git/github-credentials
    dst="$(git -C <tree> rev-parse --absolute-git-dir)/github-credentials"
    [ -s "$src" ] && [ ! -f "$dst" ] && install -m 600 "$src" "$dst"

Its text is never read, printed or logged, and a `.git` path is never `git add`ed. Tried 2026-12-01 on a scratch repository
with a dummy file: the worktree's `git credential fill` answered from the copy, mode 600. Changing the helper to read the common
directory too was not chosen: it is the user's own configuration, not this repository's. From step 8 on, `/diagram/.git` holds
the file (T86's line above) and the pool's own copy covers the trees made after.

## Step 7's trees - their expected cold builds and disk (D4; 463 T135)

Written before step 7's tasks (463 T030 stopped on its absence, 2026-12-02). A tree made at `/diagram/.worktrees/<role>` builds
into `~/.cache/l7r-cargo-target/<role>` (`scripts/gates/l7r-gate.sh` line 25, `TARGET` named by the tree's basename), so every
one starts cold. D4's two builds are the tool build and the guard's test build. Each figure below is observed 2026-12-02 unless
dated otherwise; the record, its commands and its outputs are `dev/measurements/2026-12-02/463-t135-d4-cold-trees/results.md`.
The cold-build sources, three trees made fresh since the caches were last emptied (the pool log's `make` rows and each cache's
`stat %w` birth times):

- the tool build cold: at most 3.3 min in `-b2` (cache born 2026-11-28 20:06:48Z, its first crate build 20:10:05Z), 3.7 min in
  `-b3` (20:40:01Z to 20:43:43Z) and 2.0 min in `-check` (2026-11-29 03:06:51Z to 03:08:48Z); T520 measured it alone at 94-98 s
  (`dev/measurements/2026-11-27/t520-cache-working-set/results.md`).
- the guard's test build cold: `-b2` 74.7 s for `lane` (31 units, the third-party ones) then 73.4 s for `shared`, 2.5 min; `-b3`
  66.5 s then 71.8 s, 2.3 min (the event logs' `build` phases, `first-builds.out`).
- a pre-warm of a crate family not yet built: 20 such phases since 2026-11-26, median 38 s, longest 83 s (`prewarm.out`); paid on
  first use, not counted in the lines below.

The disk is each cache's size now (`du -s --block-size=1M`, 2026-12-02 15:59Z, `du-trees.out`); a role with no cache standing is
a GUESS with its reason. One line a tree:

- `.worktrees/coordinator` - cold: 6 min (the tool build at most 2.0 to 3.7 min and the guard's test build 2.3 to 2.5 min, the fresh trees above; the clone's own cache was born 2026-11-28 13:20Z beside six others, so its interval is not a clean reading); disk 4 GB (the clone's cache, 3,900 MB: `tool` 2,244, `debug` 1,638).
- `.worktrees/b1` - cold: 6 min (the tool build at most 3.3 and 3.7 min, the guard's test build 2.5 and 2.3 min, in `-b2` and `-b3` made fresh 2026-11-28); disk 16 GB (the six pool trees' caches 10.0 to 17.2 GB, median 15.6: `-b1` 16,094 MB, `-b2` 16,205, `-b3` 9,999, `-t269` 17,182, `-t270` 14,278, `-t271` 15,016).
- `.worktrees/b2` - cold: 6 min (as `b1`: the pool's fresh trees `-b2` and `-b3`); disk 16 GB (the six pool trees' median, 15.6 GB).
- `.worktrees/b3` - cold: 6 min (as `b1`); disk 16 GB (the six pool trees' median, 15.6 GB).
- `.worktrees/b4` - cold: 6 min (as `b1`); disk 16 GB (the six pool trees' median, 15.6 GB).
- `.worktrees/b5` - cold: 6 min (as `b1`); disk 16 GB (the six pool trees' median, 15.6 GB).
- `.worktrees/b6` - cold: 6 min (as `b1`); disk 16 GB (the six pool trees' median, 15.6 GB).
- `.worktrees/check` - cold: 13 min (`-check` made fresh 2026-11-29 03:06:47Z: the tool build at most 2.0 min, then the correctness tier's first build of all 35 crates, 686 s summed, 11.4 min); disk 13 GB (`-check`'s cache, 13,263 MB: `debug` 10,046, `tool` 3,204).
- `.worktrees/land` - cold: 12 min (`-land`'s cache born 2026-11-28 13:29:54Z: the tool build at most 6.5 min, to its first lint at 13:36:23Z, while eight caches were born cold in that half hour; then the landing's first lint and coverage builds to 13:41:40Z, 5.3 min); disk 14 GB (`-land`'s cache, 14,205 MB: coverage 7,705, `debug` 3,810, `tool` 2,670).
- `.worktrees/review` - cold: 4 min, GUESS (a tool build alone, the fresh trees' 2.0 to 3.7 min: `-review` built nothing since 2026-11-25 09:51Z and its cache is gone, so its next work is taken to be the tool binary's, unmeasured); disk 3 GB, GUESS (a `tool` profile alone, 2,234 to 3,204 MB in the clone's, the mirror's and every pool and role tree's cache).
- `.worktrees/pages` - cold: 4 min, GUESS (a tool build alone, as `review`: no event row names `-pages` and it has no cache; its last commit 2026-10-25); disk 3 GB, GUESS (a `tool` profile alone, as `review`).

All eleven grown in full: about 133 GB, against 193 GB free on `/diagram`'s volume (`df`, 2026-12-02) while the old caches, 127 GB
in all, stand until the sweep's dead-tree rule takes them; step 7 warms only the two builds a tree, each only where the sweep's
disk floor still stands after it (D4).

**Measured at step 7 (463 T136, 2026-12-02 16:36Z to 17:36Z).** `make layout-move STEP=trees` made the eleven trees at
`origin/main` `454d97c622`, each FREE in `/diagram/.git/builder-pool.json`, and each got the credential file, mode 600 (11 of 11,
checked by `test -f` alone). Each was then warmed in turn, one build at a time, under load 20 to 61 on 22 cores: the tool build
(`l7r-gate` and `l7r-rust`) and the guard's test build (`make rust-test CRATE=rust/guard` with a name filter no test matches). The
disk floor stood for every build (171 GB free at the last), so no tree was left cold; four builds waited 15 s on the handout line.
The record, its commands and its outputs: `dev/measurements/2026-12-02/463-t136-step7-warm/results.md`. One line a tree, measured
against the expected line above:

- `.worktrees/coordinator` - the two builds 5.8 min (tool 3.3, guard 2.5) against 6; disk 1,752 MB against 4 GB.
- `.worktrees/b1` - 5.2 min (3.1, 2.1) against 6; 1,752 MB against 16 GB.
- `.worktrees/b2` - 6.0 min (3.3, 2.7) against 6; 1,752 MB against 16 GB.
- `.worktrees/b3` - 6.9 min (4.0, 2.8) against 6; 1,752 MB against 16 GB.
- `.worktrees/b4` - 5.4 min (2.8, 2.6) against 6; 1,752 MB against 16 GB.
- `.worktrees/b5` - 5.0 min (2.4, 2.6) against 6; 1,752 MB against 16 GB.
- `.worktrees/b6` - 4.1 min (2.7, 1.4) against 6; 1,752 MB against 16 GB.
- `.worktrees/check` - 4.3 min (2.4, 1.9) against 13; 1,752 MB against 13 GB. The 13 counts the correctness tier's first build of
  all 35 crates, which step 7 does not warm: paid at the role's first use.
- `.worktrees/land` - 5.1 min (2.5, 2.5) against 12; 1,752 MB against 14 GB. The 12 counts the landing's first lint and coverage
  builds, likewise paid at first use.
- `.worktrees/review` - 5.0 min (3.4, 1.6) against 4 (GUESS); 1,752 MB against 3 GB (GUESS).
- `.worktrees/pages` - 4.3 min (2.4, 1.9) against 4 (GUESS); 1,752 MB against 3 GB (GUESS).

All eleven: 57.0 minutes of builds and 19,272 MB of cache (`tool` 1,206 and `debug` 547 a tree). The minutes bear D4's lines out;
the disk is a tenth of them because D4's lines are the old caches grown over days of use (coverage, every crate's debug build),
while a tree warmed by the two builds holds only those: each grows toward its D4 figure as it is used, under the sweep's floor.

## Step 8's carry list, in its order (463 T99; written by 463 T031)

T99 asked for its items as one checklist here; each is carried into its task line, T139 or T140 (`tasks.md`, "Step 8"), and
stated in full in the entry above that it cites. The order is the drafter's, set by when each must stand:

1. **The origin check** (T88; "Owed by steps 7 and 8"), before the pause: T139's step (1). Observed 2026-12-02 ~17:50Z (method:
   `git -C /diagram ls-remote --get-url origin`): `https://github.com/EliAndrewC/diagram`, so it passes today.
2. **The claims sheet moved** (T104, T107; `.clones/`'s `RESEARCH-CLAIMS.md` entry), with the registry switch under one hold:
   T140's job (1)(a), `make research-claims-move TO=/diagram/.worktrees THEN="make layout-move STEP=cutover" REOWN=diagram-backlog=coordinator` from the clone. THEN
   is the whole cutover, not its registry write alone: `layout-move STEP=cutover` writes the registry as its own step 5, after the
   refs, the state and the coordinator's tree, and offers no command that writes only that entry - the drafter's choice, the
   route that needs no code (the other, a cutover step that moves the sheet itself, is a change to `cutover.rs`). Its cost: every
   claim write waits on the old sheet's lock for the cutover's length, inside the pause, where no builder runs. A cutover that
   fails refuses the switch: the old sheet stays live and unsealed, the copy left equal. The live claims' owner moved by the same command's `REOWN=diagram-backlog=coordinator` (T105).
3. **The credential installed into `/diagram/.git`** (T86; the common directory's `github-credentials` entry), before the first
   push from the new layout: T140's job (1)(b).
4. **The tooling-state branch carried** (T87; the tooling-state branch entry), after the move and before the first push: T140's
   job (1)(c), `git --git-dir=/diagram/.git/tooling-state.git branch coordinator diagram-backlog`.

The first push from the new layout is T140's job (2) at the earliest (`make lane-start` from the coordinator's tree), so items 3
and 4 stand before it.

## Step 8's cutover - what was moved and what it broke (463 T139, T140; 2026-12-02)

**The drain.** Handouts were paused 2026-12-02T19:42:44Z and unpaused 8 minutes later: 8 minutes with no new tree handed out. The
lane held ("the develop branch layout's cutover") from about 19:39Z to its release from the coordinator's tree, about 19:50Z.

**The check (T139).** `make layout-check STEP=cutover` found 10 of 10 preconditions standing: the registry named no coordinator's
tree, the run was from the session clone, the lane held, no batch open, no correctness-tier run in flight, every unreserved
tree free, the clone clean, step 7's 11 trees standing, no carried ref pointing elsewhere in `/diagram`, and every entry of the clone's
git directory written since the inventory in one of its classes. Output: scratchpad `t139-layout-check-cutover.txt`.

**The move (T140).** Output: scratchpad `t140-move.txt`.

- The claims sheet moved: 1,482 lines, compared equal, 3 claim lines reowned from diagram-backlog to coordinator.
- The state directories moved, each checked by rows and SHA-256.
- The coordinator's tree was checked out at `754dc45abc`.
- The pages clone was fetched under `refs/parked/pages-clone`.
- The registry names the trees, with coordinator, lane and check reserved; the clone is marked parked-pending.
- The credential was installed into `/diagram/.git` (mode 600), and the tooling-state branch `coordinator` was carried from
  `diagram-backlog`.

**After.** FR-007's four places all stand (`make layout-check`: 5 of 5, 11 trees). `git -C /diagram status --porcelain` is empty, on
`main`. The first hand-in from a new tree, 468 T86 (`4e997ac53c`, from `/diagram/.worktrees/b1`), reached main.

**What the cutover broke, and how it was settled.** `make file-staged` refused the coordinator's tree; the round arbiter ruled
`ask:463-coordinator-filing-deadlock` a process fault, fixed as 463 T144 (`f6b9c2e73e`). The scheduler offered T139 and T140 to
builders; queue holds were set with waits=GM.

## Step 9's switch - hand-in-ref at branch (463 T159; 2026-12-05)

**The switch.** `make tiers SET=hand-in-ref=branch` was run by the session at 2026-12-05T12:54:17Z (the lane's `knob` row,
`done-ref` to `branch`; commit `b3c376df7d`), its reason "463 step 9: B1, B2 and B3 landed (T158, T161, T162), E1a's world at
branch landed (T163, lane-189)". From then on a handout checks its tree out on `task/<feature>-<tasks>` and a hand-in keeps its
commit there in place of the done refs.

**What preceded it, each with its lane batch** (method: the `landed` rows of `/diagram/.git/l7r-lane/lane.jsonl` and the tick
commits of `tasks.md`):

- B2, the readers of a task branch (T148 to T156, units B2a to B2i): T148 in lane-167 (2026-12-05T01:38Z); T149, T151, T153,
  T154 and T155 in lane-172 (05:08Z; T149, T151, T153 and T155 ticked by hand, `652dcfa337`, as on main through it); T150, T152
  and T156 in lane-174 (07:19Z).
- B3 (T157): lane-177 (08:32Z).
- B1, the knob itself (T158): lane-182 (09:49Z), after its one fix-up (repair r237, `1d624b4dcb`).
- The two fixes the switch waited on, found after B1: T161 (a task branch a worktree stands on is no hand-in) and T162 (a handout
  never moves a task branch holding an uncarried hand-in, the tier review of lane-182's finding f246): both in lane-183 (10:03Z).
- T159's step (1), E1a's world run at `branch` (T163, a case in `rust/gate/crates/lane/src/runner/run/tests/end_to_end.rs`):
  lane-189 (12:53:44Z), 33 seconds before the switch.

The reason's own list names B1 by its task and the two fixes beside it; B2 and B3 are the units above.

**Rollback.** `make tiers SET=hand-in-ref=done-ref REASON="<why>"`, then a revert if wanted; a branch in flight still lands, its
reader kept.

**Step (3)'s proof - the first real hand-in from a task branch.** It is this very hand-in: 463 T159's own record, handed in from
`/diagram/.worktrees/b1` on `task/463-T159`. What proves it is read after it lands, not written here: the lane's `landed` row
naming 463 T159 and its commit, and the branch `task/463-T159` gone after the carry (`git -C /diagram branch --list
'task/463-T159'` empty).

## Step 12's park (463 T191; 2026-12-05)

Run by a builder from its pool tree `/diagram/.worktrees/b3` (the coordinator's ruling, the task line's reading: the park's grounds
ask nothing of the pool). Outputs: scratchpad `463-t191-check-before.txt`, `463-t191-move.txt`, `463-t191-check-after.txt`.

**The check before (job 1).** `make layout-check STEP=park`, exit 0: "6 of 6 preconditions stand" - run from a tree of the main
checkout, the cutover's clone is `/diagram/.clones/diagram-backlog`, not parked yet, marked parked-pending, its tree and its 9 old
trees clean, and "every commit of the clone and its old trees is reachable from a ref of /diagram (49 tips)". It listed
`.session-clones`, `.tools`, `diagram-backlog-pages` and `diagram-research` as left standing.

**The move (job 1).** `make layout-move STEP=park`, exit 0, at 2026-12-05T16:27:12Z:

- the park's record `/diagram/.worktrees/.parked/diagram-backlog.json` written first (each old tree's commit);
- the 9 old trees removed unforced: `-b1` (`a28375a6ca`), `-b2` (`a8fc652ba2`), `-b3` (`afb96f990e`), `-check` (`754dc45abc`),
  `-land` (`1227e1d32a`), `-review` (`eee909ad1d`), `-t269` (`3924ec5ec1`), `-t270` (`942d0014c9`), `-t271` (`754dc45abc`);
- the clone's `.git` moved to `/diagram/.worktrees/.parked/diagram-backlog.git` and its directory removed;
- one `layout` line on the lane's log (`"verb":"move","step":"park"`, `"failed":null`, utc `2026-12-05T16:27:12Z`).

After it the check reads "2 of 3 preconditions stand", its NOT "the clone is parked already", as it should. `make layout-check`
(step 7's view) stands 5 of 5, "nothing but the layout's own trees stands under /diagram/.worktrees", 11 trees in the registry.
`git -C /diagram worktree list` names `/diagram` on `main` and the 11 trees under `/diagram/.worktrees/`, no old tree;
`git -C /diagram status --porcelain` is empty, on `main`.

**The rest of `.clones/` (job 2).**

- (a) The old trees' build caches, left to the sweep's dead-tree rule (`du -sm`, 2026-12-05 16:28Z): 11 caches,
  79,596 MB in all - `diagram-backlog-t269` 15,962, `-b1` 15,370, `-t270` 13,224, `-land` 12,543, `-t271` 12,313, `-check`
  10,127, `diagram-backlog`, `-b2` and `-b3` 13 each, `-land-tooling` 12, `-tooling` 11 (the task line's 79,601 MB the same
  morning).
- (b) Moved, unclobbered, to `/diagram/.worktrees/`: `.ritual.lock` (0 bytes) and `RESEARCH-PEER-CHECKS.log` (26,714 bytes).
  No reader in `rust`, `scripts` or the `Makefile`, tests left out (`git grep`, re-run first: no hit for either name).
- (c) **Not done: filed as T192.** `diagram-backlog-pages` and `diagram-research` pass the hand check of The other clones (D8)
  re-run at the park: each clean (`git status --porcelain` empty), no stash, no other worktree, every distinct tip (each ref,
  each stash entry, the HEAD) reachable from a ref of `/diagram` (`git -C /diagram rev-list --count <tip> --not
  --glob='refs/*'` 0): pages 5 of 5, research 8 of 8 (the 7 and 11 above counted tips with repeats). But D8's move removes each
  directory once its `.git` is moved, and that deletes its ignored files, which the moved `.git` cannot restore: 71 in pages
  (776 MB with the tree; `__pycache__`, lint caches, `pool/` renders, `research/site/`) and 53 in research (1,085 MB; among them
  `.claude/settings.local.json`, `.specify/feature.json`, the `pool/` driver JSON, SVG and PNG renders, `scripts/record/`). The
  coordinator's ruling for this run was "never delete anything", so both clones stand as they were; T192 owes the ruling on
  those files and the move.
- (c), done by T192 (2026-12-05 16:33:42Z). **The ruling** (the session, 2026-12-05 ~16:40Z, on T192's line): keep the ignored
  files - the session read every one and found all of them regenerable (caches, `__pycache__`, pool renders, `research/site/`,
  a fixture `Cargo.lock`; `scripts/record/` holds only `__pycache__`; `settings.local.json` holds only `claudeMdExcludes`) - by
  moving each clone's WHOLE directory, tree, ignored files and `.git` together, so nothing is deleted at step 12; step 13 deletes
  the park with them. **Re-checked first**, by the hand method above: each clean (`git status --porcelain` empty), one worktree,
  no stash, every distinct tip reachable from a ref of `/diagram` (pages 5 of 5, research 8 of 8); no process with its cwd inside
  either (`ls -l /proc/*/cwd | grep .clones/<name>`, 0 each); no alternates in `/diagram`. **Moved**, one `mv` each, the target
  checked absent first:
  - `/diagram/.clones/diagram-backlog-pages` to `/diagram/.worktrees/.parked/diagram-backlog-pages/` - 776 MB (`du -sm`), HEAD
    `b6b6dc4a05`, clean after the move, its 71 ignored entries with it;
  - `/diagram/.clones/diagram-research` to `/diagram/.worktrees/.parked/diagram-research/` - 1,085 MB, HEAD `6514ef010a`, clean
    after the move, its 53 ignored entries with it.

  After the moves `make layout-check STEP=park` reads as after job 1 ("2 of 3 preconditions stand", NOT "the clone is parked
  already"), its left-standing list now `.session-clones` and `.tools` alone; `make layout-check` stands 5 of 5;
  `git -C /diagram status --porcelain` is empty, on `main`. Note for step 13: these two park entries are whole clones, not the
  `<name>.git` form of `diagram-backlog.git`, so its deletion and `make layout-check`'s unsaved-work reading of the park take them
  as directories with a tree.
- (d) `.clones/` holds `.render-sync.log`, `.render-sync.running`, `.render-sync.status`, `.session-clones/`, `.sync.lock`,
  `.tools/`, `RESEARCH-CLAIMS.md` and its lock (untouched, live readers, step 11's to move), and, since T192, nothing else.

**Rollback.** `make layout-restore STEP=park` (the caches cold, counted above), then step 8's restore directly, step 11 not yet
run; (b) by moving the two files back; (c) by one `mv` back per clone, `/diagram/.worktrees/.parked/<name>` to
`/diagram/.clones/<name>`, nothing else to restore.

## Step 13's deletion (463 T193; 2026-12-05)

Run by a builder from its pool tree `/diagram/.worktrees/b1`. Outputs: scratchpad `463-t193-grounds-a.txt`,
`463-t193-grounds-bcde.txt`, `463-t193-layout-check-before.txt`, `463-t193-delete.txt`, `463-t193-after.txt`,
`463-t193-layout-check-after.txt`, `463-t193-layout-check-park-after.txt`.

**The ruling** (the GM, 2026-12-05 ~17:20Z, on T193's line, replacing the session's archive ruling): "I think we can just
straightforwardly get rid of those old clones and stuff without archiving them". So no archive, no bundle, no tar: every tip
reachable from `/diagram` is quoted once below; the commits no tip reaches (reflog-only, `git fsck` unreachable, dropped stash
entries, `lost-found/`) and every non-git file of the park (the three patches, the `.moved-463` copies, the logs) went with it,
not re-counted (the job's (f) lists, which only fed the archive the ruling withdrew).

**The grounds (job 0), each standing before anything was deleted.**

- (a) The layout working: T191 and T192 ticked on `origin/main` (`- [x] T191`, `- [x] T192` in its `tasks-done.md`, after
  `git -C /diagram fetch origin`); lane-201's `1982d7ff37` ("463-develop-branch-layout: T035 T190 T191 T192 ticked (make
  land)") an ancestor of `origin/main`. `make layout-check`, exit 0: "step trees (463 step 7) - 5 of 5 preconditions stand",
  among them "nothing but the layout's own trees stands under /diagram/.worktrees". `git -C /diagram worktree list`: `/diagram`
  on `main` and the 11 trees under `/diagram/.worktrees/` (`b1` to `b6`, `check`, `coordinator`, `land`, `pages`, `review`),
  no path under `.parked`.
- (b) The parked `.git`, `/diagram/.worktrees/.parked/diagram-backlog.git`: 57 refs, 3 stash entries, "45 of 45 reachable from a
  ref of /diagram; unreached: none" (each distinct tip - each ref, each stash entry, HEAD - `git -C /diagram cat-file -e` and
  `git -C /diagram rev-list --count <tip> --not --glob='refs/*'` 0); `worktrees/` entries 0.
- (c) The two whole clones: `diagram-backlog-pages` - status lines 0 (`--untracked-files=all`), stash 0, worktrees 1, "5 of 5
  reachable", ignored 71, HEAD `b6b6dc4a05`; `diagram-research` - status lines 0, stash 0, worktrees 1, "8 of 8 reachable",
  ignored 53, HEAD `6514ef010a`. The ignored files deleted with them (T192's ruling: each regenerable).
- (d) Nothing reads the park: `/diagram/.git/objects/info/` holds `commit-graph` and `packs`, no `alternates`, and no tree's git
  directory has one; processes with a cwd under `.parked` 0 (`ls -l /proc/*/cwd`), with an open file under it 0
  (`ls -l /proc/*/fd`), both re-read just before the first `rm`; `git grep -n '\.parked'` over `rust`, `scripts` and the
  `Makefile`, tests left out: `rust/gate/crates/task/src/builder_tree/layout/park.rs` and the `Makefile`'s `layout-move` help
  line alone.
- (e) The parked `.git`'s `github-credentials` byte-equal to `/diagram/.git`'s (`cmp`). Its other entries - git's own, the
  `.moved-463` copies step 8 left, the logs, locks and three patches of step 8's inventory - deleted by the ruling, not classed.

**The deletion (job 1)**, sizes by `du -sm` first: `diagram-backlog.git` 1,423 MB, `diagram-backlog.json` 1 MB,
`diagram-backlog-pages` 776 MB, `diagram-research` 1,085 MB. One at a time, each exit 0:

- 2026-12-05T17:20:43Z `rm -rf "/diagram/.worktrees/.parked/diagram-backlog.git"`
- 2026-12-05T17:20:45Z `rm -rf "/diagram/.worktrees/.parked/diagram-backlog.json"`
- 2026-12-05T17:20:45Z `rm -rf "/diagram/.worktrees/.parked/diagram-backlog-pages"`
- 2026-12-05T17:20:45Z `rm -rf "/diagram/.worktrees/.parked/diagram-research"`
- 2026-12-05T17:20:46Z `rmdir "/diagram/.worktrees/.parked"`

`df -m /diagram` used 246,248 MB before, 242,979 after: 3,269 MB freed. No path outside `.parked` touched: `/diagram/.clones/`
still holds `.render-sync.log`, `.render-sync.running`, `.render-sync.status`, `.session-clones`, `.sync.lock`, `.tools`,
`RESEARCH-CLAIMS.md` and its lock. No layout line (no command deletes).

**After.** `git -C /diagram fsck --connectivity-only` exit 0, nothing but dangling objects. `git -C /diagram worktree list` the
same 12 lines as in (a), no `.parked` path. `git -C /diagram status --porcelain` empty, on `main`. `make layout-check`, exit 0,
"5 of 5 preconditions stand". `make layout-check STEP=park`, exit 2, "4 of 6 preconditions stand": with the park gone it reads
"the clone is not parked yet: /diagram/.worktrees/.parked/diagram-backlog.git is free" as ok and its two NOTs are that
`/diagram/.clones/diagram-backlog/.git` holds no `layout-parked-pending` and that "the old tree /diagram/.clones/diagram-backlog"
is not gone from disk's wording for a clone no longer there - the step's own reading, not a ground; filed as T194.
`make layout-restore STEP=park` is not run: with neither the clone's `.git` nor the parked one standing, `park.rs`'s
`restore_grounds` holds it, "nothing to put back".

**FR-007's four places, as `make layout-check` prints them after:** (1) the lane's log, `/diagram/.git/l7r-lane`: `lane.jsonl`
9,022 rows sha256 `088099fd1deb0653`, `repairs.jsonl` 248 rows sha256 `59c928c71b14d080`, `findings.jsonl` 510 rows sha256
`28a00aca8185203e`, `attempts/` 1,754 files; (2) the pool's trees: 11 in the registry, each "stands" (`coordinator`, `b1` 463
T193, `b2` to `b6`, `check`, `land` lane, `review`, `pages`); (3) the build caches: the 11 trees' caches under
`/home/agent/.cache/l7r-cargo-target/`, each present. The old trees' 11 caches (79,596 MB at step 12), left to the sweep, counted
again by hand (`du -sm`, the check does not print them): 5 stand, 62 MB - `diagram-backlog`, `-b2` and `-b3` 13 each,
`-land-tooling` 12, `-tooling` 11; the six large ones (`-t269`, `-b1`, `-t270`, `-land`, `-t271`, `-check`, 79,539 MB) are gone,
the sweep's; (4) the hand-ins in flight: `refs/l7r` base 1, batch 1, done 9,
fixup-ended 40, hand-in 3, held 1, keep 11, kept 1; `staging` `8b8e7e0771`, `develop` `09329729cb`, `main` `1492548cac`.
SC-005 closed: the old clone, its parked `.git` and the two old clones are gone, and nothing reads them.

**Rollback.** None: a restore would need only a clone of `origin`, which holds every commit a ground read.

## The decisions of 2026-12-05 on steps 11-13's order and the park (moved here from docs/process-decisions.md, the GM's question that day: one-time decisions of this feature, not standing process)

**463 reordered: delete the old clone before step 11** (the session, 2026-12-05 ~15:25Z). This answers the GM's "I do want to delete the old clone and trees Before we begin" (the process reviewer). The escalation check ruled the order the session's own call (MERGE: the GM's ruling ties the deletion to "confirmed to work" and "no unsaved work", never to step 11).
- **The new order.** Steps 12 (park) and 13 (delete) of `diagram-backlog` and its 9 old trees now run before step 11. Step 11 (the old layout's code arms and about 68 test units, plan.md:608-622) follows the reviewer's start, or becomes its test material.
- **Why it is safe.** `make layout-check STEP=park` shows 5 of 6 preconditions standing. The tool asks nothing of step 11. The sixth is 3 commit tips no ref reaches: 470 T59's build half b3a5937115, superseded on main by a9104c663a; a stash of 451 plan edits from 11-23; the old review tree's 11-25 gate record.
- **The route.** That clone has 3 stashes (10-28, 11-03, 11-23), one of them among the 3 tips. Those tips, the other 2 stashes and diagram-research's 30 commits (T37) are pushed to archive refs on origin, so nothing is lost. Then park, land one batch, delete. Rollback is easier with step 11 not yet done (plan.md, Step 12's Rollback).
- **What stays until step 11.** Only the `.clones/` entries live code still reads: `.clones/RESEARCH-CLAIMS.md` (`pages/src/research_claims.rs:49`), `.clones/.session-clones` (`guard/shared/src/session.rs:183`), `.clones/.tools` (`record/src/record/sources.rs:32`) and `.clones/.render-sync.log` (`measure/maps_moved.rs:218`). `diagram-backlog-pages` has no live reader: it is parked at step 12 and deleted at 13 with the rest (plan amendment, round 2 FAITHFUL, 00775f0296).
- **What would reopen it.** A park or delete precondition that fails because of a live reader of `diagram-backlog`.

**The park is deleted without an archive (the GM, 2026-12-05).**

**DECIDED** (the GM, ~17:20Z, dictated): "while I understand the desire to back those things up j- as a just-in-case measure,
um, I think we can just delete them because at this point, we have progressed so far that even if it turned out that there was
work that we ended up duplicating because we lost it there, I think it will be less effort to duplicate it than it would be to
look it up in the archive. So I think we can just straightforwardly get rid of those old clones and stuff without archiving
them". It replaces the session's ruling of ~17:10Z (a local bundle of the park's 2,189 + 8 + 32 + 4 unreached commits and a tar
of its 955 MB of non-git files, two unsaved patches among them, before 463 T193 deletes the park). T193 quotes the tips'
reachability (step 12's check) and deletes. Nothing reopens it: the deletion is the point of no return.

**Step 11 is the first shakedown run, on the GM's go (the GM, 2026-12-05).**

**DECIDED** (the GM, ~20:00Z, dictated): before the process reviewer, run a set of ordinary tasks through the current system "to
make sure that everything basically works", because past runs of a dozen tasks at once found "really ... basic issues where
things were not able to land, or they had to be rescued and fixed by hand, or they got stuck". The set: 463 step 11 (T034 writes
its units, about 68; R0 lands last). Its conditions, in his words: it starts only after the lint changes land (468 T212, T213's
verdict, T214) and then "explicitly give the go-ahead rather than just having you start this on your own" - the session tells
him when they are done and waits for his go. He may check in partway, and a run going poorly stops for a talk. His preference
for what follows: "get the system stable first" before the process reviewer, abandoned if that proves "prohibitively and
unexpectedly difficult" - the reviewer would help stabilize the system, but "will be much more effective if it is working on a
system that is already reasonably stable".

Measured against a recorded start time: wall time per task (hand-in to main) and tasks landed per hour; batches, fix-ups,
ejections and repair builders; every stall and every intervention by hand, logged as it happens; tasks filed during the run by
kind (a regression the run caused, a pre-existing defect it found, a review finding, a planned filing - step 11's own units are
planned); and the GM's queued-message waits. The report compares these to the run's start.

**The shakedown's precondition, extended (the GM, 2026-12-05 ~22:30Z):** every tooling change already known is done before step 11 starts, not only the lint changes - "I'd like to knock out these tooling changes that we already know about before we start. That longer run ... I feel like that would make it a better test from my perspective, even though I imagine that we will end up filing and doing tooling fixes during that run." At that hour: in flight 470 T141, T142; open 468 T217, T218, T221, T226-T230, 470 T134, T136-T139; measurements 468 T223 and T231 wait on batches to measure and do not hold the start. His go (463#0) is still asked once these land.

