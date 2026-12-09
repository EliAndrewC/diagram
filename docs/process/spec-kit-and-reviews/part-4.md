# Spec-kit hooks and the subagent-check TDD procedure - part 4 of 4

Part 4 of [spec-kit-and-reviews.md](../spec-kit-and-reviews.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The development workflow of the root CLAUDE.md, in full (continued)

### Added since 2026-10-17

(moved VERBATIM from the root CLAUDE.md on 2026-12-04 by feature 470 T101, which slimmed the root to what every session needs every time; lines this section already held in fuller form were not repeated)

- **A feature is filed only with the GM's approval** (GM 2026-10-10), proposed in the turn's FINAL message; its `spec.md`
  carries `**Approved**: the GM, YYYY-MM-DD, "<their words, verbatim>"`. A feature the GM asked to be filed - including a
  money research request gm-assistant opens for him - is approved by asking; file it without an approval round, its
  `**Approved**:` line quoting his standing approval of the features he asked to be filed (GM 2026-10-18, `specs/395-shrine-building-costs/request.md`, "The GM's standing approval (2026-10-18, verbatim, dictated)"). `make speckit-todo` lists what is open. Each spec carries an `**Affects**:` line; its stage is derived from it
  (`make speckit-todo BY=affects`, `CHECK=1` at the push). An item owed at a tier goes into that tier's placeholder (380 village,
  381 town, 382 provincial city), never filed alone. A feature closes when every task is ticked, or when its status line opens
  `Done`, `Superseded by NNN` or `Withdrawn` with the evidence beside it.
- Decide first, then check: a task's decisions carry a verdict before its checks run (`make decide`). The TRIPWIRES -
  a check's third round on one subject, a block an earlier version had and a later dropped coming back,
  a second red gate in a row, check dispatches past 1.0 a changed line - each owe the `round-arbiter`'s ruling
  (`make arbiter-bundle`) before the next check or gate. A ruling stays in the arbiter's log; the ONE door to the GM is a
  `for_gm` question, owed escalation-check until `make gm-escalated` keeps or cuts it (feature 432). `make gm-review` lists his
  kept questions first.
- A builder's brief is SIZED - one task, at most three jobs - and opens with the block `make builder-brief T= F= KIND=` prints
  (`scripts/container/builder-brief.md`); a one-turn edit is the session's own.
- `specs/NNN-*/` - the features. There is deliberately no single active-plan pointer; current status
  is the highest-numbered spec, its `tasks.md` and `git log`. A path in a spec before 329 that starts with
  the old skill directory (`.claude/skills/` + the project's name) now drops that prefix (the specs are history and keep their words); the Markdown that
  feature 329 moved or retired is listed in `specs/329-unskill-the-repo/audit.md`.
