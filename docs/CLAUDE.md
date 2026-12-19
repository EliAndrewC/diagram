# `docs/` - the project's documentation, one folder a kind (484, spec US2 and US3)

Each folder has its own index; each guidance file opens with "Load this file when:". A folder named as an `.md` beside it
(`gm-rulings/` beside `gm-rulings.md`) holds that file's parts, read through the file. An index is read before writing in its folder, and gains a line when a file is added.
A document points to what another holds and does not copy it.

- `guidance/` - how to work on the engine (`engine/`), draw maps (`maps/`) and keep the research record (`research/`): when you
  are about to do one of them and the root CLAUDE.md's one-liners do not settle it.
- `process/` - how the work itself is run: the process decisions (`process-decisions.md`), one folder an ident with its
  ruling, the audit register (`audits/`), what the guards enforce (`guards/`) and the process guidance (worktrees, reviews,
  measurement): when you change how work is organized, a guard blocked you, or a check names an ident.
- `records/` - what happened: the review ledger, measurements, session records, logs a tool appends to: when you need the
  evidence a decision cites, or a figure measured before.
- `settings/` - the files a tool reads as its inputs (switches, policies, baselines, exemptions): when a check's behavior
  depends on a list or switch and you need to see or change it.
- `generated/` - what a tool writes (`make docs`, the work budget, the claims index) and one frozen reference: when you read
  one; never edit it by hand.
- `gm-rulings.md` - the GM's rulings no feature's `request.md` recorded: when you cite a ruling and cannot find his words in a
  feature.
