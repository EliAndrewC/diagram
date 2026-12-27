# What it would cost a builder to run the tests that read a document it changed (S1577, 2026-12-26)

The question: `make builder-checks` tests only the crates `CRATE=` names. Should it also test each crate that declares, by `reads` in its
`Cargo.toml`, that its tests read a document or a setting the work changed?

**What it would add** (`replay.py`, run in a tree of the repository). Of the 1,288 commits of a task on `develop` from 2026-12-23 to
2026-12-26, 253 changed a document or a setting read by a crate they did not change: 703 crate runs, 0.55 a commit, nine at most. 108 of the
253 changed no Rust, so their builders compiled nothing. Left out: files under `scripts/`, `tests/` and `rust/`, the Makefile, and the
crates that declare the whole tree (`.`). `develop` was read at 2026-12-27T00:30Z, about; a later run counts what
has landed since. With the scripts and the Makefile counted it is 558 commits and 2.96 crates a commit.

**What one costs.** `make rust-test CRATE=rust/gate/crates/review_ledger ONLY=reviews::agent_sync` took 121 s at a load of 60, one run. At
that price 703 runs are about 24 hours of builders over the four days; how much of it a builder waits for was not measured.

**What it would catch** (`tally.py`, over the 1,909 logs of promotion runs written since 2026-12-12, each panicking test that names the
tree in its own body). One test of a document was red in three separate faults: `every_agent_file_carries_its_sources_as_they_are`
(check-3227, 3926, 4034). The other tests it lists were red in one or two faults each, several of them for a script or for the clock and
not for a document. The changes behind check-3227 and check-3926 held no Rust, and check-4034's changed comments and documents
alone, for all of which `make builder-checks` compiles nothing. So the wider choice would have caught none of the three.

**The reds the task names.**

| repair | batch | what it was |
|---|---|---|
| r711 | check-3863 | an arbiter's commit, no builder's; the test is a scan of `make static` since 491 T30 |
| r721 | check-4025 | 529 T09 brought the test that asks a setting's place, at 14:03; S1539 had added its setting at 13:52, before there was such a test |
| r723 | check-4034 | the agent files, above |
| r724 | check-4050 | a setting deleted (503 T103) under `Deletion safe:`, which compiles nothing and leaves its test to promotion; the test that went red is of a crate the change itself touched |

Settings: since the test of their places stands, three commits have added a row to `docs/settings/knobs.json` (a20396029b, 613f9b3aac,
5a0fd8bcec). None left out its place.
