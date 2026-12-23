# What the gate's `CLAUDE.md` files said that no module's comment says (T07, for T78)

Each is written whole, with the file it belongs to. The words are those of the row that was cut. Everything else the sweep cut was found
in the code (`gate.md`, "What was cut, and where it stands").

1. **`rust/gate/crates/process_checks/src/checks/decision_quiz/bundles.rs`**, at the comment `485 T45` where a reader's `bundle.md` lists the
   files of its `ident/`. The comment has the reason, not the case: "the 2026-12-15T10-31-11Z rerun of COORDINATOR_KEPT_AWAKE's reader
   opened CLAUDE.md, why.md and history.md alone and answered Q10 "cannot tell", taking `ident.json` (its reopen triggers), in its bundle,
   for missing".
   **T78: placed.**
2. **`rust/gate/crates/core/src/own_tool.rs`**, at its top, which says "the setting that runs the tree's own" and names neither the setting
   nor where the choice is made: "that build's commit and `L7R_GATE_OWN_BUILD=1`, which runs the tree's own
   (`scripts/hooks/lib/tool-source.sh`'s `tools_beside`, `tools_paperwork`)".
   **T78: placed.**
3. **`rust/gate/crates/core/src/lib.rs`**, at `pub use l7r_base::spawn`, which says why it moved and not what it does or who starts through it:
   "a child's start made again where it failed for a passing reason - EINTR, EAGAIN, ENOMEM, EFAULT - at most `SPAWN_TRIES`, never its wait,
   462 T638; the test fixture's git, the lane's, land's `unfinished::git`, the task crate's git and the lane and task tests' own,
   `marks::places` and `tasks::all_text_at`; `docs/process/audits/spawn-tries.md`". The tries and their reasons are at the function itself, in
   the guard's shared `base`; a line pointing there may be enough.
   **T78: placed, what it does, its reasons and a pointer to the function; the callers named as kinds, since the list goes stale (`git grep spawn::` gives it).**
