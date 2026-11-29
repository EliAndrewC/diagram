# 461 T92 and T148: has the case each waits on arisen? (2026-11-29)

Two conditional tasks read against the record, nothing built. Tree at develop 618f24b376. Times UTC unless marked.

## T92 - make verify's review commit and the put-back rule: NOT ARISEN

The case: a review commit (`scripts/gates/review-tree.sh` step 2, `l7r-gate own-split`) takes a clone file whole that the bundle
edited and reverted while another task's change to it remains.

**Count read.** Review commits since 2026-11-25: **1**.

- Every review commit leaves a record `<git common dir>/review-trees/<commit>.json`. One common dir in `/diagram/.clones/` has the
  directory (`/diagram/.clones/diagram-backlog/.git/review-trees`, 73 files, so 36 records and the `current` pointer). The newest
  record is 4456d9eaaa (`review tree: 449-rust-codebase T434 (451 T164, never landed)`, 2026-11-25 04:49 -05:00 = 09:49Z, green,
  no units). Nothing was written there after it (`ls -la --time-style=+%FT%T`).
- The event logs agree: `grep '"make":"verify"' .git/l7r-events/*.jsonl`, filtered to `t >= 2026-11-25`, gives one `make verify`
  call (PreToolUse 2026-11-25T09:49:07Z, by builder a05c79f7f0987a0a8, T434) and its PostToolUse. There is no other call in any
  feature's log.
- That commit's tree differs from its parent in **0 files** (`git diff --name-only 4456d9eaaa^ 4456d9eaaa | wc -l`). Nothing was
  taken whole, so there was nothing a put-back rule could have changed. It is the newest of the line's "last 8" (0-27 files).

**Is own-split on a live path?** Yes, but only when someone calls it. On develop: `Makefile:194-196` `verify:` runs
`scripts/gates/review-tree.sh`, and `review-tree.sh:110` calls `"$GATE" own-split` (`rust/gate/crates/task/src/own_split.rs`,
dispatched at `rust/gate/crates/task/src/lib.rs:47`). Nothing calls `make verify` automatically. It is named in the review gates'
refusal texts as the way to re-take a review snapshot (`reviews/prereq.rs:271,273,468`, `prereq/scoped.rs:102,163,279`,
`prereq/tree.rs:75`, `checkpoint.rs:431,444`), so a building-review or settlement-review occasion still leads a session to it.
Under the tiers (464), review commits are not the only route to review any more, so the zero count since 2026-11-25 is expected.
Also, under pool trees a builder's tree holds one task's work, so ROOT's uncommitted files rarely hold another task's change at all.

**Next step:** none now. The condition stays open, as 461 T204 (below), as its line says ("port leaves_change only if a verify bundle meets one"). The
next `make verify` that takes a file whole from a reverted edit is the trigger. The path is live, so the watch is kept open in T204 past T92's tick.

## T148 - coordinator-hooks does not see a git write of a held file: ARISEN

The case: the main session writes a file the guard holds (`specs/<f>/spec.md|plan.md`, `rust/**`, `scripts/**` in its clone,
`/diagram/.clones/diagram-backlog`; `held()` at `rust/guard/src/guards/coordinator_hooks.rs`) through a git command the guard
does not read (`apply`, `checkout <rev> -- <path>`, `restore`, `cherry-pick`, `merge`, `stash pop`), so it is neither refused nor
logged.

**The guard log (`make guard-log GUARD=coordinator`): 44 firings,** 2026-11-28T20:58:02Z to 2026-11-29T10:36:57Z. There are 41
escapes (36 `coordinator-edit-ok`, 2 `carry-here-ok`, 3 `coordinator-permit`) and 3 blocks (2 `code`, 1 `spec`). The escapes have
NOT stopped. The session kept stating reasons for edits and for conflict resolutions through the night. So the go-around runs
beside the escapes, not in place of them. The log cannot show it at all, because an unseen write leaves no row. The transcript
does show it.

**The transcript.** I replayed `~/.claude/projects/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51.jsonl` (the one main-session
transcript since 2026-11-28). I kept non-sidechain Bash calls from 2026-11-28T18:58:20Z, the moment T129's c83bb549df put the
guard in place: **893 calls**. A git write verb was taken where the call stands (`git -C`, then a `cd`, then the record's `cwd`).
The script is `git-writes.py` and its rows are `git-writes.tsv`, both beside this file. There are **90 git writes**:

| where | writes | held by the guard |
|---|---|---|
| pool trees (t269, t270, t271; `$T` = t270) | 41 (22 checkout of a whole tree, 5 checkout of paths, 5 cherry-pick, 9 merge) | no, by design: `held()` reads whole components, so `<clone>-t271` is another tree |
| the clone | 39 merge, 8 checkout, 2 apply | see below |

The clone's writes that touched a held file:

- **`git checkout staging -- specs/464-develop-to-main-tier/tasks.md specs/464-develop-to-main-tier/plan.md`** (2026-11-29T07:03:14Z,
  call ...PKXXPH). A held `plan.md` was written with no escape, then committed (`464: the tasks its builders filed (T07-T17),
  brought from staging`). This is the line's own form, `checkout <rev> -- <path>`. It is the same kind as the replay's one miss
  (the 462 plan.md `git apply` at 2026-11-28T17:03:53Z, before the guard stood).
- **`git checkout -- rust/gate/crates/task/src/builder_brief.rs`** twice (2026-11-29T00:02:56Z, 00:03:00Z) and
  **`git checkout -- rust/guard/shared/src/builder_queue/repairs.rs`** (08:01:27Z). Each discards the session's own edit, made
  under a live permit (the `coordinator-permit` rows at 00:02:39Z and 07:59:18-22Z). These are held writes with no reason stated.
  They are harmless, because each puts HEAD back, and `DISCARD_OK` was stated on two of the three.
- **37 `git merge` commands with no escape** (2 more carried `COORDINATOR_EDIT_OK`, call ...wHuNF4, 04:32:09Z). These merged
  staging or a builder's done commit into the clone's `main`: the hand merges the night ran on the GM's 2026-11-28 bypass (the
  escapes' reasons: "bypass the normal procedure", "merging staging ... into main", "staging into main on the bypass"). The
  clone's reflog over the same window (`git reflog --date=iso-strict HEAD`, 2026-11-28 13:58:20 to 2026-11-29 05:30 -05:00) has
  36 merge entries: 17 `merge staging`, 11 merges of a commit and 8 `commit (merge)` resolutions. **35 of them wrote held files:
  431 held paths in all** (`git diff --name-only <h>^1 <h>`, matched against `^(rust/|scripts/|specs/[^/]+/(spec|plan)\.md$)`).
  Each is a hand carry. Rule (c) asks `CARRY_HERE_OK` of `make carry` but nothing of the `git merge` that does the same carry. I
  counted apart and did not count: 10 `pull` merges of origin (a sync; 9 wrote 19 held paths) and 3 `commit (cherry-pick)`
  entries (`make carry`'s own, whose `carry-here-ok` escapes are in the log).
- Not held: the 2 `git apply` calls (`gm-verdicts.patch` and `gm-v2.patch`, both `+++ b/dev/guard-messages.tsv`), 2
  `checkout -- dev/guard-messages.tsv`, and 2 `checkout <rev> -- specs/464.../tasks.md`.

**Verdict.** ARISEN. Since the guard stood, the main session wrote held files in its clone through git, with no escape and no log
row, in **4 single-file writes** (1 a held plan.md taken from another branch, 3 discards of its own rust/ edits) and **37 merge
commands** that wrote 431 held paths. The escapes are not gone from the log. The writes were sanctioned by the GM's bypass but
invisible to the guard, so "only if guard-log shows the escapes gone around" is met in substance, but not by the log, which
cannot show it.

**The line's next step:** "see them all or none". The volume is the merges (37 of 41), and each one is a carry. So the shape that
sees them is for rule (c) to treat `git merge|cherry-pick <rev>` in the clone as it treats `make carry` (`CARRY_HERE_OK`), and for
rule (b) to read `checkout <rev> -- <paths>` / `restore` / `apply` by the paths named (for apply, the patch's `+++` lines). The
other choice is "none": declare git writes outside the guard in its head and docs/guards.md. Either is T148's own build. It is not
done here.

## Where the open parts live

The batch's landing ticks T92 and T148 with the rest of its hand-ins. Neither open part is lost by the tick:

- **T148's build is filed as 461 T206**, open. The "see them all" shape above is built by **1e99012493** (`461 T148:
  coordinator-hooks sees a git write of a held file`), on staging and develop, not in the batch that carries this record. Its
  hand-in names T148 alone, so once this batch ticks T148 the lane would read it landed, drop its done ref and leave it out of the
  next snapshot's changes: no tier review and no eject handle. T206 carries it past the tick: 1e99012493 is handed in again under
  T206, a task main does not tick, so the next snapshot reviews and lands it as a change. T148's tick stands on this reading of
  ARISEN; the build is T206's.
- **T92's watch is filed as 461 T204**, open, carrying T92's condition word for word: port `leaves_change` only if a verify bundle
  meets one. T92 is ticked by this reading of NOT ARISEN; the watch for the next `make verify` that takes a file whole from a
  reverted edit is T204's.
