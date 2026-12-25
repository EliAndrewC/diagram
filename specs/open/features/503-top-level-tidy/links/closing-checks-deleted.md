### {T} (`closing-checks.sh`, the sixth dead script, a deletion alone)

- **Serves**: FR-013 of feature 503, FR-002. **Kind**: `docs/tooling`, for a tree that compiles nothing; not held for low priority (FR-001). Parted from S1710.
- **What goes**, by the section on it in feature 503's `sorting/scripts-b.md`, asked again by `git grep` first: the script; its target, `.PHONY` name,
  disk check and names in the rosters; its suite `tests/hooks/test-closing-checks.sh`; its rows in `scripts/tool-registry.json` and the two lists; the
  command `l7r-gate closing-split`, less what `own_split.rs` uses of `closing_split.rs`; the test in `land_run/src/tests/bundle.rs` that runs it and
  the manifest's `reads`; its name in the event log's lists; and what the documents still tell a session to run.
- **The reason**, on the hand-in's line `Deletion safe:`: its own last record of a run is of 2026-11-30, measured 2026-12-25 (the lines of the tool `closing-checks` in
  `/diagram/.git/tool-usage.jsonl` whose `kind` is `check`), and no program calls it.
- **What is left, S1710's**: what must be rewritten - the suites that use the target as their example, and the static-runs guard's rules on it with their
  tests and the words of `STATIC_RUNS_PER_TASK`. A test there that holds the script's path as text is cut here if that is a deletion; if
  not, the script itself waits for S1710, and the hand-in says so. Any other string in code that names the target is S1710's, such as the one in
  `task_brief/src/builder_brief/checks_line.rs`.
- **Done**: the script, its target and its suite are gone, and `make static` passes.
