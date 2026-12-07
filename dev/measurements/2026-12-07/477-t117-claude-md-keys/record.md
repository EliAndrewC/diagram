# 477 T117: does a crate's own CLAUDE.md belong in its kept keys and its `make rust-changed` pick?

Measured 2026-12-07 in the pool tree `/diagram/.worktrees/b2`, at `e6160779b9`, one cargo job at a time.

## What a CLAUDE.md edit cost before the fix

Method: `make rust-test CRATE=rust/gate/crates/lane` three times, `time` around each - a first run, a second with nothing changed,
then a third after one empty line appended to `rust/gate/crates/lane/CLAUDE.md` (the file restored after).

| run | what moved | outcome | wall |
|---|---|---|---|
| 1 | (first run in the tree) | 953 tests ran, 67.00 s of tests | 204.1 s |
| 2 | nothing | `test unchanged on rust/gate/crates/lane - its last green result stands` | 0.8 s |
| 3 | one line of `crates/lane/CLAUDE.md` | the test build asked again and all 953 tests ran, 58.45 s of tests | 60.0 s |

A CLAUDE.md moved the crate's test key (`kept.rs`'s `inputs`: every file its directory holds most nearly), and the binary key did
not save it: the tests ran again. The lint, coverage and dead keys read the same `inputs`, and `changed.rs`'s `owns` picked the
crate for `make rust-changed` and `make lint-changed` the same way.

## How often a CLAUDE.md edit was the only thing moving a crate

Method: `git log --no-merges --since=2026-11-20 --until=2026-12-07T11:00 -- rust/gate/CLAUDE.md` (before 477 T110 split it), and
for each commit `git diff-tree --name-only -r`: did it change another file the gate binary crate owns (under `rust/gate/`, not
`rust/gate/crates/`), and another file under `rust/`?

- 264 commits edited `rust/gate/CLAUDE.md`;
- 245 of them (93%) changed no other file of the gate binary crate: the crate `rust/gate`'s keys moved for its notes alone;
- 2 changed no other file under `rust/` at all.

Since T110 the same row edits fall to the 28 crates whose rows they are (`lane`, `land`, `rustc` the largest by row bytes), most
with code of that crate in the same change - but a hand-in that edits only rows, or rows of a crate it does not code in, re-tests
and re-lints that crate.

## Does any test read a crate's own CLAUDE.md?

Method: `grep -rln 'CLAUDE.md' rust --include=*.rs`, each hit read; `include_str!`/`include_bytes!` naming a CLAUDE.md searched.

- No crate compiles a CLAUDE.md in.
- The tree-wide document checks that read CLAUDE.md files are `checks`' (house style, research pointers, file scale, the one root
  CLAUDE.md), and `checks` declares `reads = ["."]`, so a CLAUDE.md is its input through the declared reads, not through ownership.
- Every other hit is a fixture's path or a rule that excepts CLAUDE.md (`record.rs`'s canon, `land` carry's registries, core's
  `runs_in`, which treats a CLAUDE.md as never running since T110).

## Decision

A directory's CLAUDE.md is no crate's own input (`changed.rs`'s `notes`): `kept.rs`'s `inputs` and `changed.rs`'s `owns` leave it
out, but where a crate compiles it in (the test key's includes, `owns`'s `compiled_in`) or a declared read covers it. Pinned by
`rustc::tests::changed::a_crate_s_claude_md_is_no_input_of_its_own_unless_compiled_in_or_declared_read`, red on the old code at the
kept key (a's test build asked again) and, with the key fixed alone, at the pick (`1 of 2 crate(s) ... - rust/a`).
