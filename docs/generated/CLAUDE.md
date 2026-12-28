# `docs/generated/` - what a tool writes

Never edit one by hand; run the command that writes it. That also settles a merge conflict in `make-targets.html` or `work-budget.md`.

- `make-targets.html` - every make target and its help. The hand-in of a pool tree writes it again where a makefile changed, so a builder
  runs nothing; elsewhere `make docs`, after any edit to a target's `##` line (`make quick` refuses a stale one).
- `work-budget.md` - what each stage of the hamlet roll costs in counted operations, against its budget: `make work-budget WRITE=1`.
- `claims-index.json`, `claims-pages.json` - each research claim of the code with its last verdict, and the state of the research
  pages it was judged against. `make claims-checked` writes them; read them by `make claims-report`. No command
  writes them again from their sources and no merge rule covers them, so a conflict is settled by keeping both sides' entries: a row is one
  claim's, a snapshot is named by its text's digest. Where both sides changed one row, take the later `date`; `make claims-owed` then names
  any row that no longer matches its code or research.
- `placement-stages-frozen/` - the hamlet's placement stages as the deleted Python engine drew them on 2026-10-31, kept as the
  Rust engine's reference. Nothing rebuilds it.
