# L7R Diagram - the settlement and building map generator

<!-- container-mounts: ..:/host-l7r-repo .cargo-cache:/home/agent/.cache/l7r-cargo-target .tools-cache:/home/agent/.cache/l7r-tools ~/.local/share/diagram-private:/home/agent/.config/l7r -->
<!-- PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.caches_on_host_mount -->

This project makes the maps of the GM's L5R worldbuilding: settlement maps, and maps of buildings and compounds. This file holds
what every session needs every time, and an index; the detail is in the files it names.

Much of the repository is the process tooling that runs the work (the lane, builders, guards, reviews; mostly `rust/gate/`,
`rust/guard/` and `scripts/`). Its size is by design, not a concern to raise: it is to become a project of its own.

| you are | read |
|---|---|
| drawing a map | `docs/process/map-work-checklist.md`, "A new map", and `map-data/CLAUDE.md`, "Drawing a map"; for a building or compound also `map-data/buildings/drawing.md`; before scripting a settlement map, `pool/CONVERSION.md` |
| changing the engine or a pool map's spec | `map-data/CLAUDE.md` - the dev loop; it loads by itself under `map-data/` and `pool/` |
| writing or checking the research record | `research/CLAUDE.md` - it loads by itself under `research/` |

Every top-level folder, with when to look there: "Folders", at the end.

The GM's setting notes are in `/host-l7r-repo/setting/` (the canonical campaign notes are its `l7r.md`) and in gm-assistant, at
`/host-l7r-repo/gm-assistant` (`setting/`, `cosmology/`, `campaigns/`); `make canon TERMS=` searches the two `setting/` folders. What
is written here follows them in tone, style and detail. Nothing under `/host-l7r-repo` is edited, committed or pushed from here.

A feature number is this repository's own: gm-assistant numbers its features too, so name the repository when citing one of its.
<!-- PROCESS: FEATURE_NAMED_BY_NUMBER.number_not_path -->
A feature, a task or a file in a feature is written by number, `F498`, `F498.T09`, `F498/spec.md`, a standalone task by its id, `S118`,
never by its path: they move between folders, and the landing refuses a new path. `scripts/gates/l7r-gate.sh find F498/spec.md` prints the path to open.

## Core rules

### House style

- Hyphens only (no em- or en-dashes) and American spellings, everywhere - a hook corrects the text. Both stop
  at a quotation: another source's passage and the GM's own writing (`<!-- SOURCE: GM NOTES -->`, `l7r.md`,
  `specs/*/request.md`) keep their own.
- "People" has caste meaning: only samurai are "people". In demographic, statistical or analytical writing use humans /
  inhabitants / population / a caste term; `people` is fine for samurai and in narrative, lore, dialogue, vow and folktale
  voice (`/host-l7r-repo/gm-assistant/docs/l7r-style.md`).
- "Domain", never "demesne"; silently fix it in any text you edit.
- Gender-neutral office-holders: they / their / them for a generic daimyo, governor, magistrate, minister or samurai.
- Kanji in generated content passes the kanji - romaji - meaning triangle (`docs/process/MAP_LABEL_WORDS/`).
- Never invent setting details that contradict the GM's notes; a newly invented name is none already used in them or in a campaign.

### Research

The record's own rules are in `research/CLAUDE.md`; why each rule below holds is in its process decision, from `docs/process/RESEARCH_BEFORE_GUESS/` on.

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

<!-- PROCESS: RULES_KEPT_WITHOUT_CONSTITUTION.own_feature_route -->
- Feature work is a feature under `specs/`: the claim (`make claim SLUG=<slug>`, export both lines it prints), the GM's words in
  `request.md`, the spec and its `spec-fidelity` review against those words, the plan sections, the tasks
  (`docs/process/feature-work/part-1.md`, "The route"); a tweak needs no feature.
- A task is one file, never a line you write. An improvement that serves no feature's goal is a STANDALONE TASK, with no spec and no
  cap: `make task-add FORM=file KIND= TITLE=` and no `F=`. A feature is for work with a goal and an end of its own
  (`docs/process/feature-work/part-1.md`, "A standalone task or a feature").
- The coordinating session talks to the GM and hands the work out: a code change goes to a builder, a spec or plan to a spec agent, and
  a hook refuses it the edit. A small wording edit of a document is its own (`docs/process/COORDINATOR_ONLY_ORCHESTRATES/`).
- **A feature is filed only with the GM's approval**, proposed in the turn's FINAL message; one he asked to be filed is
  approved by the asking, and an overflow feature (the successor of a feature at its task cap) needs none. `make open-features` lists what is open.
- A builder's brief is SIZED (one task, at most three jobs) and opens with `make builder-brief T= F= KIND=`'s block; a
  builder follows its brief and `docs/instructions/builder/`.
- Decide first, then check; a tripwire or a PROCESS stop goes to the round arbiter (`make arbiter-bundle`,
  `make arbiter-ask`); the ONE door to the GM is a `for_gm` question through `escalation-check`.
- Run the chain end to end, unattended; when stuck, the next step is a measurement. Do the literal thing: asked for X, build X,
  never "X except where Y".
- No known regressions; fix a defect in the code at hand, file any other in the same turn - a defect is a wrong outcome, not a
  difference (`docs/process/feature-work/part-2.md`).
- A decision is recorded where it is made: `docs/process/process-decisions.md` or `docs/process/audits/`, in the same turn or landing.
<!-- PROCESS: COORDINATOR_ONLY_ORCHESTRATES.ends_own_sessions -->
- The coordinating session ends any agent or session it started, on its own judgment and without asking the GM: its work kept first, the
  process known by its tree and command line (RN-263).
<!-- PROCESS: COORDINATOR_KEPT_AWAKE.quiet_job -->
- It runs a command whose good end asks nothing of it (a sweep) by `make quiet-job SCRIPT=<file> WHAT="<what it does>"`: every
  `run_in_background` end wakes it, a quiet job's only where it fails. A hook runs its filings and landings so; one whose result it needs
  next carries `WAKE_OK="<why>"`.
- An ad-hoc agent states its model: `model: sonnet` to read, fetch, translate or extract; no `model` and a prompt line
  `SESSION_MODEL: <what it judges or builds>` for anything that judges or builds. Review checks run on their occasion
  (`docs/process/reviews.md`); a wave of 4 or more of one type is ONE `check-wave` Workflow call
  where it takes the type (the WAVE JOBS list; not `size-audit` or `fix-check`), else Agent calls.

## Verification and iteration

Full text: `docs/process/efficiency-tooling.md` ("Verification and iteration, from the root CLAUDE.md, in full").

- Everything runs through `make` (each target's `##` line says what it takes; `scripts/make/CLAUDE.md` says which file holds it): `make quick` while iterating,
  `make done` once at the end, backgrounded, never polled; `make done` reports every failure together - fix them all, re-run once.
  A green check covers the map code (`rust/building_maps/`, `rust/phases/`) only while `make switches` shows `map-work` at `on`,
  but for the hamlet seeds `make done` rolls through `rust/phases/`.
- An output may differ from what it replaces so long as everything works and the research claims hold - no change is held
  to its bytes, and speed work may always change maps.
- New Rust code owes 100% line coverage from its own tests. Edit with `Edit`; a large file through its make target.
- Nothing is reported done until what it made has been checked itself: the file read, the map looked at, the command run. Delegated
  work too: read a sample of what changed, or run a query on it, before passing on an agent's "done".

## Worktrees

The full spec and every failure mode: `docs/process/worktrees.md`.

- `/diagram` is the one checkout, clean at `develop`'s last promotion (detached; on `main` where `hand-in-base` is `origin`): its files
  and the rendered maps, never a workspace. Every working tree hangs off it at `/diagram/.worktrees/<role>`: the coordinating session works in `coordinator` (detached; a session needs no particular
  name), a builder in the pool tree its brief names. A scratch tree alone, for a baseline or a measurement, goes under `/tmp`
  (`git worktree add --detach /tmp/base HEAD`, never a stash).
- Stop-work: commit, then, where `make tiers` shows `hand-in-base` `staged`, `make file-staged MSG=`, which files onto
  `staging` and never pushes to main - or, at `origin`, `scripts/sync-with-main.sh done`.
- A task's work goes in by its hand-in, `make builder-done`, which ticks its box and commits onto `staging`. PROMOTION moves
  `staging` to `develop` once the correctness tier's checks pass; VALIDATION (the lane, its gate and review) lands `develop` on
  `main`. Nobody commits to `staging`, `develop` or `main` by hand.
- Never rewrite history (no rebase, squash, amend or force push).
  `git -C <path>` for every git call, one tree per command, no bare `cd`.
- Never commit a secret's value: secrets stand in `development-secrets.ini`, which git ignores; no check reads a commit for one
  (`docs/process/SECRET_NEVER_COMMITTED/`).

## What is enforced

Every guard has a message naming the compliant command and, where it allows one, an escape stating a reason of two words or more
(some have none by design); every firing is recorded (`make guard-log GUARD=<name>`). What is enforced: `make guards`; each guard's
rule and ruling: `docs/process/<IDENT>/`, for the idents it cites (index: `docs/process/guards/CLAUDE.md`).

## Folders

<!-- PROCESS: FOLDER_GUIDE_IS_AN_INDEX.what_and_when_to_open, MAP_KINDS_NAMED_IN_WORDS.no_mode_letters -->
A folder's own `CLAUDE.md`, where it has one, says the rest. Adding a top-level folder: first search the code for lists of folder
names, since no test sees a folder that such a list misses.

- `.cargo/` - the Rust build's settings: when a build's flags or target directory surprise you.
- `.claude/` - Claude Code's settings, `agents/` (the review and verification agents), `workflows/`: when you
  dispatch an agent or wire a hook.
- `.settings/` - the switches, knobs, policies and baselines the tools read: when a check or a target behaves by one.
- `.tooling/` - our own templates (`templates/`: the spec, the plan, a phase's checklist, a budget's derivation) and
  `affects.json`, the tags a spec's `**Affects**:` line may name: when you start one of them. `logs/`: the logs the tools write
  and read, the review ledger among them.
- `docs/` - `instructions/` (what sessions and builders are told at their start), `process/` (how the work is run, and why), `generated/`.
- `map-data/` - the engine's data: the building types, the map page's script, styles and pop-up texts.
- `pool/` - the live maps, each its spec and notes: when you draw, render or review a map.
- `pool/legacy/` - the frozen hand-authored maps: only to compare with an old one.
- `research/` - the research record the rendering decisions cite: before any rendering decision.
- `rust/` - the Rust code. The engine: `phases/` (settlement maps), `building_maps/` (building and compound maps),
  `parked/` (stages set aside, resumed only on the word of the GM). The tooling: `gate/` (`l7r-gate`, the checks and tools),
  `guard/` (the hook guards), `browser/` (headless Chromium), `embed/` (the record's semantic search).
- `scripts/` - the shell behind the make targets and hooks.
- `specs/` - the features (request.md, spec, plan, `tasks/`) and the standalone tasks, a file each: when you work a task.
- `tests/` - the hook tests and the fixtures; a crate's own tests stand in the crate.
