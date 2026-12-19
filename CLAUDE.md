# L7R Diagram - the settlement and building map generator

<!-- container-mounts: ..:/host-l7r-repo .cargo-cache:/home/agent/.cache/l7r-cargo-target .tools-cache:/home/agent/.cache/l7r-tools -->

This repository is the diagram project of the GM's L5R worldbuilding: building plans (Mode A) and settlement maps
(Mode B), deliberately one package (`docs/guidance/maps/package-boundary.md`). This file holds what every session needs every time
and an index; the detail is in the `docs/` topic files it names, each opening with "Load this file when:".

The process tooling (the lane, builders, guards, reviews; mostly `rust/gate/`, `rust/guard/`, `scripts/`) has outgrown the map
project it serves, by design: the GM plans to extract it into its own project, and its size is not a concern to raise
(`docs/gm-rulings.md`, 2026-12-09).

| you are | read |
|---|---|
| drawing a map or a building plan | `docs/guidance/maps/usage.md` (Mode A detail: `docs/guidance/maps/buildings.md`; before scripting a settlement map, `docs/guidance/maps/migration-plan.md`) |
| changing the engine, a pool generator or a test | `l7r/diagram/CLAUDE.md` - the dev loop; it auto-loads under `l7r/diagram/`, `pool/` and `tests/` |
| writing or checking the research record | `research/CLAUDE.md` - it auto-loads under `research/` |

Every top-level folder, with when to look there: "Folders", at the end.

The GM's setting notes the research cites live in gm-assistant, mounted at `/host-l7r-repo/gm-assistant` (`setting/`,
`cosmology/`, `campaigns/`), and in `/host-l7r-repo/setting/` (`make canon` searches both); the canonical campaign notes are
`/host-l7r-repo/setting/l7r.md`. What is written here draws on them for tone, style and detail. Nothing here edits them or runs git against `/host-l7r-repo`; the webapp, the content
skills and Obsidian Portal are gm-assistant's.

**A feature is REPOSITORY + number.** This repository's numbers continue from 132 (gm-assistant restarts at 200).

## Core rules

### House style

- Hyphens only (no em- or en-dashes) and American spellings, everywhere - `house_style_hooks.rs` corrects the text. Both stop
  at a quotation: another source's passage and the GM's own writing (`<!-- SOURCE: GM NOTES -->`, `l7r.md`,
  `specs/*/request.md`) keep their own.
- "People" has caste meaning: only samurai are "people". In demographic, statistical or analytical writing use humans /
  inhabitants / population / a caste term; `people` is fine for samurai and in narrative, lore, dialogue, vow and folktale
  voice (`/host-l7r-repo/gm-assistant/docs/l7r-style.md`).
- "Domain", never "demesne"; silently fix it in any text you edit.
- Gender-neutral office-holders: they / their / them for a generic daimyo, governor, magistrate, minister or samurai.
- Kanji in generated content passes the kanji - romaji - meaning triangle (`docs/guidance/maps/usage/part-1.md`, "Labeling rule").
- Never invent setting details that contradict the GM's notes; a newly invented name is none already used in them or in a campaign.

### Research

Every rule in full, with the GM's words: `docs/guidance/research/research-doctrine.md`.

- A question about how a place was built, farmed, planted or lived in is a RESEARCH question: search (the `research-pass`
  agent) before asking the GM or writing "guess", or draw a new rendering decision as `UNRESEARCHED` onto
  `make research-backlog`. The research and claims switches (`make switches`, `docs/process/switches.md`) change what binds.
- Whether a finding APPLIES is the record's and the reviewers' to rule, never the GM's; where the record is silent, take a
  knob or the easier route and say which. A number no research states is a knob, never a target (`make tunables`).
- Every rendering decision is labeled - historically accurate, deliberate deviation, map drawing convention, guess,
  unresearched - and its why recorded beside it. An unlabeled guess is the one failure.
- A citation quotes a public page verbatim; every cited page is archived in the PRIVATE `EliAndrewC/diagram-research`,
  never linked or copied anywhere public.

### Process idents

New and changed tooling and every checklist cite their process idents (`PROCESS:`, or `GUESS` or `NONE`), and a new process
reviewer note goes in `docs/process/reviewer-notes.md` alone - in full: `docs/process/process-idents.md`, "The rule".

## Development workflow

The full text with the GM's rulings: `docs/process/feature-work.md`; how
we work and why, each decision with its numbers: `docs/process/process-decisions.md`.

- Feature work is a feature under `specs/`: the claim (`make claim SLUG=<slug>`, export both lines it prints), the GM's words in
  `request.md`, the spec and its `spec-fidelity` review, the plan sections, the tasks
  (`docs/process/feature-work/part-1.md`, "The route"); a tweak is done directly.
- **A feature is filed only with the GM's approval**, proposed in the turn's FINAL message; one he asked to be filed is
  approved by the asking, and an overflow feature (the successor of a feature at its task cap) needs none. `make open-features` lists what is open.
- A builder's brief is SIZED (one task, at most three jobs) and opens with `make builder-brief T= F= KIND=`'s block; a
  builder follows its brief and `scripts/container/builder/`.
- Decide first, then check; a tripwire or a PROCESS stop goes to the round arbiter (`make arbiter-bundle`,
  `make arbiter-ask`); the ONE door to the GM is a `for_gm` question through `escalation-check`.
- Run the chain end to end, unattended; when stuck, the next step is a measurement. Do the literal thing
  (`docs/process/feature-work/part-1.md`); a spec is reviewed by `spec-fidelity` against the GM's words before implementation.
- No known regressions; fix a defect in the code at hand, file any other in the same turn - a defect is a wrong outcome, not a
  difference (`docs/process/feature-work/part-2.md`).
- A decision is recorded where it is made: `docs/process/process-decisions.md` or `docs/process/audits/`, in the same turn or landing.
- An ad-hoc agent states its model: `model: sonnet` to read, fetch, translate or extract; no `model` and a prompt line
  `SESSION_MODEL: <what it judges or builds>` for anything that judges or builds. Review checks run on their occasion
  (`docs/process/reviews.md`); a wave of 4 or more of one type is ONE `check-wave` Workflow call.

## Verification and iteration

Full text: `docs/process/efficiency-tooling.md` ("Verification and iteration, from the root CLAUDE.md, in full").

<!-- PROCESS: NO_POLLING.busy_waits - A wait the harness tracks is not polled: a sleeping loop is refused, a file wait backgrounded -->
- Everything runs through `make`: `make quick` while iterating, `make done` once at the end, backgrounded, never polled;
  `make done` reports every failure together - fix them all, re-run once.
- An output may differ from what it replaces so long as everything works and the research claims hold - no change is held
  to its bytes, and speed work may always change maps (the GM, 2026-10-18 and 2026-11-18).
- New Rust code owes 100% line coverage from its own tests. Edit with `Edit`; a large file through its make target.
- Nothing is reported done until what it made has been checked itself: the file read, the map looked at, the command run. Delegated
  work too: read a sample of what changed, or run a query on it, before passing on an agent's "done".

## Worktrees

The full spec and every failure mode: `docs/process/worktrees.md`. A guard's message that still says "Session clones" means this
section (463 step 11 rewords them).

- `/diagram` is the one checkout, clean on `main`: landed state and the rendered maps, never a workspace (render-sync is the
  one thing that runs there); GitHub `main` is main. Every worktree hangs off it at `/diagram/.worktrees/<role>`: the
  coordinating session works in `coordinator` (detached; a session needs no particular name), a builder in the pool tree its
  brief names (on its task branch `task/<feature>-<tasks>`). `scripts/sync-with-main.sh sync-in` starts every piece of work.
- Stop-work: commit, then, where `make tiers` shows `hand-in-base` `staged`, `make file-staged MSG=`, which files onto
  `staging` and never pushes to main - or, at `origin`, `scripts/sync-with-main.sh done`. The delta picks the route: no engine
  code -> DIRECT; engine code (`l7r/diagram/buildings/types.json`, `rust/**/*.rs`, `pool/*.json|*.svg|*.notes.md`)
  -> GATED on a green `make done`. `make land F= T= NOTE=` lands and ticks a task; `make land-tooling FILES=` lands tooling
  alone; a builder hands in with `make builder-done`.
- The three branches: a hand-in lands on `staging`; PROMOTION moves it to `develop` once the correctness tier's checks pass;
  VALIDATION (the lane, its gate and review) lands `develop` on main; nobody commits to either by hand.
  A fault first found at validation is no reason for an earlier check: one moves to a builder, the filing or promotion only
  where what slips through keeps breaking `develop` for others (the GM, 2026-12-19; RN-213).
- Never rewrite history (no rebase, squash, amend or force push); never commit or push against `/host-l7r-repo`.
  `git -C <path>` for every git call, one tree per command, no bare `cd`.
- Never commit a secret's value: secrets stand in `development-secrets.ini`, which git ignores; no check reads a commit for one.

## What is enforced

Every guard has a test companion (`make hooks-test`), a message naming the compliant command, and an escape stating a
reason of two words or more; every firing is recorded (`make audit`, `make guard-log GUARD=<name>`). What is enforced:
`make guards`; each guard's rule and ruling: the `decision.md` of the idents it cites, `docs/process/<IDENT>/` (index:
`docs/process/guards/CLAUDE.md`).

## Folders

Every top-level folder and when to look there; a folder's own `CLAUDE.md` index says the rest.

- `.cargo/` - the Rust build's settings: when a build's flags or target directory surprise you.
- `.claude/` - Claude Code's settings, `agents/` (the review and verification agents), `skills/`, `workflows/`: when you
  dispatch an agent or wire a hook. A pre-329 path under `.claude/skills/` + the project's name now drops that prefix.
- `.tooling/` - our own templates (`templates/`: the spec, the plan with its Rules Check, the trial, a phase's checklist, a
  budget's derivation) and `affects.json`: when you start one of them. `.specify/` holds links to the
  templates and a copy of `affects.json` (edit both) until 496 T20.
- `docs/` - the documentation by kind: `guidance/` (engine, maps, research), `process/` (the decisions, idents and process
  guidance; `process/measurement.md`, how the project measures its own work), `records/` (`records/review-ledger/`, every
  review pass), `settings/` (tools' inputs), `generated/`, `gm-rulings.md` (his words no spec records): when you need how or
  why the work is done (`docs/CLAUDE.md`).
- `l7r/` - the engine's Python and data under `l7r/diagram/`: when you change the engine (`l7r/diagram/CLAUDE.md`).
- `pool/` - the shipped maps, each its spec, renders and notes: when you draw, render or review a map.
- `legacy-hand-authored-pool/` - the frozen hand-authored exhibits: only to compare with an old hand-drawn map.
- `research/` - the research record the rendering decisions cite: before any rendering decision (`research/CLAUDE.md`).
- `rust/` - the Rust code: `gate/` (`l7r-gate`, the checks and tools), `guard/` (the hook guards), `phases/` and `mode_a/`
  (the engine), `browser/`, `embed/`, `parked/`: when a make target, check, guard or engine stage changes (each its
  `CLAUDE.md` where it has one).
- `scripts/` - the shell behind the make targets and hooks; `container/builder/` holds a builder's rules: when a target's
  plumbing is in question (`scripts/CLAUDE.md`).
- `specs/` - the features, `NNN-*/` (request.md, spec, plan, tasks): when you work a task; current status is the
  highest-numbered spec, its `tasks.md` and `git log`.
- `tests/` - the test bed (fixtures, hook tests, soak runs): when a test or fixture is in question (`tests/CLAUDE.md`).
