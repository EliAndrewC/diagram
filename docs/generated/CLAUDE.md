# `docs/generated/` - artifacts a tool writes

Look here to read one; never edit one by hand - rerun the target that writes it (a conflict in one is resolved by rerunning it).

- `make-targets.html` - every make target and its help, from the Makefile: `make docs` (`make static` checks it is current).
- `work-budget.md` - each hamlet stage's counted operations against its budget: `l7r-gate measure work-budget --write`.
- `claims-index.json` - every research claim of each unit, its code and research fingerprints: the claims tools.
- `claims-pages.json` - the research pages' block snapshots a claim's check is owed against: the claims tools.
- `placement-stages-frozen/` - FROZEN, not rebuilt: the hamlet placement stages generated on 2026-10-31 from the deleted
  Python engine, kept as the reference the Rust port is judged against (`make placement-stages` says so).
