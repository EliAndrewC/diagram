# Feature 503 - spec, part 5: records, settings and dot files

Part 5 of [`spec.md`](../spec.md), which lists every part. FR-003 (what must not be lost) binds each of these.

**FR-022 - `docs/records/` goes.** "it is all right to remove the records folder, moving what's still useful and deleting the rest" (11:10).
It held 2,206 files, 53.9 MB (observed 2026-12-22, method: `git ls-tree -r -l c6262e7c78 docs/records`, sizes summed), 1,756 of the files
in what the session counted as 237 units of measurements.

- **A measurement** moves to what it was made for: "under, like, a process decision measurement or something, or maybe under, like, an actual
  feature or standalone measurement task subdirectory" (10:44). One that serves several stays with the first, the others pointing to it.
- **A measurement nothing cites** but an index page or a finished spec is read, and kept only if it still bears on something in force. A
  unit is deleted whole or moved whole, script and figures together, so a kept figure can still be reproduced.
- **The logs that tools write and read** (the review ledger, the deferred reviews, the claims' logs, the guard messages) go to one place
  of their own. It is not at the root; its name is the plan's. Their writers, their readers and their merge rules in `.gitattributes` move in
  the same landing, no row lost.
- **Finished one-time files** are deleted once what cites them is changed. `phase-1-close.md` and `phase-2-close.md` are two, their figures
  also in feature 449's `measurements.json`, which is checked first.
- **Still read, so kept**: the newest runs of `work-budget/`, as many as the view in
  `rust/gate/crates/cohort/src/open_features/work_budget_view.rs` needs. They move to where the view then looks. The older of the 127 runs go.
- **Named by code and not read**: the 2026-10-01 rewrite's map of old commits to new (`history-rewrite-301`).
  `rust/gate/crates/land_run/src/parity.rs` and `scripts/sync-with-main.sh` name its folder in a refusal's message alone. The sorting
  decides whether the map is still useful; the two messages change with what is decided.
- The folder's own rule for what a new measurement's home is goes to the document that tells a session how to record one, so that the
  folder does not grow back.
- The sorting, a line a unit or file, is phase 1; the moves are phase 2 wherever code names the path.

**FR-023 - Settings stand in `.settings/`, at the top level.** "I approve of what you're saying about settings, but can we make it a .settings/
directory"; "it should be .settings/ unless there's some reason not to do that" (11:10). No such reason has been found.

- `docs/settings/` moves there whole first, behind a link, its files in their present format (FR-027). What the rest of this requirement asks
  of a file comes after that, file by file.
- It is checked in. Its files are TOML, one format in place of three but for status-line.jinja, a text template, which keeps its
  form and its whole text.
- The code holds each default, and the file holds only what differs from it: "your settings files only contain the things that you have had
  to set because there is not a default, or that you've had to override" (10:54).
- What moves is what is a setting: `switches.json`, `builder-policy.txt`, `status-line.txt` (`status-line.jinja` since 2026-12-23) and `step-back.json`, by the session's reading.
  "if our settings were just, like, basically all in one place" (10:15) covers any other found by FR-024.
- A switch whose trial is finished stops being a switch: what the trial settled is how the code works, and the other branch goes.
  [a documentation task where it is a deletion alone (FR-002); phase 2 only where code must be rewritten]
- A setting's reason, its author and its date, where the old file holds them, go with it. The `why` of several switches is the GM's own
  words: they stand in the TOML file while the value does, and when the switch goes, in a dated rulings file that the decision's record names
  (FR-018).
- A live switch whose value is its default is not in the file, so its reason, author and date go to the record of the decision that covers
  it, or, where no decision covers it, to a comment beside the default in the code (a choice). His own words among them go
  to the dated rulings file, as above.
- Four of the 17 switches stand at their default today, `docs/settings/switches.json` compared with the defaults in
  `rust/guard/shared/lane/src/tiers.rs`, `rust/guard/shared/lane/src/switches.rs` and `rust/gate/crates/ci/src/ci/switches.rs` (2026-12-22).
  The task makes the comparison again when it runs, since switches change.
  - `research` (`open`): to `docs/process/RESEARCH_WAITS_ON_SWITCH/`.
  - `claims` (`report`): to the decision that covers it, `docs/process/RESEARCH_CLAIMS_CHECKED/`, whose history describes the switch.
  - `validation` (`on`): no decision covers it, so to the comment.
  - `port` (`rust-only`): judged first as a finished trial, since its Python stages are deleted; if it is found live, it follows this rule.
- The commands that read or change a setting (`make switches` and the rest) work on the new files. A file changes its form in one
  landing with its readers and its writers, so no session at work reads a default where a value was set.

**FR-024 - The lists and data that are no settings move beside the tools that use them.** "has anyone audited these settings files to see
if, like, they are all actually still used" (10:54).

- Each file in `docs/settings/`, 15 of them on 2026-12-22 and those added since, gets a verdict: what reads it, what writes it, and whether it is still wanted. Then the folder
  goes, its link last (FR-027). Until its own move, a file that is no setting stands in `.settings/` with the rest.
- The finished ones are deleted with the code that reads them, if nothing needs them: `gm-attribution-baseline.jsonl` (0 bytes) and
  `coverage-exempt.json` (no entries) are the session's two.
  [a documentation task where it is a deletion alone (FR-002); phase 2 only where code must be rewritten]
- A list that a check allows exceptions by, or data a tool computes from, moves beside its tool.
- The files that read as settings and stand elsewhere are judged the same way: `scripts/gates/room_table.json`, `scripts/tool-registry.json`,
  the `scripts/container/*.pin` files and `.tooling/affects.json`. (`closed-before-375.txt` is FR-013's, `knobs.json` FR-011's.) What a tool
  looks for at a fixed place stays there: `clippy.toml`, `.cargo/config.toml`, `.claude/settings.json`.

**FR-025 - The agents are audited.** "are all of them used? Like, are they all still good? ... I would definitely like an audit of that" (11:00).

- Each of the 46 in `.claude/agents` gets a verdict: what starts it, whether that still happens, and whether each command, path and rule its
  text names is live. The text is corrected. [phase 1]
- An agent whose occasion no longer exists is deleted, with its row in `rust/gate/crates/checks/src/checks/documents/agent_models.rs` and
  whatever else names it. `perf-audit` says itself that it has nothing to run. One that has not run lately but whose occasion still stands,
  a check on maps while map work is on hold for instance, is kept. [a documentation task where it is a
  deletion alone, the rows that name the agent included (FR-002); phase 2 only where code must be rewritten]
- Each names the process decisions it carries out, where they exist already: "in the long run, every agent would reference the specific
  process decisions and process decision rules that it, like, exists to carry out". Those not yet written are the conversion rollout's.
- **No index is written for them.** He asked and left it open: "there should probably be one ... But maybe not. Maybe that's kind of pointless
  for agents". That there is none is a choice, on the session's advice that every session is already shown each agent with its description.
  He has neither agreed nor objected.
- The rest of `.claude` that git tracks (`settings.json`, `issue-watch.json` and the two `workflows/`) is audited the same way.

**FR-026 - The other dot files and folders are audited.** "are those both up to date? Like or do they have just a bunch of legacy cruft that
we could delete just to make them cleaner?" (11:00).

- **`.gitignore`** (190 lines): each rule is kept if something can still write what it ignores, or if a file it covers still stands in a tree. The
  rest go, with their comments. A rule that keeps a secret or a spoiler from being committed stays whether or not such a file exists today.
  History in its comments goes, once any fact still needed - that the legacy renders cannot be rebuilt, for one - stands in the
  document that covers it. A documentation tree's hand-in does not take this file today, not even its comments, so it is phase 2.
- **`.gitattributes`**: each line is kept if its file still exists and is still appended to. Feature 250's line is the one to check. Its paths
  follow FR-022's moves.
- **`.cargo/config.toml` and `clippy.toml`**: the session found the settings right and the comments long; the comments are cut in phase 1.
- **`.tooling`**: of what git tracks, `affects.json` (FR-024) and the five templates are each kept if used. Of what it does not, nothing is
  deleted that a tool still writes or that cannot be fetched again. The working copy of the private source archive and its count of
  bytes not yet pushed are not touched.
