<!-- Part 4 of specs/483-process-ident-format/plan.md, its head's oldest decisions, whole and in order (477 T384); plan.md lists every part -->

**D17 - process-format's new ground and stopping rule (US8 scenario 6, FR-033; T31).** The pilot's four bundles,
in order, are `/diagram/.git/l7r-process-format/` `20261212T052330Z`, `20261212T053751Z`, `20261212T055225Z` and
`20261212T060047Z`; `20261211T121357Z` is not the pilot's (the session's word, 2026-12-12). Their verdicts (13, 16, 5 and 10
findings, 44 in all, observed 2026-12-12, method: one finding per BROKEN entry of each verdict file, an entry being each BROKEN
line and each numbered item under one - run 2's one `no_duplication` line holds items 1 to 10, its eleventh marked "counted
with 4" and counted as part of item 4; run 1's header says 12, its entries are 13)
were never ledger rows; they stand in
`/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/process-format-verdict-1.md` to `-4.md`. T31's
builder first copies each verdict into `docs/process/DECISION_FILES_HELD_TO_FORMAT/measurements/2026-12-12/483-t31/` (`verdict-1.md` to `verdict-4.md`),
beside `findings.tsv` and `summary.md`, and reads each finding there. Each finding is classed by a fixed-string search of its quoted words in each earlier bundle: found in the same file of an earlier bundle, old
text an earlier run saw; that file in an earlier bundle but the words not, text a fix introduced; the file in no earlier bundle,
a file new to the bundle; the words overlapping an earlier finding that a fix answered, a finer reading of a fixed finding,
which is judged by hand. Where two classes fit, the first in that order is taken (the plan's choice); every finding's row
carries its quoted words, as all 44 quote some (observed 2026-12-12, method: each entry of the four verdict files read whole). The rows (run, finding, file, class, words) and a count of each class a run are saved
as `docs/process/DECISION_FILES_HELD_TO_FORMAT/measurements/2026-12-12/483-t31/findings.tsv` and `summary.md`; these two and the four verdict files are
each named by the entry the task's "Decided by a measurement?" writes. The stopping rule is written from those counts as a section of process-format.md and a line of the agent's
contract, each of its numbers a GUESS against them; T31's example (at most two fix rounds an ident, a third run's findings on
text earlier runs saw going to the round arbiter, `make arbiter-ask`) is weighed first.

