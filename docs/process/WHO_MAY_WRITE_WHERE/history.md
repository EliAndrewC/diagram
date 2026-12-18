## A spec agent's commit: everything staged, or its own feature's paths (2026-12-01, 467 T32)

- **Weighed**: a spec agent's plain `git commit`, which takes everything staged, against a guard limiting a `spec-amend` or
  `spec-cycle` commit to its own `specs/<feature>/` paths, from several cycles running side by side in the coordinator's
  tree that day (346, 358, 463 and 467-474), with 0 of 85 spec-agent commits yet sweeping another's file (467 T32's line).
- **Taken**: the guard (commit 5314d32a67), for the reason why.md's `spec_commits_own_feature` gives; the refusal names the
  command that unstages a path staged by mistake, as 467 T32's line asks.
- **Reopens**: a spec agent's commit found carrying another cycle's file, or one refused that carried only its own.

## The review ledger: a cycle's pathspec commit, its own hunks, or its own file (2026-12-02, 467 T42)

- **Weighed**: the two routes 467 T42's line names for a cycle's pathspec commit of the one ledger, which carries the other
  cycle's uncommitted rows - staging only its own hunks, or each cycle its own ledger file merged at landing.
- **Rejected**: a ledger file a cycle, merged at landing: one ledger stays for every reader, with no merge at landing (commit
  ca1daa8920's decisions).
- **Rejected**: staging its own hunks in the shared index: that cannot be the commit itself, since a pathspec commit takes the
  working tree's text (commit ca1daa8920).
- **Taken**: its own rows alone, written by `make ledger-owed ... COMMIT=` in a private index and moved onto HEAD
  (commit ca1daa8920); the guard then refuses any git commit of the ledger by a spec agent, `ledger_by_tool` (why.md).
- **Reopens**: a cycle's rows lost or carried by another cycle's commit.

## A builder's writes: anywhere, or its own tree (2026-12-01, 470 T06)

- **Weighed**: a builder writing where its shell happens to stand against a guard refusing a subagent's Edit, Write or shell
  write outside the tree the pool's registry holds for its task, the scratchpad, `/tmp/l7r-check` and the common git
  directory's tooling state through the tooling's own commands left open (470 T06's line, part 3), from 66 of 128 landings
  taking the path for a tree with uncommitted work while builders shared the coordinator's tree, and 1 of the 11 since builders moved to worktrees, the mistaken
  landing whose uncommitted work was its task's own code.
- **Taken**: the guard, `builder_confined` (why.md; commit 56f48cd768); its replay of 2026-12-01's 260 builders' 4,753 writes
  refused 6, none a write into the coordinator's tree, and the fixes it found cut the wrongly refused to 2. The same commit
  opened these places from the start: `/dev/`, and the common git directory's `l7r-handoffs/` and `l7r-reports/`.
- **Rejected**: opening `/tmp` by its prefix for the two refused writes that were fixtures in a fresh `mktemp` directory: a
  `mktemp -p` place inside the coordinator's tree dirties it, and any other `/tmp` path has the scratchpad (commit 56f48cd768).
- **Reopens**: a builder's correct work refused, or a write landing outside its tree unrefused.

## The lane runner's headless builder: unseen, or confined (2026-12-02, 468 T92)

- **Weighed**: the guards keyed on a subagent's agent id, which a headless session has none of, against reading a session that
  carries `L7R_LANE_AGENT` and a `BUILDER-BRIEF` first prompt as a builder too (468 T92's line).
- **Taken**: read as a builder (commit 23ff85f6d2), so `builder_confined` holds the lane runner's builder as a dispatched one.
- **Reopens**: a builder the lane starts some other way, unseen.

## A builder's git write: judged by the path it names, or where git runs (2026-12-08, 477 T232)

- **Weighed**: judging a git write by the files it names, against judging it where git runs, from a builder's repro whose `cd`
  failed so that its `git add` and `git commit` ran three times in the coordinator's tree, the commits blocking every handout
  once filed (477 T232's line, ask:handouts-blocked-stray-test-commits).
- **Taken**: where git runs, and every write after a `cd` whose failure the command does not stop placed in the coordinator's
  tree too (commit cebe51ab85), the message naming `git -C <path>` and `mkdir -p X && cd X || exit 1` as 477 T232's line asks:
  `git_writes_placed` (why.md).
- **Reopens**: a builder's git write landing outside its tree unrefused, or a sure `cd` refused.

## One who-may-write-where decision, or three (2026-12-07, 481 T06, T09, T10, T20)

- **Weighed**: the make-only, builder-tree and coordinator-edit guards as three idents, as 481 T02's sort gave them, against one
  decision, the grouping the GM approved (481 request.md item 2; spec FR-003, which lets one guard serve two).
- **Rejected**: three idents alone: the sort's record gave no reason to depart from the grouping (481 T20, tier-review
  finding f354).
- **Taken**: both: the three guards' rows brought to this ident (481 T06, T09, T10), each guard keeping its narrower ident.
- **Reopens**: the three guards found not one decision, brought to spec-fidelity as an exception, as 481 T20's line asks.

## The old root CLAUDE.md's rows: which decision each covers (2026-12-07, 481 T16)

- **Weighed**: sending each row of the old root `CLAUDE.md`'s guard table to the idents of the decision it covers, or to the
  feature's archive where it covers none (481 T16's line).
- **Taken**: the make-only and builder-tree rows to this ident beside their narrower ones, and the builder-confine and
  spec-commit rows, whose guards cited no ident, to this ident alone, as a builder writing only in its tree and a spec cycle
  committing only in its own feature are who may write where.
- **Reopens**: either guard's rules claimed by a narrower ident of their own.

## The guards' rows: kept here, or pointed to their narrower idents (2026-12-16, 485 T140)

- **Weighed**: keeping the three guard rows 481 T06, T09 and T10 moved here, of which the coordinator row
  recorded its rules a second time beside its narrower ident (485 T50's line), against card rules pointing to the narrower
  idents and the rules of the two guards no narrower ident holds written here.
- **Rejected**: keeping the rows: a rule recorded twice drifts in one copy, as this ident's coordinator row had, still naming
  the letters (a) to (g) its narrower ident had replaced by named rules.
- **Taken**: the pointers `make_only`, `pool_trees` and `coordinator`, cited at each guard's file after its owner, and
  `builder_confined`, `git_writes_placed`, `spec_commits_own_feature` and `ledger_by_tool` as this ident's own.
- **Reopens**: a narrower ident made for either guard, which takes its rules from this card.
- **Measurements**:
  - `results/2026-12-16T12-18-38Z/` - the two guards' firings by case since each was first logged and over the last 50
    landed tasks: `builder_confined` and `git_writes_placed` refused 985 writes (74 in the window) and were escaped 14 times
    (none in the window); `spec_commits_own_feature` and `ledger_by_tool` logged no refusal and no escape, so the trigger
    stands unmet.
