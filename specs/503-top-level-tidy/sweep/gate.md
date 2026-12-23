# The sweep of the gate's own `CLAUDE.md` files and its checks' (T07)

What was opened for each file, what was false, where the words that were cut stand, and the folders passed over. Read at 110a3b7d5d,
2026-12-22 (`rustc_base`, new on staging since, at 71f1b6ce85). What a module's own comment lacks is in [`gate-moves.md`](gate-moves.md), for T78.

## The files

| file | bytes before | after |
|---|---|---|
| `rust/CLAUDE.md` | none | 1,139 |
| `rust/gate/CLAUDE.md` | 15,065 | 8,276 |
| `rust/gate/crates/rustc/CLAUDE.md` | 13,588 | 3,324 |
| `rust/gate/crates/checks/CLAUDE.md` | 8,528 | 2,088 |
| `rust/gate/crates/reviews/CLAUDE.md` | 8,600 | 2,106 |
| `rust/gate/crates/claims/CLAUDE.md` | 8,419 | 2,251 |
| `rust/gate/crates/core/CLAUDE.md` | 7,670 | 2,157 |
| `rust/gate/crates/process_checks/CLAUDE.md` | 6,057 | 2,311 |
| `rust/gate/crates/process_checks/src/checks/decision_quiz/CLAUDE.md` | 4,646 | 1,123 |

## How each statement that stands was opened

| statement | opened |
|---|---|
| every path the nine files name | looked up in the tree by a script, the ones it could not place by hand |
| what each module of the six crates is for | the comment at the top of each `.rs` file under their `src/`, tests apart |
| what each of the gate's 51 crates is for | the top of its `src/lib.rs`, its `Cargo.toml` where that points there, and its row as it stood |
| that the crate table is whole | its names compared with the folders of `rust/gate/crates/`: the same 51 |
| each make target named | looked for among the Makefile's targets |
| the way from a verb to its crate; which verbs are programs of their own | `gate_program` and the arms above it in `scripts/gates/l7r-gate.sh`; `dispatch` in each `programs/*/src/lib.rs`; `rust/gate/src/tests.rs` |
| the task and land programs hold no lane crate | the tops of `programs/task/src/lib.rs`, `programs/land/src/lib.rs` and `programs/common/src/lane_ask.rs` |
| `path`, `workspace = true`, `testkit` | `rust/Cargo.toml`, the tops of `guard_deps/feature_sets.rs` and `outside_sets.rs` |
| a test that reads the tree declares it, or is refused | `undeclared_refusal` in `rustc/kept.rs`; the `readers` list in `checks/Cargo.toml` |
| a green result stands; `FRESH=1`; where it is kept | `rustc/kept.rs`; `FRESH_ESCAPE` in the Makefile; the folder `/diagram/.git/rust-checks` |
| `check <name>` and its module | the match in `checks.rs`: 25 names, five of them another crate's module |
| the spec lint's eleven checks | the numbered list at the top of `spec_lint.rs` |
| every crate of the gate builds on `core` | each `Cargo.toml` |
| a read under `docs/process/<IDENT>/` shows an agent the decision | the comment on it in `decision_quiz/bundles.rs` and `blind.rs` |

## What was false

- "Three crates beside it are not gate crates": the table under it named three crates in two rows, and `rust/phases` and `rust/guard` stand
  beside them too. `rust/CLAUDE.md` now lists what is under `rust/`.
- The "builds on" column was wrong for eight crates against their `[dependencies]`: `claims` lacked `research`, `plan` `reviews`,
  `process_checks` `plan`, `lane_dispatch` `plan`, `lane_batch` `claims`, `lane_snapshot` `claims` and `tree`; `arbiter` named `owed` and
  `lane` `lane_snapshot`, which only their tests use. It is cut: a `Cargo.toml` cannot be out of step with itself.
- `reviews` was described as `reviews owed` alone, and holds the ledger, the GM-review queue and the closing checks too.
- `checks` said `guard_part_links.rs` was a file; there is none.
- `under_load.rs` was said to end its run at the bound plus 20 s; the code says the bound plus twice its grace.
- "Mode A" is said in words.

## What was cut, and where it stands

- **The accounts of how a module works.** Each row was compared with the code by two scripts: every name, task number and figure in it
  looked for in the crate's sources; and each clause matched against every stretch of 16 lines of the gate's and the shared crates' sources.
  Of the clauses, 32 shared less than 62% of their weight of words with any one stretch (a GUESS at where to look, no measure of
  meaning); those of the eight files were read beside the code by hand. What no comment holds is in `gate-moves.md`.
- **The task numbers and dates** of the rows stand in the same comments, and in the history of the files.
- **"One entry a line"**: each table still has one module or one group a line. The rule that a new entry goes into its topic's part is
  replaced: the account goes in the module's own comment, one line here.
- **Why the gate's file was split** (115,765 bytes, 477 T110): `docs/process/process-decisions/part-8.md`.
- **Why the gate is many crates, and one program an area**: `rust/Cargo.toml`, `rust/gate/src/lib.rs`, `programs/common/src/lib.rs`.

**Kept as another file or a tool needs it**: no hook, script, agent file or guard quotes a phrase of these files, and none held a
`PROCESS:` comment of its own (the three hits are the word in prose). The table of parts (`| part | its rows |`) keeps its form where a crate
has a `guide/`, since `land_filing`'s `guides.rs` reads it. The files' module tables have a new heading on purpose: that tool moves rows
under the old one into the parts.

## Folders considered

| folder | verdict |
|---|---|
| `rust/` | given one: `embed`, `phases`, `parked` and `mode_a` do not say what they are |
| `rust/gate/programs/` | passed over: its folders are the areas' names, and `rust/gate/CLAUDE.md` says how a verb reaches one |
| `rust/gate/programs/checks`, `land`, `lane`, `measure`, `reviews`, `task` | passed over: four to six files each, `lib.rs` the whole of it |
| `rust/gate/programs/rest` | passed over: eight files, named for what they do |
| `rust/gate/programs/common` | passed over: seven files, `lib.rs` opening with what each is for |
| `rust/gate/src` | passed over: three files |
| `rust/gate/guide` | passed over: two files, both named in `rust/CLAUDE.md` |
| `rust/gate/crates` | passed over: `rust/gate/CLAUDE.md` is its list |
| `crates/process_checks/src/checks/process_idents` | passed over: the crate's own file says which of its files to open |
| the other folders under the six crates' `src/` | passed over: the crate's own file names them |
