# 491 T79: the branch figure of the modules whose tests 491 T58 moved off real git (measured 2026-12-25)

FR-002 asks that a refactored module's unit tests reach every branch of its decisions, measured. 491 T58 moved these modules' tests
to a git held in memory and no figure was taken. This record gives it, before and after the tests added for the arms no test reached.

## Method

- **The run.** 491 T21's method (`t21-results.md`): no make target runs `cargo llvm-cov --branch`, so it ran directly, the hook's
  override naming plan D5. The command, in `rust/` of pool tree b7 at `788de663f6`: `env -u L7R_BUILDERS RUSTC_BOOTSTRAP=1
  CARGO_TARGET_DIR=<a scratch target> cargo llvm-cov --branch --json --ignore-run-fail -j 8 -p l7r_hooks -p l7r_guard_tree_rules -p
  l7r_guard -p l7r_base -p l7r_held_git --lib -- --skip e2e::`. The kept real-git `e2e::` tests are left out.
- **The figure.** `t79-branch-arms.py <report>` merges the report's branches by (line, column) over a generic function's
  instantiations, as `t21-branch-arms.py` does, and names each arm missed (`line:column true|false`).
- **The tables.** `t79-branch-before.tsv` is the tree as it stood. `t79-branch-after.tsv` is the tree with this task's tests (725
  passed, 0 failed). `t79-held-git.tsv` is the git in memory itself, by its unit tests alone and with its `e2e::` tests.

## Figures

All 24 files together: 1,149 of 1,214 arms before, 1,200 of 1,208 after (three conditions fewer: `swept.rs` lost one
that no input made false, and `trace.rs`'s two are now a `?` each, which LLVM counts as no branch and a test drives both ways). A module's files are added together:

| module | arms before | arms after |
|---|---|---|
| `conflict_marker_hooks` | 175 of 184 | 183 of 184 |
| `feature_approval_hooks` | 150 of 160 | 158 of 160 |
| `check_bundle_hooks` | 61 of 62 | 62 of 62 |
| `discard_hooks` | 85 of 88 | 88 of 88 |
| `ledger_hooks` | 79 of 80 | 79 of 80 |
| `no_branch_hooks` | 244 of 254 | 254 of 254 |
| `record_edit_hooks` | 9 of 10 | 10 of 10 |
| `spec_commit_hooks` | 213 of 228 | 226 of 226 |
| `suite_tools/messages` | 94 of 106 | 102 of 106 |
| `suite_tools/trace` | 39 of 42 | 38 of 38 |
| `testkit/git` | no branch | no branch |

## The arms left (8), each with its reason

- `conflict_marker_hooks.rs` 357, two staged files or more: the arm asks one `git grep` for them all, which the git in memory does not
  know. The kept `e2e::many_staged_files_are_judged_by_one_question_as_by_one_each` reaches it on the real git.
- `feature_approval_hooks.rs` 206, a spec in no repository: each path judged is one git itself listed, so its repository answers.
- `feature_approval_hooks.rs` 305, the lock of the asked close checks poisoned: only a panic of a thread that holds it does that.
- `messages/typed.rs` 47 to 52 (4 arms) and `ledger_hooks/apart.rs` 95: a test's own assertion failing and a test's own wait running
  out. Both files' tests stand in the file, so the report counts their lines.

## The git in memory

`testkit/git.rs` holds no branch now: its git moved to the crate `rust/guard/shared/held_git`. That crate stands in for git in tests
and decides nothing of a guard's, so its judge is its `e2e::` script, asked of it and of the real git alike. Its unit tests alone reach
699 of 1,430 arms, and 1,366 with that script. The 64 that neither reaches are named in `t79-held-git.tsv` and filed as S126.
S126 asked or took out each of them: 1,420 of 1,420 arms by the same command over the crate, its `e2e::` tests with it (measured 2026-12-25).

## What the arms found

- `spec_commit_hooks/style.rs` `added`: an added line whose text opens with `++` was taken for a diff header, so each later line of its
  hunk was numbered one short and a British spelling there could pass. Its test failed on the old code; the hunk's own count is read now.
- `spec_commit_hooks/swept.rs` `spend`: `!matches` could not be false where it stood, and is gone.
- `suite_tools/trace.rs`: the record of `git ls-files -s -z` is read by `staged`, tested on values.
- The conflict-marker guard refuses a plain `git commit` for a conflict in a staged path's disk copy, which that commit does not take.
  Filed as S127.
- Five other readers of a diff, in other crates, take such a `++` line for a header too. Read in the code, not seen in a run. Filed as S129.
