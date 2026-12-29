## A suite started as a file from a builder's shell (2026-12-29, S2850)

- **Weighed**: a further attempt after S2160, not enough because nothing enforced the rule: it said a suite is never run as a file, and
  builders ran them so, 14 times in three days of the eight suites below. The coordinator's guards say nothing in a builder's session, so
  the suites went red: `test-coordinator-hooks.sh` on 76 checks, `test-escalation-hooks.sh` on 87. A refusal of a run as a file, or
  a run as a file that reads the same.
- **Taken**: `escape_spares_its_test`, reworded: `tests/hooks/main-session.sh` clears what the runner clears, sourced by the eight suites
  seen red and by `test-guard-log.sh`. `test-parts.2.sh` fails where one list holds a name the other lacks.
- **Rejected**: the runner sourcing the same file, since its fixtures copy it alone. A refusal: a run as a file is the quick look at one suite.
- **Reopens**: a suite red as a file and green by `make` on the same code.

## Thirteen more commands that read a missing root as clean (2026-12-28, S2035)

- **Weighed**: a further attempt after S1260, not enough because nothing enforced the rule outside the commands it mended. Its `Reopens`
  came true: `reviews checkpoint` and `measure task-time`, which it named, and eleven more found by running the commands that take a
  `--root` on one that is not there, or by reading them. A refusal in the two alone, or in each one found.
- **Taken**: `subjects_counted`, its words unchanged: each asks `given_root` before it reads, the checks of
  `rust/gate/crates/checks/src/checks/` through one `named_root`. `pair-hooks` refuses on what `checkpoint due` prints on stdout, and
  the refusal is on stderr, so it holds no dispatch.
- **Rejected**: the refusal in the shared argument parser, in this task: S2369 holds it, and until then a new command must remember to ask.
- **Reopens**: another command found to answer a missing root as clean.

## A check that passed over the files it was meant to read (2026-12-27, S2186)

- **Weighed**: a further attempt after 162, 491 T30, 503 T66 and S1260, not enough because a plain bug: `check tool-signals` read a file
  only where it held one of two words, and a Rust check may hold the constant `USAGE_LOG_TOOL` and neither. Its test wrote the word beside
  the constant, so it passed. Two registered checks read as recording nothing, and five that no registry named went unseen. A third word
  in the list, or no list.
- **Taken**: `subjects_counted`, its words unchanged. No list says which files are worth reading, by word or by directory; a clean run says
  how many tool files and names it judged, and one that judged none is refused.
- **Rejected**: a rule of its own for the seventh way 503 T66's entry waits for: "What it says it reads is what it reads" already says it.
- **Reopens**: a tool that records its runs by a call the check does not know.

## A session's feature read by a guard's suite (2026-12-27, S2160)

- **Weighed**: a further attempt after 503 T66, not enough because the rule was too loose: it left each test to clear what silences its
  guard, and named no feature a session exports. Four suites had cleared theirs, S1176's after 7 red cases; `test-checks-hooks.sh` had
  not, and passed two dispatches it should have refused. The unset in that suite as well, or once in the runner that starts them all.
- **Taken**: `escape_spares_its_test`, reworded: `tests/hooks/hookrun.sh` clears the feature beside the escapes it cleared already, for
  every suite.
- **Rejected**: a guard that does not read the exported feature: a builder's own feature is rightly read there.
- **Reopens**: a suite red under a variable the session exports that the runner does not clear.

## A listing asked of a root that is not there (2026-12-26, S1260)

- **Weighed**: a further attempt after 162 and 491 T30, not enough because nothing enforced the rule outside the checks they mended. A
  mistyped `--root` read as a tree with nothing owed, exit 0, in seven commands; a refusal in each, or one that all of them ask.
- **Taken**: `subjects_counted`, its words unchanged: `given_root` in `rust/gate/crates/core/src/record/args.rs` refuses a root that is
  no directory before anything is read. A tree that is there and owes nothing still says so and passes.
- **Reopens**: another command found to answer a missing root as clean, past the two S2035 holds.

## Six ways a check was found blind, from the engine's guide (2026-12-26, 503 T66)

- **Weighed**: the lessons left in the engine guide, against rules of this decision or of one of their own.
- **Taken**: `declaration_asserted`, `threshold_from_world`, `several_directions`, `path_from_root`, `bad_sheets_kept` and
  `escape_spares_its_test`, here: each is a way a check judges nothing and passes, and a change to one weighs `subjects_counted` again.
- **Reopens**: a check found blind in a seventh way.

## The floors of the scans of the repository (2026-12-25, 528 T68)

- **Weighed**: where the floors belong: this decision, or one of the scans' own; and a floor above one, against failing only where a scan
  finds none. The floors stood in the code before this entry, most of them put into the scans by 491 T30 (b85462f60b); no source
  weighs them against failing at none, or gives a basis for a figure, so all are guesses.
- **Taken**: `subjects_counted`, floors and all, for the reason why.md gives there.
- **Rejected**: an ident of their own: a floor would be weighed again only with the rule that a check counts its subjects. This was
  judged as the
  entry was written; neither 528 T68's line nor its findings file says it.
- **Reopens**: a floor that refuses a tree with nothing lost from it.

## The question asked of a new check (2026-12-23, 503 T44)

- **Weighed**: in no source found: 503 T44 (4bbab36038) wrote question 9 with the map work checklist, and neither its line nor its commit
  sets asking against refusing.
- **Taken**: `new_check_questioned`, asked of map work alone.
- **Reopens**: a new check of the maps found to have judged nothing, or everything alike, whose plan section left question 9
  unanswered. Set here, no source giving a trigger.

## A check that said it read the live maps (2026-08-30, 162)

- **Weighed**: in no source found: 162's record names no alternative to having a check count what it judged. The fault came out by
  counting the test's files, after reading the test had not shown it.
- **Taken**: `subjects_counted`.
- **Reopens**: a check that may rightly find nothing to judge.

## A metric that could only confirm (2026-08-20)

- **Weighed**: the metric believed on the unknown maps, against known shapes tried first. The metric measured the turn in
  the edge a cluster of houses stands along. The engine's lessons held the case, `docs/guidance/engine/lessons/part-1.md`, until 503 T44
  (4bbab36038) took them out; the passage names no feature.
- **Weighed**: for `accepts_something`, no alternative in any source found. Its case is a filter of August 2026 on the paddy fields'
  canals, which tested the canal's upper end, always outside the field, and so refused every layout. The lessons held it too
  (`part-3.md`, "Four lessons from the scripted-hamlet experiment"), with the five searches a map and no day or feature.
- **Taken**: `known_cases_first`, and `accepts_something` for filters.
- **Reopens**: an instrument for which no known case can be made.
- **Measurements**: the first count
  - `2026-12-23T18-22-17Z`: 7 tests stand by the finished map's check, and 46 sheets among the fixtures
