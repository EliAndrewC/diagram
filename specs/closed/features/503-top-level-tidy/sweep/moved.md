# T75: the CLAUDE.md files of the folders this feature made or moved, claim by claim

Load this file when: you ask how a sentence of one of these files was checked, or why one left it (feature 503 T75, 2026-12-27, read at
af4a7e8a45, in a documentation tree: nothing was compiled there). A target is "read" where its recipe or help was read in `scripts/make/`.

## How the text was checked

- **Paths and targets**: a script took each backticked path, each link and each `make <target>` of the files, asked the tree for the path and
  the Makefile's parts for the target. What it could not find was looked at by hand: patterns, `F<n>` names, paths written from a folder
  named in the same sentence. None was wrong.
- **Nothing left out**: each folder's tracked entries (`git ls-tree`) were held against its rows.
- **Who reads a file**: the readers of each were searched for before a line was cut. `knobs/tests.rs` and `opened.rs` need the
  `Its place - never moved:` lines of `.settings/CLAUDE.md`, which stand. Every `PROCESS:` comment of `map-data/CLAUDE.md` stands (its list
  before and after compared).

| file | bytes before | after |
|---|---|---|
| `map-data/CLAUDE.md` | 17,405 | 14,038 |
| `.settings/CLAUDE.md` | 4,460 | 4,422 |
| `.settings/sheets/CLAUDE.md` | 4,638 | 4,296 |
| `scripts/CLAUDE.md` | 2,658 | 2,937 |
| `pool/legacy/CLAUDE.md` | 1,088 | 2,029 |
| `docs/CLAUDE.md` | 1,850 | 1,884 |
| `.tooling/logs/CLAUDE.md` | 1,691 | 1,719 |
| the root's | 12,924 | 13,039 |
| `docs/instructions/CLAUDE.md`, `.tooling/logs/review-ledger/CLAUDE.md` | 629, 1,983 | unchanged |

## The root file, "Folders"

Each top-level entry of `ls -a` held against its line. `.settings/` had none, and `docs/` was said to hold the settings: corrected. The rest of the
root file is T01's and was not judged again.

## docs/CLAUDE.md

- `settings/` as a folder of `docs/`: false since T106, it is a link to `.settings/`. Now said under "Not here", with the logs and the evidence,
  which stood in the list of folders though they are none.
- `docs/records/`, `docs/guidance/`, `docs/gm-rulings/`: not named, and none is tracked. True.

## docs/instructions/CLAUDE.md

Each file's opening read; `builder/` listed. True, nothing cut.

## scripts/CLAUDE.md

- The opening lines of every script read against its row. Five that no row named are added: `work-range.sh`, `builder-green.sh`,
  `meets-staging.sh` in `gates/`; `suite-build.sh` and `writer-alive.sh` in `hooks/lib/`. Not named: helpers a launcher alone sources
  (`put-back.sh`, `lld-path.sh`, `failed-open-log.sh`).
- `scripts/container/builder-report-format.md` is a pointer left by T58 until `develop`'s kept tools read the new place. It is not
  named in the index, since nobody should open it. It still stands against SC-011: S2189 takes it out.

## pool/legacy/CLAUDE.md

- 9 of the 19 maps were listed, with nothing to say so: now all 19 (`git ls-files pool/legacy`), each line from the opening of the map's `.notes.md`.
- Kikuta "in a ribbon, on one comb of fields fed by a pond": its notes say none of this; its record says `cluster_shape: crescent`, and its
  notes that it was rolled. Corrected. Tango "sized from its budget": its notes tell of a wall drawn close round some 600 households. Corrected.
- Hirameki "with every lawful layout of its water": its notes tell of five fields, each fed and drained in its own way. Corrected.
- Added: the pictures stand in `/diagram/pool/legacy/` alone (`pool/CLAUDE.md`).

## .settings/CLAUDE.md and .settings/sheets/CLAUDE.md

- Every entry of the folder has its line. The five lists and the log that S2187 moves: read in its title; kept, shorter.
- The sheets' file named its own folder `docs/settings/sheets/`: corrected. The hourly scatter of the week to 2026-12-26 (8.5 and 5.1) is a
  measurement and is cut; `make tasks-landed` prints today's.
- Cut: the task ids that told when a check began.

## .tooling/logs/CLAUDE.md and its review-ledger/

- "Each path is held once, in `logs_dir.rs`": not so of `history-rewrite-301`, which `land_run/src/parity.rs` and `sync-with-main.sh` name
  themselves. Corrected. Every other entry of the folder is in that file and has its line.
- `review-ledger/`: read whole; true, kept.

## map-data/CLAUDE.md

The tables and "Drawing a map": every path and target opened, the setting notes listed on the mount. True, kept. "The always-on rules" had grown
a manual again. What was cut, and where it stands:

| cut | where it stands |
|---|---|
| the GM's words on expensive iterations, 2026-08-25 | `F133/gm-request.md`, now named |
| how the freeze of a reviewed tree works | `docs/process/REVIEWED_TREE_FROZEN/` |
| the GM's words on timings and counts, 2026-10-26 and 10-27 | `F427/request.md`, `F435/request.md`; the rule in `docs/process/TIME_THE_GOAL_COUNT_THE_GATE/` |
| his words that maps may change for speed, 2026-09-30 and 10-18 | `F297/request.md`, `F449/request.md` |
| his words against bitwise sameness, 2026-11-18 | `docs/process/feature-work/part-2.md` holds the rule |
| his words on random draws, 2026-09-08 | `F219/request.md`, now named |
| Sawada recorded unchanged after its board moved | the case behind the rule is history; the rule is kept |
| the "gate" and "diagnostics" paragraphs | joined into "Placement" |

Kept whole, since no other file holds them: his words of 2026-08-10 on the eleven defects and on the granaries.

## Folders considered for a new file, and passed over

| folder | why none |
|---|---|
| `.tooling/`, `.tooling/templates/` | the root's "Folders" says what each entry is for, and the four templates are named for what they start |
| `docs/instructions/builder/` | a file a kind of builder; the brief names which to read |
| `.tooling/logs/work-budget/`, `history-rewrite-301/` | their lines in `.tooling/logs/CLAUDE.md` say who reads them |
| `pool/legacy/`'s folders | a folder a map, all alike |
| `scripts/container/`, `scripts/gates/`, `scripts/hooks/` | a row each in `scripts/CLAUDE.md`, and each script its header |

## Left

- `docs/settings/` in the code and in `rust/gate/crates/checks/CLAUDE.md` and `pace/CLAUDE.md`: S2187 names every reader anew and takes out the link.
