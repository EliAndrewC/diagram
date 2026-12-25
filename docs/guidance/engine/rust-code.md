# How the Rust code is written

Load this file when: you write or review Rust under `rust/` - an exception to a lint, a long function, a test's name or its inputs, a
test of an outside service, a constant, a comment, or a list that repeats what the code already says.

<!-- PROCESS: COVERAGE_FLOOR_FULL.whole_gate_full -->
<!-- PROCESS: FILE_LINE_CAP.over_bar_refused -->
Gathered here by feature 496 T09. What a check already
refuses is named, not restated: the lint and the format (`scripts/gates/static-run.sh`), 100% coverage (`COVERAGE_FLOOR_FULL`), the file
length (`FILE_LINE_CAP`). What each Python check became is [`rust-tooling.md`](rust-tooling.md). Where a rule below has no check, it
says so.

## Lint and format

- **One lint tool, clippy, and one formatter, rustfmt.** Their settings are in git (`rust/Cargo.toml`'s `[workspace.lints]`, the root
  `clippy.toml`), and no other linter or formatter is run beside them. No check.
- **An exception is `#[expect(<lint>, reason = "...")]`, not `#[allow(...)]`**: an `expect` fails once it is no longer needed, and an
  `allow` stays for ever. The lint refuses an exception with no reason; nothing refuses an `allow` that gives one.

## Functions

<!-- PROCESS: FUNCTION_SPLIT_BY_STEPS.hundred_line_cap -->
The cap is 100 lines, clippy's `too_many_lines` (the GM, 2026-10-10, feature 370: "Please go with 100").

- **Why 100 and not 50, the default when the cap was set**: of 1,209 public repositories that set the value (GitHub code
  search, 2026-10-10), 131 chose 100, the second most common value and the most common chosen over that default
  (`F370/research.md` R1).
- **The cap is not a call for small functions.** The rule that a function should be ten lines is rejected: cutting a design too small
  damages it more than length does, and a long function that does one thing is sound. Split where the parts stand on their own; where
  the body must stay whole, say why at its definition. No check can judge this.
<!-- PROCESS: FUNCTION_SPLIT_BY_STEPS.split_by_steps -->
- **A function a check has refused as too long is split by its steps, not trimmed to just under the cap** (the GM, 2026-12-19, 497 T37):
  name the steps it takes and give each its own function. The builder's tree remembers the refusal, and the function, and each one split
  from it, passes again only at 70 lines or fewer (a GUESS knob, `LOWER` in `rust/gate/crates/rustc/src/rustc/fn_length/split.rs`). One
  that is truly one step says so directly above it, `// ONE STEP: <reason>`, two words or more; past 100 lines it needs the lint's
  `#[expect(...)]` as well. A function no check has refused keeps the 100-line cap. Checked by `l7r-gate rust fn-length`.

## Tests

<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.run_with_the_code -->
Tests are written with the code and both run together; the one case that runs a test first: `scripts/container/builder/common.md`.

- **A test's name says the behavior, not the implementation**: `picks_a_random_name_when_no_filter_is_given`, not `pick_name_1`. The
  intent reads off the name. No check.
- **One test over a table of its variant inputs**, not a family of near-identical tests: the table shows what varies. No check.
<!-- PROCESS: TESTS_DECIDE_ON_VALUES.no_process_started -->
<!-- PROCESS: TESTS_DECIDE_ON_VALUES.real_git_tests_kept_few -->
<!-- PROCESS: TESTS_DECIDE_ON_VALUES.slow_test_rewritten -->
- **A unit test of the tooling starts no process and takes milliseconds**: the code decides on values the test hands in. The bars, and the
  few tests kept on a real program: `docs/process/TESTS_DECIDE_ON_VALUES/`. No check.
- **A module at an external boundary is tested on saved responses**, not on a mock of the transport: an HTTP client, a browser session,
  an API call, files read from an outside service. The responses are real ones, kept in a `fixtures/` directory beside the tests that
  read them. No check.
<!-- PROCESS: COVERAGE_FLOOR_FULL.nothing_marked_out -->
- **A call no test can reach is not marked out of the coverage count**: the part that decides is lifted out to where a test calls it, a
  boundary's answer is read from a saved response (above), and a line nothing can run is deleted. `l7r-gate check coverage-marks`
  refuses shipped code left out by a `cfg` that names `coverage`.
- **No list of tests, and no list of tests to skip.** A crate's tests are in the crate, and every crate is found by walking `rust/`
  (`find_manifests` in `rust/gate/crates/rustc_base/src/lib.rs`). A kept skip list went stale within a day (feature 135). No check.

## Constants

- **No magic string and no constant that depends on the machine in production code.** The repository's root above all is asked of git,
  never written out: it was `/gm-assistant` and is now `/diagram`. No check; `/diagram` is still written in places, for one in
  `rust/guard/shared/text/src/layout.rs` (seen 2026-12-19), which is no model for new code.

## Comments

<!-- PROCESS: CODE_COMMENT_SAYS_WHY.why_never_history -->
A comment says why the code exists or what would surprise its next reader: no restatement of the code, no account of how it came to be,
no person's name. A reason is never dropped with the history around it. No check. The standard:
`docs/process/CODE_COMMENT_SAYS_WHY/`.

## A list that repeats the code is derived from it

(The GM's direction, 2026-08-16.)

<!-- PROCESS: FILE_LINE_CAP.repeating_list_derived -->
- **When a file's bulk is a list whose rows repeat what the code declares elsewhere, derive the list; do not split the file.**
  Repeated information does not shrink by being divided.
- **The line is information, judged fact by fact, not file by file.** A list that states real decisions - an order of execution, a
  choice of members, a note that stands nowhere else - is data and stays. A row that could be generated from the code it points at goes.
  Where one file mixes the two, derive the first kind of fact and keep the second.
- **A safety property the list gave moves into a test** that fails loudly, proven to fire on a made-up case before it is trusted.
- **The order of work**: count who reads each name, since most of a grown list has no reader and simply goes; write the test of the
  surface against the file as it stands; derive; run the gate. The worked example is `F027`: 3,148 lines of
  Python imports became 63 with no reader changed.

No check finds such a list; the file-length check's refusal sends a reader here in other words.
