# L7R Diagram - the settlement and building map generator

<!-- container-mounts: ..:/host-l7r-repo .cargo-cache:/home/agent/.cache/l7r-cargo-target .tools-cache:/home/agent/.cache/l7r-tools ~/.local/share/diagram-private:/home/agent/.config/l7r /mnt/ext:/ext:rslave ../karo:/karo -->
<!-- PROCESS: BUILD_CACHE_OUTLIVES_CONTAINER.caches_on_host_mount -->

This project makes the maps of the GM's L5R worldbuilding: settlement maps, and maps of buildings and compounds. This file holds
what every session needs every time that is this project's own, and an index; the detail is in the files it names. What holds for any project is
in the two files imported here:

@docs/instructions/any-session.md
@docs/instructions/main-session.md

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

## Core rules

### House style

- The GM's own writing, whose dashes and spellings stay, is here also `l7r.md` and what follows a `<!-- SOURCE: GM NOTES -->`.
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

## Worktrees, checks and reviews here

The rules are in the imported `main-session.md`; this is what they mean in this repository.

- The one checkout is `/diagram`: its files and the rendered maps. The working trees are at `/diagram/.worktrees/<role>`.
- A green check covers the map code (`rust/building_maps/`, `rust/phases/`) only while `make switches` shows `map-work` at `on`,
  but for the hamlet seeds `make done` rolls through `rust/phases/`.
- Work may always change maps, speed work too, so long as the research claims hold.
- A map made or changed is looked at before it is reported done. `size-audit` and `fix-check` never go in a `check-wave`.

## Folders

<!-- PROCESS: FOLDER_GUIDE_IS_AN_INDEX.what_and_when_to_open, MAP_KINDS_NAMED_IN_WORDS.no_mode_letters -->
A folder's own `CLAUDE.md`, where it has one, says the rest. Adding a top-level folder: first search the code for lists of folder
names, since no test sees a folder that such a list misses.

- `.cargo/` - the Rust build's settings: when a build's flags or target directory surprise you.
- `.claude/` - Claude Code's settings, `agents/` (the review and verification agents), `workflows/`: when you
  dispatch an agent or wire a hook.
- `.settings/` - the switches, knobs and policies the tools read: when a check or a target behaves by one.
- `.tooling/` - our own templates (`templates/`: the spec, the plan, a phase's checklist, a budget's derivation) and
  `affects.json`, the tags a spec's `**Affects**:` line may name: when you start one of them. `logs/`: the logs the tools write
  and read, the review ledger among them.
- `docs/` - `instructions/` (what sessions and builders are told at their start), `process/` (how the work is run, and why), `generated/`.
- `map-data/` - the engine's data: the building types, the map page's script, styles and pop-up texts.
- `pool/` - the live maps, each its spec and notes: when you draw, render or review a map.
- `pool/legacy/` - the frozen hand-authored maps: only to compare with an old one.
- `research/` - the research record the rendering decisions cite: before any rendering decision.
- `rust/` - the Rust code. The engine: `phases/` (settlement maps), `building_maps/` (building and compound maps),
  `parked/` (stages set aside, resumed only on the word of the GM). The tooling: `gate/` (`karo-gate`, the checks and tools),
  `guard/` (the hook guards), `browser/` (headless Chromium), `embed/` (the record's semantic search).
- `scripts/` - the shell behind the make targets and hooks.
- `specs/` - the features (request.md, spec, plan, `tasks/`) and the standalone tasks, a file each: when you work a task.
- `tests/` - the hook tests and the fixtures; a crate's own tests stand in the crate.
