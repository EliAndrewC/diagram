## Map decisions in a category of their own (2026-12-22, 503 request.md; 503 FR-019)

- **Weighed**: whether how maps are drawn is a process decision at all, or a third kind beside the tooling's decisions and the facts of the
  setting; and how such a decision is told from the rest: a prefix on its name, or a field in its `ident.json`.
- **Rejected**: a third kind, the session's proposal: the GM ruled that process decisions cover both sorts.
- **Rejected**: a prefix on the name: it would have to be put on decisions already cited everywhere (503's plan).
- **Taken**: `about_maps_marked`, `unmarked_is_tooling` and `marked_stay_behind`. The category and its purpose are the GM's; the field is
  the plan's choice. Answers RN-221 with `about_maps_marked`. Answers RN-221 with `marked_stay_behind`.
- **Reopens**: the move of the tooling begun, when the mark is first used. Set here, no source giving a trigger.

## An ident of its own (2026-12-25, 528 T86)

- **Weighed**: which decision owns the mark, until now a paragraph of `docs/process/process-idents.md`: `CONCERN_NEEDS_OWN_IDENT`,
  `CONCERN_FITS_EXISTING_IDENT`, `DECISION_FILES_HELD_TO_FORMAT`, `MAPS_DRAWN_TRUE_SIZE`, or an ident of its own.
- **Rejected**: `CONCERN_NEEDS_OWN_IDENT` and `CONCERN_FITS_EXISTING_IDENT`: they say which decision takes a concern, and the mark says
  which side a decision is on once it stands; either could change with the other as it is.
- **Rejected**: `DECISION_FILES_HELD_TO_FORMAT`: it says how a decision's files are written and reviewed. The mark sorts decisions for the
  move of the tooling, and would go with that plan while the format stood.
- **Rejected**: `MAPS_DRAWN_TRUE_SIZE`, the first decision marked: it settles how maps are drawn, and carries the mark as the others do.
- **Taken**: this ident, itself unmarked by `unmarked_is_tooling`. No behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-29-31Z/` - of 180 decisions 23 carry the mark and 157 do not, none with another value; 3 unmarked
    ones name a map in their summary, and each is about a check or a review.
- **Reopens**: a decision found on the wrong side.

## The mark is read, and covers the research record and the checks (2026-12-28, F532.T01)

- **Weighed**: a further attempt after 477 T651 and 503 T28 and T44, not enough because nothing enforced the rule: T651 sorted the crates and checks once,
  by hand, and the mark of 503 was read by no tool. The first count of F532 then listed the map project's decisions again, in
  `.settings/split/sides.json`, and the two disagreed on 26 of 297: `DOORS_SHOW_THE_WAY_IN`, marked and not listed, and 25 listed and not
  marked, about the research record or the checks of maps. T01's plan review found it. Nine more both had missed, found by reading the
  titles of all 207 left unmarked and the cards that name maps or the record: `HEADLESS_SESSION_RESUMED`, about the runner of the research page
  sessions; `PORT_DEFERRED_REVIEWS_RECORDED`, `REVIEWED_TREE_FROZEN`, `REVIEW_ONE_UNIT_PER_DISPATCH` and `REVIEW_ON_GREEN_GATE`, whose reviews
  are all of maps and sheets; `TEST_COST_EARNED`, on when a test draws a map; and three retired with the Python map engine,
  `PERF_AB_QUICK_FIRST`, `PERF_BOOKENDS_REQUIRED` and `PYTHON_TYPECHECK_ONE_SHOT`.
- **Rejected**: both records kept, with a check that they agree: two places to set for each new decision, and nothing the second one adds.
- **Rejected**: the list alone and the marks taken out: whoever writes a decision has its `ident.json` open, not that list.
- **Rejected**: the research record's decisions left unmarked, as tooling: the proposal the GM approved that day keeps the research tools with
  the maps, "since they serve the research record".
- **Taken**: `mark_alone_places`; and `about_maps_marked` and `unmarked_is_tooling` reworded, so that a decision about the record, or about checking
  maps, is marked by its main use. The 34 are marked: 98 of 297. Left unmarked, since their rules hold for any work though their
  examples are maps or the record: `DEFECT_IS_WRONG_OUTCOME`, `NO_KNOWN_REGRESSION_LANDS`, `CHEAPER_CHECK_PROVED`, `LARGE_FILE_EDITED_BY_TOOL`,
  `TIME_THE_GOAL_COUNT_THE_GATE`, `SETTING_CHANGED_WITHOUT_TASK`, `GM_SOURCE_BLOCKS_UNEDITABLE` and `PAID_CI_RUN_CONDITIONS`; and
  `CLAIMS_REFUSAL_ROUTED_EARLY`, on when a landing is stopped or waits, whatever the claims are of.
- **Measurements**: of the 25, 19 have files that cite them, and for 13 of those more than half of the citing files are the map project's; the other
  six and the six cited by none were judged by their cards. By `refs.json` against `make split-count LIST="map project"`, 2026-12-28.
- **Reopens**: a decision found on the wrong side, or one of use to both projects.

## The decisions counted by their marks (2026-12-28, F532.T02)

- **Weighed**: a further attempt after 477 T651, 503 T28 and T44, and F532.T01, not enough because nothing enforced the rule until T01 had
  `make split-count` read the mark; T01 then counted files alone, so the command did not say how many decisions go to each side.
- **Rejected**: the decisions sided by the files that cite them, as plan D3 of F532 first had it: a second answer beside the mark.
- **Taken**: `mark_alone_places` as it stands. The command prints a table of the decisions, each by its mark. It sides the open tasks too, by
  F532's plan D3, which no rule here covers.
- **Measurements**: 199 decisions the factory's and 98 the map project's, 297 in all, by `make split-count`, 2026-12-28.
- **Reopens**: a decision found on the wrong side, or one of use to both projects.

## The ties read by the side of each decision (2026-12-28, F532.T03)

- **Weighed**: a further attempt after 477 T651, 503 T28 and T44, F532.T01 and F532.T02, not enough because nothing enforced the rule
  until T01, and T01 and T02 say which side a decision is on but not what still ties the two sides, so nobody could tell how far off the move is.
- **Rejected**: every decision of the map project that names the factory's tools counted as holding the factory's rules: a program cannot tell a
  guide that says to run a command from a rule of the factory. They are candidates, which a session marks in `.settings/split/by-hand.json`.
- **Taken**: `mark_alone_places` as it stands. An unmarked decision's files are read for the map project's names, a marked one's for the factory's.
- **Measurements**: 75,424 ties in the factory's files, 50,925 of them in records of work done, and 7,744 names in the 1,402 candidate files, by
  `make split-count`, 2026-12-28. Of 50 ties in code drawn at random and read, none was false and one doubtful.
- **Reopens**: a word of `.settings/split/words.json` found to mean something else, or a tie found by hand that the count passed over.

## The code built on a module of the other side (2026-12-28, F532.T07)

- **Weighed**: a further attempt after F532.T03, whose `Reopens` case came true: a tie found by hand that the count passed over. A plain bug:
  T03 read a `Cargo.toml` alone, and the map project's modules inside the factory's own crates stand in none.
- **Rejected**: a match on the last names of each path: `cohort` is a module of the map project in one crate and of the factory in another, and
  a re-export hides the crate it comes from.
- **Taken**: `mark_alone_places` as it stands. `make split-count` follows each path in the Rust code to the file that defines what it names, and
  lists a file marked `held` that names nothing of the factory's.
- **Measurements**: factory code built on the map project's, outside tests: 28 lines before, 112 after, 84 of them Rust code in 35 files built on 28 modules, by
  `make split-count TIES=dependencies`, 2026-12-28; the marked files listed went from 43 to 48.
- **Reopens**: a module of the other side used by code and not listed, found by hand.

## A new tie of the factory's code to the map project refused (2026-12-28, F532.T06)

- **Weighed**: a first attempt: no step refused such a tie before. Of the like, `check make-lists` (S862) was adopted for lists its builder alone can fill at once.
- **Weighed**: which decision owns the refusal: this one, `BUILDER_STEP_WEIGHED`, or an ident of its own.
- **Rejected**: `BUILDER_STEP_WEIGHED`: it says how a step's worth is judged, whatever the step refuses. The step has its row there, by `row_judged`.
- **Rejected**: an ident of its own: the mark and the refusal both serve the move of the tooling, so dropping the move would weigh both again.
- **Taken**: `new_tie_refused`, here, weighed together with `marked_stay_behind`: `check split-ties`, asked only where a file of code changed. 171 ties
  came in a day with nothing to refuse them. It has no escape: a wrong side or word is put right in `.settings/split/`.
- **Taken**: a tie that a removed line held lets one of its name stand on an added line, wherever in the factory's files, so that a line may move, be edited or be wrapped anew.
- **Taken**: what lands past the step is filed by the four-hourly look as one task, first in the queue, each tie with its commit.
- **Rejected**: the check at `make quick` or at the push: no builder runs the one, and the other's checks are off. At promotion: one name would turn back a batch.
- **Taken**: `glossary` added to `.settings/split/words.json`: 8 of the 37 new ties found by a search apart from the check said it, and the check passed them.
- **Measurements**: `docs/process/BUILDER_STEP_WEIGHED/measurements/2026-12-28/f532-split-ties/`, beside the step's row. Over that day it caught 29 of 37, and stopped wrongly 8 of 1805 sound files.
- **Reopens**: over 5 new ties at a look, or the step above 0.5 s a run in a day's log.

## A made-up name is no tie to the map project (2026-12-28, F532.T08)

- **Weighed**: a further attempt after F532.T06, not enough because of a plain bug: 16 of the 171 ties its own count told were none. The cause: a name was judged by its form. A
  pattern with a `*` fits any name of that form, and a bare name took the side of whichever file here has it.
- **Taken**: what a pattern with a `*` places counts only where the tree has something of that name, in any folder, so that a feature that closed is still told.
- **Taken**: git's own files and six more names that tests make up or any program writes stand under `not files`. Such a name after a folder of the map project is a tie still.
- **Rejected**: a bare name passed wherever only work records bear it: real ties went with it.
- **Rejected**: tests left out of the check: a test that names the maps ties the factory as code does.
- **Measurements**: `measurements/2026-12-28/f532-made-up-names/results.md`: 16 of 16 gone, 9 real ties told that were hidden.
- **Reopens**: a report that a made-up name was refused, over 2 at a look.

## One crate's ties taken out, as a trial (2026-12-28, F532.T09)

- **Weighed**: a further attempt after F532.T04, not enough because a question was missing: whether the decisions a module cites are marked as the maps'. T04 placed the crate
  `review_owed` as the factory's whole, but for `glyph.rs`, and the 50 files it drew held none of it. The cause: a crate was placed by its name.
- **Taken**: `marked_stay_behind` for code: `owed`, `prereq`, `snapshot`, `glyph` and `readings` are on the map project's side, all five decisions they cite for it being marked. The hourly checkpoint, left with
  the factory, is a crate of its own and asks the project what it owes by a command named in `.settings/project.toml`.
- **Rejected**: the names in the tests changed by a program: 98 of 191 tests failed, since the names are what the code compares with.
- **Rejected**: the names of the reviews moved to settings and all the code kept as the factory's: it reads hamlets, compounds and the engines' drawing code, which no setting can name for another project.
- **Measurements**: `measurements/2026-12-28/f532-one-crate-trial/results.md`: 14,488 ties before, 13,335 after.
- **Reopens**: factory code found on the map project's side, or a refusal that the command of `reviews-owed` failed.

## The other crates' map modules placed on the maps' side (2026-12-28, F532.T11)

- **Weighed**: a further attempt after F532.T09, not enough because it read one crate and left the rest to this task. The cause: a crate was placed by its name, so what a module in it is for was not asked.
- **Taken**: `marked_stay_behind` for code, unchanged: 35 modules, 16 suites and scripts, in `.settings/split/sides.json`, by main use, the marks of the decisions a module cites read first and its callers where they left doubt. Modules under 3 ties with no marked decision were gone through by name alone.
- **Taken**: three modules with a part of the factory's go whole to the maps' side, that part marked `held`, so that it is counted until it is moved.
- **Rejected**: placement by the marks alone: `phase_source_hooks` cites no decision and serves the engine's stages only, and `core`'s `build.rs` cites a marked one alone and serves the lane too.
- **Rejected**: the modules moved to crates of their own now: that waits for the list by which a project hands over its guards and commands.
- **Measurements**: `measurements/2026-12-28/f532-other-crates/results.md`: 13,334 ties before, 11,819 after.
- **Reopens**: a module on the maps' side found to serve the factory with no `held` mark, or one of the maps' found among the factory's.

## Ten items on the maps' side split by what is general (2026-12-28, F532.T16)

- **Weighed**: a first attempt at these ten; F532.T06 stops new ties and moves none. For the agents: a pointer to the general rule's page, a copy
  written from it, or the sentence left. For the decisions: the general rules copied, or moved.
- **Rejected**: a pointer: an agent starts without the project's guides, and two of the seven are told not to read the repository.
- **Rejected**: a finder of agent files by their markers, in place of `make agent-sync`'s table: that table stands on the maps' side already, so a
  row there for one of the maps' agents is no tie.
- **Rejected**: the rules copied: two cards that say one rule come to disagree.
- **Taken**: `marked_stay_behind`, unchanged: the agents carry copies of `docs/instructions/agents/`; the general rules went to
  `TESTS_DECIDE_ON_VALUES`, `HELD_CODE_LEFT_UNCHECKED` and `FILING_REPLAYED_NEVER_MERGED`, whose histories say why each.
- **Reopens**: a general rule found in one of the ten.

## The guides that every session reads, each split in two (2026-12-28, F532.T15)

- **Weighed**: a first attempt at the guides; F532.T04 marked seven of them as holding the factory's rules and left them so.
- **Taken**: `marked_stay_behind` for guides: what holds for any project went to `any-session.md`, `main-session.md` and `any-code.md` in `docs/instructions/`, and to
  `docs/process/work-habits.md`. The root `CLAUDE.md` and `map-data/CLAUDE.md` import the first three, so what they load is what they loaded before.
- **Taken**: two pages for a session, not one, since a headless page session needs the first alone. Its runner puts that page in its
  system prompt, before its own rules.
- **Taken**: the habits keep the numbers they had, so that a pointer to one still finds it.
- **Rejected**: a page session told to read the page itself: one that did not would work without rules it always had, and no guard stands behind some of them.
- **Rejected**: a rule that a card holds already written out again: coverage and the freeze of a page under check are pointed to.
- **Reopens**: a session found to have worked without a rule that moved.

## The claims of process decisions in a crate of the factory's (2026-12-28, F532.T14)

- **Weighed**: a further attempt after F532.T03, F532.T04, F532.T08 and F532.T09, not enough because they placed crates whole, freed one, and listed names that both kinds of claim bear: the crate `claims` read both process decisions and the research record,
  so four checks of the factory were built on the map project's code. The cause: a crate was placed whole, though two groups of users each took one half.
- **Taken**: `marked_stay_behind` for code: `process_claims` holds the claims of process decisions and what both kinds share, and `claims`, the map project's, is built on it.
- **Taken**: a process row keeps no digest of its pages beside them: it said the same twice, under the research record's name.
- **Taken**: `claims bundle`, `check`, `index`, `owed`, `triage` and `triaged` out of `.settings/split/words.json`: they are the names of the factory's own commands too, so they tie nothing. The record's
  folders, `claims gate` and `impl drift` still tell a tie.
- **Rejected**: the shared helpers copied into both crates: two readers of a Rust file's items could come to disagree.
- **Rejected**: `saving_outweighs_cut` as the ground: this cut is made for the move of the tooling, whatever it saves in compiling.
- **Reopens**: a factory crate found built on `claims` for something that is not about the research record.

## The project's names read from its settings (2026-12-28, F532.T10)

- **Weighed**: a further attempt after F532.T09, not enough because other: it moved map code to the maps' side, which leaves the names in code that is truly the factory's. F532.T06 told a builder to read a
  name from the project's settings, and no reader stood there. The cause: the tools were written for one project and had no place to ask for its names.
- **Taken**: `.settings/project/names.toml` and one reader, `rust/guard/shared/project`, asked by key when a command runs, in the repository it works in and no other. `rust/guard/shared/text` is the
  first caller: 67 ties before, 0 after (`make split-count`).
- **Taken**: a file broken or missing is said, as `MISSING_SETTINGS_RECORD_SAID` tells, and the names of the tree's checkout or its coordinator are read.
- **Rejected**: the names compiled in from the file: one build of the tools must serve several projects.
- **Rejected**: a default in the code where a key is missing: it would be the map project's name again.
- **Reopens**: a guard or a command that lost a path the file names, or a key that only the maps could mean.

## What takes it that there is one project is counted (2026-12-28, F532.T12)

- **Weighed**: a first attempt. The nearest is F532.T03, which counted ties between the two sides and nothing that assumes a single project.
- **Weighed**: which decision owns the count: this one, whose command it is, or an ident of its own.
- **Rejected**: an ident of its own: the count reads the same files by the same command and is dropped with the ties once stage 3 is done.
- **Taken**: `one_project_counted`, by the form of what is written, in code and not in comments. The branches stand in `.settings/split/branches.json`.
- **Rejected**: the branches in `words.json`: an installed build older than the change refused the file, and with it every tree's check.
- **Rejected**: a new place refused at `make builder-checks`: every id counts as bare until a form with a project is settled.
- **Measurements**: `specs/*/features/532-factory-own-project/one-project-estimate.md`. Of 193 lines that a search apart from the program found with the path or the two branches' refs,
  it told 192, and the last after a mend; of 37 lines where a branch's name is only a table's key it told none.
- **Reopens**: a place of one of the five sorts found by hand and not listed, or over 2 of 40 listed that are none.
