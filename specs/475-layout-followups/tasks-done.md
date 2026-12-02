# 475-layout-followups - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T02 (463 T83) scripts/container/setup-dev-env.sh has no test suite: its git-config section's main checkout, now read from l7r-gate.sh layout main-checkout with a fallback to its own tree (463 T069), runs untested in either shape; a seam to run that section alone (no apt, no sudo) and a case for each shape
      research: rendering
      verify: DONE. on origin/main (builder-next named its done commit there)
- [x] T03 (463 T84) verify-gate.log's writers read where verify_wait.sh now does: scripts/gates/review-tree.sh (ln -sfn at $ROOT/.git/verify-gate.log, line 219; T070's file) and one-gate.sh's message write the link in `l7r-gate.sh layout common`, the dir T074's verify_wait.sh reads - same place in the clone, but a worktree's .git is a file in the develop branch layout; check at T070's landing, else file the writer's switch
      research: rendering
      verify: DONE. landed on main by the correctness tier's direct route (check-672): develop 1fa8ce6501 fast-forwarded onto main, its checks green
- [x] T04 (463 T85) scripts/records-move.sh and scripts/pages/page-session.sh have no suite: make hooks-test runs only tests/hooks/test-<x>.sh of its roster (the Makefile's hooks-test list), so T073's two-shape cases for them were run by hand on a stub gate (both shapes, page-session's missing pages tree refused, exit 2) and not pinned; a suite for each, and the roster naming them, would pin them
      research: rendering
      verify: DONE. landed on main by the correctness tier's direct route (check-672): develop 1fa8ce6501 fast-forwarded onto main, its checks green
- [x] T09 (463 T124) check first: possibly done by 463 T125, which carries lane-78's fix-up r124 (02c17b77dc), whose commit covers this lint (T125's line: 'covers 463 T124'); clippy naive_bytecount red in rust/gate/crates/task/src/builder_tree/layout.rs:322 (body.iter().filter(|b| **b == b'\n').count(), 463 T115's 60ffca6a2b) fails make crate-checks CRATE=rust/gate/crates/lane at lint (seen by main r123), so its cover step never reports; use bytecount or an #[expect] with reason
      research: rendering
      verify: DONE. done by 463 T125 (d843609b5f, on main): layout.rs no longer has the filter-count; line 379 counts by split, which naive_bytecount does not flag
