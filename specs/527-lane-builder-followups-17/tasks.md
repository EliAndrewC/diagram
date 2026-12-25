# Tasks - feature 527, 526's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
- [ ] T01 [detection] [bugfix] [kind: local/tooling] make guard-messages in a builder's tree leaves a build of the guard behind it: 522 T33's run in b11 ended and its scripts/hooks/l7r-guard.sh still waited on a compiler token 22 minutes later, its parent dead, for a tool no builder is to build (the GM, 2026-12-23); the build is not started there, or ends with the run that started it (found 2026-12-24)
      research: rendering
