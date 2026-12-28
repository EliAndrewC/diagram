# The success criteria checked, one by one (T77)

Load this file when: F503 is about to close, or you ask how one of its success criteria was shown to hold.

Checked 2026-12-27 at 6fd339684e, develop's tip, by a builder of a tree that compiles nothing. No test was run here.

| criterion | result |
|---|---|
| SC-001 the old names are gone | **NOT MET**: `/diagram/.clones` stands. S2198 |
| SC-002 nothing sends a reader to an old path | met |
| SC-003 the GM's words are found | met |
| SC-004 the 39 renders | met |
| SC-005 | moved to S1813 |
| SC-006 both readers' last verdicts are clean | the sweep: met; the guidance: **closed by the round arbiter's ruling, not by a CLEAN verdict** |
| SC-007 a verdict for every script, agent and settings file | met, with the verdicts below |
| SC-008 no "Mode A" or "Mode B" | met |
| SC-009 the order of the work | first half met; second half **NOT MET**: T51, T72 and T60, handed out before the GM's word of 2026-12-25, 9:27 PM Eastern |
| SC-010 deletions from a documentation tree | met as far as it can be read; the tests not run here |
| SC-011 Markdown under `scripts/` | met |
| SC-012 true size, and the maps' mark | met |
| SC-013 the dot files | met; one line of `.gitattributes` serves only `origin/main`'s files, and S2110 takes it out |

## SC-001

`ls -A` of `/diagram` and of `/diagram/docs`, and a test of each of the 12 names, links counted. One is there: `.clones`.

- It holds what `steps/clones.md` lists and nothing else. That file's "What the runs printed" says "Not yet run".
- Its part 1 cannot pass today: `/diagram/.tooling/session-claims` does not exist. A claim is written only at an edit in the coordinator's
  tree (`routed` in `clone_sync_hooks.rs`), and the last was on 2026-12-23, before T53 landed.
- Four old claims name the coordinator's tree. The session of the one of 2026-12-23 was still at work on 2026-12-27, so part 2, which carries
  the claims over, is needed.
- S2198 holds the run. S1896, which takes out the `.clones/` rule and the reading of the old map, waits for it.

This tree also held an ignored `docs/records/`, one `.pyc` file; git tracks nothing there, and `/diagram` has no such folder.

## SC-002

`git grep` for each old path, outside `specs/`, saved measurements, each decision's history, `.tooling/logs/`, quizzes and `refs.json`. The
documents and code left were read by their lines, the long lists of tests by their file names. What is left:

- **tests and their fixtures**, which use an old path as an example or replay a recorded command;
- **records of the past**: audits, the reviewer's notes, `coverage-sources/` (measured on 2026-12-06), the claims indexes, `research/source-attempts.jsonl`,
  the frozen maps' notes;
- **names of Python files that were deleted** before the folder moved: the `Grounds:` comments of the research pages, `rust-tooling.md`,
  `blocked-domains.json`. T108 left these on purpose;
- **code that means the old place**: `map_data.rs` and `change_kind.rs`, which read history, and `l7r-guard-permits.jsonl` in the git directory, which FR-006 keeps;
- **one fallback**, in `scripts/container/setup-dev-env.sh`, to `scripts/container/append-system-prompt.md`: S1898 takes it out.

## SC-003

- **Every passage, by a script.** It read 10,269 files that left `docs/gm-rulings`, `docs/guidance`, `docs/records`, `docs/settings`, `l7r/`,
  `legacy-hand-authored-pool/` or `scripts/` since c6262e7c78, each at its last version, and looked for the GM's words in the files git tracks now,
  line breaks and quotation bars aside. Three files it could not read back.
- **Marked blocks**: 121 paragraphs, 5 not found, all in one index of session transcripts. Four are his words with a patch's marks in them,
  and stand in a `request.md`; the fifth is a session's.
- **Quotations in the text of the rulings and the guidance**: 205, 19 not found. Read by eye, 16 are text between two quotations, which the
  script took for one. Two are a session's words. One is his, shortened: "if you are the main session, you should not continue"; his whole
  sentence stands in `F129/gm-request.md`.
- `sorting/rulings-compared.md` and `sorting/guidance-compared.md` name the place of each.

**User story 3's sample**, drawn by a script (seed 503):

- **Ten of the 163 rulings**: 3.9, 3.4, 4.2, 3.15, 5.5, 12.10, 3.1, 1.5, 1.11, 7.8. Six are to stand whole and do. In the other four his passages are
  found; in 1.5 three more quoted strings are not, and they are the entry's own prose.
- **Ten of the 958 live guidance rows**: six are rules, and each decision named has its card (`SOURCE_JUDGED_BEFORE_USE`, `FIRE_TUBS_AT_ENTRANCES`,
  `REVIEW_OWED_ON_OCCASION`, `ARCHIVE_READ_BEFORE_WEB`, `CITED_PAGES_ARCHIVED`, `CHECK_PROVEN_TO_FIRE`). Four are reference, found by a
  search of their subject: the period defaults and the hearing court's floor in `map-data/buildings/drawing/` (parts 1 and 3), where things
  are in `research/CLAUDE.md`, and the page's mechanics in `research/editing-the-record.md`.

## SC-004

`sha256sum --strict -c` of `steps/legacy-sums.txt` in `/diagram/pool/legacy`: all 39 match, and git ignores 39 files there. `pool list` gives 30 maps,
19 frozen and 11 live, the counts T107 compared line for line with the list before the move.

## SC-006

- **The sweep**: the second reading (`sweep-2.md`) was NOT CLEAN, 3 findings. The arbiter ruled that a check of the correction, by a reader who
  wrote none of it, is FR-016's last verdict; T14 is closed on that check. The guides of the moved folders were read after: `moved-2.md`, CLEAN.
- **The guidance**: the second reading (`guidance-2.md`) was NOT CLEAN, 6 findings. The arbiter ruled no third reading: the findings were
  applied and the session checked the diff. T36 itself says that it is closed "by the ruling, not as a CLEAN verdict".

## SC-007

Each of the 73 files under `scripts/`, each agent and each file `docs/settings/` held on 2026-12-22 was looked for by name in `sorting/`, `links/` and the
tasks. A name found there was taken for its verdict; the verdicts were not read again. The files with none came after the review. All are
**kept**; what uses each was found by `git grep`:

| file | what uses it |
|---|---|
| `scripts/container/install-sccache.sh`, `keep-commands.sh` | `setup-dev-env.sh` |
| `scripts/gates/builder-green.sh`, `meets-staging.sh` | the builder's checks and the hand-in |
| `scripts/gates/work-range.sh` | `plan-gate.sh`, `review-gate.sh` |
| `scripts/hooks/l7r-kept.sh` | the hooks; `make_only_hooks.rs` names it |
| `scripts/hooks/lib/put-back.sh`, `suite-build.sh` | `l7r-gate.sh`, `l7r-guard.sh` |
| `scripts/hooks/lib/build-slot-pool.sh`, `tool-command.sh`, `tool-refresh.sh` | parts of the tool launchers and the build slots, named in the lane's code |
| `scripts/make/*.mk`, 21 of them | the `Makefile`, which includes the folder (S1813) |
| the agent `builder-step-check` | `make builder-steps` |
| the agents `complaint-count`, `complaint-read`, `pace-look`, `question-miss` | the lane's runner |
| the agents `desk-read`, `session-desk` | the coordinator's watchdog |
| `.settings/knobs.json`, `.settings/pace.json` | the setting's review in `lane_dispatch`; `make pace` |

## SC-008

`git grep -i` for the two names in every spelling. What is left: the card of `MAP_KINDS_NAMED_IN_WORDS`, which must say them; the frozen maps' notes and
other records of the past; quotations; and the old name `rust/mode_a` in audits and notes. No crate, command or string has the name.

## SC-009

From `/diagram/.git/builder-pool.log`, each task's first handout:

- **Phase 1**: T01 to T50, T59, T78, T79, T81, T84, T87, T99, T103 to T105 and T109, as far as the log names them, each went to a `light` tree first. Met.
- **Phase 2**: 24 tasks were handed out, the whole-folder moves and what must come before each left out. At every one of those moments
  between 92 and 252 tasks marked `bugfix` stood open on `staging`, never handed out and waiting on no open task. Holds are not in the
  log, so the count takes in fixes that were held. But so many cannot all have been: fixes stood ready each time.
- **After the GM's word**: on 2026-12-25 at 9:27 PM Eastern he asked for this feature and others to be closed first ("I'd like to prioritize closing out
  those features"). 21 of the 24 were handed out after that. SC-009 and FR-001 now read his word as taking the place of phase 2's low priority from then
  on, so the 21 do not count against the criterion.
- **Before it**: T51 went out that day at 5:36 PM Eastern, T72 at 5:40 PM and T60 at 6:10 PM. His word does not reach back to them: **not met**.

A log of the past cannot be mended, so no task is filed.

## SC-010

- **The scenarios' tests** are in `rust/gate/crates/land_hand_in/src/hand_in/tests/light.rs`: `a_deletion_said_to_be_safe_is_handed_in_from_a_light_tree`,
  `a_deletion_without_a_reason_or_still_named_is_turned_back` and `code_added_beside_a_deletion_is_turned_back`. They were found by name, not run or read.
- **The deletions**: T103, T105 and T109 deleted code from a documentation tree. Each landed message has its `Deletion safe:` line, and
  each commit stands on `develop`.
- T47 also dropped 8 scripts of old measurements, on 2026-12-22, with no such line. The hand-in counts a saved measurement's script as a document.

## SC-011

`git ls-files 'scripts/*.md'`: `scripts/CLAUDE.md` and `scripts/make/CLAUDE.md`.

## SC-012

`MAPS_DRAWN_TRUE_SIZE` is a decision that `settlement-review`, `building-review` and `size-audit` ask about and that code in `rust/building_maps` and `rust/phases` cites. 64 decisions
carry `"about": "maps"`, the plan's mark. Of those without it, the ones whose names suggest maps were looked at by name alone: none is about how a
map is drawn.

## SC-013

- **`.gitignore`**: every rule has its verdict in `sorting/dotfiles.md` but `.tooling/session-claims`, which T53's guard writes. `.clones/` stays while
  the folder does.
- **`.gitattributes`**: every line but one matches a file tracked here. `specs/**/tasks/[0-9]*.md` matches none, and S1931 deleted the code that wrote
  such files on 2026-12-26. But `origin/main` holds 29 of them, and a merge can still bring them in, so the line is kept until S2110 takes out
  the `tasks` merge driver, which waits for `origin/main` to hold S1536. S2110's file now names this line.
- **`.tooling`**: `affects.json` and the four templates are each named by code or by a document in use.
- **The comments**: `clippy.toml` went from 288 bytes to 254, `.cargo/config.toml` from 1,529 to 782, compared with c6262e7c78.
