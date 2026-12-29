A crate is split where crates use different parts of it and a replay shows the cut pays, never for its line count

- `users_not_lines`: a crate of `rust/`, any of them, is parted by who uses which item, where one group of crates uses one part and
  another group the rest. A small crate may be cut so, and so may a part only a few crates use. Where the same crates use all of it, it
  stays whole, however long. No line count makes a cut owed.
- `saving_outweighs_cut`: before a cut is built, recent commits to `rust/` are replayed over it, nothing compiled, the record naming
  which commits, and it is built only where the recompiling saved outweighs the lines moved and the crate added. Once built, it is
  replayed again on the moved tree, and dropped if the saving does not show there. A cut made for compile memory rests on its measured
  compile peak instead. Otherwise: leave the crate whole, and record the cut with its figures and what would reopen it in
  `docs/process/audits/shared-crate-cuts.md` or `docs/process/audits/declined-rust-compile-levers.md`.
- `pieces_named`: after a cut, a crate names in its `Cargo.toml` the pieces it uses. No crate is left over the pieces to re-export
  them to the crates above.
- `answers_named_by_tests`: `karo_held_git`, which answers for git in tests, is named in `[dev-dependencies]` alone. Any other
  dependency table that names it, under its own name or by `package`, fails `karo-gate check guard-deps`, a step of `make static`.
  Instead: name `karo_git_seam`, which asks it the same questions. There is no escape.
- `program_per_area`: the gate's verbs are parted the same way, into seven areas (checks, measure, reviews, task, land, lane, rest),
  each a program built from its own crates alone, to which `scripts/gates/karo-gate.sh` hands the verb. The shared builds stay one
  whole `karo-gate`, which answers every verb. A new verb goes in one area's arm of `gate_program` and in that program's `VERBS`; a
  test fails where the two differ or two programs hold one verb.

`program_per_area` is held by a test and `answers_named_by_tests` by a check; the others are judged by whoever proposes the cut. None
has an escape.
