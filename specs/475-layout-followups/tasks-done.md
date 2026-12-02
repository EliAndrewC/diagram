# 475-layout-followups - the ticked tasks, archived by `make tick` (feature 449 T142; the open ones are in tasks.md)

- [x] T09 (463 T124) check first: possibly done by 463 T125, which carries lane-78's fix-up r124 (02c17b77dc), whose commit covers this lint (T125's line: 'covers 463 T124'); clippy naive_bytecount red in rust/gate/crates/task/src/builder_tree/layout.rs:322 (body.iter().filter(|b| **b == b'\n').count(), 463 T115's 60ffca6a2b) fails make crate-checks CRATE=rust/gate/crates/lane at lint (seen by main r123), so its cover step never reports; use bytecount or an #[expect] with reason
      research: rendering
      verify: DONE. done by 463 T125 (d843609b5f, on main): layout.rs no longer has the filter-count; line 379 counts by split, which naive_bytecount does not flag
