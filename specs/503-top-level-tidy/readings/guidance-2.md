# The guidance sorting read, second round (T36, FR-021)

Load this file when: you correct the guidance sorting after its second reading, or move a passage by it (T44 to T46, T65, T66, T80).

**Verdict, 2026-12-23, at 50e7f6d15b: NOT CLEAN. 6 findings, on three of the four lists.** The reader did none of the sorting, neither first
reading and none of the corrections, and corrected nothing.

| list | verdict |
|---|---|
| `sorting/guidance-engine.md` (T29) | FINDINGS: 1, 2 |
| `sorting/guidance-research.md` (T32) | FINDINGS: 3, 4 |
| `sorting/guidance-buildings.md` (T30) | CLEAN |
| `sorting/guidance-programs.md` (T31) | FINDINGS: 5, 6 |

**What was read**: the 55 findings of the first round with T35's line under each; every row T35 changed (162), its source passage opened
wherever the correction turned on what the passage says; and the files a corrected answer names as holding a decision. A script compared
the four lists with the 71 source files as they stand today: every line that is not blank has a row, but for the lines added since the
sorting (below). The totals T35 gives are right: 313, 286, 305 and 250 rows. Rows no finding touched were not read against their source again.

**The first round's findings**: 54 of the 55 are answered. Finding 15 of `guidance-b-1.md` stands in part (finding 5 here).

**The one answer given in place of a correction, E4 on `lessons/part-2.md` 101: UPHELD.** The GM's sentence stands in
`specs/158-hamlet-test-cost/request.md` 31-32, "reducing the size of a test fixture settlement"; the lesson changes one word of it.

## The engine list

1. **Two decisions that are one.** `OUTPUT_JUDGED_BY_USE_NOT_BYTES` is `DEFECT_IS_WRONG_OUTCOME.difference_stands`: a change may alter an
   output's bytes so long as its tests pass and its claims hold. T42 wrote that decision after T35 had handed in. Rows: `decisions.md` 36,
   `part-3.md` 36, `part-5.md` 36 and the reason at 74. Put right: the rows join the decision that stands, and the new name goes.
2. **An answer that does not hold.** `cache.md` 82-84 (E7's correction) joins `MAP_CACHE_SERVES_NO_STALE_MAP`, held by
   `rust/gate/crates/pool/src/cache/tests.rs`. Those tests cover the reads an engine reports. A read it does not report is, as the passage says,
   invisible to the cache, so they cannot catch it. The audit the passage gives in their place, `strace`, does not run in this container
   (`PTRACE_TRACEME: Operation not permitted`, tried 2026-12-23). Put right: that rule held by a citation at `reads::note`
   (`rust/mode_a/src/reads.rs`) or a question for a new read, and the row marked: the audit cannot be run here.

## The research list

3. **Two decisions that are one.** `RESEARCH_BEFORE_GUESS.silent_takes_easier` is `MAPS_FOLLOW_RESEARCH_UNASKED.silent_record_easier`: a silent
   record gives a knob or the easier way to build. Rung 2 of the ladder, a decisive finding is implemented, is its `research_followed`. T42
   wrote it after T35. Rows: `part-1.md` 65, 67 and 69, `part-2.md` 88. Put right: those rules join the decision that stands;
   `RESEARCH_BEFORE_GUESS` keeps the search coming first, and its row says where the border is.
4. **The same.** `RESEARCH_CLAIMS_CHECKED.claim_restated` (`part-2.md` 114) is `DEFECT_IS_WRONG_OUTCOME.claim_restated`. The row points for the
   rule to `docs/process/feature-work/part-2.md`. Put right: the row joins the decision that stands.

## The programs list

5. **A rule filed as reference: what is left of finding 15.** The index says that a composition rule or rolled knob another list calls a
   decision has two rows, the rule and the type's own part. Four lines still do not name a decision they carry:

   | `building-programs/` | what it says | the decision |
   |---|---|---|
   | `part-3.md` 16 | the kitchen garden's site and its size are two knobs, a plan taking one of each | `ATTESTED_FORMS_ROLLED` (the row names three others) |
   | `part-5.md` 12 | where a capital magistrate's staff live "is a knob, each plan taking one" | `ATTESTED_FORMS_ROLLED`, as `part-3.md` 15 has it for the court's floor in the same words |
   | `part-7.md` 12 | the shrine's garden stands "wherever it gets its sun"; the wood on the sides its knob gives | `KITCHEN_GARDENS_GET_SUN`, `ATTESTED_FORMS_ROLLED`, as the buildings list has them at `buildings/part-7.md` 38 and 43-44 |
   | `part-7.md` 14 | the monk's garden gets six hours of sun | `KITCHEN_GARDENS_GET_SUN` (the row names another) |

   Put right: the decision named in each, with a rule's row for `part-5.md` 12 and `part-7.md` 12.
6. **A border not written.** K, `DEFECT_GETS_A_TEST`, meets `DEFECTS_FIXED_WHERE_FOUND.fixed_here`, "fixed there, with its test", which T42 wrote after
   T35. The index names the pair and says each pair has one name or its border in the row above; K's row has no word of this one. Put right:
   K joins it, or K's row says what is K's alone (that the test stays, and that only what needs judgment goes to a reviewer).

## The round arbiter's ruling (`ask:503-T36-guidance`, 2026-12-23)

Accept, with no third reading. A builder other than this reader applies the six findings as their "Put right" lines say; the session checks
the diff against them row by row; then the guidance may move. Where a finding offers two ways: 2 takes the question for a new read, since someone
adding an unreported read need never open `reads::note`; 6 keeps `DEFECT_GETS_A_TEST`, its row saying what is its own alone. T36 stays open
for that work, the feature being at its cap of tasks.

## For whoever moves the passages

By the same ruling: before a new decision is written, search the decisions standing that day for one that makes the same choice, and join it or
write the border in both; and find a passage by its words, not its line number. The tree has moved since the sorting:

- **Line numbers have shifted** in five sources. `migration-plan/part-2.md`: rows after line 11 stand one line higher. Lines were added in
  `research-doctrine.md` (two, at 149), and in its `part-1.md` (one, at 165), `part-3.md` (two, at 5) and `part-4.md` (one, at 21).
  The added lines are process citations, which move with their passage.
- **`ARCHIVE_READ_BEFORE_WEB` is converted** (502 T61). The research list still has it among the decisions whose rows wait.

## Counted

| kind of finding (the brief's numbers) | findings | count |
|---|---|---|
| 2, a rule filed as reference | 5 | 1 |
| 4, two decisions that are one, or a border missing | 1, 3, 4, 6 | 4 |
| 5, an answer that does not hold | 2 | 1 |
| 1, 3, 6, 7, 8 | none | 0 |

Findings 1, 3, 4 and 6 are no fault of T35's: the decisions they meet did not exist when it handed in.
