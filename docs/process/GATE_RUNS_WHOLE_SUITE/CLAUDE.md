The gate runs whole: no picked subset of tests stands in for it, and no `make quick` runs whole beside it

- `whole_before_gate`: a hand-picked subset of tests (`ONLY=`) is no check before the gate; `ONLY=` is for iterating. Before
  `make done`, run each crate you touched whole: `make rust-test CRATE=<dir>`, with no `ONLY=`. A builder's run before the lane's
  gate is `make builder-checks`, which runs the tests that reach its change. No guard holds this rule, so it has no escape.
- `probe_or_survey`: a run that asks whether anything broke may stop at its first failure. One that asks how far a change reached runs to the
  end and reports every failure, as the gate does. A run that stopped early never stands for the tests it did not reach.
- `quick_folded`: in a command that runs both `make quick` and `make done`, `quick` is rewritten to `make doc-checks`, with a notice:
  `done` skips some of quick's text and ident checks and covers the rest of quick. Nothing is refused. Instead: `make quick`
  while iterating, `make done` once at the end.
- `unsure_left_alone`: a command naming both that the guard cannot rebuild exactly runs unchanged, never refused and never guessed
  at.
- `reasoned_escape`: `GATE_OK="<why>" make quick && make done`, or `# GATE_OK: <why>` at the command's end, runs both as typed, for
  a command that truly needs the two, such as a comparison of them. Any Bash command that uses `GATE_OK` with no
  reason, or one under two words or eight characters, is refused, whether or not it runs either target (`make done  # GATE_OK` is);
  give the reason and run it again. A mention of the token is no use of it (`GUARD_ESCAPE_STATES_REASON.used_not_mentioned`).

`quick_folded` and the two after it are the gate-hooks guard's (`rust/guard/command_rules/src/guards/gate_hooks.rs`), on Bash
calls alone. How often a full gate runs is `EXPENSIVE_RUN_NOT_REPEATED`'s.
