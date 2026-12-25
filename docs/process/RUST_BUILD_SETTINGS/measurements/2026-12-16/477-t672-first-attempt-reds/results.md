# 477 T672: why lane batches are red at their first attempt in lint or coverage

Measured 2026-12-17 ~02:00Z (local 2026-12-16) by 477 T672's builder, nothing changed. Window: the lane's batches whose `batch`
event in `/diagram/.git/l7r-lane/lane.jsonl` stands on or after 2026-12-14 (lane-466 to lane-563, 98 batches), their first-attempt
logs `l7r-lane/attempts/lane-<n>-1.log` (87 present) and each one's `.lint-fix` sidecar (the lane's `make lint-fix` run before it
asks a fix-up builder).

## Method

- Red steps: `== static: <step> == RED` lines of each first-attempt log (`steps.txt`).
- Lints: each clippy error's first `-->` site and the lint its `-D` note names, deduplicated by lint and site, from the first
  attempt (`lint-first.txt`) and from the lint-fix sidecar, what was still red after the machine fixes (`lint-left.txt`).
- Coverage: `cover FAILED on <crate>` and `<file> - lines no test reaches: <lines>` (`cover.txt`), each line's text read at the
  batch's snapshot commit (`cover-lines.txt`).
- Crates: the `.rs` files the batch's `changes` commits touch (`git diff c^1 c`), against the crates red (`crates.txt`).
- What a builder runs: `make builder-checks` (Makefile line 1803) runs format, test, the dependents' `cargo check` and tests, the
  file-scale bar, spec-lint, process-idents and comment-form: no lint (`BUILDER_LINT=1` only on a lint-repair brief, 464 T153) and
  no coverage (451 T308, T381). `make builder-done`'s first pass runs no gate and no coverage (its own help text).

## Figures

- First attempts: 87 logs; 35 red at `make static` (1 also hooks-test), 3 red at preflight, 1 refused before running (spec-lint).
- The 35 static reds: rust lint 30, rust cover 28, rust format 1. Lint alone 7, cover alone 5, both 22 (plus 481's format).
- Batch to fixed: median 36 min (11 to 365) over the 35; fix-up builders' work in each (the lane's `fixup` and `fixed` events).
- Every red crate was a crate the batch's own changes touched (35 of 35; `crates.txt`, "red-outside-changed" empty) - but for
  lane-529/530, the one-comment-form sweep (477 T580), red on every crate for `missing_errors_doc`/`missing_panics_doc`, allowed in
  every workspace's lints since fix-up r558 (3f5af6b4d7).

### (a) Lint: what the lane's lint-fix left

Lint-fix sidecars stand for 29 of the 30 lint reds (lane-551 has none); after the machine fixes 28 were still red (lane-509 alone
clean; lane-534 clean on land, red on task). 46 distinct (lint, file) sites were left:

| lint | sites left | machine fix | what would end it before the fix-up |
|---|---|---|---|
| too_many_lines | 10 (101-157 lines; 484 485 490 531 534 539 542 559 560 562) | none | a no-compile function-length check over the delta's fns in builder-checks (T677); the split is the builder's |
| missing_errors_doc | 8 (529/530 only) | none | allowed since r558 - gone |
| format_push_string | 5 | none | a rule: `s.push_str(&format!(..))` to `write!(s, ..)` in lint-fix (T680) |
| similar_names | 4 | none | allow in the workspace lints, or rename by hand (T680) |
| format_collect | 3 | none | a rule: fold with `write!` (T680) |
| case_sensitive_file_extension_comparisons | 3 | none | allow (our paths' extensions are lower case), or `Path::extension` (T680) |
| doc_lazy_continuation | 3 | none | moot: no doc comments since 477 T580 |
| type_complexity | 2 | none | a type alias by hand |
| missing_panics_doc, dead_code, float_cmp, match_same_arms, many_single_char_names, unnecessary_wraps, unnecessary_get_then_check, assigning_clones | 1 each | none | by hand |

too_many_lines was the only lint left in 6 batches (485, 531, 534, 559, 560, 562) - the GM's 559, 560 and 562 among them - but in
each of those 6 a coverage red owed the fix-up builder anyway. The lint step itself, in the lane: green median 92.9 s, red 185.6 s
(own crates, `== static: rust lint` lines of every attempt since 2026-12-15, n=50 and 42).

### (b) Coverage: why the builder's check passed it

No builder ran any coverage: the first tier has none by design, so no narrower check passed the code - there was none to pass it.
Of the 28 cover reds:

- 24 batches named uncovered lines: 165 lines in 68 (batch, file) sites, 19 of them in test files. Kinds, read at the snapshot:
  an error or refusal branch no test drives (an io `map_err`, an `Err` arm: lane-481 own_tick/rows_filed/handoff, 485 pool_filed,
  531 tick.rs, 534 eject_revert, ...); an unreached fallback, default or early return (`continue`, `unwrap_or_else`, a closure
  passed and never called: 469, 486, 488, 489, 520, 521, 526, 560's Display arm, 561's `-j` arm, ...); whole new code no test
  calls (558 repair_held.rs, 24 lines; 486 claims.rs `carry_keys`); test-file lines never run (a closure argument, a panic arm).
- 4 were the coverage run's own tests failing (lane-484/485 `revive::...supervisor_watches_is_left_to_it`, 531 `tempdir::...
  a_waiting_child_ends_with_its_parent`, 513 shared), timing under the instrumented build.
- 4 sites were poll-until-deadline loops in tests whose sleep body runs only when the awaited thing is late (481 heartbeat and
  silent tests, 513 and 527 starting tests): coverage by timing, which a builder's own cover run could pass and the lane's fail (T679).
- Every red crate was a crate the batch changed; lane-559's red lay in a file outside its diff (lane's `runner/run/snapshot.rs`,
  made dead or unreached by T644's change to the lane crate's flow tests; fix-up r588's message), so a cover of the delta's files
  alone would miss it; a cover of the changed crates would not.

Price of a builder-side cover of its changed crates (T678): the lane's warm `cover tests <crate>` times, mean over 2026-12-15..17:
reviews 187 s, lane 74, land 48, shared 35, guard 34, task 31, rustc 15, the rest under 13 s, each report 1.5-4.7 s; plus the
crates' instrumented build in the builder's tree, not measured here (a coverage build of 1-9 crates added 0.96 GiB a live span,
477 T621's regression). Against it, each cover red cost its batch a fix-up builder and a second gate: batch to fixed median 36 min.

## Levers filed

- T677: a function-length check (the 100-line bar) over the delta's changed functions in builder-checks, no compile.
- T678: a builder-side coverage run over the crates its delta changed.
- T679: one wait-until helper for tests' poll loops, its loop covered by its own test.
- T680: lint-fix rewrite rules for format_push_string and format_collect; allow or keep similar_names and
  case_sensitive_file_extension_comparisons.

## Files

`steps.txt` (red steps per first attempt), `lint-first.txt`, `lint-left.txt`, `cover.txt`, `cover-lines.txt`, `crates.txt`.
