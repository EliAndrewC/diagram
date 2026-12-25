# T01: the root CLAUDE.md, claim by claim

Load this file when: you ask how a sentence of the root `CLAUDE.md` was checked, or why one left it (feature 503 T01, 2026-12-22, read at
b6a7205f74). 11,951 bytes before. What belongs elsewhere is in `root-moves.md`.

## Opening and the index

- The `container-mounts` line: kept, byte for byte; `.gitignore` and `docs/process/container.md` name it.
- "building plans (Mode A) and settlement maps (Mode B), deliberately one package": cut. `docs/guidance/maps/package-boundary.md` read: a decision
  of 2026-08-27 on the package `l7r.diagram`; `git ls-files l7r` shows no code there now. Rewritten without modes.
- "topic files ... each opening with Load this file when": false, cut. The files named were opened: `usage.md`, `buildings.md`,
  `usage/part-1.md` and parts 1 and 2 of `feature-work.md` do not open so.
- The tooling has outgrown the project, by design: `docs/gm-rulings/part-12.md`, the heading of 2026-12-09, read. Kept, shorter, the pointer to a
  file that goes left out.
- The three "read" rows: each file opened. `pool/CLAUDE.md` and `tests/CLAUDE.md` import `l7r/diagram/CLAUDE.md`, so "loads by itself" holds.
  "Pool generator" became "a pool map's spec": no generator script is left in `pool/`.
- The setting notes: the folders listed on the mount. "`make canon` searches both" was loose: `CANON_ROOTS` in `rust/gate/crates/record/src/record.rs`
  is the two `setting/` folders alone; `cosmology/` and `campaigns/` are not searched. Corrected; `make canon TERMS=koku` run.
- "The webapp, the content skills and Obsidian Portal are gm-assistant's": cut unopened, not needed to work here.
- "Numbers continue from 132 (gm-assistant restarts at 200)": cut to the rule. `make claim` gives the number; both `specs/` listed, and
  gm-assistant's numbers fall inside this repository's range, so naming the repository is still needed.

## Core rules

- House style: `house_style_hooks.rs` corrects dashes and spellings. `l7r-style.md` searched for "people", its lines 37 to 47 read. The kanji
  triangle is in `usage/part-1.md`, "Labeling rule", line 74. Kept; the hook's file name cut. "Domain", the office-holders' "they" and the rule on
  names are rules, with nothing to open.
- Research: `research-doctrine/part-4.md` read in part; `make switches` run; the targets `research-backlog` and `tunables` and the agent
  `research-pass` found; the private archive is named in `research-doctrine/part-1.md`. Kept whole.
- Process idents: "The rule" is a heading `docs/process/process-idents.md` lists in its part 1. `reviewer-notes.md` says of itself that it is the
  one place. Kept.

## Development workflow

- The route: `feature-work/part-1.md` read; `make claim` prints two exports (`rust/gate/crates/author/src/claim.rs`). Kept.
- Approval and the overflow feature: `feature-work/part-1.md`, and `docs/process/FEATURE_FILED_WITH_GM_APPROVAL/history.md`, 2026-12-18. Kept.
- One task, at most three jobs: `docs/process/audits/builder-brief-sizing.md`. Kept.
- The arbiter's targets and the agent `escalation-check`: found. Kept.
- "A spec is reviewed by spec-fidelity against the GM's words" was said twice: joined into the route's line. "Do the literal thing" now says what it
  means, in place of a pointer (`feature-work/part-4.md`, line 27).
- No known regressions: `feature-work/part-2.md` read. Kept.
- A decision recorded where it is made: both places opened. Kept.
- The ad-hoc agent's model: `agent_model_rule.txt` read. The three phrases `tests/hooks/test-agent-model-hooks.sh` looks for stand unbroken, each
  on one line.
- The wave of 4 or more: `.claude/workflows/check-wave.js`. Kept.

## Verification and iteration

- The quoted heading is in `efficiency-tooling/part-4.md`. `quick` and `done` read in the Makefile: the phases all run and the failures come
  together. Kept; added that a target's `##` line says what it takes, since the Makefile is 331,795 bytes.
- No change held to its bytes: `efficiency-tooling/part-4.md`. Kept, its two dates cut (they stand there).
- Coverage, `Edit`, and checking what was made: rules, the first two in the same part. Kept.

## Worktrees

- The heading is kept: the guards' messages and the Makefile send readers to it.
- "A guard's message that still says Session clones means this section": false now, cut. `git grep` finds the words in no message, only in
  tests, a comment and history.
- The checkout, the roles, `coordinator`: `worktrees/part-1.md` read, `/diagram/.worktrees` listed. Kept. Render-sync's exception cut: the tools
  run it, and the document says it.
- "`sync-in` starts every piece of work": no longer so, cut. An edit on a stale base syncs itself (`worktrees/part-2.md`).
- Stop-work: `make tiers` run, `hand-in-base` is `staged`. Kept. The three branches: `worktrees/part-4.md` read. Kept, shorter.
- DIRECT and GATED, with a list of engine paths: cut. The script chooses, and the list was short of the code's (`root-moves.md`, 1).
- `make land` and `make land-tooling`: cut. The first is refused outside the lane's tree, naming the right command (its help line); the second is
  in `worktrees/part-3.md`.
- "A fault first found at validation is no reason for an earlier check": cut. It binds one who moves a check, and stands in
  `docs/process/audits/check-tier-checks.md`, which names the request that holds the GM's words.
- "Never commit or push against `/host-l7r-repo`": said at the top already, cut here.
- Secrets: `git check-ignore development-secrets.ini` names the rule in `.gitignore`; a search of the guards, the git hooks and the
  `checks` crate for "secret" finds no scan. Kept.

## What is enforced

- "Every guard has a test companion": cut; it concerns one who writes a guard, and the guards' own `CLAUDE.md` points there.
- A reason of two words: read in the guards' shared `escape.rs`. `make guards` run. Kept.
- "The `decision.md` of the idents": true of the old layout alone (79 folders have a `decision.md`, 32 a `why.md`). Now the folder is named.

## Folders

- Every top-level folder listed with `ls`; each line held against what is in it.
- `.claude/`: the note on paths from before feature 329 cut; `feature-work/part-4.md` holds it.
- `docs/`: shortened; `docs/CLAUDE.md` says the rest.
- `l7r/`: "the engine's Python and data" was false: no `.py` file is tracked there. Corrected.
- `rust/`: which crate draws which map added; each crate's `Cargo.toml` or `CLAUDE.md` read. `parked/` is resumed only on the GM's word (its own
  `CLAUDE.md`).
- `specs/`: "current status is the highest-numbered spec" cut: `make open-features`, named above, answers it.
- `tests/`: "soak runs" cut: `tests/soak/` holds its `CLAUDE.md` alone.
