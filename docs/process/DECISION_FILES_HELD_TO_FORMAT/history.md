## A renamed rule and the verdicts recorded under its old name (2026-12-26, 529 T02)

- **Weighed**: a rule's rename was refused on `docs/process/claims-index.json`, which quotes each citation as it was judged. Only a claims
  round writes it, and a builder may not run one.
- **Taken**: the index is not asked for its names of rules. The citation is asked where it stands, and a changed one is owed a new verdict.
- **Rejected**: taking the rows out by hand, since that file is never written by hand; keeping the old name for a rule that says something else.
- **Reopens**: a row whose old name misled a reader after the next claims round.

## An ejected hand-in's lists written again (2026-12-26, S1951)

- **Weighed**: an eject's revert keeps the review ledger and took the lists back with the work, so a ledger file the hand-in newly made could
  name a decision whose list no longer held it. None of the 57 such reverts on `staging` that moved a list left it so; it was shown by a test.
- **Taken**: `touched_lists_alone` names that revert. It writes the touched lists in its own commit, and again in the commit of each later
  hand-in it carries back.
- **Rejected**: keeping the lists as the tip has them, as the ledger is kept: they would go on naming the code that was taken out.
- **Reopens**: `check process-idents` naming a stale list on `staging` after an eject.

## A resumed close-out follows the newest verdict (2026-12-26, S1365)

- **Weighed**: a close-out resumed with an earlier run's verdict had its next run judge the change since that run, so text a later run had read
  passed for new, and the record was refused. Of 300 later runs to 2026-12-26, 18 were given a verdict older than the newest bundle before them.
- **Taken**: `later_run_reads_change` as it stands. The close-out finds the last verdict by its bundle's time, and records that one too.
- **Rejected**: refusing a resume given an old verdict: the newest is on disk, and a stop would cost the session one more start.
- **Reopens**: a later run given a verdict older than the newest before it.

## A passage that quotes is one passage (2026-12-26, S1420)

- **Weighed**: a further attempt after 490 T51, not enough because a plain bug. `make procedure-close` split a finding's words at each joined
  quotation, one line's own included, so a line a fix wrote was refused for a phrase it quotes: 2 of 1,082 findings of third or later runs.
- **Taken**: `two_fix_rounds` as it stands. Words that stand whole in the judged run's text of the file are one passage; others are split as before.
- **Rejected**: a narrower pattern for the joint: the line alone cannot say whose quotation it is, and the judged text can.
- **Reopens**: a third run's finding on text a fix wrote put to the arbiter for a phrase inside it.

## A rule's full name made bare by the check (2026-12-27, S2221)

- **Weighed**: a first attempt at why builders run `make builder-checks` again: 182 of 2,131 runs stopped before compiling, 75 of them for a test
  naming no rule and 30 for a rule named in full in its own decision's files.
- **Taken**: `reviewed_by_another`: the full name is always mended by the same edit, so `make builder-checks` makes it. `tests_name_their_rule`
  as it stands: which rule a test asserts takes judgment, so the builders' rules now say the line to write before the first run.
- **Rejected**: the check writing the `Asserts` line too: a card names several rules, and a guessed one would be a false claim.
- **Reopens**: over 10 in 100 builder sessions still refused for a test naming no rule, 64 of 387 in that count (the bar is a GUESS).
- **Measurements**: the runs that stopped, by what refused.
  - `measurements/2026-12-27/s2221-check-reds/` - the counts, and the script that takes them again.

## A hand-in's lists written by the build that holds its work (2026-12-27, S1852)

- **Weighed**: a further attempt after 503 T110, which had a hand-in take the tree's own build where current. Not enough, because a plain bug:
  the hand-in puts the work onto `staging`, which gives files new times, and the launcher then passed that build over for a kept one
  without the work. T110's own commit lost 55 rows so, and 41 lists were stale.
- **Taken**: `touched_lists_alone` as it stands. The hand-in knows the build by what its sources held, not by their times.
- **Rejected**: compiling at the hand-in, which the GM ruled out, and refusing one with no such build, which would cost every change of the
  checks a compile, though few touch what a list holds; the hand-in says it, with the command that mends a list.
- **Reopens**: a stale list left by a hand-in that said the tree's own build wrote it.

## A test may name another decision's rule (2026-12-28, S2309)

- **Weighed**: a further attempt after S2221, whose line in the builders' rules left 33 of 113 sessions refused in the four hours after it. Not
  enough, because a plain bug: the check asked a test for a rule of every decision its code cites, where the rule asks for the one it tests.
- **Taken**: `tests_name_their_rule` counts a rule of any decision that its card names. The baseline fell from 660 tests to 122 by it.
- **Rejected**: standing tests passed whatever they name: a new citation would then never have them read.
- **Rejected**: a baseline row or an `untested_by_design` entry written by the check: the first grows what only shrinks, the second gives a
  reason nobody weighed.
- **Reopens**: a rule's behavior found tested and unstated under another decision's rule; or over 10 in 100 builder sessions still refused for a
  test naming no rule (the bar is a GUESS).
- **Measurements**: the tests refused, by which decision's rule they name.
  - `measurements/2026-12-28/s2309-test-reds/` - 98 of 141 older tests refused in Rust files named another decision's rule alone.

## Stating a rule in a test makes no citing code of its file (2026-12-28, S2312)

- **Weighed**: a further attempt after S2221 and S2309, not enough because of a plain bug: the check took every file naming a rule for code
  citing the decision, so one test's `Asserts` line made each test beside it owe a rule. That alone stopped 19 of the 37 runs of `make
  builder-checks` refused in four hours for a test naming no rule.
- **Taken**: `tests_name_their_rule` asks the tests of code that cites the decision, or names its rule on any other line.
- **Rejected**: a guard that says the line as a test with no `Asserts` is written: it reaches 10 of 38 refused runs and spares 7, some 8
  minutes in four hours of 113 sessions, for one more guard to keep. Two in three writes of a test name a rule unasked.
- **Rejected**: the some 190 entries of `untested_by_design` that only this bug asked for refused as naming no test: a tree handed out
  before this still writes such an entry, and would then turn `staging` red.
- **Reopens**: a rule's behavior found tested and unstated in a file that states another test's rule; or over 10 in 100 builder sessions
  still refused for a test naming no rule (the bar is a GUESS).
- **Measurements**: which tests were refused, and what made them owe a rule.
  - `measurements/2026-12-28/s2312-stops/` - 19 of 37 refused runs asked only tests that no code citing the decision reaches, by the
    citations of a39e8270fc.

## A hand-in assembles the lists its work can move (2026-12-28, S2298)

- **Weighed**: a further attempt after S166's repair r719, not enough because its premise did not hold: it skipped the lists where `staging`'s move since the
  builder's green shares no decision with the work. That was so in 1 of 60 hand-ins, since a base stands 68 to 1,075 files behind and
  its move touches 71 to 224 decisions, so the question was asked each time and spared nothing.
- **Weighed**: what `write:lists` spends: 7.4 processor seconds a hand-in, 10 watched from outside. The largest part was a whole reading of
  the tree, 4 to 11 s, asked where the work changed any source of the two crates that hold the lists' writer. 10 of 60 hand-ins did,
  and 2 of those changed the writer.
- **Taken**: `touched_lists_alone` as it stands. A hand-in's first write asks no such question; a carry still does, its move being small. The
  whole reading is asked for the writer's own sources alone, a list that a test holds. A directory that a decision names counts only where
  the change made or emptied it, and the untracked files are listed once a step. Each step's line holds `cpu`, its processor seconds.
- **Rejected**: keeping the lists one decision at a time: a work touched 25 decisions and shared 23 of them with the move, at the middle of the 60.
- **Rejected**: `claims rekey` asked less often: 40 of 1,176 hand-ins were asked it, at about 1.2 processor seconds each.
- **Reopens**: a stale list left by a hand-in whose work changed a source that the test does not know the writer reads.

## The entries only a fault had asked for taken out (2026-12-28, S2322)

- **Weighed**: a first attempt at what S2312 left aside: 193 of 2,208 entries of `untested_by_design`, in 61 decisions, that no code citing
  the decision calls for. S2312 kept them while trees handed out before it still wrote such entries; on 2026-12-28 none was held.
- **Taken**: `tests_name_their_rule` as it stands; the 193 are out, and the check asks for none of them. It still passes
  such an entry in silence, so one written again is not named: S2353 is to refuse it.
- **Reopens**: over 10 such entries found again (the bar is a GUESS).
- **Measurements**: which entries no citing code calls for.
  - `measurements/2026-12-28/s2322-unasked/` - 193 of 2,208 entries before, 0 of 2,015 after.

## An entry nothing asks for is refused (2026-12-28, S2353)

- **Weighed**: a further attempt after S2322, which took out 193 such entries. Not enough, because nothing enforced the rule: the check
  counted an entry as used where it covered any test found, one that owes no rule too, so they could come back in silence.
- **Taken**: `tests_name_their_rule` refuses an entry of `untested_by_design` whose tests all stand in files that only state the decision's
  rule, as it refuses one that names no test. S2312 had left it for the trees handed out before it, which wrote such entries; none is held now.
  Tried on 2026-12-28 by the new check: the 193 put back were all refused, and none of the 2,017 entries that stand.
- **Rejected**: the check taking the entry out itself: a citation dropped by mistake makes an entry look unasked, and the refusal shows it.
- **Reopens**: `staging` or a promotion turned red by such an entry that no builder's own check had named.

## Task ids in parentheses cut from why.md by the check (2026-12-28, S2312a)

- **Weighed**: a further attempt after S2221, S2309, S2312 and S2700 at the runs of `make builder-checks` stopped before a compile, not enough
  because each took away another cause: 119 runs were stopped in the eleven hours after S2312, 14 of them for a task id in a `why.md`.
- **Taken**: `reviewed_by_another`: parentheses holding ids alone are always mended by the same cut, so `make builder-checks` makes it, as it
  writes a rule bare. It would have reached 7 of the 14.
- **Rejected**: an id inside a sentence cut too: the sentence must then be written anew. Standing tests asked for no rule once their code gains
  a citation: of 143 so asked one came to name a rule, but the whole check knows no base to tell a standing test by (S2736 weighs it).
- **Reopens**: a `why.md` whose sentence the cut left wrong.
- **Measurements**: what stopped the runs, how the ids stood, and what became of the tests.
  - `measurements/2026-12-28/s2312a-stops/` - 14 of 119 stopped runs for a task id, none for a stale `refs.json`.

## Only a test added or edited is asked for a rule (2026-12-28, S2736)

- **Weighed**: a further attempt after S2221, S2309 and S2312 at the runs of `make builder-checks` refused for a test naming no rule. Not
  enough, because the rule was too wide: it asked every test of code that gains a citation, whoever wrote it. Of 143 older tests so
  refused, one came to name a rule of the decision, 39 were listed and 103 owed none once the citation went elsewhere.
- **Taken**: `tests_name_their_rule` asks the tests a change adds or edits, told from the base by name and code. The check of the whole
  tree has no base and asks none, so the baseline, 122 tests in 9 rows, is gone.
- **Rejected**: the whole check given a base, a landing's: it would ask again what each builder's own check has asked.
- **Rejected**: the some 2,000 entries of `untested_by_design` taken out: each still covers its test when someone edits it, and says why.
- **Rejected**: a reworded comment counted as an edit: it changes nothing the test asserts.
- **Reopens**: a behavior found tested, stated on no card, whose test stood when its code came to cite the decision; or tests on
  `staging` naming no rule that no builder's check had asked, a merge's say.
- **Measurements**: how many of those older tests had been edited.
  - `measurements/2026-12-28/s2736-stood/` - at least 124 of 143 stood unedited.
