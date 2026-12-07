# Implementation Plan: process idents - stable, citable process decisions, and a coverage ledger for the process reviewer's notes

**Branch**: none (main, in the coordinator's tree) | **Date**: 2026-12-07 | **Spec**: `spec.md`

**Input**: `spec.md` (FAITHFUL at round 3, f7acc69396); `request.md`, its sections "The GM's request", "Amendment 1: enforcement and self-assessment (2026-12-07)" "Amendment 2: how a self-assessment is run (2026-12-07)" and "Amendment 3: build the seeded-flaw test now (2026-12-07)" and "Amendment 4: one measurement document (2026-12-07)" (spec FR-030 to FR-038, D28 to D31). A bare `T<n>` below is this feature's; another feature's is written `<feature> T<n>`.

## Summary

The spec's three phases, in the order the GM approved (`request.md`, its last paragraph: "the coverage ledger built first, then the citation convention and checker, then the three meta-decisions"), as sixteen tasks, and amendment 4's four (T32 to T35), each sized for one builder at three jobs or fewer:

- **Before phase 1**: T01 moves the process reviewer notes out of `specs/449-rust-codebase/port-talk-gm-goal.md` to a repository-level file, `dev/process/reviewer-notes.md`, a pointer left behind, before the ledger writes its item ids into them (D1); T16 fixes the source-block guard, which refuses the writes outside the GM's words that close the notes' two open blocks (D27).
- **Phase 1, the coverage ledger** (FR-001 to FR-006): T02 gives every item (each quoted GM passage, and each headed section of the notes with none, D3) an id and a ledger row, the seeded-flaw test's among them; T03 the completeness check and the ratchet; T04 the adversarial coverage check, run as a wave.
- **Phase 2, the citation convention** (FR-007 to FR-013, amendment 1's FR-018 to FR-020, amendment 2's FR-021 to FR-027): T05 the convention, the ident directory and the checker; T06 the settings rule and its baseline; T15 process claims through the claims machinery (D14); T07 the project-guidelines rule and checklist tags; T08 the self-assessment checklist and its completeness tool; T09 a self-assessment run's record; T10 the measurer and assessor agents and the arbiter's route; T11 reviewer criteria carried in a shared reviewer's bundle.
- **Phase 3, the first idents** (FR-014, FR-015): T12 the three meta-idents; then T13 the reviewer-calibration ident (FR-028).
- **The seeded-flaw test** (FR-029, amendment 3): T14, the seeded-flaw calibration test, built after T09 and T10 and run by hand, on no schedule (D25).
- **The measurement document** (FR-030 to FR-038, amendment 4): T32 writes `docs/measurement.md` (D28); T33 the drift check (D29); T35 the pointers to it (D30); T34 its facts checked by a reader that did not write it (D31).

Most items stand UNCOVERED when phase 1 lands, and that is its expected state (FR-006). The reviewer's own work (the notes sorted into themes, themes into idents) is out of scope (spec, "Out of scope").

## Decisions

Each decision the spec leaves to the plan, with its why. A number no measurement backs is labeled GUESS. Where the simpler route was taken, the decision says so.

### Phase 1: the ledger

- **D1 Where the notes live.** The notes move to `dev/process/reviewer-notes.md` (T01), a repository-level file in no feature's directory, and the old path, `specs/449-rust-codebase/port-talk-gm-goal.md`, keeps a pointer file of a few lines naming the new one. Why: feature 449 is closed, and by the session's account of 2026-12-07 a closing check 449 owes held the notes back from `staging` twice that day; a filing or landing that touches a closed feature's directory is held while that feature owes what closing owes (`rust/gate/crates/land/src/land/file_staged/held/closing.rs`, 477 T34, the push's own judgment), and the plan's reading is that the session's "held back from staging" is this hold. Kept in any feature's directory, this one's included, the notes would meet the same hold once that feature closed; so they leave every feature's directory (the session's ruling, 2026-12-07). T01 waits on none of 449's or 478's owes (the session's ruling, 2026-12-07). The pointer at the old path stays in 449's directory, as worded (the session's ruling, 2026-12-07): by the session's account, 449 owes nothing at closing now, its close-check having passed on `develop` at about 02:10Z on 2026-12-07 after the 0082 impl-drift was recorded, so the hold does not bite; if a later owe of 449 holds it, the move still stands and the pointer follows. Measured by the session at 03:3xZ on 2026-12-07 in the coordinator tree: `scripts/gates/l7r-gate.sh close-check specs/449-rust-codebase` exits 0 with nothing printed. The ledger (T02) writes an id beside every passage, so the move comes first, and the ids are written once, at the new path. The ledger's files go with the notes, to `dev/process/` (D4), on the same ground: the session appends to the ledger as long as notes arrive, and a feature directory would close under it; this is the plan's choice, the ruling naming the notes alone. `dev/process/` also holds the ident directories (D10); the checker reads as an ident only a directory whose name is of D8's form, so these files at its top are no ident. The comments in code that cite the old path are left to the pointer (T01's section says which references move and why).

- **D2 Where else the notes are kept (FR-001).** The search, case-insensitive, for both forms ("process reviewer" and "process-reviewer", a hard wrap between the two words included, since the specs are wrapped), over every tracked text file of the repository, whatever its kind (spec-fidelity, round 1, 2026-12-07: the first search, `.md` files only and the spaced form only, found 52 files and missed concerns such as 462's FR-005, `dev/audits/builder-count.md` and 470's `gm-review.jsonl`):

  ```
  git ls-files -z | xargs -0 perl -0777 -ne 'print "$ARGV\n" if -T $ARGV && /process[-\s]+reviewer/i'
  ```

  Measured 2026-12-07 at 92c70c6e22: 85 files (a line search, `git grep -IilE "process[- ]reviewer"`, finds 83 of them; the two only the wrapped form finds are `.claude/agents/escalation-check.md` and `scripts/container/builder-brief.md`). By place: 15 files of 461, 7 of 451, 4 each of 462 and this feature, 3 each of 449 (the notes, `port-talk-handoff.md` and `port-talk-interrogations-draft.md`), 463, 470 and 477, 2 each of 464, 467 to 469, 471 to 474 and 478, and 1 of 476, their archives and `gm-review.jsonl` files included; 5 under `dev/audits/` and 5 under `dev/measurements/` (three of them a measurement's `.json` data); `docs/process-decisions.md` (its section "For the process reviewer: kinds of new task, counted apart", the GM, 2026-12-05), `docs/gm-rulings.md` and `docs/make-targets.html`; 7 files of `rust/gate` and 1 of `rust/guard`; the Makefile; and the two above. T02's builder runs that command again with the matching lines printed, reads each hit, and gives each passage that records a concern for the reviewer, and is not already a passage of the notes file, a ledger row naming its file and anchor (D3): each quoted GM passage there, as in the notes, and, the plan's choice, where a file records the concern in the session's words with no passage of his quoted, the section that records it (a file outside the notes may hold no passage of his at all), or in a file with no sections (a `.jsonl` record, a code comment), the line that records it; 449's two other port-talk files are read first, as the notes' neighbors left in a closed directory. **The kinds of hit left out, each listed by file and line in `coverage-sources.md` with its kind:** (a) the notes file and its pointer (their passages are items already); (b) this feature's own files, which describe the ledger, not a concern, but for the seeded-flaw row (D25) and amendment 4's third message (D30); (c) a code comment that only cites a message of the notes as the source of the code beside it (`task_time/turns.rs`'s "the GM's fifth process-reviewer message ... kept in" the notes), whose concern is the notes' item already; (d) a line that names the reviewer only as a reader with no concern of its own (a make target's help text, `docs/make-targets.html` generated from it, a module doc saying its figures are "for the GM and the process reviewer"). Kinds (c) and (d) are narrow: a document that records a concern, or what was done or left open about one, gets a row though it also cites a message of the notes, and so does a line that says what the reviewer is to judge or decide, or what waits on the reviewer. The three spec-fidelity named as missed get rows by name: 462's FR-005 ("A task that belongs to the process-reviewer feature moves there once that feature is filed"), `dev/audits/builder-count.md` (the builder count the GM's sixteenth message asked to be measured and settled, left at four with five on trial) and 470's `gm-review.jsonl` question (the tooling run "we said we want before the process reviewer"); so do `task_add/fold.rs`'s "when to require or default to folding is the process reviewer's question" and 476's `gm-review.jsonl` question (the shakedown's unbuilt tasks as "the process reviewer's first wave"). Why: FR-001 asks for "wherever else they are kept", and the search is the only way to find them; writing them all into the notes file instead would copy other features' text, some of it in closed features' directories.

- **D3 What one item is, and its id (FR-001).** An item is each quoted GM passage: in the notes file, each block between a line opening the GM's words (the HTML comment `SOURCE: GM NOTES`) and the next line closing them (the comment `END SOURCE`), a GM block below (the session's ruling, 2026-12-07: whole sections "would hide uncovered concerns", the GM's worry being to "make sure that literally everything that is captured in them has been translated"). Measured 2026-12-07 at the file's last commit, 7bd19f67a2, by `grep -c 'SOURCE: GM NOTES -->$'` and `grep -c 'END SOURCE -->$'` of the file at its 449 path: 94 openings and 92 closings, so 94 passages, the measured count standing (the session's ruling, 2026-12-07: its 87 was a rough count); the two blocks left open begin at that path's lines 893 and 904 (under the forty-ninth and fiftieth messages' headings), found by pairing each opening with the next closing.

  **A headed section with no quoted passage is an item too (the session's ruling, 2026-12-07)**, one item a section; with the words of each item below, nothing in the notes but the title and header is outside every item. Measured at the same commit by counting, for each `##` or `###` heading, the opening lines between it and the next heading of either level: seven sections hold none, at the 449 path's lines 54 ("What the session found when it looked for the earlier version"), 536 ("The incident, in order"), 569 ("The same failure, twice more that day"), 576 ("What he asks of the reviewer's design (his words, no more)", his words paraphrased with no block), 623 ("The exchange and its context"), 636 ("Added to his thirtieth message (the expedited route)") and 648 ("CORRECTION to the thirty-fourth entry"). So the notes hold 101 items at that commit, 94 passages and 7 sections. **Named exception, ruled legitimate by spec-fidelity (round 1, 2026-12-07):** the file's title (`#`, line 1) and the header under it before the first `##` heading (what to load the file for, why it is kept, "Nothing here is decided") is no item, on the ground that it records no concern, so leaving it out takes nothing from "literally everything that is captured in them"; a GM block written there would still take an id by D5's block rule.

  **An item's words, so nothing in the notes but the title and header is outside every item (spec-fidelity, round 1, 2026-12-07).** The session's notes stand beside the GM's blocks in most sections: spec-fidelity measured on 2026-12-07, on the notes at 7bd19f67a2, that 51 of the 55 sections holding a GM block also hold the session's prose (each section heading to next heading, its text outside GM blocks), 85,262 characters of it, the forty-ninth message's "The deadline, for the reviewer to hold the session to: on or after 2026-12-23..." and "The reviewer's questions" (lines 895 to 901) among them; the plan's own count, reading an open block as running to the next heading, also finds 51 of 55. The figures are spec-fidelity's; the plan records no command for the character count, and none of its decisions rests on it. So a passage item's words run from its id line to the next item's id line or the next heading of either level, whichever comes first: its block and the session's text after it; and a section's first passage begins at the line after the section's heading, so the session's text before a section's first block joins that passage. A section item's words are its lines from its heading to the next heading of either level (the plan's choice). Wherever an item's words are read (the coverage bundle's original words, D7; a split child's anchor, below; D5's anchor check), these are the words read; so text the session appends later under an existing block is read with that block's item, and a section splits as a passage does, its children's anchors quoting words of the section, and, as for a passage, no child id written into the notes.

  Each id is written on its own line, as `<!-- item: RN-001 -->`: for a passage, immediately BEFORE the block's opening line; for a section, immediately AFTER its heading line (the plan's choice: the heading is what names a section, and the line after it lies in no block). Ids and the END markers below go outside the GM's blocks and nothing is written inside his text, so no escape is used (the session's ruling, 2026-12-07); `source-block-hooks` refuses an Edit anchored inside a block (`rust/guard/src/guards/source_block_hooks.rs`). Numbered in file order at T02, never renumbered or reused. The two open blocks are closed first (T02), each by an `<!-- END SOURCE -->` line written after its last quoted line, outside his text. The guard's pattern runs from an opening to the next closing, so today the block opened at line 893 reads as running on through the one opened at 904 to the fifty-first message's closing (line 919), and the END markers and the id lines before the openings at 904 and 915 lie inside it; the guard refuses those writes, a guard bug fixed by T16 before T02 (D27). An item outside the notes file (D2), and the seeded-flaw test (D25), is a ledger row with an id of the same series, a `source` (its path) and an `anchor` (its heading, or its first words quoted), and no id is written into that file. A new item, wherever it is kept, takes one past the ledger's highest id. Why a written id: a position in the file is no stable id, since passages are appended into earlier messages ("Added to his thirtieth message", "CORRECTION to the thirty-fourth entry"), and a written id is what the completeness check can read.

  **A passage split (the session's ruling, 2026-12-07).** A passage is split further where the coverage check (D7) rules it PARTIAL because it holds distinct concerns. The split is recorded in the ledger: each concern becomes a row taking the next id of the series, with `split_from` the passage's id, the passage's `source`, an `anchor` quoting the words of that concern (words of the passage's item, above), and its own status; the passage's row gains `split_into`, its children's ids, and `split_ruling`, the id of the `coverage-rulings.jsonl` line (D7) whose `PARTIAL` names the concerns split on, each child's anchor being one of that ruling's `concerns` quoted whole (the plan's choice of how a ruling "names the children"); from then on the passage is counted by its children, not itself. No child id is written into the notes: a child's words may lie inside the GM's block, which is not edited, and the notes keep one id line a passage (the plan's choice, where a child's words lie in the session's text); the passage keeps its own id line. A child of a passage that stood `COVERED` or `DECLINED` takes the status that fits its concern, `UNCOVERED` included, only on a recorded reason: the passage's `split_ruling`, or a `returns` entry on that child (D6). The split itself is a ledger edit by the coordinating session, the ledger being one of its kept files (D4); T03 checks it, T04's ruling names the concerns it splits on.

- **D4 The ledger.** `dev/process/coverage.jsonl`, one JSON line an item: `id`; `source` and `anchor`; `status`, one of `UNCOVERED`, `COVERED`, `DECLINED`; for `COVERED`, `by` (one or more idents) and `extent` (`partly` or `fully`, the proposal's words); for `DECLINED`, `reason`; `returns`, a list of `{date, reason}`, one entry each time the item went back to `UNCOVERED` (D6); and, for a split passage (D3), `split_into` and `split_ruling` (where the split needs a reason, D6) on the passage's row and `split_from` on each child's. Kept beside the notes, in `dev/process/` (D1), and both on the coordinating session's kept-files list (`rust/guard/shared/src/coordinator.rs`'s `kept`), so the session appends a new note's row as it appends the note; a kept file rides the session's filings as `dev/review-ledger.md` does (`rust/gate/crates/land/src/land/fast_track.rs` reads `kept_path`). Why one JSON line an item: the project's records are kept so (`dev/gm-attribution-baseline.jsonl`, `coverage-rulings.jsonl` below), and a row is appended in one line by hand.

- **D5 Where the refusal fires (FR-003).** `l7r-gate check process-coverage`, a check of the `checks` crate: every GM block of the notes (D3) is closed and has an id line immediately before it, and every `##` or `###` heading whose section holds no GM block has one immediately after it (D3; the title's header excepted); ids are unique; every id written in the notes has exactly one ledger row, and every row whose source is not the notes file, or that is a split's child, has an id of the series no other row holds; every row one valid status with its fields; a row whose source is not the notes file names a file that exists; a `split_into` names two rows or more, each with `split_from` naming it back and an anchor whose words stand in the passage's words (D3: its block and the session's text with it, not the block alone); a `split_ruling` names a line of `coverage-rulings.jsonl` that rules this passage `PARTIAL` and whose `concerns` hold each child's anchor (D6; an absent rulings file read as no rulings, the plan's choice, so T03 waits on no task of T04's and its fixtures write ruling lines by hand in D7's form). It runs in `make quick`, in the push's table, and at `make file-staged` when the filing changes the notes or the ledger. Why the filing too: the notes reach main through the session's spec-only filings, which the fast track lays onto `develop` with no gate of the lane's (468 T192), so a check at the push alone would never see a note added without an id. In phase 1 a `COVERED BY` ident is checked for its form only (D8), since no ident exists yet; T05 adds the check that its directory exists. **A new reviewer note is written in the notes file only (spec-fidelity, round 1, 2026-12-07: a note recorded elsewhere, as the 2026-12-05 section of `docs/process-decisions.md` was, would meet no refusal).** The notes' header (T01) and the `CLAUDE.md` rule (T07) say so: the notes file is the one place a new note for the process reviewer is written, other files pointing at it; D2's search finds what was kept elsewhere before. The plan's choice, the simpler of the two routes spec-fidelity named; the other, T03 flagging hits of D2's search with no ledger row, is not taken, since its hits are mostly pointers (D2's kinds (c) and (d)) that a mechanical flag cannot tell from a concern.

- **D6 The ratchet (FR-004).** The check compares the ledger with its copy at the merge base with `origin/main`: an item that was `COVERED` or `DECLINED` there and is `UNCOVERED` here must carry one more `returns` entry than it did there, with a reason; the returns are counted and printed apart from the UNCOVERED count; a row new since the base enters as `UNCOVERED` and passes, but a split's child (D3), which may enter with any status within the cases below; a row removed fails. The reason is recorded in the row's own `returns` (where FR-004 leaves it to the plan). Why the row: the reason stays with the item it explains, and the check reads one file. A passage gaining `split_into` is no return; its children are new rows, and those entering `UNCOVERED` are counted and printed apart, as returns are. **A split, by what it splits (spec-fidelity, round 1, 2026-12-07, ruling the plan's earlier exception, that a split of a `COVERED` passage may raise the count with no recorded reason, not legitimate as written):**
  - **A split of an `UNCOVERED` passage** raises nothing, so it needs no reason; its children enter with any status.
  - **A split of a `COVERED` or `DECLINED` passage on a recorded `PARTIAL` ruling naming distinct concerns** (the passage's `split_ruling`, D3) passes with UNCOVERED children: such a child corrects a parent's coverage that was overstated, and the ruling is its recorded reason, as FR-004 asks of a return.
  - **A split of a `COVERED` or `DECLINED` passage with an `UNCOVERED` child and no ruling behind it** (no `split_ruling`, or one naming no `PARTIAL` of this passage with the children's anchors among its concerns), a "fully" COVERED passage turned into all-UNCOVERED children among them, fails, unless that child carries a `returns` entry with its reason, as a return does: coverage lost with no reason on record is what FR-004's last sentence forbids and SC-002 refuses. The `returns` route is kept beside the ruling because D7 bundles only `COVERED` items, so a `DECLINED` passage has no `PARTIAL` to cite.

- **D7 The adversarial coverage check (FR-005).** A new agent, `coverage-check`, its tier Opus at high effort (a GUESS: a judgment of whether words are spoken to, no lower tier tried). `make coverage-bundle [IDS=<ids>]` writes, for each `COVERED` item, its original words whole (D3's words of an item: for a passage, its block and the session's text with it, not the block alone) and the whole directory of each ident it names (whatever files are there, so T04 does not wait on T05's file names); the agent rules `CAPTURED`, `PARTIAL` or `MISSED` with its why, and a `PARTIAL` says whether the passage holds distinct concerns, quoting the words of each (`concerns`), the ground for a split (D3), or is one concern partly spoken to; `make coverage-checked` records each ruling as a line of `dev/process/coverage-rulings.jsonl` (`id`, item, idents, ruling, why, concerns, date, the ledger's commit), its `id` the next of the series `CR-001` on, numbered in file order and never reused (the plan's choice: a ruling line has no other stable key, and a split's `split_ruling` names it, D3). Run as a wave: bundles of 8 items each (a GUESS), dispatched at once. Informal (FR-005): run when asked, read by no gate. Why a new agent rather than `quote-check` or `impl-drift`: its verdicts and its reading differ from both, the test FR-020 records for a new agent. Until an item is `COVERED` (T12 covers none by design, D23) the wave has nothing to read; T04 is tested on fixtures.

### Phase 2: the convention

- **D8 The ident format (FR-008).** Upper snake case, two words or more, matching `^[A-Z][A-Z0-9]*(_[A-Z0-9]+)+$`, at most 40 characters (a GUESS), no word all digits (a number in a name is an outcome, FR-007's "not the specific result of the decision"). The name says what the decision is, after the GM's `MEASURED_MAX_BUILDERS`; a label word in it is allowed, never required.

- **D9 The citation, in each kind of file (FR-008).** In Rust, shell, a Makefile or TOML: a comment holding `PROCESS: <IDENT>[, <IDENT>...]`. In Markdown (an agent file, a checklist, a doc): `<!-- PROCESS: <IDENT>[, <IDENT>...] -->`. A JSON knob file (`dev/*.json`) carries none, having no comments: the code that reads the knob cites. Two words stand in an ident's place: `PROCESS: GUESS` (a setting chosen with no ident behind it yet, FR-012's "or says GUESS") and `PROCESS: NONE` (no process decision behind the item, D13). Why: the session's example, `// PROCESS: MEASURED_MAX_BUILDERS`, in each file's own comment syntax.

- **D10 The ident's directory and its file names (FR-009, FR-025).** `dev/process/<IDENT>/`, holding:
  - `decision.md` - the decision, stated as what it is (FR-007), and its motivation (required);
  - `ident.json` - its label (D11); its current values, each `{name, value, date, measurement, at}` (`at` the code item that holds it, D13); its triggers (D12); its `enforcement` and its `self_assessment` (D16); `retired`, `{date, replaced_by, why}`, once it is retired (required);
  - `history.md` - append-only, a dated entry a change (required);
  - `measurements.jsonl` - dated measurements, each with its command (where a value is MEASURED);
  - `declined.md` - declined options, each with its numbers and what would reopen it (where one was declined);
  - `self-assessment.md` - the self-assessment checklist (D19; where a checklist is declared);
  - `criteria.md` - its adversarial reviewer criteria (D17; where a reviewer criterion is declared);
  - `assessments/<YYYY-MM-DD>/` - each self-assessment run's record (D20).
  Why three required and the rest where they apply: the meta-idents (T12) have no value, measurement or declined option, and an empty file is a file to keep that says nothing. The structured fields go in one JSON file because the checker reads them; the prose stays Markdown.

- **D11 The labels (FR-010).** The session's five, each defined: `MEASURED` (a measurement in `measurements.jsonl` backs the current value); `RULED` (the GM's ruling, the record of his words named as `check gm-attributions` requires); `CONVENTION` (a choice made for consistency, no figure behind it); `GUESS` (a value stands with no measurement behind it); `UNMEASURED` (no value stands yet, or none to measure yet - the meta-idents, which have no procedure). A label is the basis of the decision's current outcome, so it may change while the ident stays.

- **D12 The triggers (FR-011).** Four kinds in `ident.json`: `date` (due on a day); `landings` (due once a count of tasks has landed on `origin/main` since a date, counted from main's history by a reader T05's builder names and pins); `figure` (a make target and a line its output's figure crosses, the session's third kind); `event` (a case in words, never due by any tool - the meta-idents' "the first case that arises"). `make process-owed` lists every ident whose trigger is due, and the citers of a retired ident as owed a check (FR-007); `make quick` reads dates and landings only and never runs a `figure` target, which costs a run of its own.

- **D13 What "a setting" is, and the baseline (FR-012).** Mechanically (spec-fidelity, round 1, 2026-12-07: a definition by numeric type left out `Duration` constants, 38 of them, such as `WAIT: Duration = Duration::from_secs(160)` in `reviews/wait_reply.rs`, and the Makefile's and scripts' knobs, though each is the same kind of setting and mechanically readable), a setting is:
  - in a tooling crate (`rust/gate/`, `rust/guard/`), outside test files, any `const` or `static` item whose initializer holds a numeric literal, whatever its type (`Duration`, an array, `256 * 1024` included; a digit inside a string, a character or a comment no literal);
  - in the root `Makefile`, a line wholly `NAME = <number>` (with `=`, `:=`, `?=` or `+=`), a trailing comment allowed;
  - in any file under `scripts/`, a line wholly `NAME=<number>`, after `export`, `readonly`, `local` or `declare` or none, a trailing comment allowed;
  - in the root `Makefile` and any file under `scripts/`, a default inside a parameter expansion, `${NAME:-<number>}` or `${NAME-<number>}`, whose NAME is upper case (`${VERIFY_WAIT_S:-5400}`, `${L7R_BUILD_SLOTS:-2}`, the Makefile's `$${L7R_GUARD_COLD_SECS:-600}`), wherever on its line it stands, keyed by file, name and default; a key read at several places in its file (`${L7R_GUARD_BUILD_SECS:-45}` four times in `scripts/hooks/l7r-guard.sh` (lines 143, 264, 270, 272)) is one setting (spec-fidelity, round 2, 2026-12-07: a default of this form is a precise pattern of its own, and what it matches are the shell side's timeouts, caps and slot counts, which the whole-line rule left out).

  A number is digits with at most one decimal part, so a version (`RUST_TOOLCHAIN=1.87.0`, a `.pin` file's `151.0.7922.34`) or a digest is none (the plan's choice). **Named exception, ruled legitimate by spec-fidelity (round 2, 2026-12-07):** spec-fidelity's words were "`NAME = <number>` assignments in the Makefile and scripts"; the plan reads a whole-line assignment and a parameter-expansion default (above), and leaves out only an assignment written before a command on its line (an environment for one call). Measured 2026-12-07 at 92c70c6e22 by `git grep` for `NAME=<number>` anywhere on a line of the Makefile and `scripts/`: such hits are mostly switches (`L7R_GATE_STALE_OK=1`, `CARGO_INCREMENTAL=0`) and help text or comments naming a switch (`ROUTE=1`, `ALL=1`), noise a line reader cannot tell from a setting; but they also hold two settings the rule thus misses, `L7R_GUARD_BUILD_SECS=300` (`scripts/land-tooling.sh` line 240) and `=600` (the Makefile, line 367). Those two are left to D15's rule in words. (`KEEP=${STATIC_FAILED_KEEP:-50}` and `FINDINGS=${STATIC_FINDINGS:-3}`, `scripts/gates/static-run.sh` lines 72 and 73, which round 1's text left out with them, are parameter-expansion defaults, now read.)

  Measured 2026-12-07 at d7ec4fd401 by these four commands, which T06 re-runs (spec-fidelity, round 1: the earlier figure, 434, was a described method no one could reproduce; round 2: the fourth kind's count recorded by its exact command, and the total re-measured):

  ```
  git ls-files 'rust/gate/*.rs' 'rust/guard/*.rs' | grep -vE '(^|/)tests(/|\.rs$)|_tests\.rs$' | xargs perl -0777 -ne 'while (/^[ \t]*(?:pub(?:\([^)]*\))?[ \t]+)?(?:const|static)[ \t]+(?:mut[ \t]+)?([A-Z_][A-Z0-9_]*)[ \t]*:([^=]*?)=(.*?);/msg) { my ($n,$t,$i)=($1,$2,$3); $i =~ s/"(?:[^"\\]|\\.)*"//gs; $i =~ s/\x27(?:[^\x27\\]|\\u\{[0-9A-Fa-f]+\}|\\.)\x27//g; $i =~ s{//[^\n]*}{}g; $i =~ s{/\*.*?\*/}{}gs; print "$ARGV\t$n\t$t\n" if $i =~ /(?<![A-Za-z0-9_])[0-9]/ }' | wc -l
  git grep -cIE '^[A-Z_][A-Z0-9_]*[ \t]*[:?+]?=[ \t]*[0-9]+(\.[0-9]+)?[ \t]*(#.*)?$' HEAD -- Makefile
  git grep -nIE '^[ \t]*((export|readonly|local|declare)[ \t]+)?[A-Z_][A-Z0-9_]*=[0-9]+(\.[0-9]+)?[ \t]*(#.*)?$' HEAD -- scripts | wc -l
  git grep -IoE '\$\{[A-Z_][A-Z0-9_]*:?-[0-9]+(\.[0-9]+)?\}' HEAD -- Makefile scripts | sort -u | wc -l
  ```

  609 Rust items (all 38 `Duration` items among them; 608 at 92c70c6e22 and at 635a8c81da, the one since `DEPTH: usize = 4` in `rust/guard/shared/src/tree/program/root.rs`, 477 T55), 2 Makefile knobs (`COHORT_FRESH = 4`, `QUICK_BUDGET = 60`), 5 script knobs (`CHECK_ONLY=0` and `ENSURE=0` in `setup-dev-env.sh`, `L7R_GUARD_HOOK=1`, `L7R_BUILD_SLOT_HELD=1`, `GIT_TERMINAL_PROMPT=0`) and 18 parameter-expansion defaults (22 hits, a key read at several places in its file counted once: `L7R_GUARD_BUILD_SECS:-45` four times in `l7r-guard.sh` (lines 143, 264, 270, 272), `SYNC_BACKUP_SECS:-120` twice in `sync-with-main.sh`; 1 in the Makefile, 17 under `scripts/`): 634 settings. The first command counts a const of an in-file `#[cfg(test)]` module too; T06's reader, the `claims` crate's unit reader (D14), may read those as test code, and T06 records the count its reader finds beside this one, each difference named. In a file the change touches, a setting added or changed must carry, in its doc comment or the comment beside it (a `#` comment on the line or the line above, in the Makefile and scripts), `PROCESS: <IDENT>`, `PROCESS: GUESS` or `PROCESS: NONE`; for a parameter-expansion default, a marker beside any one place its key is read in its file carries it, and one marker carries every setting on its line (`scripts/hooks/lib/build-slot.sh` line 30 holds three) (the plan's choice). The settings standing when T06 lands sit in `dev/process-citation-baseline.jsonl`, keyed by file, name and initializer (not by line, as `dev/gm-attribution-baseline.jsonl` keys by text): for a Rust item its initializer's text, comments dropped and white space collapsed, so `256 * 1024` and an array are keyed whole; for a knob its value, for a parameter-expansion default its default (the plan's choice). The baseline only shrinks; a baselined setting whose initializer changes leaves the baseline and owes its marker, so FR-012 (a)'s "new and changed code" binds it, and one moved or renamed with its initializer unchanged is carried by it. `NONE` is the author's declaration that no decision lies behind the item (FR-012 (b): a line with no decision behind it owes no citation); the checker never judges it; a reviewer reading the change sees it, and as an owed process claim it goes to `process-drift` (D14), which judges it as `impl-drift` judges a research `NONE`. Ruled within the spec by spec-fidelity (round 1, 2026-12-07): it carries out FR-012 (b), matches the research grammar, where `NONE` is a backing whose why is optional, and the checker, unable to tell which constants are decisions, has no mechanical ground but the author's declaration. A value in `ident.json` whose `at` names a setting is compared with that setting's numeric literal, and a mismatch fails (FR-012's "a plain number in code matches the ident's current value"); `at` is `<file>:<NAME>`, and where the initializer holds more than one literal (an array, `256 * 1024`) `<file>:<NAME>#<n>`, the n-th literal in reading order, 1 on (the plan's choice); an `at` with no `#<n>` on an initializer of more than one literal fails, naming the form.

- **D14 What of the claims machinery is reused (FR-012).** The GM, 2026-12-07: "I do like your idea for reusing the existing machinery"; the session's ruling of 2026-12-07: reuse claims triage and `impl-drift`'s shape unless a part is shown, with a measured or stated reason, not to fit. A `PROCESS:` citation (D9) is a process claim of the unit it sits in, and runs through the machinery as a research claim does (T15). Part by part:
  - **The grammar's shape** - reused: a marker and its backing on one line (D9), its words `GUESS` and `NONE` meaning what they mean in a research claim.
  - **The Rust unit reader** (`claims`' `units.rs`) - reused. **Its walk** (`units::walked`) - not reused: it prunes the tooling crates (read at its source), so the checker walks `rust/gate/` and `rust/guard/` itself with the same reader.
  - **What makes a claim owed** - reused: a claim is owed a check when it is new or when its unit's code or what it cites moved since its last verdict (`make claims-owed`'s rule); for a process claim, what it cites is its ident's `decision.md` and `ident.json`.
  - **Triage** - reused, the `claims-triage` agent and `make claims-triage` / `make claims-triaged` unchanged in rule: where an ident's `decision.md` changed and its citers' code did not, the changed blocks go to triage, which names the claims they touch (owed a full check) and clears the rest. Why it fits: its question, whether a changed block of the cited text bears on what a claim says the code does, is the same for a decision's text as for a page's.
  - **`impl-drift`'s shape** - reused: a bundle written out of the repository, one verdict per claim with its note, recorded by `make claims-checked`'s code at the fingerprints the bundle read. **The `impl-drift` agent file itself** - not reused: a sibling, `process-drift`, of its shape and tier (Opus at medium effort), judges a process claim. Why: its reading differs (an ident's directory, not question files) and so do its verdicts (below), FR-020's test for a new agent; and a process section in `impl-drift.md` would sit in every research run's brief. The plan's choice.
  - **The verdicts** - `IN-STEP`, `DRIFTED` (with its fix and effect), `MISLABELED` (a `NONE` on a setting a decision lies behind, a citation of an ident whose decision is about something else) and `CANNOT-TELL` reused. Not reused: `NEEDS-RESEARCH`, the `UNRESEARCHED` and `DEVIATION` backings and the research backlog, since a process decision rests on a measurement or a ruling, not on the research record, and its want of a measurement is its label (`GUESS`, `UNMEASURED`, D11), which the checker reads (T05); and `UNCLAIMED`, since the baseline holds uncited items by design (FR-012 (a)) and T06's settings rule finds a new uncited one mechanically.
  - **The claims index** (`dev/claims-index.json` and its companions) - not reused as a record: the spec's Out of scope keeps the research record's claims "untouched", so process claims keep their own index, `dev/process/claims-index.json`, of the same form, written by the same code.
  - **The landing's claims wait and refusal** (`rust/gate/crates/land/src/land/claims_wait.rs`, which refuses a landing on a claim owed with no check in flight) - not reused: a process claim owed or found refuses no landing in this feature, and `make claims-report KIND=process` lists it, as the claims switch's shipped state, "report" (`dev/switches.json`, the GM 2026-10-28), lists a research finding. Why: the wait would put an agent run before every landing that adds or changes a marker, a cost the GM's words do not ask for and whose worth is itself a process decision; the simpler route, the plan's choice.
  - **Filing findings as tasks** (`make claims-carry`, `make claims-known`) and **the coverage test** (`make claims-coverage`) - not reused: findings are report-only (above); and FR-012 (b) has a line with no decision behind it owe no citation, T06's rule with its baseline being this feature's coverage test.
  - **The one-time migrations** (`make claims-rekey`, `claims-refingerprint`, `claims-backfill`) - not reused in this feature: they carry existing rows across a change, and the process index starts empty; a moved unit's process claim is owed a fresh check instead, one agent run, until a move first costs more (the simpler route).

- **D15 Which guideline file holds the rule, and checklists (FR-013).** The root `CLAUDE.md`, "Core rules", gains a short rule - new and changed tooling cites its process idents, a checklist carries the ident of the process it encapsulates, work done by a checklist cites that ident and any others relevant; a new note for the process reviewer is written in `dev/process/reviewer-notes.md` alone, other files pointing at it (D5) - pointing at `docs/process-idents.md`, the convention's whole text (T05). Why `CLAUDE.md`: every session loads it; not the constitution, the simpler route for a rule the checker enforces. A checklist, for the check: a file named `*checklist*.md` under `docs/` or `.specify/`, or a `self-assessment.md`; one with no `PROCESS:` tag fails, those standing at T07 sit in the baseline of D13.

- **D16 Where the two declarations sit (FR-018, FR-019).** In `ident.json`, two fields kept apart: `enforcement` and `self_assessment`, each either a list of `{kind, what}` with `kind` one of `tool`, `checklist`, `reviewer` (one or more), or `{"none": "<why>"}`. The checker fails an ident with either missing, a `none` with an empty why, or a kind outside the three (FR-019's named exception: a kind is added when one is needed). Why the JSON: the checker reads them.

- **D17 The shared reviewer agents (FR-020).** An enforcement's `reviewer` entry names, in `what`, a criterion of the ident's `criteria.md` and the existing agent that applies it; T11 carries the criteria of every ident a reviewed change cites into the lane's tier review bundle, the one reviewer every landing passes, and other agents' bundles take the same function as a criterion names them. A self-assessment's reviewer is the assessor (D18). No new enforcement reviewer is made in this feature (`process-drift`, D14, judges a citation against its decision, not a criterion). Why: FR-020's "a new agent only where the verdicts, reading or tools differ", and no ident declares a reviewer criterion until the reviewer's own work writes them.

- **D18 The measurer and the assessor (FR-026).** Two new shared agents, `process-measurer` (Sonnet, a GUESS: it runs recorded commands and reports figures) and `process-assessor` (Opus at high effort, a GUESS: it judges). Why new rather than `measure-reader`, which the session's answer names as precedent: the measurer's input is a decision's recorded commands and the checklist's evidence requirements with no expected answer, and the assessor's verdicts are FR-021's four; neither is an existing agent's reading or verdicts (FR-020's test).

- **D19 The self-assessment checklist and its completeness tool (FR-021, FR-022, FR-024, FR-025).** `self-assessment.md`: one `- [ ]` item a line block, each with `evidence:` (what its MET needs) and `origin:` (the incident, measurement or ledger item id that taught it), ending in the open question under its own heading (no verdict, evidence or origin). A filled copy gives each item `verdict:` (`MET`, `NOT MET`, `N/A`, `NEEDS-MEASUREMENT`) and, as the verdict needs, `evidence:` (MET), `short:` (NOT MET, what falls short) or `why:` (N/A). The completeness tool is a mode of the checker, `l7r-gate check process-self-assessment <file>` behind `make self-assessment-check FILE=` (where FR-022 leaves it to the plan), failing an item with no verdict, a MET with no evidence or an N/A with no why, never a verdict's rightness; an item with no origin is listed as a pruning candidate, never failed. Why a mode of the checker: it reads the same directory with the same reader.

- **D20 A self-assessment run's record (FR-023, FR-026).** `dev/process/<IDENT>/assessments/<YYYY-MM-DD>/`: `author.md` (the author's filled checklist), `figures.md` (the measurer's, each figure with its method), `assessor.md` (the assessor's), `findings.jsonl` (each item on which author and assessor differ, and each open-question answer as a proposed item). `make self-assessment-bundle IDENT= ROLE=measurer|assessor` writes each agent's bundle: the measurer's holds the recorded commands and the evidence requirements, not the current value or any verdict; the assessor's holds the checklist, the decision's directory and `figures.md`, never `author.md`, and is refused until `author.md` is committed. A NEEDS-MEASUREMENT item goes back to the measurer, and the run is not closed while one stands.

- **D21 The round cap (FR-027).** Two rounds (a GUESS) of the author answering the assessor's findings and the assessor ruling again; a dispute standing past the second goes to the existing `round-arbiter` through `make arbiter-ask`, its ruling recorded in `findings.jsonl` and the run going on from it.

- **D22 The calibration ident (FR-028).** `REVIEWER_CALIBRATION`, one ident for every reviewer, created by T13 after the meta-idents, since the proposal names those "the first idents"; label `UNMEASURED` until its first measurement; its two measures the session's, every threshold on them a GUESS; its measurement a make target T13 builds over the review ledger, the round arbiter's rulings and the regression marks (`[regresses: <ref>]`, 471 T18) that name a change a reviewer passed.

### Phase 3, and the order

- **D23 The meta-idents (FR-014, FR-015).** `CONCERN_FITS_EXISTING_IDENT` (when a concern falls under an existing decision), `CONCERN_NEEDS_OWN_IDENT` (when it needs its own) and `IDENT_SPLIT_WHEN_OVERGROWN` (when a decision must be split). Each: label `UNMEASURED`; `decision.md` saying no procedure yet, revisit when the first case arises; one `event` trigger, the first case; `enforcement` and `self_assessment` each `{"none": "no procedure yet (FR-015)"}`. None covers a ledger item at T12: whether a note is spoken to by one is the adversarial check's to rule, not the plan's to assume.

- **D24 The landing order and the queue's waits (FR-017, SC-010).** T01 waits on nothing (D1), nor does T16 (D27); T02 `waits=T01,T16`; T03 and T04 `waits=T02`; T05 `waits=T03`; T06, T07, T08 and T11 `waits=T05`; T15 `waits=T06` (it reads the citations T06's reader finds); T09 `waits=T08`; T10 `waits=T09`; T12 `waits=T05,T06` (phase 2's checker, SC-010); T13 `waits=T12,T09`; T14 `waits=T09,T10` (D25); amendment 4 (spec FR-038): T32 waits on nothing, T33 `waits=T32` (D29), T34 `waits=T32,T33` (D31), T35 `waits=T32,T09,T10` (D30). Each line goes into `queue.txt` as the session queues it; the spec's Status opens with "Draft", which the builders' unlisted walk reads as not open, so only queued lines are offered.

- **D25 The seeded-flaw test (FR-029).** T14, built in this feature (the GM, amendment 3: "T14 should be built now even if we're not actively making use of it right away"), on T09's run record and bundles and T10's measurer and assessor agents, so `waits=T09,T10` (D24). A seeded run is a run directory of its own beside the run it copies, so no real assessment's record is changed (the plan's choice). The flaw planted is one figure of `figures.md` changed so that a named item no longer meets its evidence requirement (the plan's choice: the assessor rules on the figures alone, FR-026, so a flaw put anywhere else it could not find). The key, `seed.json`, never enters the assessor's bundle, and nothing in the bundle says which item holds the flaw (SC-022). Its close records the assessor's verdict on the seeded item in `dev/process/seeded-flaws.jsonl`: `FOUND` for NOT MET, `MISSED` for MET or N/A, `NEEDS-MEASUREMENT` as itself, not sent back to the measurer (the plan's choice: the run is a test of the assessor, not an assessment of the decision, so it writes no finding of the decision either). No trigger, no step of `make quick` and no entry of `make process-owed` is built here to run it: it is run by hand (the session's reading of "not actively making use of it right away": nothing has to run it on a schedule yet). Reading `seeded-flaws.jsonl` into `make reviewer-calibration` (T13) is not part of it (the plan's choice, kept by the session, 2026-12-07). Why: the GM asked for the test built "even if we're not actively making use of it right away", and feeding its outcomes into T13's calibration figures would be a use of it he did not ask for; it is also the simpler route, since T14 then waits on T09 and T10 alone. The names T14 builds are the plan's choices too, kept by the session on the same date: the command `make self-assessment-seed`, the seeded run's directory `dev/process/<IDENT>/assessments/<date>-seeded/`, the key `seed.json` and the record `dev/process/seeded-flaws.jsonl` (T14); so are the seeded copy as a run directory of its own and a planted figure as the flaw, above. Its ledger row, filed by T02 from `request.md`'s amendment 2 as `UNCOVERED`, is left as it stands. The pool hold this decision named while T14 was deferred is not wanted now; lifting it, if set, and queuing T14 are the session's (D24).

- **D26 No task folded into another.** At filing, `make task-add` told that T02, T06, T07, T09 and T11 share a file or crate with an earlier open task (477 T25's hint, never a refusal). None is folded: each is a task of up to three jobs on its own, and folding would put more than three jobs in one builder's brief, against the sizing this plan holds to. T15, filed 2026-12-07 for D14's reuse, is likewise unfolded: its three jobs are its own. T16, filed 2026-12-07 for D27, was told it shares `rust/guard` with T01, T02 and T06; it is unfolded: T01 and T02 hold three jobs each, T06 waits on T05, and T16 must land before T02. The session ruled on 2026-12-07 that leaving T16 unfolded stands, per this decision.

- **D27 The source-block guard refuses writes wholly outside the GM's words (a guard bug, the session's ruling, 2026-12-07; T16).** Measured 2026-12-07 at about 03:10Z: the guard's pattern (`BLOCK` in `rust/guard/src/guards/source_block_hooks.rs`), read by Python's `re` with the same expression over the notes at 7bd19f67a2, matches lines 893 to 919 as one block: the forty-ninth message's open block running on through the fiftieth's open block, both headings, the session's notes under each, and the fifty-first message's heading, to that message's closing. An Edit of a copy of the file in the session's scratchpad, anchored on the session's own text at line 896 ("The case (measured 2026-12-02 12:22Z ...") to write an END marker before it, was refused ("an Edit whose anchor lies inside a SOURCE block"). So neither END marker, nor the id lines before the openings at 904 and 915, can be written by an Edit anchored outside his text; by the code's reading a Write is refused too, since closing a block changes the block the guard matched. The session's ruling: a refusal of a write wholly outside his text is a guard bug, filed (T16), and the escape is not used. T16's fix, the plan's choice as the simpler reading, kept by the session's ruling of 2026-12-07 that T16's form is the plan's choice: an opening met by another opening before any closing is read as itself and the run of quoted lines after it, so an Edit anchored in those quoted lines is still refused and one anchored on the session's text is not. T02 waits on T16 (D24).

- **D28 The measurement document (FR-030 to FR-033; T32).** `docs/measurement.md`, its first line after the title `**Load this file when:** you measure something, read a measurement, or judge the process.`, in the form every `docs/` topic file opens with (the root `CLAUDE.md`, line 7). Its nine sections are the shape's, as `##` headings in its order, and a tenth, "Reference implementations", the table of FR-032, last (the plan's choice: the porting reader and the session alike reach it from any section, and the nine stay in the shape's order). Where each section's facts are read, for T32's builder:
  1. **Why we measure.** The GM's words on token cost from `dev/process/reviewer-notes.md`, his fifth message (2026-11-27, "That's just as important as task throughput, since over the course of a week, the real limit on throughput is often tokens"; the section's heading, "TOKEN COST is as important as throughput", is the session's, not his), the shape's `specs/449-rust-codebase/port-talk-gm-goal.md` being a pointer there since T01; "it doesn't have to be 100% exact" from `docs/process-decisions.md`'s blocking-time section, which records it as his. For "measure before concluding 'can't'", the drafter found no words of his (searched 2026-12-07 at c7c539c5b5: `grep -rn -i` for "can't" or "cannot" within a line of "measur" over the root `CLAUDE.md`, `.specify/memory/constitution.md`, `docs/gm-rulings.md`, `docs/process-decisions.md` and the notes); T32's builder quotes his words if it finds them and names where, and otherwise states the rule in the project's words, citing the root `CLAUDE.md`'s "when stuck, the next step is a measurement", with no quotation marks and no attribution to him (spec SC-023).
  2. **The units.** Read from the measure crate's modules (`task_time`, `turn_time`, `tool_yield`, `events`, `event_log` among them) and from where tokens are read: in the measure crate (`turn_time`, `task_time`, `where_time` and `wave_report` among the readers, `grep -rln input_tokens rust/gate/crates/*/src` at 27f1f24d6e), the reviews crate's `review-cost`, and `agent-census` (`rust/gate/crates/trials/src/record/agent_census.rs`); each unit's definition as that code computes it, the readers found again by grep at the build.
  3. **Minutes versus blocking minutes.** `docs/process-decisions.md`, "What counts as blocking time (decided 2026-11-25)", the GM's ruling quoted verbatim from there, not moved (the plan's choice: that section stays the ruling's record, which `check gm-attributions` reads); the two rejected definitions, the `Blocks:` clues and their defaults, waiting on the GM out of the denominator and landing time on its own side, each as that section and `task_time` have it.
  4. **Categories.** A turn by the tool it ends in and a run by its make target and phases, as the code sorts them (`task_time`'s categories among them, `task_time/sized_tests.rs`'s `every_category_has_its_group`), the sorting code found by grep at the build.
  5. **How the data is captured.** The hook event log and each line's fields (`event_log`, `events`), the Phase lines make recipes write through `l7r-gate measure event-log phase`, the transcripts (tokens, message ids) and git.
  6. **The reports.** One line each on the question it answers, from its help text and its module's doc: every target the check requires (D29's two rules: the 41 of the recipe rule and the six of the stated search, `agent-census`, `budget-sheets`, `review-census`, `review-cost`, `reviewer-calibration` and `test-times`), and the gate's `measure turn-time` subcommand by that name, since no make target `turn-time` exists (`git show c7c539c5b5:Makefile | grep -c '^turn-time:'`, 0); adding one is not asked, and naming the subcommand is the simpler route (the plan's choice). A target of D29's set that calls a report only beside its own work (`make done`, `make help`, `make map` and the like) gets its line too, saying what that call records or prints.
  7. **What we use them for.** A process ident's MEASURED label and its falsifiers (`docs/process-idents.md`, `measurements.jsonl`), a performance task's BENEFIT (`make task-add BENEFIT=`, `docs/performance-checklist.md`), the builder count (`dev/audits/builder-count.md`).
  8. **Known limits.** Each default of the measure crate cited `PROCESS: GUESS` (T06's markers) or called a guess in its doc comment, and what the module docs and `docs/process-decisions.md` say is not yet told apart; FR-034's known limit: a target wrongly recorded as ruled out (D29's list) is caught by no check, since whether it reports a figure is a judgment no check can make.
  9. **Porting to another workflow.** The shape's mapping (a task a merge request, a landing a merge, a `Blocks:` clue a dependency between merge requests), and the least capture to start with: the builder's proposal, stated as a proposal, of the fewest records from which the task time breakdown, turns, tokens and tool calls can be computed again (FR-033).

  The reference table: one row a concept of sections 2 to 5, its module's repository path and one test, by its function name, that pins it. Every module directly under `rust/gate/crates/measure/src/measure/` is named by its repository path (D29), in the table where it implements a concept, and otherwise in its report's line of section 6 or the capture section's account of what it reads (the plan's choice: some modules are reports, such as `fixup_prewarm` or `maps_moved`, not concepts). The document describes the measurement as built; where its writer finds the code and a record of the project disagree, the code is described and the disagreement is filed with `make task-add`, never fixed in T32 (spec, Out of scope). Why one file and not a directory: the shape's "ONE canonical document", and the porting section "in the same file".

- **D29 The drift check (FR-034; T33).** `l7r-gate check measurement-doc`, a check of the `checks` crate's `documents` module beside `docs_mechanism.rs`, run wherever the other document checks run (`make quick`, the push). A Makefile target is a name the Makefile defines, by `awk '/^[a-z][a-z0-9-]*:/ && !/:=/ && !/: *export/{t=$1; sub(/:.*/,"",t); print t}' Makefile | sort -u` (287 at b94db3372c, 2026-12-07). Every one is placed in one of two sets: the measurement targets, by two rules, which the document must name, or the ruled-out list, with a reason each; the modules are one more set, by one rule:
  - **The measurement make targets, rule 1 (the recipe):** every Makefile target with a recipe line holding `l7r-gate.sh" measure ` or `scripts/measure/`. Measured 2026-12-07 at 9d7d42dbde, and again at d0f9d01afa: 41 targets, by
    ```
    awk '/^[a-z][a-z0-9-]*:/{t=$1} /^\t/ && (/l7r-gate.sh" measure / || /scripts\/measure\//){print t}' Makefile | sort -u | wc -l
    ```
    The targets that call a report only beside their own work (`done`, `help`, `map`, `hooks-test`, `coordinator-handover` and the like) are in the set and named in the document (D28, section 6), and none of rule 1's targets may be ruled out (the plan's choice: the recipe rule is mechanical, so what it finds is required, and a ruled-out entry it finds fails the check).
  - **The measurement make targets, rule 2 (the named reports):** every Makefile target an entry of one constant of the check finds. The constant holds entries of three kinds, each finding its targets and going stale its own way (spec-fidelity, round 3 of amendment 4):
    - **A gate subcommand** finds every Makefile target with a recipe line running the gate with that subcommand, and is stale when no recipe runs it. At d0f9d01afa the constant holds six entries, all of this kind: `record agent-census`, `budget-change sheets`, `reviews census`, `reviews review-cost`, `reviews calibration` and `rust test-times` (the targets `agent-census`, `budget-sheets`, `review-census`, `review-cost`, `reviewer-calibration` and `test-times`). A subcommand entry keys on the subcommand, not the target's name, so a renamed target or a second one running the same report is still required.
    - **A script path** outside `scripts/measure/` (rule 1 holds those) finds every Makefile target with a recipe line running that script, and is stale when no recipe runs it. None at d0f9d01afa.
    - **A target name**, for a target judged a measurement target whose recipe runs no gate subcommand and no script to key on, finds the Makefile target of that name, and is stale when no Makefile target has that name. None at d0f9d01afa.

    A stale entry of any kind fails the check, naming it and its kind, so the constant cannot outlive its targets unseen. Why a constant (the plan's choice, the simplest way to make the document dropping `make review-census` fail): these targets share no recipe pattern with each other or apart from the gate's other subcommands, so an entry keyed on the subcommand or script keeps them required when a target is renamed, where an entry by name would not; a name entry is the fallback for a target with nothing else to key on, and renaming that target fails the check as a stale entry until the constant is edited.
    **The stated search that found the six** (the drafter, 2026-12-07 at d0f9d01afa; FR-034): every target with a `##` help line outside rule 1's set, 245 of them, by
    ```
    awk '/^[a-z][a-z0-9-]*: *##/{t=$1; sub(/:.*/,"",t); print t}' Makefile | sort -u | grep -vxFf <(awk '/^[a-z][a-z0-9-]*:/{t=$1} /^\t/ && (/l7r-gate.sh" measure / || /scripts\/measure\//){print t}' Makefile | tr -d : | sort -u)
    ```
    each target's own `##` help line read whole, at full width (its `##  ` argument lines below it not read). The one target with no `##` line, by `awk '/^[a-z][a-z0-9-]*:/ && !/:=/ && !/: *export/{t=$1; sub(/:.*/,"",t); print t}' Makefile | sort -u | grep -vxFf <(awk '/^[a-z][a-z0-9-]*: *##/{t=$1; sub(/:.*/,"",t); print t}' Makefile | sort -u)`, is `render-sync`, whose recipe renders the tree it runs in (out). The rule of selection, the plan's choice, from the shape's units (its section 2) and its reports (its section 6): a measurement target is one whose help line says its purpose is to report a figure - a count, a duration, tokens or a cost - of the project's work (its turns, tool calls, runs, tests, agents and reviews) or of the engine's work (its counted operations against a budget, as a performance task's BENEFIT reads them, the shape's section 7). Out by that rule, each by its help line: a target that acts and prints a figure only beside its own work (`hamlet`, `cohort`, `preflight`, `layout-unpause`, `budget-set`, `budget-accept`); a bundle or a record for an agent (`work-budget-bundle`, `record-checked`); a test, a test harness or a replay (`counters-inert`, `parts-sweep`, `under-load`, `closing-checks`, `seeds`, `hookbench`); a trial started or bundled for its review (`trial`, `trial-review`); a count of the research record's or a map's contents, or of what the engine's seeds find (`footnote-census`, `question-sizes`, `claims-report`, `tunables`, `research-backlog`, `notes-census`, `picture-diff`, `pack-audit`, `size-table`, `cohort-seeds`); a size on disk, not a figure of work (`disk-audit`, `builder-trees`); a list or a state, not a figure (`bypass-audit`, `builder-status`, `ledger-owed`, `process-owed`, `audits`, `lane`). The other 205 targets of the 245 (245 less the six in and the 34 named out above) are out because their help lines name no figure at all: they act on the tree, the queue, the lane, the record or the pool, or bundle and record an agent's work. This full reading replaces the sample that missed `review-census` (spec-fidelity, round 1 of amendment 4). Why rule 1 keeps a target that prints a figure only beside its own work (`map`, `done`) and this search leaves one out (`hamlet`): rule 1 is a mechanical recipe rule, and it keeps all it finds (above); the search is for targets rule 1 misses, so it reads purpose, and a target whose purpose is to act is no measurement target by it (the plan's choice, the simpler route than widening rule 1's catch).
  - **The ruled-out list (FR-034; spec-fidelity, round 2 of amendment 4):** `dev/measurement-ruled-out.jsonl`, one line a target, `{"target": "<name>", "reason": "<why it reports no figure of the project's or the engine's work>"}`, read by the check at run time (the plan's choice: a data file beside the gate's other check-read records, `dev/gm-attribution-baseline.jsonl` and `dev/process-citation-baseline.jsonl`, not markers in the HELD root `Makefile`, and not a section of `docs/measurement.md`, whose every claim T34 reads and whose `make <target>` matching would have to tell sections apart). The check fails on a Makefile target in neither set, naming it and both places: if its help line says it reports a figure (the selection rule above), rule 2's constant and a line in `docs/measurement.md` section 6, else a line in `dev/measurement-ruled-out.jsonl` with its reason; so a target added later is judged when it is added. A target judged a measurement target that neither rule finds joins rule 2's constant, by the gate subcommand or script its recipe runs, or by its target name where it runs none (rule 2's three entry kinds) (the plan's choice: so the rules and the list are the only two places a target can be, as FR-034 says, and no third state of a target named in the document but on neither exists). The check also fails (the plan's choice) on an entry with an empty reason, an entry that rule 1 or rule 2 finds, and an entry naming no Makefile target, so the list cannot outlive its targets or contradict the rules unseen. Its seed at T33, 240 lines at b94db3372c (287 - 41 - 6, measured 2026-12-07: the definition command above gives 287; rule 1's command 41; rule 2's six by the same awk as rule 1's with the six `l7r-gate.sh" <subcommand>` patterns in place of its two; `comm -12` of rule 1's and rule 2's sets gives 0, and `comm -13` of the 287 and rule 1's gives 0, so the three sets are disjoint and the rest is 240), is the stated search's reading, not judged again: the 34 named out above with the reason of their class there; the 205 whose help line names no figure, by the stated search's command less the six and the 34, each with the reason `its help line names no figure: it acts on the tree, the queue, the lane, the record or the pool, or bundles and records an agent's work`; and `render-sync`, with the reason that its recipe renders the tree it runs in. **Known limit (FR-034):** a target wrongly recorded as ruled out is caught by no check, since whether it reports a figure is a judgment no check can make (D28, section 8).
  - **The modules:** every `<name>.rs` directly under `rust/gate/crates/measure/src/measure/` (38 at 9d7d42dbde, `ls rust/gate/crates/measure/src/measure/*.rs | wc -l`); a module's own submodules are not required (the plan's choice: the shape names the directory's modules, and their submodules are their parts).

  "Named" is mechanical: the document's text holds `make <target>` for a target and the module's repository path, `rust/gate/crates/measure/src/measure/<name>.rs`, for a module. Each is matched as a whole word, so `make maps-moved` does not name `map`, nor `make sampler-report` `sampler`. A missing one fails the check with its name and where it belongs (section 6 for a target; the reference table, or its report's line, for a module, D28). The reference table's test names are not checked here (the shape asks the check for targets and modules; T34's reading checks the tests, SC-024). Its test: fixtures of a Makefile and a module directory, a document lacking a target of rule 1 failing, lacking `make review-census` (a target of rule 2) failing, lacking one module failing, a fixture Makefile where no recipe runs a listed subcommand failing, a fixture target whose recipe runs no gate subcommand, entered in the constant by its name and named in section 6, passing, the same target dropped from the document failing, a name entry whose target is gone from the fixture Makefile failing as stale, a fixture Makefile gaining a new target that neither rule places and the list does not hold failing, whether or not the document names it (FR-034's unclassified target, SC-026), a ruled-out entry with an empty reason, one rule 1 finds and one naming no target each failing, naming only a longer target that begins with a target's name (`maps-moved` for `map`) failing, naming all passing. On the real tree at the build, the check's required set is rule 1's targets and rule 2's six (47 at d0f9d01afa and b94db3372c) and its ruled-out list the other 240; a target either rule finds later is required from then on, any other target added later fails until it joins rule 2's constant (and section 6) or is recorded as ruled out, and FR-034's known limit, a target wrongly recorded as ruled out, is the document's stated known limit (D28, section 8). If wiring it into `make quick` edits the root `Makefile`, that file is HELD (`make guard-edit`).

- **D30 The pointers and the ledger item (FR-035, FR-036; T35, both).** (a) The root `CLAUDE.md`, "Key paths", its `docs/` list gains `measurement.md`. (b) `docs/process-idents.md`: its MEASURED label's definition and its section "A self-assessment run" each gain a line naming `docs/measurement.md` as how a figure is measured. (c) `make self-assessment-bundle` (T09): both bundles, ROLE=measurer and ROLE=assessor, carry a line naming `docs/measurement.md` by its path, not its text (the plan's choice: the agent reads what it needs, and the bundle stays small), the bundle's test pinning that line. (d) `.claude/agents/process-measurer.md` and `process-assessor.md` (T10): the measurer is told the document says how each measurement is taken and its known limits; the assessor is told to judge a MEASURED value or a figure knowing how the document says it was measured, its known limits included. Why these: the session's reading of "the process reviewer's bundle and criteria" (spec FR-035) - the process reviewer is not built, and a self-assessment run is where this feature judges measured values; T11's `criteria.md`, carried into the lane's tier review for spec-fidelity (D17), is not the process reviewer and gains nothing. So T35 `waits=T32,T09,T10` (D24). At filing, `make task-add` told that T35 shares `docs/measurement.md` with T34 (477 T25's hint, never a refusal); none of T32 to T35 is folded into another, as in D26: T34 must be built by a builder that did not write the document (D31), and T35 waits on T09 and T10, which T32 to T34 do not.

  **The ledger item (FR-036).** D2's kind (b) leaves this feature's own files out of the ledger but for the seeded-flaw row (D25, RN-184, from amendment 2); amendment 4's third message is the second such row, since it records a concern for the reviewer ("shouldn't the process reviewer need a high-level description of these metrics"). His first, second and fourth messages name none. T35's builder appends the row, as T02's appended RN-184 (84b1a1e7f6): the plan's choice, since D30 already joins the pointers to the row that holds the reviewer to them, and no other task touches the ledger for this amendment; filing this amendment wrote no row (at d0f9d01afa `dev/process/coverage.jsonl` ends at RN-184), and the coordinating session may append it sooner by hand, which T35 then finds done. The row: the next id of the series (RN-185 if none is taken first), `source` `specs/479-process-idents/request.md`, `anchor` `Amendment 4: one measurement document (2026-12-07) - "shouldn't the process reviewer need a high-level description"`, `status` `UNCOVERED`, `returns` empty. It stays UNCOVERED until an ident covers it; it is what holds the process reviewer, once built, to carrying the document.

- **D31 The facts checked by a reader that did not write them (FR-037; T34).** T34 is a task of its own, after T32 and after T33 (`waits=T32,T33`, D24), so the document is read in the form the drift check passes; its builder is dispatched for T34 alone, so T32's author is not its reviewer. The reader is `measure-reader`, the existing read-only Sonnet agent that "counts, times or extracts figures from ... code ... and reports them with how each was got, editing nothing" (the plan's choice: an existing agent fits the shape's "a Sonnet reading, or an existing check type", the simpler route than a new agent). One dispatch a section, the table its own (a GUESS at what one reading holds well, ten dispatches), each given its section and told to list every factual claim in it (a path, a make target, a field, a default, a test name, a behavior, a quoted ruling) and return each as HOLDS, WRONG or CANNOT-TELL with the file and line it read. The verdicts are recorded in `dev/audits/measurement-doc.md`, one row a claim: its section, the claim, the verdict, the file and line. A WRONG is fixed in the document's text, never in the code (spec, Out of scope; a code defect found is filed with `make task-add`), and the fixed claim is read again by a fresh dispatch; a CANNOT-TELL is reworded to what can be read from the tree and read again, or removed. T34 is ticked when every claim has a verdict and none stands WRONG or CANNOT-TELL (SC-029).

## Task sections

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T02 to T02 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T03 to T03 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T04 to T04 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
### T05 (the citation convention, the ident directory and the checker: spec FR-007 to FR-011, FR-012's existence checks, FR-018, FR-019, SC-004, SC-011, SC-012; plan D8 to D12, D16)

- **Approach**: three jobs. (1) `docs/process-idents.md`, the convention whole: the ident format (D8), the citation in each kind of file (D9), the directory and its files (D10), the labels (D11), the triggers (D12), the two declarations (D16), retiring an ident (a changed rule is a new ident, the old one's `retired` naming it, FR-007). (2) `l7r-gate check process-idents` (`checks` crate): every `dev/process/<IDENT>/` has its required files and a well-formed `ident.json`; its name is of D8's form; its label one of D11's; its `enforcement` and `self_assessment` each present, each a list of the three kinds or `none` with a why (SC-011, SC-012); every `PROCESS:` citation under `rust/gate`, `rust/guard`, `scripts`, the Makefile, `.claude/agents` and `docs` names an ident with a directory, or `GUESS` or `NONE`; every ledger `COVERED BY` ident exists (T03's form check widened). In `make quick` and the push's table. (3) `make process-owed`: each ident whose `date` or `landings` trigger is due, each `figure` trigger's target run and read, each citer of a retired ident, listed as owed; `event` triggers listed, never due. Test idents live in fixtures only; `dev/process/` holds no ident directory until T12, and the checker reads as an ident only a directory of D8's form (the ledger's files sit at its top, D1).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the checker and the owed listing | fixtures: an ident missing `ident.json`, an unknown label, a missing self-assessment, a `none` with no why, a fourth kind, a citation of no ident fail; a due date and a retired ident's citer listed owed | no engine output changes | none | - |

### T05 Approach (checklist part A)

1. **The goal, in the world.** A process decision has a stable name and a directory of predictable files; code cites the name; a tool says when a citation is dangling, a directory incomplete or a decision due to be measured again.
2. **The constraints.** FR-007 to FR-011, FR-018, FR-019 and its named exceptions, SC-004, SC-011, SC-012; D8 to D12, D16.
3. **Where each comes from.** G: the GM 2026-12-07 ("a specific directory that is named for that ident, whose files are themselves standard and have predictable file names"; "should declare its enforcement ... it should also declare its means of self-assessment"); the GM 2026-12-06 ("in some cases it might be time, and in other cases it might be number of tasks landed").
4. **Do they describe the world here?** The `landings` reader is chosen at the build from what records main's landed tasks (the tick's commits on `origin/main`), named in the doc and pinned by a test.
5. **The order.** After T03 (SC-010); before T06, T07, T08, T11 and T12.
6. **The exits.** Green: the checks crate's tests, `make quick` green with no ident directory under `dev/process/`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The fixtures above, and `make process-owed` on the tree printing none owed.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new convention (FR-008).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T06 (every new or changed setting in tooling code cites an ident or says GUESS, behind a baseline that only shrinks: spec FR-012 (a) and (b), SC-005; plan D9, D13, D14)

- **Approach**: three jobs. (1) The settings rule in `l7r-gate check process-idents` (T05's check), over D13's settings: in the tooling crates (`rust/gate/`, `rust/guard/`), a `const` or `static` item whose initializer holds a numeric literal, of any type, `Duration` included; in the root `Makefile` and any file under `scripts/`, a whole line `NAME = <number>` or `NAME=<number>`; and in the same files, a default `${NAME:-<number>}` or `${NAME-<number>}` with an upper-case NAME, anywhere on its line. One added or changed against the merge base carries `PROCESS: <IDENT>`, `PROCESS: GUESS` or `PROCESS: NONE` in its doc comment or the comment beside it, else fails naming the setting and the three forms; the Rust items read with the `claims` crate's Rust unit reader (D14), its tooling-crate pruning bypassed, the knobs and defaults by a line reader of D13's three patterns. (2) `dev/process-citation-baseline.jsonl`, every such setting standing when this lands (634 measured 2026-12-07 at d7ec4fd401 by D13's four commands: 609 Rust items, 2 Makefile knobs, 5 script knobs, 18 parameter-expansion defaults), keyed by file, name and initializer or default (D13), a baselined setting whose initializer changes owing its marker; the check fails a baseline that gains a line, and drops a line whose setting now cites or is gone (the `gm-attributions` pattern). (3) The value match: an `ident.json` value whose `at` names a setting (`<file>:<NAME>`, or `<file>:<NAME>#<n>` for the n-th of several literals, D13) fails where that literal differs from the recorded value, or where `at` gives no `#<n>` on an initializer of more than one.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the settings rule, the baseline, the match | fixtures: a new uncited numeric const fails, as do a new uncited `Duration` const (`Duration::from_secs(160)`), a new uncited Makefile knob, a new uncited script knob and a new uncited `${NAME:-<number>}` default in a script; each with `PROCESS: GUESS` or `NONE` passes; a const whose only digits sit in a string or a comment is no setting; a baselined one passes; a baseline line added fails; a value differing from its setting's literal fails, as does an `at` with no `#<n>` on `256 * 1024` | no engine output changes | none | - |

### T06 Approach (checklist part A)

1. **The goal, in the world.** No new tooling setting is chosen without saying which decision it follows, or that it is a guess, or that no decision lies behind it; existing code is held to it as it changes.
2. **The constraints.** FR-012 (a), (b) and its named exception, SC-005; D13 (the plan's reading of NONE), D14.
3. **Where each comes from.** G: the proposal ("the ratchet baseline for existing code"); the GM 2026-12-06 ("static checks of the code to make sure that things are doing that or that things are up to date"); O: 634 settings at d7ec4fd401, D13's count by its four commands.
4. **Do they describe the world here?** The count re-measured at the build by D13's four commands, run as written, and by T06's own readers; the baseline's length matching the readers' count, each difference from the commands' count named in the landing's notes (D13: an in-file test module's consts).
5. **The order.** After T05; before T12 (SC-010: phase 3 after phase 2's checker).
6. **The exits.** Green: the checks crate's tests, `make quick` green with the baseline in place. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The baseline's line count, and a scratch change adding an uncited constant refused by `make quick`.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new check (FR-012).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T07 (the project-guidelines rule and checklists tagged with their ident: spec FR-013, SC-006; plan D15)

- **Approach**: two jobs. (1) The root `CLAUDE.md`, "Core rules", a short rule pointing at `docs/process-idents.md`: new and changed tooling cites its process idents; a checklist carries `<!-- PROCESS: <IDENT> -->` for the process it encapsulates; work done by a checklist cites that ident and any others relevant; a new note for the process reviewer is written in `dev/process/reviewer-notes.md` alone, other files pointing at it (D5). (2) The checklist tag in `l7r-gate check process-idents`: a file named `*checklist*.md` under `docs/` or `.specify/`, or a `self-assessment.md`, with no `PROCESS:` tag fails; those standing untagged when this lands go into `dev/process-citation-baseline.jsonl` (D13's), which only shrinks.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the rule and the tag | fixtures: a new untagged checklist fails, a tagged one passes, a baselined one passes | no engine output changes | none | - |

### T07 Approach (checklist part A)

1. **The goal, in the world.** Every session reads the rule; a new checklist names the process it serves.
2. **The constraints.** FR-013, SC-006; D15.
3. **Where each comes from.** G: the GM 2026-12-06 ("one of the first things that we need to add to the project guidelines, maybe"; "the checklist has an ident, and the checklist also Uses that ident to refer to the documentation for the process").
4. **Do they describe the world here?** The checklist files listed at the build (`git ls-files` of the patterns), each baselined.
5. **The order.** After T05.
6. **The exits.** Green: the checks crate's tests, `make quick` green, the CLAUDE.md quote checks green. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The rule's line in `CLAUDE.md`; the count of baselined checklists.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new rule (FR-013).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T08 (the self-assessment checklist as an answer form, and the tool that checks a reply's completeness: spec FR-021, FR-022, FR-024, FR-025, SC-014, SC-015, SC-017, SC-018; plan D19)

- **Approach**: two jobs. (1) The form of `dev/process/<IDENT>/self-assessment.md`, written into `docs/process-idents.md`: items as `- [ ]` blocks, each with `evidence:` (what its MET needs) and `origin:` (an incident, a measurement or a ledger id); after the items, the open question under its own heading ("What is wrong that no item covers?"), which takes no verdict, evidence or origin; a filled copy's `verdict:` (`MET`, `NOT MET`, `N/A`, `NEEDS-MEASUREMENT`), with `evidence:` for MET, `short:` for NOT MET and `why:` for N/A; and `check process-idents` failing a checklist with an item lacking `evidence:` or no open question last. (2) `l7r-gate check process-self-assessment <file>` behind `make self-assessment-check FILE=`: fails an item with no verdict or with "considered" or any word outside the four, a MET with no evidence, an N/A with no why; passes a complete reply whatever its verdicts, NEEDS-MEASUREMENT included; lists items with no origin as pruning candidates, never failing them.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the form and the completeness tool | fixtures: each failing case of SC-015 and SC-014's "considered" fail; a complete reply with a NEEDS-MEASUREMENT passes; an origin-less item is listed, not failed | no engine output changes | none | - |

### T08 Approach (checklist part A)

1. **The goal, in the world.** A self-assessment cannot be answered by "considered": each item gets a real verdict with what backs it.
2. **The constraints.** FR-021, FR-022, FR-024, FR-025, SC-014, SC-015, SC-017, SC-018; D19.
3. **Where each comes from.** G: the GM 2026-12-07 ("actually considering each of the things and then checking them off"; "the checklists could require actual measurements rather than just asserting 'yeah that's fine'"); the session's answers he approved.
4. **Do they describe the world here?** No ident has a checklist until the reviewer's own work: fixtures carry the test.
5. **The order.** After T05; before T09.
6. **The exits.** Green: the checks crate's tests. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The fixtures above.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new tool (FR-022).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T09 (a self-assessment run's record and bundles: author first, measurer apart, assessor blind, disagreements as findings: spec FR-023, FR-024, FR-026, SC-016, SC-017, SC-019; plan D20)

- **Approach**: three jobs. (1) The run's directory, `dev/process/<IDENT>/assessments/<YYYY-MM-DD>/` (`author.md`, `figures.md`, `assessor.md`, `findings.jsonl`), and `make self-assessment-start IDENT=`, which makes it and copies the checklist into `author.md` for the author to fill. (2) `make self-assessment-bundle IDENT= ROLE=measurer|assessor`: the measurer's bundle holds the ident's recorded measurement commands (`measurements.jsonl`) and each item's evidence requirement, never the current value or any verdict; the assessor's holds the checklist, the decision's directory but `assessments/`, and `figures.md`, never `author.md`, and is refused until `author.md` is committed and passes `make self-assessment-check`. (3) `make self-assessment-close IDENT=`: compares `author.md` and `assessor.md` item by item, each difference a `findings.jsonl` line, each open-question answer a proposed item line; refuses to close while an item stands NEEDS-MEASUREMENT, naming the measurer's next bundle. The code beside T08's tool.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the record and the bundles | fixtures: the assessor's bundle refused before `author.md` is committed and never holding its text; the measurer's holding no value; a differing item a finding; a NEEDS-MEASUREMENT holding the close | no engine output changes | none | - |

### T09 Approach (checklist part A)

1. **The goal, in the world.** The measuring and the judging are done by different hands, the judge never sees the author's answers, and where they differ it is written down.
2. **The constraints.** FR-023, FR-024, FR-026, SC-016, SC-017, SC-019; D20.
3. **Where each comes from.** G: the GM 2026-12-07 ("two DIFFERENT subagents: one which gathers the metrics and then a different one that makes the assessment"); the session's answers he approved (the author fills first, the reviewer re-judges blind).
4. **Do they describe the world here?** Fixtures carry the test; no ident has a checklist yet.
5. **The order.** After T08; before T10 and T13.
6. **The exits.** Green: the crate's tests over the fixtures. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** A fixture run from start to close.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new tooling (FR-023, FR-026).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T10 (the measurer and assessor agents, and the round arbiter for a dispute past its cap: spec FR-026, FR-027, SC-019, SC-020; plan D18, D21)

- **Approach**: three jobs. (1) `.claude/agents/process-measurer.md`: runs each recorded command of its bundle and reports each figure with its method, read-only, judging nothing; tier Sonnet (a GUESS), pinned in `agent_models.rs`'s table. (2) `.claude/agents/process-assessor.md`: rules every item of the checklist on the figures alone (MET, NOT MET, N/A, NEEDS-MEASUREMENT, with its evidence, shortfall or why), never measuring, and answers the open question; tier Opus at high effort (a GUESS). (3) The dispute: the author's answer to a finding and the assessor's ruling again count rounds in `findings.jsonl`; past 2 rounds (a GUESS, D21) `make self-assessment-dispute IDENT= ITEM=` asks the existing `round-arbiter` through `make arbiter-ask` with the item, both verdicts and the figures, and records its ruling, the run going on from it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the agents and the dispute | the agent files' checks; a fixture dispute at round 3 asks the arbiter and records a stand-in ruling | no engine output changes | none | - |

### T10 Approach (checklist part A)

1. **The goal, in the world.** A self-assessment is measured by one agent and judged by another, and a back-and-forth that does not settle is ruled.
2. **The constraints.** FR-026, FR-027 (any round cap without a measurement is a GUESS), SC-019, SC-020; D18, D21.
3. **Where each comes from.** G: the GM 2026-12-07 ("we probably need an arbiter to resolve the back and forth"; "two DIFFERENT subagents").
4. **Do they describe the world here?** `round-arbiter`'s ask form read at the build (`make arbiter-ask`'s help).
5. **The order.** After T09.
6. **The exits.** Green: `make static`'s documents checks on the two agent files, the crate's tests. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The fixture dispute.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new agents (FR-026).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T11 (an ident's reviewer criteria kept in its directory and carried in the shared reviewer's bundle: spec FR-020, SC-013; plan D17)

- **Approach**: two jobs. (1) A function that, for a set of changed files, finds the idents they cite (`PROCESS:` lines in the change) and returns each one's `criteria.md` with the `reviewer` entries of its `enforcement` naming the agent; `check process-idents` fails an enforcement `reviewer` entry whose criterion `criteria.md` lacks. (2) The lane's tier review bundle carries, for each cited ident whose `reviewer` entry names the tier reviewer, its criteria under a heading of their own, so the shared agent judges them with the rest.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the criteria in the bundle | fixtures: a change citing an ident with a criterion bundles it; a change citing none bundles nothing new | no engine output changes | none | - |

### T11 Approach (checklist part A)

1. **The goal, in the world.** A reviewer applying a decision's criterion reads it from the decision's own directory, fed in its bundle, not from its brief.
2. **The constraints.** FR-020, SC-013; D17.
3. **Where each comes from.** G: the GM 2026-12-07 asked whether "the shared standard subagent(s) get a detailed structural brief and then are fed additional context per process decision"; the session's answer he approved.
4. **Do they describe the world here?** The tier review's bundle writer located at the build (`reviews` crate's tier review).
5. **The order.** After T05.
6. **The exits.** Green: the crates' tests. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The fixtures above.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new tooling (FR-020).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T12 (the three meta-decisions as the first idents, each with no procedure yet: spec FR-014, FR-015, SC-007; plan D23)

- **Approach**: one job. Three directories under `dev/process/`: `CONCERN_FITS_EXISTING_IDENT`, `CONCERN_NEEDS_OWN_IDENT`, `IDENT_SPLIT_WHEN_OVERGROWN`. Each `decision.md` states the decision (when a concern falls under an existing decision; when it needs its own; when a decision must be split) and that it has no procedure yet, quoting the GM's words of 2026-12-07; each `ident.json` label `UNMEASURED`, one `event` trigger ("the first case that arises"), `enforcement` and `self_assessment` each `{"none": "no procedure yet (FR-015)"}`; each `history.md` its first entry, the date it was made.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the three idents | `check process-idents` passes them; `make process-owed` lists their event triggers, none due | no engine output changes | none | - |

### T12 Approach (checklist part A)

1. **The goal, in the world.** The questions of when a concern fits a decision, needs its own, or splits one are recorded as decisions to come back to, before any case forces them.
2. **The constraints.** FR-014, FR-015 (the session's choice of `none: <why>` for both declarations), SC-007; D23.
3. **Where each comes from.** G: the GM 2026-12-07 ("deciding when something falls under an existing process decision, when it needs its own, and when an existing process decision must be split up"; "even if the answer for starters is that we just don't have a process for that yet").
4. **Do they describe the world here?** n/a: no case has arisen.
5. **The order.** After T05 and T06 (SC-010: phase 2's checker landed); before T13.
6. **The exits.** Green: `l7r-gate check process-idents` and `make quick` green with the three directories. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make process-owed` names the three with their event triggers.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new records (FR-014).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T13 (reviewer calibration as one shared ident, and its measurement: spec FR-028, SC-021; plan D22)

- **Approach**: three jobs. (1) `dev/process/REVIEWER_CALIBRATION/`: the decision (a reviewer's adversarialness is set by measurement, one ident for every reviewer), the two measures (too harsh: findings often overturned by the round arbiter or fixed with no visible change; too lenient: a high pass rate while problems surface later in what it passed), every threshold a GUESS, label `UNMEASURED`, a `landings` trigger (every 100 landed tasks, a GUESS), `enforcement` `{"none": "<why>"}` until a threshold is acted on, `self_assessment` naming a checklist and `self-assessment.md` with its first items, each with its origin. (2) `make reviewer-calibration`: per reviewer agent, from `dev/review-ledger.md` and the features' `arbiter.jsonl`, its findings overturned by the arbiter, its findings fixed with no visible change (by a reader the builder names and pins: the `task` crate's wording check judges a task's commits, not a finding's fix), its pass rate, and the later `[regresses: <ref>]` marks (471 T18) naming a change it passed; a measure the records cannot give printed as such, never guessed. (3) Its first run recorded in `measurements.jsonl`, the label moving to `MEASURED` where a figure stands.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the ident and its measurement | `check process-idents` passes the ident; fixtures: an overturned finding, a wording-only fix and a regression mark each counted to their reviewer | no engine output changes | none | - |

### T13 Approach (checklist part A)

1. **The goal, in the world.** Whether a reviewer is too harsh or too lenient is a figure, measured the same way for every reviewer.
2. **The constraints.** FR-028 (one ident shared across reviewers; every threshold a GUESS until measured), SC-021; D22.
3. **Where each comes from.** G: the GM 2026-12-07 ("we should be tuning the degree of 'adversarialness'"); the session's two measures he approved.
4. **Do they describe the world here?** The ledgers' fields read at the build; what they cannot give is named in the measurement's output.
5. **The order.** After T12 (the meta-idents are the first idents) and T09 (its checklist's run form).
6. **The exits.** Green: the crate's tests, `make reviewer-calibration` on the tree, `check process-idents`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The first measurement's line in `measurements.jsonl`, with its command.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new ident and measurement (FR-028).

**Found and left?** none

**Performance work?** no - it measures a reviewer's calibration, not where time goes.

**Decided by a measurement?** no - it records the first measurement; nothing is adopted or declined on it here.

### T14 (the seeded-flaw calibration test, built and run by hand: an assessment given a known seeded flaw, the assessor's verdict on it recorded as found or missed: spec FR-029, SC-022; plan D25)

- **Approach**: three jobs. (1) `make self-assessment-seed IDENT= RUN=<date> ITEM= FIGURE= VALUE=`: copies a run made by T09's `make self-assessment-start`, its `author.md` and the measurer's `figures.md`, into a run directory of its own, `dev/process/<IDENT>/assessments/<date>-seeded/`, and there changes the named figure to the given value, the flaw: a figure the named item's evidence requirement rests on, set so the item no longer meets it; the key, `seed.json` (the item, the figure, its measured and planted values, the verdict it should draw, NOT MET), written beside them; refused where the item names no such figure or the run has no `figures.md`. (2) T09's code on a seeded run: `make self-assessment-bundle ROLE=assessor` never holds `seed.json`, and its bundle differs from the copied run's only in the planted figure; `make self-assessment-close` compares the assessor's verdict on the seeded item with the key and appends one line to `dev/process/seeded-flaws.jsonl` (the run, the ident, the item, the assessor agent and its tier, the outcome `FOUND`, `MISSED` or `NEEDS-MEASUREMENT`, the date), writing no finding of the decision and sending nothing back to the measurer (D25). (3) The hand-run use written into `docs/process-idents.md`'s self-assessment part: how to seed a run and read `seeded-flaws.jsonl`, and that nothing in this feature runs it on a schedule (FR-029).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the seeded run and its outcome | fixtures: a planted figure a stand-in assessor rules NOT MET recorded `FOUND`, one ruled MET recorded `MISSED`; the seeded run's assessor bundle holding no `seed.json` and differing from the copied run's in the planted figure alone; the copied run's files unchanged | no engine output changes | none | - |

### T14 Approach (checklist part A)

1. **The goal, in the world.** Whether a reviewer finds a flaw known to be there can be tested, by hand, whenever it is wanted.
2. **The constraints.** FR-029 (built and tested; nothing has to run it on a schedule), FR-023, FR-026, SC-022; D25.
3. **Where each comes from.** G: the GM 2026-12-07 ~08:15Z ("T14 should be built now even if we're not actively making use of it right away"); the session's form of the test in amendment 2 (an assessment given a known seeded flaw now and then); the session's reading that nothing has to run it on a schedule yet.
4. **Do they describe the world here?** T09's run directory and bundle code and T10's assessor agent read at the build; fixtures carry the test, since no ident has had a self-assessment run yet.
5. **The order.** After T09 and T10 (`waits=T09,T10`, D24).
6. **The exits.** Green: the crate's tests over the fixtures. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** A fixture seeded run from seed to close, its outcome line in `seeded-flaws.jsonl`.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new tooling (FR-029).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - it records whether a seeded flaw was found; nothing is adopted or declined on it here.

### T15 (process claims through the claims machinery - owed, triaged and judged as research claims are, in their own index, report-only: spec FR-012, the GM 2026-12-07 "I do like your idea for reusing the existing machinery"; plan D14, the session's ruling of 2026-12-07)

- **Approach**: three jobs. (1) A `PROCESS:` citation (D9) read as a process claim of its unit, with T06's reader, and fingerprinted on its unit's code and its ident's `decision.md` and `ident.json`, as a research claim is on its unit and its cited pages; rows in `dev/process/claims-index.json`, of the claims index's form, written by the same code; the claims verbs (`claims-owed`, `claims-triage`, `claims-triaged`, `claims-bundle`, `claims-checked`, `claims-report`) taking `KIND=process` to read and write that index alone, the research index untouched (spec, Out of scope). (2) The bundles: triage's carries the changed blocks of a cited `decision.md` with the claims citing it, for `claims-triage` as it stands; the judging bundle carries each owed unit's source, its process claims and each cited ident's `decision.md` and `ident.json` in place of question files. (3) `.claude/agents/process-drift.md`, of `impl-drift`'s shape: reads one bundle, rules each process claim `IN-STEP`, `DRIFTED` (with its fix and effect), `MISLABELED` or `CANNOT-TELL` (D14's reading of each), its tier pinned in `rust/gate/crates/checks/src/checks/documents/agent_models.rs`'s table (Opus at medium effort, `impl-drift`'s); its replies recorded by `make claims-checked KIND=process`, a verdict outside the four refused. A process claim owed or found refuses no landing: `make claims-report KIND=process` lists it (D14).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the process index, the bundles, the agent | fixtures: a new `PROCESS:` citation owed; a changed `decision.md` owing its citers a triage, a TOUCHES owing a full check and the rest cleared; a judging bundle holding the ident's files and no question file; a `NEEDS-RESEARCH` reply refused; the research index unchanged by a process round | no engine output changes | none | - |

### T15 Approach (checklist part A)

1. **The goal, in the world.** When a decision's text changes, or code citing it changes, the citing code is checked against what the decision says, by the same machinery that checks the engine against its research.
2. **The constraints.** FR-012 (the claims machinery reused for a process claim), FR-020 (a new agent only where the verdicts, reading or tools differ), the spec's Out of scope (the research record's claims untouched); D9, D14.
3. **Where each comes from.** G: the GM 2026-12-07 ("I do like your idea for reusing the existing machinery"); the session's answer of 2026-12-06 he answered (the grammar, units, triage and `impl-drift` reused); the session's ruling of 2026-12-07 (D14: each part reused unless shown not to fit).
4. **Do they describe the world here?** Read at the build: the claims crate's owed rule, its index's fields and the bundle writer (`rust/gate/crates/claims/src/claims/`), each part D14 names as reused located and pinned by a fixture; where a part does not take a second index as D14 assumes, the builder records what it found and the task goes to `make arbiter-ask` rather than to a guess.
5. **The order.** After T06 (its reader finds the citations); independent of T07 to T13.
6. **The exits.** Green: the claims and checks crates' tests over the fixtures above, `make static`'s documents checks on the agent file, and `make claims-owed KIND=process` on the tree listing the process claims standing there (few: T06's baseline cites nothing). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** A fixture round trip: a citation owed, its bundle, a stand-in `process-drift` reply, its row in the process index, and the research index's bytes unchanged.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new tooling (FR-012).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T16 to T16 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
## Review history

- 2026-12-07, round 1: CHANGES REQUIRED, 6 items (session prose joins passage words; splits tied to recorded rulings; settings include Duration and knobs; search both forms, all files; settings count by exact command; new notes written in notes only), applied.
- 2026-12-07, round 2: CHANGES REQUIRED, 1 item (parameter-expansion defaults count as settings), applied.
- 2026-12-07, round 3: CHANGES REQUIRED, 1 item (guard build default read four times), applied.
- 2026-12-07, round 4: FAITHFUL.
- 2026-12-07, round 1 (amendment 4, on d0f9d01afa): CHANGES REQUIRED, 4 items (check requires every known target; stated search adds review-census; task appends ledger row; quote ONE canonical document), applied.
- 2026-12-07, round 2 (amendment 4, on b94db3372c): CHANGES REQUIRED, 1 item (unplaced targets recorded ruled out), applied.

<!-- plan-archive: T17 to T17 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T18 to T18 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
<!-- plan-archive: T19 to T19 moved to plan-done.md, 2026-12-07 (feature 375 FR-044) -->
### T21 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T21 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T22 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T22 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T23 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T23 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T25 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T25 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T26 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T26 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T27 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T27 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T28 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T28 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T29 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T29 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T31 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T31 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process-decisions.md or dev/audits/<slug>.md, naming each results file the task saved under dev/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T32 (the one measurement document, `docs/measurement.md`: spec FR-030 to FR-033, SC-023 to SC-025; the GM 2026-12-07, "if it's scattered, then isn't that bad for us as well?", and the shape he approved, "sounds good, please do that"; plan D28)

- **Approach**: three jobs. (1) Sections 1 to 5 of D28 (why we measure, the units, minutes versus blocking minutes with the GM's ruling quoted verbatim from `docs/process-decisions.md`, categories, how the data is captured), each fact read from the module or record D28 names. (2) Sections 6 to 8: a line for every target the check requires, by both of D29's rules (rule 1's 41 by D29's command and rule 2's six, 47 at d0f9d01afa), and the `measure turn-time` subcommand; the uses; the known limits, FR-034's known limit among them. (3) Section 9, porting, and the reference table; every module directly under `rust/gate/crates/measure/src/measure/` named by its repository path, in the table or in its report's line (D28), so T33's check passes when it lands.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the document | n/a: a document, no code; D29's commands and rule 2's six subcommands run against it by hand before the hand-in, every target and module found in its text | no engine output changes | none | - |

### T32 Approach (checklist part A)

1. **The goal, in the world.** A session, the process reviewer's parts and a Claude from outside the project learn how the project measures from one file, and know where each concept's code and test are.
2. **The constraints.** FR-030 to FR-033, SC-023 to SC-025; D28; house style (hyphens, American spelling, "domain").
3. **Where each comes from.** G: the GM's four messages of 2026-12-07 (`request.md`, "Amendment 4"), the shape he approved; O: the code and records D28 names, read at the build.
4. **Do they describe the world here?** Each fact is read from the tree at the build; T34 checks every one by a reader that did not write it.
5. **The order.** Waits on nothing (D24); before T33, T34 and T35.
6. **The exits.** Green: every target of D29's two rules and every module found named; `make stale-terms` and the house-style checks clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** D29's rule 1 command, rule 2's six targets and the module count against the document: no target or module missing.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: a new document (FR-030).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - it describes the measurements; nothing is adopted or declined on one here.

### T33 (the drift check: every measurement make target and every measure-crate module named in `docs/measurement.md`, as tooling with a test: spec FR-034, SC-026; plan D29)

- **Approach**: three jobs. (1) `l7r-gate check measurement-doc` in `rust/gate/crates/checks/src/checks/documents/`, beside `docs_mechanism.rs`: the target set read from the Makefile's recipe lines by D29's two rules (rule 1, `l7r-gate.sh" measure ` or `scripts/measure/`; rule 2, the targets the check's one constant finds by its three entry kinds: a gate subcommand or a script outside `scripts/measure/`, finding every target with a recipe line running it and stale when no recipe runs it, and a target name, finding the target of that name and stale when no Makefile target has it; six subcommand entries at d0f9d01afa; a stale entry failing, naming it and its kind), the ruled-out list read from `dev/measurement-ruled-out.jsonl`, every other Makefile target (D29's definition) required to be on it, the module set from the files directly under `rust/gate/crates/measure/src/measure/`, each looked for in the document as `make <target>` or as its repository path, a missing one failing with its name and where to place it (for a target no rule places: rule 2's constant and section 6, or the list with its reason); a ruled-out entry with an empty reason, one either rule finds, or one naming no target failing. (2) The list's seed, 240 lines at b94db3372c, from D29's stated search as D29 gives each its reason, not judged again; the counts run again at the build. (3) Its tests over fixtures (a document lacking a rule 1 target fails, lacking `make review-census` fails, lacking one module fails, a listed subcommand no recipe runs fails, a target whose recipe runs no gate subcommand, entered in the constant by its name and named in section 6, passes, the same target dropped from the document fails, a name entry whose target is gone fails as stale, a new target neither placed nor ruled out fails, whether or not the document names it, a ruled-out entry with no reason, one rule 1 finds and one naming no target each fail, naming all passes) and its wiring where the other document checks run; a root `Makefile` edit is HELD (`make guard-edit`).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the check | fixtures: a rule 1 target missing fails, `make review-census` missing fails, one module missing fails, a stale listed subcommand fails, a target with no gate subcommand entered by name and named in section 6 passes, the same target dropped from the document fails, a name entry whose target is gone fails as stale, an unclassified new target fails, named in the document or not, a ruled-out entry with no reason, one rule 1 finds and one naming no target each fail, all named passes; the real tree passes at the hand-in | no engine output changes | none | - |

### T33 Approach (checklist part A)

1. **The goal, in the world.** A measurement target or module added without a word in `docs/measurement.md` fails the check, and any other Makefile target added fails until it is recorded as ruled out with its reason, so the document does not drift by forgetting.
2. **The constraints.** FR-034 (every target no rule places recorded as ruled out with its reason; its known limit, a target wrongly recorded as ruled out, the document's stated known limit), SC-026; D29; the settings rule (T06) for the check's own constants.
3. **Where each comes from.** G: the shape the GM approved 2026-12-07 ("enforced as tooling with a test, never by remembering"); O: D29's counts (41 targets by rule 1 at 9d7d42dbde and d0f9d01afa, six by rule 2's stated search at d0f9d01afa, 38 modules at 9d7d42dbde, 287 Makefile targets and 240 ruled out at b94db3372c).
4. **Do they describe the world here?** D29's commands run again at the build; the check's counts match them.
5. **The order.** After T32 (`waits=T32`, D24).
6. **The exits.** Green: the crate's tests and `make quick` with the real document. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The check on the tree: every target of both rules (47 at d0f9d01afa and b94db3372c, more if added since) and every module found, and every other Makefile target on the ruled-out list with a reason (240 at b94db3372c); its test fixtures failing as above.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: new tooling (FR-034).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - a check; nothing is adopted or declined on a measurement here.

### T34 (the measurement document's facts read against the code by a reader that did not write them: spec FR-037, SC-024, SC-029; plan D31)

- **Approach**: two jobs. (1) One `measure-reader` dispatch a section of `docs/measurement.md`, the reference table its own (ten, a GUESS), each told to list every factual claim and return HOLDS, WRONG or CANNOT-TELL with the file and line read; the verdicts recorded in `dev/audits/measurement-doc.md`, one row a claim. (2) Each WRONG fixed in the document's text and each CANNOT-TELL reworded or removed, each read again by a fresh dispatch; a code defect found filed with `make task-add`, never fixed here.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the reading | n/a: a reading; every claim's verdict recorded, none WRONG or CANNOT-TELL at the tick, T33's check passing after the fixes | no engine output changes | none | - |

### T34 Approach (checklist part A)

1. **The goal, in the world.** Every fact `docs/measurement.md` states is true of the code, checked by a reader that did not write it.
2. **The constraints.** FR-037, SC-024, SC-029; D31; the document's text changed, never the code (Out of scope).
3. **Where each comes from.** G: the shape the GM approved 2026-12-07 ("the document's author is not its reviewer"); O: the readers' verdicts.
4. **Do they describe the world here?** Each verdict names the file and line it read, at the build's commit.
5. **The order.** After T32 and T33 (`waits=T32,T33`, D24).
6. **The exits.** Green: every claim HOLDS in `dev/audits/measurement-doc.md`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The audit's rows: every claim with a verdict, none WRONG or CANNOT-TELL.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A WRONG claim is a defect of the document: a reader acting on it would look in the wrong place or misread a figure; it is fixed in the text.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - a reading of facts; nothing is adopted or declined on a measurement here.

### T35 (pointers to `docs/measurement.md` from the root `CLAUDE.md` index, `docs/process-idents.md`, and the self-assessment run's bundles and agents, which stand for the process reviewer's bundle and criteria, and the ledger row that holds the reviewer to them: spec FR-035, FR-036, SC-027, SC-028; the GM 2026-12-07, "shouldn't the process reviewer need a high-level description of these metrics"; plan D30)

- **Approach**: four jobs. (1) The root `CLAUDE.md`'s "Key paths" `docs/` list gains `measurement.md`; `docs/process-idents.md`'s MEASURED definition and "A self-assessment run" each gain a line naming it. (2) `make self-assessment-bundle` (T09's code under `rust/gate/crates/checks/src/checks/process_self_assessment/`): the measurer's and the assessor's bundles each carry a line naming `docs/measurement.md`, the bundle's test pinning it. (3) `.claude/agents/process-measurer.md` and `process-assessor.md` (T10) name it as D30 (d) says. (4) The ledger row of FR-036 appended to `dev/process/coverage.jsonl` as D30's "The ledger item" gives it, unless the session has appended it first, and the completeness check run with it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the bundles | the bundle test: both roles' bundles hold the line naming `docs/measurement.md` | no engine output changes | none | - |

### T35 Approach (checklist part A)

1. **The goal, in the world.** Whoever judges a measured value in this feature, and every session through the index, is pointed at how it was measured.
2. **The constraints.** FR-035, FR-036, SC-027, SC-028; D30; the agents' tiers unchanged (`agent_models.rs`).
3. **Where each comes from.** G: the GM 2026-12-07, his third message of amendment 4, and the shape he approved; the session's reading that the self-assessment run's bundles and agents stand for the process reviewer's (FR-035).
4. **Do they describe the world here?** T09's bundle code and T10's agent files read at the build.
5. **The order.** After T32, T09 and T10 (`waits=T32,T09,T10`, D24).
6. **The exits.** Green: the bundle test and `make quick`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `grep -l docs/measurement.md` finds the root `CLAUDE.md`, `docs/process-idents.md` and both agent files; both bundles carry the line; `grep -c 'Amendment 4: one measurement document' dev/process/coverage.jsonl` gives 1, and the completeness check passes.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect fix: pointers (FR-035).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - pointers; nothing is adopted or declined on a measurement here.

