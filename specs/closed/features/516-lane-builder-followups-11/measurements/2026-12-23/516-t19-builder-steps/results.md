# The promotions turned red in the three days before the builder's steps were taken out (516 T19)

- **Asked**: how many staging-to-develop promotions turned red from 2026-12-20T15:30Z to 2026-12-23T15:30Z, to set beside the three
  days after five steps leave the builder (`docs/process/audits/builder-steps-taken-out.md`).
- **Method**: `python3 -I promotions.py 2026-12-20T15:30 2026-12-23T15:30`, over the correctness tier's lines of
  `/diagram/.git/l7r-lane/lane.jsonl`, run 2026-12-23. A snapshot is red where a run of the whole of it, no prefix, ended with a code
  above 0.
- **Read**: 327 snapshots, 295 moved `develop`, 25 were red at a whole run: 23 named `rust-changed` and 7 `hooks-changed`, some both.
- **Not read**: why each was red. The count after is to be read by cause, a crate that does not compile and a stale `refs.json` apart
  from a failing test, since only those two are the removed steps'.
- **The steps' minutes** are the builder-steps audit's (`/diagram/.git/l7r-handoffs/builder-steps-audit-2026-12-23.md`, 2026-12-23),
  not measured again here.
