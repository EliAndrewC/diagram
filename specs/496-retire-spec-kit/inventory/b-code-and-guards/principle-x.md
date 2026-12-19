# Principle X, "Code Discipline": the rows

Load this file when: you need the ruling on a rule of constitution Principle X. How a rule was ruled, and the clauses holding none:
[the unit's head file](../b-code-and-guards.md). A row's number is its clause's. `rust-code.md` is
`docs/guidance/engine/rust-code.md`, a document T09 would write; the head file says why.

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| X-01a | 1184, 2291 | the lint passes on all production code | enforced | the `rust lint` step of `scripts/gates/static-run.sh` (clippy, warnings refused), `all` and `pedantic` denied by `[workspace.lints.clippy]` in `rust/Cargo.toml`. A red lint fails `make done`; the correctness tier only reports it |
| X-01b | 1184, 1192 | one lint tool and one formatter, their settings in git, no other run beside them | wanted | Home: `rust-code.md`. `docs/guidance/engine/rust-tooling.md` names clippy and rustfmt but not that they are the only ones. No check found. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "Lint and format". |
| X-01c | 1315-1317, 2292 | an exception to any lint says why | enforced | `allow_attributes_without_reason`, denied in `rust/Cargo.toml`'s `[workspace.lints.clippy]` and in the manifests of `rust/guard` and `rust/phases`. X-12b is its case for a long function. Added by T07 |
| X-01d | 2292 | and is written `#[expect(...)]`, which fails once it is not needed, not `#[allow(...)]` | wanted | Home: `rust-code.md`. `docs/guidance/engine/rust-tooling.md` gives the form for the function cap alone. No check found: 23 lines open with `#[allow(` beside 692 with `#[expect(` (`git grep`, 2026-12-18). Added by T07. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "Lint and format". |
| X-02 | 1192, 2293 | the format check passes | enforced | the `rust format --check` step of `scripts/gates/static-run.sh`; `RUST_FORMATTED_ON_COMMIT`: "Every commit, in every tree of the repository, formats its staged Rust files as it is made" |
| X-03 | 1196 | types are strict, every public function's signature typed, new code from its first day | enforced | the Rust compiler, which each crate's build, lint and tests run; `rust-tooling.md`'s types row: "dropped, replaced by the compiler" |
| X-04a | 1207 | new non-trivial behavior is written test first: the test fails, then the code lands | wanted | Home: `scripts/container/builder/common.md`. DW-10 is the same rule with another home: see the head file. A `fix` brief's SHAPE line says it ("a bug or new behavior: red-first", `rust/gate/crates/task/src/builder_brief.rs`); nothing checks that it was done. T09, 2026-12-19: stands in `scripts/container/builder/common.md`, "Code". |
| X-04b | 1209 | a bug fix begins with a failing test that reproduces the bug | wanted | Home: `scripts/container/builder/fix.md`, which says "red-first"; stands there. `l7r/diagram/CLAUDE.md`, "A check before the fix", says it for a defect the GM names. No check found. T09, 2026-12-19: stands in `scripts/container/builder/fix.md`. |
| X-04c | 1210 | trivial code (an accessor, a plain data type, a transform with no logic) needs no test first | wanted | Home: X-04a's. Its coverage is owed all the same (X-05a). T09, 2026-12-19: stands in X-04a's home. |
| X-04d | 1212 | where practical a `test:` commit precedes the `feat:` or `fix:` one | dropped | not how work is committed: a builder hands in one commit, and none of the 15,782 commits on `origin/main` since 2026-11-01 opens `test:` (measured 2026-12-18, `git log --format=%s`). The clause says the order of work is the principle, and that is X-04a. T08, 2026-12-19: stays dropped, on this ground. |
| X-05a | 1217-1226 | 100% line coverage on everything, from the day it lands, with no opt-in (GM 2026-09-02) | enforced | `COVERAGE_FLOOR_FULL`: "The whole gate does not finish green below 100% line coverage"; the `rust cover` step. VI-05 is the same rule. The GM's words: see below |
| X-05b | 1227-1240 | what is measured is derived, never a list someone keeps | enforced | `crates` and `find_manifests` in `rust/gate/crates/rustc/src/rustc.rs`: with no crate named, every package under `rust/`. DW-24 is the same thought for tests |
| X-05c | 1242-1253 | the engine code the Rust port replaces is exempt, each file listed with its reason (GM 2026-11-02) | dropped | the Python engine is gone and `docs/settings/coverage-exempt.json` has no entry. `rust-tooling.md`: "no Rust file is ever exempt". The decision stays in `COVERAGE_FLOOR_FULL`. The GM's words: see below. T08, 2026-12-19: stays dropped, on this ground. |
| X-05d | 1254-1257, 2309 | a module at an external boundary is tested on saved responses, not on a mock of the transport, the fixtures in a `fixtures/` directory beside its tests | wanted | Home: `rust-code.md`. VI-06 is the same rule with another home: see the head file. No check found. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "Tests". |
| X-05e | 1257-1259 | a boundary that cannot be reached has its exclusion stated where it is made, and the module is still measured | wanted | Home: X-05d's. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "Tests". |
| X-05f | 1225, 2295, 2370-2371 | a crate's lines are covered by its own tests, not by another crate's | enforced | the `rust cover` step, `rust/gate/crates/rustc/src/rustc/cover.rs`: "100% of a crate's lines by its own tests". Added by T07 |
| X-06a | 1261-1265 | no crate is used that no manifest declares | enforced | cargo, which does not build such a use |
| X-06b | 1261-1263, 2296 | an outside crate is pinned in `rust/Cargo.toml`'s `[workspace.dependencies]`, and a gate crate names it only as `{ workspace = true }` | wanted | Home: the header of `[workspace.dependencies]` in `rust/Cargo.toml`, which says the second half; stands there. No check found; every gate crate's manifest follows it today (read by `awk`, 2026-12-18). T09, 2026-12-19: stands in the home named, unchanged. |
| X-06c | 1264-1268 | `rust/Cargo.lock` is tracked | wanted | Home: `.gitignore`, beside its `!rust/Cargo.lock`; stands there. It is tracked; nothing found fails if it stops being. Three comments in `rust/Cargo.toml` (lines 42, 47 and 59) still say it is not tracked: T12 corrects them with this row's citation. T09, 2026-12-19: stands in the home named, unchanged; T12 repoints its citation. |
| X-06d | 1270, 2324 | `development-secrets.ini` and files like it stay gitignored | enforced | `.gitignore`'s `development-secrets.ini` line, which holds in any directory (`git check-ignore`, 2026-12-18). It holds that name alone; any other secret is TS-11's |
| X-07 | 1273 | no exception is swallowed: re-raise, log or handle a known type | dropped | the principle's opening binds this clause to the Python, and no Python file is left in the code (a few inline lines in three scripts: TS-01). Nothing says the same of a Rust error thrown away; whether to want that is for T08. T08, 2026-12-19: stays dropped: it bound the Python, and a like rule for the Rust would be a new rule, not one this feature moves. |
| X-08 | 1277 | no `print` in production code | dropped | as X-07: it binds the Python alone, and printing is how the Rust tools, all command-line programs, answer. T08, 2026-12-19: stays dropped: printing is how the command-line tools answer. |
| X-09 | 1281, 2312 | a test's name says the behavior, not the implementation | wanted | Home: `rust-code.md`. No owner found. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "Tests". |
| X-10 | 1285, 2312 | one test over a table of variant inputs, not a family of near-identical tests | wanted | Home: `rust-code.md`. No owner found. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "Tests". |
| X-11 | 1290 | no magic string or environment-dependent constant in production code; the repository root is derived from git, never written out | wanted | Home: `rust-code.md`. No owner and no check found. `/diagram` is written out in code today, for one in `rust/guard/shared/src/layout.rs` and `session.rs`. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "Constants". |
| X-12a | 1309-1315, 2291 | no function past 100 lines (the GM 2026-10-10: "Please go with 100") | enforced | clippy's `too_many_lines`, denied in every crate, at the root `clippy.toml`'s 100; `make builder-checks` asks it earlier (`rust/gate/crates/rustc/src/rustc/fn_length.rs`). No live ident holds the decision: `PYTHON_FUNCTION_STATEMENT_CAP` is retired |
| X-12b | 1299-1300, 1315-1317 | a longer function says at its definition why it must stay one body | enforced | the same lint with `allow_attributes_without_reason`, also denied: an exception with no reason is refused |
| X-12c | 1300-1304 | a function is measured in statements, never raw lines | dropped | replaced, as the clause says: the Rust cap "counts LINES, not logic units". T08, 2026-12-19: stays dropped, on this ground. |
| X-12d | 1304-1307 | no ten-line-function dogma: cutting too small damages a design more than length does | wanted | Home: `rust-code.md`. `PYTHON_FUNCTION_STATEMENT_CAP` was opened and does not say it. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "Functions". |
| X-12e | 1319-1323 | why 100 and not the default 50 | wanted | Home: `rust-code.md`, beside X-12a's cap: the survey is `specs/370-function-length-gate/research.md` R1, and the retired ident's row is the only decision that gives it. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "Functions". |
| X-13a | 1333-1356 | a Rust file past 1,000 raw lines fails the gate and the push, a test file as any other | enforced | `FILE_LINE_CAP`: "A source file past the 1,000-line bar fails the gate and the push"; `rust/gate/crates/checks/src/checks/file_scale.rs`, which leaves no test file out. Its guard row still says "a Python file": T09 corrects it |
| X-13b | 1333 | the same for a source file that is not Rust | wanted | Home: `FILE_LINE_CAP`. The check reads `.rs` alone, and two files are over today: the `Makefile` (1,888 lines) and `tests/hooks/test-sync-with-main.sh` (1,185), counted by `wc -l`, 2026-12-18. T08, 2026-12-19: stays wanted: the cost it names, a whole file read for one part, is the same in any language. A task widens the check and deals with the two files over it. T09, 2026-12-19: stands in `FILE_LINE_CAP`'s decision and its check, by T28. |
| X-13c | 1345-1348 | a split file becomes a directory whose `CLAUDE.md` indexes its parts with a "look here when" line each | wanted | Home: `FILE_LINE_CAP`. The check's refusal prints it, and `FILE_LINE_CAP` says only that the refusal does. Nothing checks the index. T09, 2026-12-19: stands in `FILE_LINE_CAP`'s decision. |
| X-13d | 1360-1368 | one ordered dataset may stay large, with `FILE_SIZE_OK: <reason>` of 40 characters in its first 40 lines, and `make audit` lists each | enforced | `file_scale.rs` (`MARKER`, `MIN_REASON`, `HEADER_LINES`); the Makefile's `audit`, which runs its `--list` |
| X-13e | 1369-1371 | the exemption is for ordered data alone | wanted | Home: `FILE_LINE_CAP`, which calls it "the clause's own carve-out" and so needs the words once the clause is gone. The clause says no check can judge it. T09, 2026-12-19: stands in `FILE_LINE_CAP`'s decision. |
| X-14a | 1376-1387, 1395-1402 | a list that restates what the code declares is derived from the code, not split; a list stating real decisions is data and stays, judged fact by fact | wanted | Home: `rust-code.md`. No owner found: only `file_scale.rs`'s refusal says it. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "A list that repeats the code is derived from it". |
| X-14b | 1387-1390 | a safety property the list gave moves into a test, proven to fire on a made-up case | wanted | Home: X-14a's. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "A list that repeats the code is derived from it". |
| X-14c | 1390-1395 | the order: count who reads each name, test the surface against the file as it stands, derive, run the gate | wanted | Home: X-14a's. The worked example is `specs/027-init-star-imports/`. T09, 2026-12-19: stands in `docs/guidance/engine/rust-code.md`, "A list that repeats the code is derived from it". |
| X-15a | 1408-1419, 1441-1447 | an overlap check on a map builds what does not change into an index once and asks it for each candidate, in new code and in code a profile shows costing time (GM 2026-09-08) | wanted | Home: `docs/guidance/engine/performance.md`, its part 1, "Shape one". `docs/process/efficiency-tooling/part-3.md`, section 9, has the rule whole, and T09 leaves it in one of the two. The GM's words: see below. T09, 2026-12-19: stands in `docs/guidance/engine/performance/part-1.md`, "Shape one", whole; `efficiency-tooling/part-3.md` points there. |
| X-15b | 1419-1425 | in a check the index prunes and the exact test decides; a placer may decide by a coarser, faster form | wanted | Home: the same file's part 2, "When a check is slow, INDEX it", and part 1, "Maps may change for speed"; stands there. T09, 2026-12-19: stands in the home named, and X-15a's. |
| X-15c | 1425-1437 | a change made for speed may move maps, held to the rules and the research claims, never to identical output (GM 2026-09-30, 2026-10-18) | wanted | Home: the same part 1, "Maps may change for speed"; stands there, the GM's words by pointer. The words: see below. T09, 2026-12-19: stands in `docs/guidance/engine/performance/part-1.md`, "Maps may change for speed", the GM's words added. |
| X-15d | 1437-1441 | any port or change may differ in its output so long as everything works (GM 2026-11-18) | wanted | Home: unit d's (T04), since the clause only points at Principle XIII. `docs/process/efficiency-tooling/part-4.md` has it in full. T09, 2026-12-19: stands in `docs/process/efficiency-tooling/part-4.md`, in full; XIII-04 (T11) is the same rule. |
| X-15g | 1436-1437 | a test that the new form answers as the old did is needed only where the answer is kept on purpose | wanted | Home: `docs/process/efficiency-tooling/part-4.md`, "Speed work may ALWAYS change maps"; stands there. Added by T07. T09, 2026-12-19: stands in the home named, unchanged. |
| X-15e | 1447-1449 | a plan that adds an overlap check says how it is indexed | wanted | Home: X-15a's; `efficiency-tooling/part-3.md` has it. Beyond that only the plan template asks. T09, 2026-12-19: stands in X-15a's home. |
| X-15f | 1449-1452 | no check and no review agent holds this clause, the GM having declined both for now | wanted | Home: X-15a's, so that nobody builds one unasked; `efficiency-tooling/part-3.md` has it, and `specs/218-efficient-overlap-checks/spec.md` D4 the later review he named. The GM's words: see below. T09, 2026-12-19: stands in X-15a's home. |

## The words these rows quote

**X-05a**, the GM 2026-09-02 (constitution lines 1218-1223):

> a new tool absolutely should silently owe one hundred percent coverage the day it lands. Going forward, we want one hundred percent code coverage, period. That was not previously the case. We now want that to be the case always. For tools, for our settlement generation, for the automated checks on our hand drawn diagrams, for everything.

**X-05c**, the GM 2026-11-02 (feature 448; line 1243):

> We can relax that for the engine code at this pooint since that's going away, so long as we maintain it for our other Python code not currently slated to be removed (tools, automated checks for hand-drawn maps, etc).

**X-12a**, the GM 2026-10-10 (feature 370; lines 1309-1310):

> Please go with 100

**X-15a**, the GM 2026-09-08 (feature 218; lines 1442-1445):

> We will need to take care to make sure that We do not have literally every item on the map checking for overlap with literally every other item. or anything silly like that

**X-15c**, the GM 2026-09-30 (feature 297; lines 1426-1430) and 2026-10-18 (feature 387; lines 1431-1434):

> it is perfectly acceptable for maps to change as a result of these optimizations. They do NOT need to remain identical in output

> if anything in our project guidelines says that maps can't change when making optimizations then we should strike it and say the opposite

> anytime we are trying to make things faster, it's always okay for maps to change, so long as the changes don't violate our research findings

**X-15f**, the GM 2026-09-08 (feature 218; lines 1451-1452):

> any code which involves overlaps or overlap checking gets reviewed by a subagent
