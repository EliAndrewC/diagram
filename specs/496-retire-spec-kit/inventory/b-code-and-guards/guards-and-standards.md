# Principle XVIII and the Technical Standards: the rows

Load this file when: you need the ruling on a rule of constitution Principle XVIII, "A Guard Ships With Its Test, And That Test
Runs", or of its Technical Standards. How a rule was ruled, and the clauses holding none:
[the unit's head file](../b-code-and-guards.md). `04-writing-a-guard.md` is `rust/guard/guide/04-writing-a-guard.md`.

## Principle XVIII

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| XVIII-01a | 2190, 2195-2197, 2221 | a guard whose command stands in `scripts/hooks/`, is linked in `tests/hooks/` or is named in the `hooks-test` recipe has a test suite, or the gate is red (GM 2026-08-24) | enforced | the Makefile's `hooks-test`: "GUARD WITHOUT A TEST", and the run fails |
| XVIII-01b | 2190 | the same for every other guard, gate check and refusal | wanted | Home: `04-writing-a-guard.md`, which says "a guard without one turns the gate red"; that is true of XVIII-01a's alone. A new guard module with no link in `tests/hooks/` is not named: `scratch_sweep_hooks` is one today. A Rust check owes its lines a test (X-05a), which is less than a suite. T09, 2026-12-19: stands in `04-writing-a-guard.md`, its opening. |
| XVIII-02a | 2191, 2199-2201, 2221-2222 | the suites on that roster run in the gate | enforced | the Makefile's `done`, whose phases after the static checks are `hooks-test counters-inert`. `HOOK_SUITES_RUN_BY_CHANGE` narrows it: "a change that touches no guard's dependency runs none of their suites" |
| XVIII-02b | 2191, 2199-2201 | every suite written is on it: a test nothing runs cannot fail | wanted | Home: `04-writing-a-guard.md`, which lacks it. Not so today: nothing runs `test-check-tool-signals.sh`, `test-disk-floor.sh` or `test-record-edit-gate.sh`, and `test-disk-floor.sh` has a failing case (run by hand, 2026-12-18). T09, 2026-12-19: stands in `04-writing-a-guard.md`, its opening. |
| XVIII-03 | 2195-2196, 2205 | the test fails when the guard is deleted: it fires on the case the guard is for | wanted | Home: `04-writing-a-guard.md`, "When you add a guard"; stands there ("prove it FIRES by deleting it and watching a test go red"). No check found. T09, 2026-12-19: stands in the home named, unchanged. |
| XVIII-04 | 2206-2208 | the test also shows the guard quiet on correct work | wanted | Home: the same paragraph, which lacks it as a duty of the test. The case tables in `rust/guard/src/guards/case_tables/` state it for themselves. T09, 2026-12-19: stands in `04-writing-a-guard.md`, "When you add a guard". |
| XVIII-05a | 2212 | a mention of an escape token is no escape | enforced | `GUARD_ESCAPE_STATES_REASON`: "a token escapes a guard only where it is used as an escape, never where it is mentioned"; `rust/guard/shared/src/escape.rs`, its test `a_mention_is_not_an_escape` |
| XVIII-05b | 2212-2215 | a guard matches an invocation, never a mention: at a command's position, the operator beside its target, calls read from the syntax and not by searching the text | wanted | Home: the same paragraph; stands there ("match INVOCATIONS not mentions"), without the three ways to do it. The shared readers do it for a guard that uses them (`rust/guard/shared/src/shape.rs`, `spelled.rs`); nothing makes a guard use them. T09, 2026-12-19: stands in `04-writing-a-guard.md`, "When you add a guard". |
| XVIII-06 | 2210, 2215 | the case that fooled a guard goes into its table of cases | wanted | Home: the same paragraph, which lacks it. T09, 2026-12-19: stands in `04-writing-a-guard.md`, "When you add a guard". |
| XVIII-07 | 2217-2219 | a guard checks its escape before anything else, or it blocks its own repair | wanted | Home: the same paragraph; stands there ("check the ESCAPE FIRST"). No check found. T09, 2026-12-19: stands in the home named, unchanged. |

No words of the GM's are quoted in this principle; it is dated GM 2026-08-24.

## Technical Standards

A line that repeats a clause of Principle X is on that clause's row, named in the head file.

| id | lines | the rule | ruling | ground, or home |
|---|---|---|---|---|
| TS-01 | 2279 | the Python is 3.14, the container's own | dropped | no Python file of ours is left in the code: the last the text names, `scripts/gates/codeid.py`, is deleted. Three scripts still run a few inline lines on the system's `python3` (`scripts/take-tip.sh`, `scripts/gates/review-tree.sh`, `scripts/container/install-onnxruntime.sh`), and none asks for a version. T08, 2026-12-19: stays dropped, on this ground. |
| TS-02a | 2281 | `resvg` alone draws a picture from an SVG; there is no fallback | wanted | Home: `docs/process/container.md`; stands there ("deliberately no rsvg-convert fallback"). The engine draws with the `resvg` crate, pinned in `rust/Cargo.toml`. T09, 2026-12-19: stands in the home named, unchanged. |
| TS-02b | 2281-2282 | the DejaVu faces, and `resvg`, are installed | enforced | `scripts/container/setup-dev-env.sh`, which installs them and tests for each |
| TS-03 | 2287-2288 | `l7r/` never gains an `__init__.py` | dropped | it kept Python's import of the webapp's half of `l7r` working, and no Python file is left under `l7r/` to import. The test that held it (`tests/test_namespace_portion.py`) went with pytest. `l7r/diagram/CLAUDE.md` still states the rule and names that test: T09 corrects it if this stays dropped after T08. T08, 2026-12-19: stays dropped, on this ground. |
| TS-04 | 2300 | tests live under `tests/`, laid out as the source is | dropped | not so since pytest went: `tests/CLAUDE.md` says "The tests are Rust: each crate's own", and `tests/` holds the guard suites and fixtures. T08, 2026-12-19: stays dropped, on this ground. |
| TS-05 | 2302-2306 | a found defect becomes a unit test of the placer first; a check of the finished map is added only where a later stage can undo the placer (GM 2026-08-28) | wanted | Home: `docs/guidance/engine/gate.md`, "Where a rule goes now"; stands there in other words ("a property of a FINISHED map that no single placement owns"), without the GM's. His words: see below. T09, 2026-12-19: stands in `docs/guidance/engine/gate.md`, "Where a rule goes now", the GM's words added. |
| TS-06 | 2306-2308 | a kept check proves it fires on a rolled map broken in one deliberate place, not on a frozen manifest | wanted | Home: `docs/guidance/engine/gate.md`, which lacks it. `docs/guidance/engine/pool.md` has the half on frozen manifests. The hamlet's checks do it (`a_planted_break_is_named`, `rust/phases/src/driver/check/tests.rs`); nothing asks it of a new one. T09, 2026-12-19: stands in `docs/guidance/engine/gate.md`, "Where a rule goes now". |
| TS-07 | 2308-2309 | what is left of `pool/regressions/` awaits the GM's ruling | dropped | the directory is gone; DW-20 rules on the same corpus. T08, 2026-12-19: stays dropped, on this ground. |
| TS-08 | 2316-2318 | the project stands at the repository's root: the engine in `l7r/diagram/`, shipped maps in `pool/<tier>/`, the frozen exhibits in `legacy-hand-authored-pool/<tier>/` | wanted | Home: `CLAUDE.md`, "Folders"; stands there, with the engine's Rust, which this text leaves out. T09, 2026-12-19: stands in the home named, unchanged. |
| TS-09 | 2319-2321 | the GM's setting notes are read from `/host-l7r-repo` and its `gm-assistant/setting/` | wanted | Home: `CLAUDE.md`, its opening; stands there. "Mounted read-only" is not so in this container, where the mount is writable (`mount`, 2026-12-18), so the words are not to be carried. T09, 2026-12-19: stands in the home named, unchanged. |
| TS-10a | 2321 | `l7r.md` is never edited from here | wanted | Home: `CLAUDE.md`, its opening ("Nothing here edits them"); stands there. Not enforced: `HOST_REPO_NO_GIT_WRITES` was opened and says "Editing its files stays legal". T09, 2026-12-19: stands in the home named, unchanged. |
| TS-10b | 2319-2321 | nor are gm-assistant's setting notes, in its main tree | enforced | `GM_ASSISTANT_TREE_UNWRITTEN`: "An edit, or a Bash write, in `/host-l7r-repo/gm-assistant`'s main tree is refused" |
| TS-11 | 2325-2326 | no secret value is committed | wanted | Home: `CLAUDE.md`, "Worktrees". No owner and no check found: X-06d's ignore line stops one file name, and nothing reads a commit for a secret. T09, 2026-12-19: stands in `CLAUDE.md`, "Worktrees". |
| TS-12 | 2324-2325 | `development-secrets.ini.example` stays in the repository with empty values | wanted | Home: that file's own first line, which says how it is used and not that its values stay empty. They are empty today. T09, 2026-12-19: stands in that file's first line. |

## The words these rows quote

**TS-05**, the GM 2026-08-28 (feature 141; constitution lines 2304-2306), on a check that measures again what a correct placer
guaranteed, then on a label checked again after later additions:

> wastes time with no benefit

> is an example of a useful automated check
