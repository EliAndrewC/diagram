# Citation trial 3 of 5: COORDINATOR_KEPT_AWAKE (485 T39, 2026-12-15)

<!-- PROCESS: NONE -->

The third citation trial, under the procedure as trials 1-2 amended it (485 T32, T37, T38). Read from the builder's report
(`.git/l7r-reports/485-T39.md`), the close-out's agent replies and the tree.

## Minutes

| part | wall clock | how measured |
|---|---|---|
| the builder: sites listed, cited, refs regenerated, checks | about 18 min (09:43Z to 10:01Z) | its report |
| the close-out's checks: process-format x3, the quiz (written, run, control, rerun), process-drift, two arbiter asks | about 40 min | the session's dispatch and reply times |
| the stale decision's RE-CONVERSION, apart from the trial (the arbiter, ask:cka-format-run3): fix round 1 (T42's work), fix round 2, the ruled edit | about 8 + 7 + 11 min of builder time, 10:14Z to 10:54Z | the fix builders' replies |

## Tokens

| dispatch | tokens |
|---|---|
| the builder (runner `claude -p`) | not measured (the runner's log prints no total) |
| process-format runs 1, 2, 3 | 119.6k, 145.2k, 158.3k |
| re-conversion: fix rounds 1, 2 and the ruled edit | 156.6k, 150.8k, 174.3k |
| process-drift on the 49 citations | 104.3k |
| quiz: writer, reader, no-history control, grader; rerun reader and grader | 101.2k, 26.0k, 27.2k, 23.3k; 27.7k, 22.5k |
| round arbiter (ask:cka-format-run3) | 42.3k |
| total | about 1,280k, of it about 480k the re-conversion |

## Sites

- Found: 33; cited 32 at rule level and 1 at ident level; 49 citations after the re-conversion (two new rules cited).
- Left uncited: 1, `.claude/settings.json`'s SessionStart and Stop entries (a .json file has no comment form; the code they run,
  `autostart.rs`, is cited).
- Missed: none found. process-drift, run on the trial's own citations for the first time (485 T28), ruled 48 IN-STEP and 1
  MISLABELED (`waiter.rs` cited this decision for NO_POLLING's behavior; the citation dropped).

## Duplicates

1 (2 sites).

## The close-out

process-format found 33, then 32, then 20 BROKEN. The decision had drifted from its code: its card said "code still to come"
for the watchdog and the waiter, landed weeks before, and about a dozen tasks had changed its rules with no history entry.
Fix round 1 re-converted it (485 T42's work: card 2,262 to 1,498 bytes, 14 history entries); each later run read deeper
into the decision's tests. The quiz: first run FAIL (the reader confidently wrong on the reopen triggers, scattered across
entries); after fix round 2 gathered them, PASS (8 right, 2 cannot tell - one because the quiz bundle omits ident.json,
485 T45). The no-history control settled 5 of 10 against the reader's 10: the history carries what the card does not.

## Procedure changes

Filed by the builder: 485 T44 (the opening check let a citation task through with no passing process-format verdict on its
ident). Found in the close-out: 485 T45 (the quiz bundle omits ident.json).

## For the GM's review

The citation step stays cheap (18 min). This decision cost most of its close-out in re-conversion, because its text was
stale against the code: the citation trial is what found that. A decision should pass process-format (and match its code)
BEFORE its citations are written - 485 T32 (b) and T44 - so a trial's figures measure citing, not re-converting.
