## Clippy's two sets denied (2026-11-07, 444 request.md, "Every check, sorted"; 449 T001)

- **Weighed**: which Rust tool takes the place of each Python check.
- **Taken**: `few_lints_allowed`'s two denied sets, one for one with the Python linter.
- **Reopens**: the GM's word.

## The tools' own profile (2026-11-11, 449 T95)

- **Weighed**: cargo's release profile, the dev profile, or a profile of the tools' own with incremental compilation, each timed.
- **Rejected**: the dev profile: it rebuilt more slowly, 2.7 to 6.0 s, and compiled the guard twice.
- **Rejected**: opt-level 1, 0.3 to 0.5 s off a rebuild for heavy commands 30 to 60% slower; `lto = "off"`, no faster to build and 15 to
  40% slower to run; `codegen-units = 256`, which incremental compilation already sets.
- **Taken**: `tools_incremental`.
- **Reopens**: a one-line edit's rebuild of a tool back over the 8 s it took at best before.

## The linker, and less debug information (2026-11-11, 449 T96; 2026-11-25, 451 T246)

- **Weighed**: the system's linker or `rust-lld`; full debug information, line tables alone, or none.
- **Rejected**: full debug information: one gate crate's test program was 136 MB with it.
- **Rejected**: line tables, taken by 449 T96 to keep a panic's place and the coverage report: 451 T246 found neither needs them.
- **Taken**: `linked_by_lld` and `no_debug_info`.
- **Reopens**: a toolchain that links with `rust-lld` by itself; a debugger or a backtrace coming into use here.

## One feature set a library (2026-11-26, 451 T325; 2026-12-20, 497 T06)

- **Weighed**: the sets made one in the manifests, by features named on the test call, or by cargo's own unification.
- **Rejected**: features named on the call: cargo refuses one for a crate reached only through another, 20 of the 41 pairs found.
- **Rejected**: cargo's own unification: the stable toolchain does not have it.
- **Taken**: `one_feature_set`, for our own crates by 451 T325 and for outside libraries by 497 T06, after 489 T47 found by hand the split
  no check had seen.
- **Reopens**: workspace feature unification in the stable toolchain.

## Two lints that read documentation comments (2026-12-15, 477 T580)

- **Weighed**: `missing_errors_doc` and `missing_panics_doc` denied or allowed once every comment is a plain `//`.
- **Rejected**: denied: they were red at 807 and 20 places, on every crate.
- **Taken**: both allowed, in `few_lints_allowed`.
- **Reopens**: documentation comments coming back.

## Our own crates unoptimized (2026-12-17, 477 T691)

- **Weighed**: opt-level 0, 1 or 2 for the workspace's crates, in the trials of 477 T655 and 477 T661.
- **Rejected**: 2 everywhere, set on 2026-11-07 for the map crates: the process crates paid for it at each clean build.
- **Rejected**: 1: it cut the crates' compile time by 3%.
- **Taken**: `own_crates_unoptimized`. The same day the repair of 477 T691 put the guard back at 2. Its crates split off by 494 T41,
  501 T46 and 501 T94 kept the entry, and 502 T02 added `minijinja` at 0.
- **Reopens**: 489 T49, open: the crates the guard shares with the gate at 2, on the figures of 477 T735. It names `l7r_shared`, which
  494 T40 has split since. Also a crate whose tests take twice as long at 0, by a trial of both.

## Two pedantic lints allowed (2026-12-17, 477 T680)

- **Weighed**: `similar_names` and `case_sensitive_file_extension_comparisons` allowed, or kept and mended by hand.
- **Rejected**: kept, for `why.md`'s reason. The task left the choice to the session.
- **Taken**: both allowed, in `few_lints_allowed`, as a deliberate departure from the pedantic set.
- **Reopens**: a fault that either lint would have caught.

## An ident of its own (2026-12-25, 528 T09)

- **Weighed**: an ident for each of the survey's three findings, one for all, or a standing ident: `GUARD_CRATE_NOT_DEPENDED_ON`,
  `COMPILER_RUNS_SUPERVISED` and `CHECKS_RERUN_ONLY_WHAT_CHANGED`.
- **Rejected**: one each: they share one rule and one reason, a setting of the workspace kept or dropped on its measured cost.
- **Rejected**: the standing three: they decide which crate may name the guard, how a running compiler is watched, and when a check runs
  again. None decides what a compile is asked to do, and none would be weighed again if a setting moved.
- **Taken**: this ident, with `no_debug_info`, `tools_incremental` and `linked_by_lld`, which the same files carry, beside the findings'
  three. No behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T05-15-27Z/` - the settings as the card has them, one linker line, and no crate's lint table differing:
    69 crates take the workspace's and 21 hold a table of their own with the same words.
- **Reopens**: a build setting found in these files that the card does not hold.
