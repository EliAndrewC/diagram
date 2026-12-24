The gate runs whole: no picked subset of tests stands in for it, and no `make quick` runs beside it

- `whole_before_gate`: a run of selected tests is no check before `make done`. Run each crate you touched whole first: `make
  rust-test CRATE=<dir>`, with no `ONLY=`; `ONLY=` is for iterating. No guard holds this, so it has no escape.
- `quick_folded`: a command that runs both `make quick` and `make done` is rewritten to run `make done` alone, with a notice that
  `quick` was dropped. Nothing is refused. Instead: `make quick` while iterating, `make done` once at the end.
- `unsure_left_alone`: a command naming both that the guard cannot rebuild exactly runs unchanged, never refused and never guessed
  at.
- `reasoned_escape`: `GATE_OK="<why>" make quick && make done`, or `# GATE_OK: <why>` at the command's end, runs both as typed, for
  a command that truly needs the two, such as a comparison of them. With no reason, or one under two words or eight characters, the
  command is refused; give the reason and run it again.

`quick_folded` and the two after it are the gate-hooks guard's (`rust/guard/command_rules/src/guards/gate_hooks.rs`), on Bash
calls alone. How often a full gate runs is `EXPENSIVE_RUN_NOT_REPEATED`'s.
