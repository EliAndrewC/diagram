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

### {T} Approach (checklist part A)

1. **The goal, in the world.** A command nobody runs is gone, and no document sends a session to it.
2. **The constraints.** FR-002: a deletion alone, its reason stated. FR-013: what served only the script goes with it.
3. **Where each comes from.** G: his words of 2026-12-25, 5:34 PM, and his ruling in S1513. O: feature 503's `sorting/scripts-b.md`.
4. **Do they describe the world here?** The sites are listed again by `git grep` when the task starts, since they change daily.
5. **The order.** Before S1710.
6. **The exits.** Green: the hand-in takes it as deletions, and `make builder-checks` and `make static` pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** A site whose removal adds or changes a word: it is no deletion, and goes to S1710.
8. **The budget.** One landing a task.
9. **Done, measured.** What "Done" names.
10. **Before moving a constant.** N/A: no constant moves.
11. **Before fitting things into room.** N/A: nothing is fitted into room.
