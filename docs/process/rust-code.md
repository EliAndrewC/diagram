# How the Rust code is written

Load this file when: you write or review Rust under `rust/` - an exception to a lint, a long function, a test's name or its inputs, a
test of an outside service, a constant, a comment, or a list that repeats what the code already says.

<!-- PROCESS: COVERAGE_FLOOR_FULL.whole_gate_full -->
<!-- PROCESS: FILE_LINE_CAP.over_bar_refused -->
What a check already refuses is named, not restated: the lint and the format (`scripts/gates/static-run.sh`), 100% coverage
(`COVERAGE_FLOOR_FULL`), a file's length (`FILE_LINE_CAP`), a function's (`FUNCTION_SPLIT_BY_STEPS`). What each Python check became is
`rust/gate/crates/checks/rust-tooling.md`.

## Asked of new Rust code

No tool asks these; whoever writes the code or reviews it does. Each names the decision that gives its reason.

1. **Is each exception to a lint an `expect` with its reason, and is clippy still the only linter?**
   <!-- PROCESS: RUST_LINTED_BY_ONE_TOOL.exception_questioned -->
   <!-- PROCESS: RUST_LINTED_BY_ONE_TOOL.expect_not_allow -->
   <!-- PROCESS: RUST_LINTED_BY_ONE_TOOL.one_tool_each -->
2. **At an outside service, which real responses, saved, do its tests read?**
   <!-- PROCESS: OUTSIDE_SERVICE_TESTED_ON_RESPONSES.boundary_questioned -->
   <!-- PROCESS: OUTSIDE_SERVICE_TESTED_ON_RESPONSES.real_responses_saved -->
   <!-- PROCESS: OUTSIDE_SERVICE_TESTED_ON_RESPONSES.kept_beside_tests -->
3. **Does it write out a path or a value that holds on one machine alone?**
   <!-- PROCESS: NO_MACHINE_PATH_IN_CODE.constant_questioned -->
   <!-- PROCESS: NO_MACHINE_PATH_IN_CODE.root_asked_of_git -->
   <!-- PROCESS: NO_MACHINE_PATH_IN_CODE.no_machine_constant -->
4. **Is a long function long for one thing it does, or for several?** The cap is no call for small functions: cutting a design too small
   harms it more than length does. <!-- PROCESS: FUNCTION_SPLIT_BY_STEPS.hundred_line_cap -->
   <!-- PROCESS: FUNCTION_SPLIT_BY_STEPS.split_by_steps -->
5. **Does a unit test start a program, or need gigabytes of memory?** An integration test that heavy is a one-off, run by hand, and never in the
   checks. <!-- PROCESS: TESTS_DECIDE_ON_VALUES.heavy_test_one_off -->
   <!-- PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started -->
   <!-- PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few -->
   <!-- PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten -->
6. **Does a list that later work adds to declare its own length?** Write it as a slice, `&[T]`, not `[T; 14]`. Two hand-ins that each add
   an entry write the same new length, git merges them with no conflict, and the build is red on a count that is one behind.

## Tests

<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.run_with_the_code -->
Tests are written with the code and both run together; the one case that runs a test first: `docs/instructions/builder/common.md`.

- **A test's name says the behavior, not the implementation**: `picks_a_random_name_when_no_filter_is_given`, not `pick_name_1`.
- **One test over a table of its variant inputs**, not a family of near-identical tests: the table shows what varies.
<!-- PROCESS: COVERAGE_FLOOR_FULL.nothing_marked_out -->
- **A call no test can reach is not marked out of the coverage count**: the part that decides is lifted out to where a test calls it, and a
  line nothing can run is deleted.
<!-- PROCESS: COVERAGE_FLOOR_FULL.every_crate_owes -->
- **No list of tests, and no list of tests to skip**: every crate is found by walking `rust/`. A kept skip list went stale within a day.
- **A tool that runs another program or a browser**: its arithmetic is tested directly, and the rest against a stand-in for that program.

## Comments

<!-- PROCESS: CODE_COMMENT_SAYS_WHY.why_never_history -->
A comment says why the code exists or what would surprise its next reader: no restatement of the code, no account of how it came to be,
no person's name. A reason is never dropped with the history around it. The standard: `docs/process/CODE_COMMENT_SAYS_WHY/`.

## A list that repeats the code is derived from it

<!-- PROCESS: FILE_LINE_CAP.repeating_list_derived -->
Judged fact by fact, not file by file: `docs/process/FILE_LINE_CAP/why.md` says which facts stay, and the order of the work.
