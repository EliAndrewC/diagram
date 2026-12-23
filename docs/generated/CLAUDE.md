# `docs/generated/` - what a tool writes

Never edit one by hand; run the command that writes it, which is also how a merge conflict in one is settled.

- `make-targets.html` - every make target and its help: `make docs`, after any edit to a target's `##` line (`make quick` refuses a
  stale one).
- `work-budget.md` - what each stage of the hamlet roll costs in counted operations, against its budget: `make work-budget WRITE=1`.
- `claims-index.json`, `claims-pages.json` - each research claim of the code with its last verdict, and the state of the research
  pages it was judged against. `make claims-checked` writes them; read them by `make claims-report`.
- `placement-stages-frozen/` - the hamlet's placement stages as the deleted Python engine drew them on 2026-10-31, kept as the
  Rust engine's reference. Nothing rebuilds it.
