# The sweep of the documents', maps', tests' and research record's CLAUDE.md files (503 T02)

Read and run on 2026-12-22 at `8f96625b26`, in a documentation tree: nothing was compiled or tested there. A target is "read" where its
recipe or help was read in the Makefile, "run" where it was run. Each file was searched for by name over the scripts, the agent
files, `rust/`, `.claude/settings.json` and the Makefile before anything was cut.

## docs/CLAUDE.md

| statement | how opened | result |
|---|---|---|
| each folder has its own index | `ls docs/*/CLAUDE.md` | true; kept |
| each guidance file opens with "Load this file when:" | first 8 lines of each file of `docs/guidance/` | false of `buildings.md`, `usage.md`, `research-doctrine.md`, `research-record-rules.md`; cut |
| a folder beside an `.md` holds its parts | `ls` of the pairs in `docs/` and `docs/process/` | true; kept |
| what each of the six entries holds | `ls` of each folder | true; shortened |

## docs/generated/CLAUDE.md

| statement | how opened | result |
|---|---|---|
| `make docs` writes `make-targets.html` | target read | true |
| `make static` checks it | `_quick`'s recipe; the opening comment of `make_docs.rs` | `make quick` checks it too, sooner; now says so |
| `l7r-gate measure work-budget --write` | target read | the command to type is `make work-budget WRITE=1`; corrected |
| the claims files | first bytes of each; `make claims-checked` read | true; the commands that write and read them added |
| the frozen stages, 2026-10-31 | `ls`; the target's own message | true |

## docs/process/CLAUDE.md

| statement | how opened | result |
|---|---|---|
| each file listed | its first lines read | each exists and is what is said |
| an ident's files | every ident directory listed by a loop | 79 have `decision.md`, 32 `CLAUDE.md` with `why.md`; every one has `history.md` |
| nothing said of `claims-index.json`, `claims-blocks.json` | first bytes read; `KIND=process` in the Makefile | missing; added |
| `make audits`, `make guards`, `make switches` | run | true |
| `question-lists/`, landed while this was swept | `ls`; its index | true; shortened |
| the four `conversion-` files, in two lines | the procedure that names them searched | one line: the procedure sends its reader to each |

## docs/process/guards/CLAUDE.md

| statement | how opened | result |
|---|---|---|
| a guard's rule stands in `decision.md` | every ident directory listed | true of the 79, not of the 32 converted; corrected |
| what `make guards` prints | run | true; shortened |
| `make audit` for the cost | recipe read | true; `make guard-log` added, its help read |
| the archived root table | `ls` | there |

## pool/CLAUDE.md

| statement | how opened | result |
|---|---|---|
| each map's spec is what the engine draws | `git ls-files pool` | true of the hamlets and of two sheets; the four others are drawn by hand. Corrected |
| `make map MAP=pool/<tier>/<map>` | target read | true |
| what is tracked | `git check-ignore`; `docs/guidance/engine/pool.md` | added |
| the import of `l7r/diagram/CLAUDE.md` | that file says it is imported here | kept |

## tests/CLAUDE.md

| statement | how opened | result |
|---|---|---|
| no Python test is left, and how they went | `ls`; the tag `python-tests-before-removal` exists | true, and history: cut. The GM's words quoted there stand in `specs/449-rust-codebase/request.md` |
| each guard's suite is replayed through its link | `ls -l tests/hooks`; `guard-shim.sh` read | true; the shared scripts there, which this index did not name, added from their own headers |
| `fixtures/` holds "the recorded inputs the Rust tests read" | `git grep` of each entry's name | false: the entries under "Left" are named by no code. Not listed in the table now |
| a red sheet no check names fails | `pool_sweep.rs` read | added |
| `tooling/` | `rust/gate/crates/pages/Cargo.toml`; a search for `_deps_site` | true of `brief_load` and `_deps_site` |
| the four commands | targets read | true; `SUITE=` added |
| no engine reads a file here | the two engines' sources searched for `tests/fixtures` | only tests do; kept |

Kept for its readers: "Running it", and the file itself, which `docs_mechanism.rs` and `claude_md_quotes.rs` name.

## tests/soak/CLAUDE.md

| statement | how opened | result |
|---|---|---|
| declared and empty | `ls` | true |
| `make soak` is gone | looked up in the Makefile | true, and history; cut |
| the GM's words of feature 216 | found in `specs/216-the-floor-as-doctrine/request.md` and `docs/guidance/engine/test-cost.md` | cut here |
| the GM's words of 2026-09-05 | a search for parts of them found no other copy | kept whole |

## research/CLAUDE.md

From 24,529 bytes to about 7,400. The rules stay in short; the passages stand whole in [`documents-moves.md`](documents-moves.md).

| statement | how opened | result |
|---|---|---|
| the table of where things are | the paths listed; `make record`'s help; `site/` is ignored by git | true; `source-tags.json`, `source-sections.json`, `confusables.json`, `archive/` and the uncited works added |
| `ls research/sources/` gives 2,127 entries | run | false: 8. The 2,765 are in `010-works-cited/`; corrected, without a count |
| the large files | `wc -c` | `source-attempts.jsonl` is 10.9 MB; the warning now names four |
| the make targets | each looked up in the Makefile | all there |
| 20,000 bytes a question; notes in bundles of 12,000 | `CAP` in `question_size.rs`; `NOTES_BUDGET` in `check.rs` | true |
| six reasons for a grounds note | `GROUNDS_REASONS` in `citations.rs` | true |
| the absence note's form | `ABSENCE` in the same file | true |
| a heading is the question a reader would ask | `STYLE.md`, section 1 | overturned on 2026-09-29; corrected |
| `record/xref.py`, `record/absence.py` | `git ls-files` | now `.rs`; noted with the passages |
| `sources.github_anchor` | the opening comment of `sources.rs` | not ported; noted with the passage |
| a comparative source cited only by its own questions | the refusal in `site.rs` | true |
| a bare URL opens in a new tab | `site/tests.rs` | true |
| the agents named | `ls .claude/agents` | all there |
| `language.md`, which no live document names | read | about the engine; the index now says so |

Not opened one by one: what the moved passages say beyond these rows. T79 checks each as it places it.

Kept for their readers: "The one exception" (`quote-check.md`), "A reference QUOTES"
(`docs/process/reviews/record-checks-dispatch.md`), "Comparative money sources" (`site.rs`, `money-requests.md`), "Who the
record is for" (`l7r/diagram/interactive/CLAUDE.md`), and that a renamed heading owes its pointers (`headings.rs`).

## Folders considered for a new file, and passed over

| folder | why none |
|---|---|
| `docs/process/audits/` | the names are the subjects, and `make audits` lists them |
| `docs/process/procedures/` | two files, reached by a task's own tag |
| the folders of parts in `docs/process/` (`process-decisions/`, `worktrees/` and the like) | each is indexed by the `.md` beside it |
| `docs/process/reviewer-notes/` | T25's |
| `docs/gm-rulings/` | indexed by the `.md` beside it; T73 removes it |
| `docs/generated/placement-stages-frozen/` | one page and its pictures |
| `tests/hooks/` | `tests/CLAUDE.md` loads there too, and now names its helpers |
| `tests/fixtures/`, `tests/tooling/` | the same table |
| `pool/hamlets/`, `pool/magistracies/`, `pool/country-shrines/` | a folder a map, all alike; `pool/CLAUDE.md` says what is in one |
| `research/questions/`, `sources/`, `archive/`, `assets/`, `to-download/` | `research/CLAUDE.md` loads there too and says how to find a file |

## Left

- The passages of `research/CLAUDE.md`: T79.
- Fixtures no code names, to be read and then deleted or answered for once T51 has landed. Not filed: the feature's 100 tasks are
  used up, so the coordinating session was told. In `tests/fixtures/`: `classes_before_189.json`, `folded_envelope_seed27.json`,
  `frozen_exhibit_renders.json`, `gate_check_names.json`, `mat_cells_pool_5f15c65bd.json`, `registry_legacy_rows.json`,
  `offmap_lines.txt`, `route_requests_mizuguchi.json`, `track_candidates_inashiro_seed4.json`, `shrine-synthetic.svg` and its notes,
  `modal-triage-343/`, `work-budget/`. In `tests/tooling/fixtures/`: `archive/`.
- `research/language.md` stands in the wrong folder; it belongs with the engine's guidance. Not filed, for the same reason.
