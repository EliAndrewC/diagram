A Python function past 100 statements is split, or says why its body must stay one

RETIRED 2026-11-10: the check that held these rules was deleted with the project's Python, so nothing fires today. A Rust function's cap is
`FUNCTION_SPLIT_BY_STEPS.hundred_line_cap`.
The rules as decided:

- `statements_capped`: a function past 100 statements, as ruff counts them (`PLR0915`), fails the gate and every push, in `karo/`,
  `tests/`, `scripts/`, `pool/` and `tests/hooks/`. The refusal prints both ways out: split it into parts at module or class level (a
  nested function counts in its parent), or, where the body must stay one, `# noqa: PLR0915 <why the body must remain one>` on its
  `def` line, three words or more.
- `suppression_reasoned`: in the same five trees, a suppression is refused with no reason or one under three words, off the `def` line,
  bare (`# noqa`) on a `def` line, at file level (`# ruff: noqa`, `# flake8: noqa`) bare or naming the rule, or as any `*ignore*` setting
  naming it in the ruff tables of the root `pyproject.toml`.
  No escape: write the reasoned one above, or split.
- `root_config_pinned`: the check reads the root's ruff settings alone, so neither the lint's own excluded folders nor a `ruff.toml`
  beside the code lifts the cap. No escape: the way out is `statements_capped`'s.
