# The `CLAUDE.md` sweep read, second round (T14, FR-016)

Load this file when: you correct what this reading found, or want what the sweep's readers caught (RN-234).

**Verdict, 2026-12-23, at `8ce37b98a9`: NOT CLEAN. 3 findings, on four files.** The reader wrote none of the text and none of the
corrections, and corrected nothing. T13's commit body, its report and `sweep/` were not opened. Its plan section was, since
`make plan-section` prints it.

**The first round's 34 findings: all answered.** 32 stand, applied or answered (the table below). One (`crates-b-1.md` 10) and its twin
(`root-1.md` 5) were applied in the readers' own words, and those words are not true (finding 1).

## Findings

1. **"No check compiles or tests this crate" while `map-work` is `off`: `make done` does both to `rust/phases/`.** (Untrue.)
   - The sentences: that one in `rust/phases/CLAUDE.md`; in the root file, "A green check covers the map code (`rust/mode_a/`,
     `rust/phases/`) only while `make switches` shows `map-work` at `on`."
   - Opened: the Makefile. `make done` runs a `seeds` step wherever the `port` switch stands at `rust-only`, as it does. The recipe of
     `seeds` calls `l7r-gate.sh hamlet --seeds`, whose arm builds the `hamlet` program of `rust/phases/`, rolls the known failing seeds and
     200 fresh ones of each field form, and refuses while any fails. No `map-skip` stands before it, as one does before the three steps the
     switch leaves out. The run record `20261222T064026628644-1797252.json`, five days after the switch went off, has `seeds` at 26.0 s.
   - What it costs: a session whose stage edit turns `make done` red is told that no check looks at the crate.
   - Put right by: in `rust/phases/`, "While `make switches` shows `map-work` at `off`, `make done`'s `seeds` step still builds this crate
     and rolls seeds through it; no other check compiles or tests it." In the root file, a clause to the same effect after "at `on`": "but
     for the seeds `make done` rolls". The sentence in `rust/mode_a/CLAUDE.md` is true and stays.
   - Whether `seeds` should be skipped at `off` is a question about code, and no part of this finding.

2. **`rust/gate/crates/lane/src/flow/CLAUDE.md`: "a file's first lines say what happened that asked for it".** (Untrue.)
   - Opened: the first comment of each of the 40 files in `tests/`. They say what the case shows and what would go wrong without it:
     `light.rs`, `tick.rs` and `promotion.rs` tell of no event. `505 T81` took the history out of these comments the same day.
   - Put right by: "a file's first lines say what its case shows".
   - The rest of the file holds: all 40 are listed, none listed is missing, and each stands under a step its first lines bear out.

3. **`l7r/diagram/CLAUDE.md` gives a session rules for an engine that was deleted, and has grown a manual.** (Untrue, not needed, a manual.)
   T13 corrected two such mentions and the file has more. It loads by itself for all work under `l7r/diagram/` and `pool/`.
   - Names that no Rust file holds and no Python is left to hold (`git grep`; the tree has no `.py` under `l7r/`): `_OVERLAP_STRUCTS`,
     `_OVERLAP_EXEMPT`, `_LABEL_GROUP`, `self._hjit`, `self.rng_scope`, `within_edge_gap`,
     `test_gap_verdicts_read_footprints_not_centers`, `PointGrid`, `RingIndex`, `KeepoutGrid`. They stand in instructions: "A new footprint
     feature goes in `_OVERLAP_STRUCTS`", "add a `test_gap_verdicts_...` entry with every new gap rule".
   - A command that does not take what it is given: `make cohort N=48 SEED=<...> FRESH=0 JOBS=3`. The recipe reads `N`, `SEED` and `FIELD`.
   - "Mode A" three times outside a quotation or a name in code (the rows of `buildings/types.json` and of `compound/`, and `make budget-sheets`).
   - 18,594 bytes, against a standard of "what is there and when to open which". 15 lines tell of Python or of something deleted.
   - What it costs: a session adding a feature searches for a registry that is not there.
   - Put right by: the "Placement" and "Performance" rules kept only where they hold for the Rust, in its names, the rest cut or left to
     `docs/guidance/engine/`, which each paragraph already links; `FRESH=0 JOBS=3` cut; "Mode A" as "building and compound"; the
     deleted packages said once.

## The answers given in place of a correction

| finding | T13's answer | ruling |
|---|---|---|
| `crates-a-1.md` 3, the `guide/` parts | done before it, by T84 (`b855894983`) | UPHELD: the three crates have no `guide/`, and no file sends a row there |
| `crates-a-1.md` 1, the comments naming the old path | they name the right path already | UPHELD: nothing in `rust/` names `gate/src/lane_steps` |
| `root-1.md` 4, `research/CLAUDE.md`'s sentence | gone before it began | UPHELD |
| `documents-1.md` 2, the unread fixtures | marked in `tests/CLAUDE.md`, not deleted | UPHELD: the finding asks for just that until a build shows it. The search by name was run again, with the same result. The deletion is in no task |
| `documents-1.md` 8, "every other decision: each has its line" | a script over every index | UPHELD: no dated folder is missing from any index there is. Nine decisions with such folders have no index at all, which the answer does not say; their folders' names say what each holds, so none is asked for |
| `crates-b-1.md` 6, "seven", not "five" | the families are seven since 501 T94 | UPHELD: seven folders hold guards, and the five named stand where it says |

## What was read, and how

- **Every line T13 changed** in a `CLAUDE.md`, `gate.md`, `approach-checklist.md` and guard guide part `08`, by its diff; `l7r/diagram/CLAUDE.md` whole.
  T45 has changed that one file since, and it was read as it stands.
- **By script**: over all 220 `CLAUDE.md` files but the process decisions' own, each make target, link and path; the measurement folders
  against their indexes; the flow cases against their index; the two clauses cut from 36 crates' files, which are gone but for the gate's own statement
  of the rule; no `PROCESS:` comment taken out.
- **Opened for one statement each**: every gate crate's `Cargo.toml` (`pool` names `core` for its tests alone); the manifests that name a
  version (`guard/` and `embed/` only); the constants of `coordinator_hooks.rs`; `owed.rs` on a hamlet's old record; `claims/index.rs`; `map_work.rs`; `measure.rs`'s
  dispatch; the archive's `merge.rs`; the lane's `hunks.rs`, `onto.rs` and `step.rs`; `rustc_base`'s public names.
- **Not run**: any command that builds. **Not checked**: that a measurement's line in an index describes its results rightly; the names were read, the results not.

## Outside this reading

`l7r/diagram/interactive/CLAUDE.md` (25,120 bytes), its `classes/CLAUDE.md` and `l7r/diagram/tools/CLAUDE.md` are named by none of the first
round's readings, and T13 did not change them. A look at the paths they name found the same fault as finding 3: deleted Python files and tests
(`tests/gate/test_map_vocabulary.py`, `Settlement.finish()`), and "Mode A" and "Mode B". FR-014 has every file swept but those in a folder
another requirement empties.

## The round arbiter's ruling (`ask:503-T14-sweep`, 2026-12-23)

Continue, with no third reading. One correction, by a builder other than this reader, of seven files: the four with findings and the three
named above.

- The recipe, file or test behind every sentence written is opened, this reading's own wording included.
- In the four `l7r` files, what serves only the deleted Python is cut; a rule stays where the Rust holds it, in the Rust's names; the GM's
  quoted words stay. No target of bytes.
- Every `CLAUDE.md` the sweep covers is searched for `.py` paths, deleted Python names, "Mode A" and "Mode B"; an instruction that sends its
  reader to something gone is corrected.
- It does not wait for the move of `l7r/` to `map-data/` (T57), unless that is already being built: the four `l7r` files are then corrected there.
- A reader who wrote none of it checks the diff and reads the three new files whole. What that reader finds is fixed in the same task and
  confirmed by them. That check is FR-016's last verdict. T14 stays open for this work.

## The correction, 2026-12-23

By a builder that is not this reading's reader, against `3fedac7e44`. Each sentence written was checked against the recipe, file or test
behind it. It waits for the check the ruling asks: a reader who wrote none of it reads the diff, and the three `l7r` files whole.

| finding | what was done |
|---|---|
| 1 | `rust/phases/CLAUDE.md` and the root file say that `make done`'s seeds still go through the crate |
| 2 | "a file's first lines say what its case shows" |
| 3 | `l7r/diagram/CLAUDE.md`: the table of places in the Rust's names, the deleted engine said once, `FRESH=0 JOBS=3` and "Mode A" gone. 503 T44 had already rewritten "Placement" and "Performance" |
| the three files no reading named | rewritten for the Rust, the GM's words kept, but for a clause on skipping browser tests that are deleted, which stands in `specs/206-skip-the-browser-tests-when-nothing-they-read-changed/request.md` |

**The search of every `CLAUDE.md`** for `.py`, "Python", "Mode A" and "Mode B", and of all but the process decisions' own for names in backticks
that nothing in the tree holds, found three more, corrected too: `docs/guidance/CLAUDE.md` and its `maps/CLAUDE.md` ("Mode A"; the first also
named guidance that has moved), and `shiro_daika/CLAUDE.md` in the legacy pool, an index of nine Python files that are deleted. What is left names Python as
history, or a script kept with a measurement.

**Untrue in the three files, beyond the names:** a hamlet has no page now, and the old text said each has one; `make page-check` runs no test,
only records a state; no test drives `page.js` in a browser; `see_through`, `marsh_edges`, `cohort_audit` and `cache_audit` are gone.

## What the readers caught, for RN-234

| kind (the brief's numbers) | round 1 | round 2 |
|---|---|---|
| findings | 34 | 3 |
| files with one | 53 | 4 |
| 1, untrue | 16 | 3 |
| 3, not told | 14 | 0 |
| 2 and 5, not needed, a manual, a repeat | 4 | 0 (part of finding 3) |

- One sentence wrong in one place was wrong in 23 or 28: a finding is worth a search for its twins.
- A correction in a reader's own words is not proved by that: finding 1 was proposed by two readers and applied, and no
  reading says it followed `make done` to its `seeds` step.
- Finding 2's comments were rewritten by another task while T13 was being built.
- A file the sweep left unchanged was in no reader's list, so finding 3 was seen only because T13 touched the file.
