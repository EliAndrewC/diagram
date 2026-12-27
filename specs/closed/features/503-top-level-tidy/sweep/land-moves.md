# T04: what the land crates' sweep sends to the modules' comments

Load this file when: you do T78, which writes these into the modules' comments. Each was cut on 2026-12-22 and found in no comment of its module.

1. **`rust/gate/crates/land_run/src/phase.rs`**, beside "THE HAND-IN'S PHASE LINES", which lists the lines and not how to read them: "read with
   `jq 'select(.src=="hand-in")'` over the clone's `.git/l7r-events/*.jsonl`". The clone's `.git` is now the git common directory every tree
   shares.
   **T78: placed.**
2. **`rust/gate/crates/land_hand_in/src/hand_in/own_check.rs`**, whose head says "every delta check" and names none: "the `staged` hand-in's five
   delta checks (spec-lint, audit-register, md-size, comment-form, process-idents) are asked of the tree's own build (`Land::own_tools`), built
   first where stale, never of the coordinator's older reader". The five are called in `hand_in.rs` from line 361.
   **T78: placed, in the head; the five are named and "never of the coordinator's older reader" is that head's own account.**
3. **`rust/gate/crates/land_filing/src/fast_track.rs`**, where a filing and a promotion are merged (477 T234): "a block's two different copies a
   wait, said, or the tier's error". As the code stands: a task block whose two copies
   differ makes a filing wait for the promotion, unless it lays as an addition (`additions.rs`), and leaves a promotion's `develop` unmoved, the
   conflict named (`Unmoved::Conflict`). It is an error of the tier no longer.
   **T78: placed, in the head, as the code stands.**
