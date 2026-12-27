# `.gitignore` and `.gitattributes`, rule by rule (T52; FR-026)

Load this file when: you are adding, removing or doubting a rule of `.gitignore` or `.gitattributes`.

Read on 2026-12-26. For each rule: what still writes what it covers (`git grep`), and what of it stands in `/diagram` or a tree under
`/diagram/.worktrees/` (`git ls-files -o -i --exclude-standard --directory`, then `git check-ignore -v`). A rule stays if either is found, or
if it keeps a secret or a spoiler out. Tried after the edit over every tree: no file but those of `.ruff_cache/` and `.rust-ext/` comes out
from under the rules, and no tracked file is under one.

## `.gitignore`: 44 rules stay

| rule | what keeps it |
|---|---|
| `__pycache__` | stands in 4 trees, beside measurement scripts; Python writes it |
| `*.lock`, `!rust/Cargo.lock` | the tools' lock files stand in `/diagram/.tooling/`; Cargo's own is tracked |
| `.env` | a secret |
| `development-secrets.ini` | a secret |
| `.claude/skills/dream/pool-local/` | a spoiler; the folder does not stand here today |
| `.scratch/`, `/*.out` | builders write them; `land_hand_in/src/hand_in/scratch.rs` |
| `.claude/settings.local.json` | `rust/guard/upkeep/src/guards/clone_sync_hooks/settings.rs` writes it |
| `.goutputstream-*` | the GM's GNOME programs can write it; one was committed once |
| `.clones/` | stands, with the session claim map in it. Goes with T53 |
| `.worktrees/`, `.cargo-cache/`, `.tools-cache/` | stand; `task_tree/src/builder_tree/layout.rs` asks for the first |
| `pool/*/*/*.svg`, `.png`, `.html`, `.driver.svg`, `.driver.json` (5 rules) | `make map` writes them |
| `!pool/magistracies/*/*.svg`, `!pool/country-shrines/*/*.svg` | hand-drawn sheets, tracked as the source |
| the `.svg` of `county-magistracy-example` and of `ochiba-roundtrip-test` | the engine draws these two |
| `pool/legacy/*/*/*.svg`, `.png`, `.html` (3 rules) | 39 files stand in `/diagram`; nothing can draw them again |
| `pool/index.html` | `rust/gate/crates/pool/src/index.rs` |
| `pool/*/*/.*.render-cache` | nothing writes it; 4 stand in `/diagram`. Goes when they do |
| `.roll-*/` | nothing writes it; 4 stand in `/diagram`. Goes when they do |
| `research/site/`, `research/.site-*/` | `make record`; `rust/gate/crates/research/src/record/site/write.rs` |
| `.tooling/feature.json`, `feature-numbers.jsonl`, `prefixes.jsonl`, `sources-consulted.jsonl`, `page-cache`, `model-cache`, `source-archive`, `source-archive.unpushed`, `download-ids.jsonl`, `search-seen` (10 rules) | each stands in `/diagram/.tooling/` |
| `.gencache/` | `rust/gate/crates/pool/src/cache.rs` |
| `target/`, `*.profraw` | stand in 6 trees and in 2 |

## `.gitignore`: 14 rules went

Nothing in the repository writes any of them.

| rule | what it covered |
|---|---|
| `.coverage`, `.coverage.*`, `.pytest_cache/`, `.testmondata*` | the Python tests |
| `.mypy_cache/`, `.dmypy.json` | the Python type checker |
| `.ruff_cache/` | the Python linter. Stands in `/diagram`: deleted by `steps/root.md` |
| `.venv/` | a Python environment; `checks/src/checks/stale_dirs.rs` skips the name and makes none |
| `.rust-ext/` | the Rust phases as a Python module. Stands in `/diagram`: deleted by `steps/root.md` |
| `.mapcheck.json`, `.firing-journal/` | the Python engine's own files |
| `research/*.html`, `research/assets/glossary.js` | the record's pages as built before feature 301; both go under `research/site/` now |
| `top_up-improvement.md` | one working brief of 2026-08-08, in no tree |

## `.gitignore`: what its comments held

- That the frozen maps' renders cannot be rebuilt: `pool/CLAUDE.md`, with where they stand and their checksums. The comment sent the
  reader to an archive at `/host-l7r-repo/diagram-render-archive/`, which is not to be found from this container.
- Why no render is tracked, and why a hand-drawn sheet's `.svg` is: `docs/process/RENDERS_DERIVED_NOT_TRACKED/`.
- How to write the secrets file: `docs/process/container.md`.
- The rest was history: how each rule came to be, and which feature brought it.

## `.gitattributes`: one rule went, 26 stay

| rule | what keeps it, or why it went |
|---|---|
| `specs/250-close-the-record-checks/owed-verdicts.md` | **went**: feature 250 is closed, its file stands under `specs/closed/`, and nothing writes one |
| `research/source-attempts.jsonl`, `research/not-kept.jsonl` | appended to by the fetch hook and by `make uncited` |
| `docs/records/review-ledger/*.md`, `docs/records/deferred-reviews.jsonl`, `docs/records/claims-section-words.jsonl` | appended to. Their paths change with T67 |
| `noted.jsonl`, `specs/**/rulings/*.jsonl`, `claims-carried.jsonl` | appended to in open features |
| `tasks.md`, `plan.md`, `specs/**/plan/[0-9]*.md` | open features' files |
| `specs/**/tasks/[0-9]*.md` | no such part stands today, but the roll-over that writes one does (`tasks_parts::SERIES`, `land_filing/src/file_staged/rolled.rs`) |
| `docs/process/claims-index.json`, `claims-blocks.json`, `docs/generated/claims-index.json`, `claims-pages.json`, `docs/records/guard-messages.tsv`, `research/assets/glossary-variants.txt`, `rust/Cargo.lock`, `specs/task-map.tsv` | tracked, and written by tools |
| `specs/**/queue.txt`, `specs/**/measurements.json` | tracked, and written by tools |
| `map-data/interactive/assets/glossary.json`, `.settings/known-seeds.txt` | tracked, and written by tools |
| `l7r/diagram/interactive/assets/glossary.json`, `docs/settings/known-seeds.txt` | the old names of the two above. `main` and any tree on an older base still hold the files there. The first goes with T108, the second with T71 |
