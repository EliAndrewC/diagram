# Feature 503: the repository tidied - its top level, documents, scripts, settings and records

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-22

**Status**: Draft

**Affects**: tooling

**Approved**: the GM, 2026-12-22, "go ahead and file a feature for this"

**Form**: an overhaul ("This is an overhaul feature, I guess"), so it carries adversarial checks of its own (FR-016, FR-021).

**Input**: `request.md` and its two `request/` parts: every section of 2026-12-22, 9:49 AM to 11:15 AM Eastern, cited here by their
times, and those of 2026-12-25, about 5:34 and 5:41 PM, 9:27 PM and 9:42 PM, cited with their date. Quoted words are his, dictated. What stands
outside quotation marks there is the session's note, and is cited here as such. His 11:10 words close the list and lift the hold ("I'm done with
the things that I would like to see touched"), so the line "NOT TO BE WORKED YET" that opens `request.md` is out of date.

## Why

"I'd like to clean up the repo and get rid of older files we don't need or use anymore and reorganize it to be easier for me to
navigate" (9:49). "There's like a cognitive overhead to keeping stuff around, you know?" (10:30). One item has a second reason, tokens:
the `CLAUDE.md` files ("when you should open one file or another in order to save tokens", 10:37).

## Scope

In: FR-001 to FR-027, in the parts below, but FR-010, the Makefile's split, which is now the standalone task S1813.

Out:

- Archiving finished specs: "already planned as part of the standalone task feature, so I think we can ignore that" (feature 498).
- `lost+found`, the disk image's own folder, which stays.
- Done already, outside the feature: `.mypy_cache`, `.pytest_cache`, `.specify` and the `__pycache__` folders.
- The standing process for judging `CLAUDE.md` files: "the process reviewer can maybe figure out a more comprehensive set of, like, rules"
  (10:37), reviewer note RN-234. This feature does the "initial sweep".
- Rewriting the process decisions into their new layout, which the conversion rollout does (feature 500).

Replaced: the archiving of old measurements by month, which he approved at 10:20, gives way to his 11:10 ruling that the whole records
folder goes, "moving what's still useful and deleting the rest" (FR-022).

## The parts

Each is under the 20,000-byte bar; a reader of the whole spec reads them in order.

- [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md): the user stories and the edge cases.
- [`spec/02-order-and-safety.md`](spec/02-order-and-safety.md): FR-001 to FR-004 and FR-027 - the two phases, deleting in a documentation
  tree, what must not be lost, comments in code, the links in place of moved folders. Every other requirement is held to these.
- [`spec/03-files-and-folders.md`](spec/03-files-and-folders.md): FR-005 to FR-013 - the root's files, `.clones`, `pool/legacy/`,
  `map-data/`, `scripts/`.
- [`spec/04-documents.md`](spec/04-documents.md): FR-014 to FR-021 - the `CLAUDE.md` files, "Mode A" and "Mode B", the GM's rulings, the
  guidance, and the two adversarial checks.
- [`spec/05-records-settings-dotfiles.md`](spec/05-records-settings-dotfiles.md): FR-022 to FR-026 - `docs/records/`, `.settings/`, the
  agents and the other dot files.

## Success Criteria

- **SC-001**: `/diagram`'s root, hidden entries included, holds none of `development-secrets.ini.example`, `l7r-guard-permits.jsonl`,
  `.ruff_cache`, `.rust-ext`, `.clones`, `legacy-hand-authored-pool` and `l7r`; and `docs/` holds none of `gm-rulings.md`, `gm-rulings/`,
  `guidance/`, `records/` and `settings/`. A link standing at one of these names counts as the folder it replaced until the link is gone
  (FR-005 to FR-009, FR-011, FR-018, FR-020, FR-022, FR-023, FR-027).
- **SC-002**: `git grep` finds no live code, current document or agent file that sends a reader to a path this feature moved or deleted
  (FR-003).
- **SC-003**: every passage of the GM's words that stood in a moved or deleted file is found, character for character, in the place the
  move's record names, a ruling's in `specs/` (FR-003, FR-018).
- **SC-004**: the 39 untracked legacy renders stand under `/diagram/pool/legacy/`, each with the checksum taken before the move, and
  `l7r-gate pool list` gives the same maps of the same kinds, only the legacy paths differing (FR-009).
- **SC-005**: moved to the standalone task S1813 with FR-010, on the GM's word of 2026-12-25, 9:42 PM.
- **SC-006**: both adversarial readers' last verdicts are clean, each by a reader who wrote none of what it judged. The sweep's reader
  judged every file of FR-014's sweep by that requirement's standards, and by FR-015's the files that were added and the list of folders
  passed over, a reason each (FR-014, FR-015, FR-016, FR-021).
- **SC-007**: every tracked file under `scripts/`, every agent and every file of `docs/settings/` has a recorded verdict - kept, moved or
  deleted, with what still uses it - and the tree agrees with it (FR-013, FR-023, FR-024, FR-025).
- **SC-008**: no document or code comment uses "Mode A" or "Mode B" but in a quotation, a record of the past, or beside the code name
  where that name must be given; once the rename lands, no crate, command or string does (FR-004, FR-017).
- **SC-009**: the builder pool's log (`builder-pool.log` in the git common directory: each task handed out, its tree and the time) shows
  each task that was phase 1 when handed out given a documentation tree first; and it shows no phase 2 task handed out before 2026-12-25,
  9:27 PM Eastern, while a real fix stood ready, the whole-folder moves and what must come before each left out. "Ready" is read as filed,
  not yet handed out, waiting on no open task and not held (a choice), by the task files and the queue as they stood at that time. A phase 2
  task handed out from that time on is not judged by this, on a reading of what the GM wrote then (FR-001).
  - **Not met, 2026-12-27**: three phase 2 tasks went out on 2026-12-25 before he wrote, while fixes stood ready: T51 at 5:36 PM Eastern, T72
    at 5:40 PM and T60 at 6:10 PM ([`readings/criteria.md`](readings/criteria.md)).
- **SC-010**: user story 5's second and third scenarios hold, each by a test of the hand-in; and each deletion of code this feature handed in
  from a documentation tree has its `Deletion safe:` line in the landed message, and was confirmed by promotion or, where promotion
  ejected it, was repaired (FR-002).
- **SC-011**: `git ls-files 'scripts/*.md'` lists files named `CLAUDE.md` and no other (FR-012).
- **SC-012**: true size stands as a process decision that a check or a checklist question enforces and the code that applies it cites; and,
  the list of process decisions read through, each one about maps carries the mark the plan chose, by the plan's meaning of it (FR-019).
- **SC-013**: each rule of `.gitignore`, each line of `.gitattributes` and each file of `.tooling` that git tracks passes FR-026's own test for
  being kept; and the comments of `.cargo/config.toml` and `clippy.toml` are shorter than on 2026-12-22 (FR-026).

## Choices of this spec, not the GM's rulings

Each is named where it is made; the ones a reader is likeliest to take for his:

- No index for the agents (FR-025): the session's advice, which he has neither agreed nor objected to.
- A ruling or a rule that joins a process decision still to be converted waits for that conversion; nothing else waits (FR-018, FR-020).
- The `CLAUDE.md` sweep's verdict is not shown to him before it lands (FR-016). He said that of the guidance alone.
- A ruling's words go into a dated rulings file in this feature's folder (FR-018). That they stand in the specs and in no decision is his.
- Where no decision covers a switch that stands at its default, its reason, author and date go to a comment beside that default (FR-023).
- **The link in place of a moved folder is checked in** (FR-027), where he asked for links "not checked into source control": the session's
  change to his words, for his aim, and the coordinating session tells him so.
- The whole-folder moves are taken out of phase 2's low priority (FR-001), on his asking on 2026-12-25 whether they could go now.
- His word of 2026-12-25, 9:27 PM, is read as ending phase 2's low priority from then on (FR-001).
- The names left to the plan: the `mode_a` crate's new one, the home of the live logs, and the folder the scripts' Markdown goes to.

## Review history

- 2026-12-22, round 1: CHANGES REQUIRED, 4 items (deletion rule reached live code; the rollout wait too wide; `history-rewrite-301` not read by
  code; a default setting's reason homeless), applied, with the two asides.
- 2026-12-22, round 2: CHANGES REQUIRED, 1 item (four switches at their default, not two), applied, with the aside.
- 2026-12-22, round 3: FAITHFUL.
- 2026-12-22, the plan's round 1: CHANGES REQUIRED, 8 items (his words out of the decisions; two guides in no task; text that tests hold;
  indexes in no task; start-now tasks sharing files; when the sweep is done; the priority bullet; `/diagram/l7r` left standing), applied.
- 2026-12-22, the plan's round 2: CHANGES REQUIRED, 1 item (three statements of which tasks share files), applied.
- 2026-12-22, the plan's round 3: FAITHFUL.
- 2026-12-25, the links amendment, round 1: CHANGES REQUIRED, 2 items (deletions still phase 2 in FR-001, FR-013 and FR-025; T60, T70, T71 and T72
  unsplit), applied, T72 but for its own file, with two asides.
- 2026-12-25, round 2: CHANGES REQUIRED, 3 items (six finished switches held back; the sixth dead script parked; new settings files
  with no verdict), applied, S1710's own file left to the session, with the three asides.
- 2026-12-25, the round arbiter: ACCEPTED at `484b2b5327`, with four edits, applied (`rulings/round-spec-fidelity-503-top-level-tidy-1.jsonl`).
- 2026-12-25, the criteria amendment, round 1: CHANGES REQUIRED, 3 items ("ready" counted fixes handed out; the maps' mark too narrow; T75's
  range of criteria stale), applied, T75's own file left to the session.
- 2026-12-25, round 2: FAITHFUL.
- 2026-12-25, round 3, the records folder's size dropped from FR-022 since round 2: FAITHFUL.
- 2026-12-25, the plan's facts brought up to date, round 1: CHANGES REQUIRED, 4 items (T103's row contradicted itself; `agents-deleted` already
  settled by T72; closed tasks listed as startable; S1767 missing from FR-013), applied, with the aside.
- 2026-12-25, round 2: FAITHFUL.
- 2026-12-25, the Makefile's split moved out to S1813, round 1: FAITHFUL.
- 2026-12-27, the order-of-work amendment (SC-009, FR-001), round 1: CHANGES REQUIRED, 2 items (user story 5 kept old order; the plan's
  low priority without end), applied, with the aside.
- 2026-12-27, round 2: FAITHFUL.
