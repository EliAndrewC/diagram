## Nothing compiles in a light tree (2026-12-19, 497 T07, 497 T09)

- **Weighed**: the GM's proposal of builders set aside that cannot compile (497 T07; `specs/497-lane-builder-followups-6/request.md`), and
  what holds such a builder to it: the guard on its commands alone, or the compiling steps and the tool wrappers refusing too; and an
  escape from the guard, or none.
- **Taken**: `nothing_compiles_there`, in all three layers, the light count kept at none until they stood.
  Answers RN-218 with `nothing_compiles_there`.
- **Rejected**: the guard alone: a command it misreads would compile (the opening comment of `builder_confine_hooks/light.rs`).
- **Rejected**: an escape from the guard: the other layers would refuse the command all the same (497 T09's plan section, decision 6).
  That holds of a command that goes through `l7r-gate rust` or the wrapper; of a bare `cargo` the source says nothing.
- **Reopens**: a build found run in a light tree.

## Code goes back to a Rust builder with its work (2026-12-19, 497 T09)

- **Weighed**: what becomes of a light task that turns out to need code, and how its work is kept.
- **Taken**: `code_turned_back`, the work at a ref of its own and a line of the pool's log making the task a Rust builder's.
- **Rejected**: the work kept as a done commit: the queue reads one as built and would not offer the task again
  (497 T09's plan section, decision 2).
- **Reopens**: over 5 of the last 50 tasks handed a light tree turned back (a GUESS).

## A conversion files the code work it exposes (2026-12-19, 497 T09)

- **Weighed**: the GM's question, whether a conversion should do the code work it exposes or file it as tasks that are no document's
  (497 T09; `specs/497-lane-builder-followups-6/request.md`).
- **Taken**: filed, the answer the session gave him, as the conversion procedure's opening check already had it:
  `conversion_not_turned_back`.
- **Rejected**: the conversion turned back whole, as any other task is. No source names a cost of it beside the reason `why.md` gives.
- **Reopens**: of the last 20 conversions handed in from a light tree, over 5 were refused for a code change (a GUESS), read in their
  reports, since no log holds that refusal.

## A stopped hand-in's work is read from HEAD (2026-12-20, 497 T85)

- **Weighed**: the work read from the tree's recorded start always, or from HEAD while a hand-in stands stopped.
- **Taken**: HEAD, in `code_turned_back`, one reading for the hand-in and `make builder-checks`.
- **Rejected**: the recorded start: a stopped hand-in has moved the tree onto `staging`, whose own code then read as the builder's. The
  task's line asks for its merge base with HEAD; the task's plan section found that to be the old start itself, and the fault (D1).
- **Reopens**: a light tree refused for code it did not change.

## A guard's suite runs on the kept guard (2026-12-21, 500 T09, 500 T18)

- **Weighed**: `make guard-messages` skipped in a light tree, or its suite run on develop's kept guard.
- **Taken**: the kept guard, the GM's ruling (500 T18), in `nothing_compiles_there`.
- **Rejected**: the suite as it stood, which found no guard, failed 119 of 128 cases and started a build there; and skipping it (500 T09),
  which only noticed the case.
- **Reopens**: a light tree's suite judges a guard whose code the tree changed.

## A document is told by its place, not its name (2026-12-23, 497 T73, 500 T35; the baseline's rows 2026-12-19, 490 T95)

- **Weighed**: a list of the data files that count as documents, against every data file under `docs/` or `specs/`; and whether
  `docs/settings/` is among them, the citation baseline's pruned rows with it.
- **Taken**: the place, in `code_turned_back`, `docs/settings/` left out (500 T35) but for the pruned rows (490 T95), for the reasons
  `why.md` gives.
- **Rejected**: the pruned rows read as code: one conversion's two saved scripts and one pruned row had five crates' checks run past 10
  minutes for a change of comments (490 T95).
- **Rejected**: the list. A light task of documents alone was turned back on four records its own closing steps had written (497 T73), and
  each new record was code until a builder met it (500 T35's plan section).
- **Reopens**: a crate compiles in a file of `docs/` or `specs/`.

## An ident of its own (2026-12-25, 528 T49)

- **Weighed**: `MEASURED_MAX_BUILDERS`, `BUILDER_TREES_FROM_POOL`, `WHO_MAY_WRITE_WHERE`, or an ident for what a light tree may do.
- **Rejected**: `MEASURED_MAX_BUILDERS`: it says how many light builders there are and which tasks are theirs; another count would not
  mean weighing again what their trees may do.
- **Rejected**: `BUILDER_TREES_FROM_POOL`: it says how a tree is made, handed out and dropped, for a light tree as for any.
- **Rejected**: `WHO_MAY_WRITE_WHERE`: its guard carries the refusal, but it holds a builder to its tree, whatever it runs there.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T06-18-00Z/` - 19 of 502 tasks handed a light tree turned back; 26 builds refused there, 12 of them a
    path through the folder `rustc` read as the compiler (filed as 527 T72).
- **Reopens**: a rule of what a light tree may run or hand in found in the code that this card does not hold.

## A deletion with a stated reason is taken (2026-12-25, S1513)

- **Weighed**: every deletion of code left to the Rust builders; deletions of files, settings and scripts taken but none in Rust code, as
  the task was first filed; or any deletion with a reason to think it safe.
  490 T95, 497 T73 and 500 T35 had each let one more kind of file in, by where it stands or whether its lines are comments; none asked
  whether a change is safe unbuilt, the question here.
- **Taken**: the last, the GM's ruling (S1513's file), in `code_turned_back`: a `Deletion safe:` line in the message, a search by the hand-in
  for each file gone, promotion the test, and each such change ejected counted.
- **Rejected**: Rust deletions left out, for fear that a red batch holds promotion up: the GM wanted them where there is a reason.
- **Rejected**: a deletion without a reason held for its builder to add one: the ruling sends it to a builder that compiles, and
  `make builder-checks` names the line beforehand.
- **Reopens**: over 5 of the last 50 such deletions ejected (a GUESS).

## A page and a saved output are documents too (2026-12-25, S1769)

- **Weighed**: the make-targets page alone let through, by its name or as what `make docs` writes; or every `.html` under `docs/` or
  `specs/`, and with it the other text no crate compiles in that is saved there: `.out`, `.err`, `.patch` and `.diff`.
- **Taken**: the second, in `code_turned_back`. Deleting a make target rewrites the page's count of targets, so the page read as code
  rewritten: 503 T105's deletion, turned back 2026-12-25, met it.
- **Rejected**: the page by its name, for the reason a list of names was rejected before (500 T35).
- **Reopens**: a crate compiles in a file of `docs/` or `specs/`.

## The report's step frees the tree, for a repair too (2026-12-25, S1785)

- **Weighed**: a light builder told which words its STATE must hold, or its step taken whatever STATE says.
- **Rejected**: the words told: S1783 went back to a light tree on a STATE of its own words, and the step alone says all that is needed.
- **Weighed**: the tree freed by a release the builder names as a second step, or by the step itself.
- **Rejected**: the second step: it refuses a tree that holds work, and one more line is one more to forget.
- **Taken**: `code_turned_back` and `COORDINATOR_KEPT_AWAKE.runner_takes_step`, at each end of a light builder: a task's, a repair's, a fix-up's.
- **Measurements**: of the 9 tasks whose reports named the step, 8 had their light tree released by hand; read 2026-12-25 from the
  reports and the pool log's `hand-release` lines. Repair r724 woke the session while its light tree held off every later brief.
- **Reopens**: a `hand-release` of a light tree after its task's `light-back` line.

## Research data moved unchanged is taken (2026-12-25, S1809)

- **Weighed**: a brief that sends a task moving data to a Rust builder; every data file moved unchanged taken, wherever it lies; or only
  an entry of the four folders of the research record that hold one file for each thing recorded.
- **Taken**: the last, in `code_turned_back`, with no reason asked. The search for a file that is gone is made by folder past 16 files (a
  GUESS), and not at all where the change adds code, which settles it.
- **Rejected**: the brief's word: a move is seldom known from a task's title, and the Rust builder's tree compiled nothing for it either.
- **Rejected**: data anywhere: a table such as `knobs.json` is opened by its name, and a crate may compile in a file under `rust/`.
- **Rejected**: each file in the four folders: the plan review found `research/archive/gm-copies.json`, which code opens by its name and
  takes for an empty table where it is gone.
- **Measurements**: S1627 moved 8,033 files and was turned back after 40 minutes in its light tree, 2026-12-26T00:00Z to 00:39Z in the pool's
  log. One search for 200 of its paths took 21.6 s, and one for a folder they lay in 3.5 s. The
  whole question, asked again of S1627's move: 118 and 128 s with the search mended alone, 21.8 and 4.8 s once the old texts were read by id
  (`cat_blobs` in `rust/gate/crates/core/src/record/repo.rs`).
- **Reopens**: a crate compiles in an entry of the four folders, code opens one by its name, or a move taken so is ejected.

## The research record is a document (2026-12-26, S1779)

- **Weighed**: a further attempt after 500 T35, S1769 and S1809, not enough because the rule was too loose. A task that writes record pages
  briefed to a Rust builder; the question pages alone taken; or every data file of the research record, what stands with a page included.
- **Taken**: the last, in `code_turned_back`: a page, a source, a glossary term, a table or a log, written or changed, with no reason asked.
  `make task-add FILES=` reads the same files as documents. The checks the record owes are asked there as in any tree.
- **Rejected**: the Rust builder: the record is documentation by the GM's word, and no crate compiles a file of it in, so nothing is gained.
- **Rejected**: the pages alone: S154's 34 files held the sources and the log of source attempts beside its pages.
- **Rejected**: one gone or emptied taken so too: it is a deletion, its reason asked and the code searched for its name, since code opens
  some tables by name and takes one that is gone for an empty one (S1809).
- **Measurements**: of the 57 `light-back` lines of the pool's log on 2026-12-26, 3 are of tasks that changed record files and documents alone:
  S81, S1464 and S154, all of 2026-12-25 (the files of each line's kept commit).
- **Reopens**: a crate compiles in a file of `research/`, or a change of the record taken so is ejected.
