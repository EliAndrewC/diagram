## The old value is searched for before a later round (2026-09-19, 253 research R1 and R2)

- **Weighed**: what a session does about text its own change left stale, found until then by the review round itself; and which files
  the search may read.
- **Rejected**: a note beside the dispatch, since the round is already going (253's `spec.md`, Review history, round 1); a list of the
  three files to search, since it dropped text that other features hold (the same, round 2); and `research.md` among the files searched,
  since 16 of 18 candidates were then false, against 1 of 3 without it (R1).
- **Taken**: `searched_before_sent`, `old_value_beside_subject`, `records_not_searched`, `reason_passes` and `searched_by_hand`, on the
  GM's words in 253's request of that day. It was built knowing that it catches 2 of 13 findings and saves none of their rounds.
  253's FR-002 says such a dispatch is "REFUSED once", and gives two ways on: the lines mended, or `STALE_TERMS_OK` with its reason. The
  guard has kept no count of refusals since it was built (commit 77adcec1ec): a dispatch with neither is refused again, as 253's plan P2
  has it.
- **Reopens**: a later round spent on a value left beside its subject, in a file the search does not read.

## A line rewritten on purpose is spared (2026-10-27, 440 T01)

- **Weighed**: a candidate that is itself a line the same change rewrote.
- **Rejected**: sparing every line the change wrote. A line put in, or rewritten to bring the subject in, is still searched (440's FR-006).
  No source gives the reason.
- **Taken**: `rewritten_line_spared`, one of the small snags whose repair the GM approved (`specs/440-iteration-tooling-five/request.md`,
  item 5).
- **Reopens**: a round that finds an old value in a line the same change rewrote.

## A criterion left behind is a candidate (2026-10-27, 442 T01)

- **Weighed**: where a requirement rewritten without its success criterion is caught.
- **Rejected**: the spec's lint, which trial 441's report had proposed (`specs/441-lattice-search-batched/report-trial.md`), since it reads
  one tree and only the round's snapshot holds the same edit (442's FR-003).
- **Taken**: `criterion_left_behind`, with the same escape. The GM approved the improvement in
  `specs/442-gate-and-review-friction/request.md`.
- **Reopens**: a lint that comes to read two states of a specification.

## A subject is read in its own sense (2026-11-21, 451 T54)

- **Weighed**: a review refused on 66 candidates, all of the word `end`, against the real catches of the guard's log.
  The catches, the options' grounds and the replay are in 451 T54's plan section,
  `specs/451-time-retro-and-efficiency/archive/plan-done/009-T54-T70.md`.
- **Rejected**: reading every subject as a code span alone, which would lose real stale lines written bare: 283's `780 sq ft` and 285's
  `GUESS`; and reading the old text as strictly in `rewritten_line_spared`, which added one false candidate and no real one.
- **Taken**: `subject_in_its_sense`. Over 82 reconstructed refusals, 497 candidates fell to 299 and 60 refusals to 57, every real catch
  still named.
- **Reopens**: a real stale use of a plain word written with no backticks.

## An old value is a word the change touched (2026-11-21, 451 T73)

- **Weighed**: words only wrapped onto the next line, 12 of the 28 candidates left on one refusal, read as old values.
  The figures and both rejected options are in 451 T73's plan section,
  `specs/451-time-retro-and-efficiency/archive/plan-done/010-T67-T75.md`, which finds the task line's 27 one short of the 28. The two
  real catches of that refusal are `contracts/refusals.md:12` and `plan.md:329`.
- **Rejected**: the words the whole new passage lacks, which lost both real catches of that refusal; and keeping the lines that carry two or
  more wrapped words, where 15 of the 16 candidates brought back were false.
- **Taken**: `touched_words_alone`. Over the same 82 refusals, 299 candidates fell to 245 and 57 refusals to 53. The accepted cost is two
  lines stale by an omission, which the old reading had caught by coincidence, and one right refusal with them.
- **Reopens**: a round that finds a line made stale by words the change only inserted.

## The parts of a split record are records too (2026-11-28, 462 T545; 2026-12-09, 477 T294)

- **Weighed**: a verdict file and a request that outgrew one file and were cut into parts, whose names the search's skip of the whole file
  did not cover. Each split's own commit extended the skip to its parts (462 T545, commit 815ac15102, and its plan section in
  `specs/462-efficiency-backlog/plan-done.md`; 477 T294, commit bbd7b2490d).
- **Rejected**: searching the parts as ordinary text, since each part is still the record the whole file was.
- **Taken**: `records_not_searched` covers `archive/plan-review/` and the `request/` parts, each as the whole file was. Why a record is
  not searched is that rule's reason in `why.md`.
- **Reopens**: another record it names being split.

## This decision's own rules alone (2026-12-24, 526 T48)

- **Weighed**: the three guard-table rows this decision held whole, against the search's own rules.
- **Rejected**: the rest of those rows. The rewritten round is `LATER_ROUND_READS_DIFF`'s, the one reading of a verdict
  `SPEC_VERDICT_READ_ONCE`'s, the mirror's lock `SYNC_IN_LOCK_BOUNDED`'s, the landing's claims refusal `CLAIMS_REFUSAL_ROUTED_EARLY`'s and
  the time judged net of load `TARGET_TIME_RATCHETED`'s.
- **Taken**: the nine rules of the card.
- **Measurements**: the first run of its self-assessment, whose escapes already pass the trigger: 526 T60 is to rule on the search's reach.
  - `measurements/results/2026-12-24T20-34-03Z/` - since 2026-11-24, 62 rounds refused, and after 58 of them the same session's next dispatch took the escape. One went out
    clean. In the span of the last 1,000 landed tasks 19 rounds passed on the escape.
- **Reopens**: the trigger of `ident.json`.

## Where the code and the text disagreed at the close-out (526 T48, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for the two shortfalls why.md names under
  `searched_before_sent`.
- **Taken**: the text of `searched_before_sent` stands, decided before the conversion, and the code is to follow: the failed search is
  filed as 526 T57, the unsearched full reading as 527 T48. The shortfall why.md names under `rewritten_line_spared` was found by the
  format check that followed (526 T76), and is settled the same way: the text stands, as 440's FR-006 has it, and the code is to follow, filed as 527 T51. Drift run 2 found the
  same fault and filed it again as 527 T56: one repair answers both.
- **Rejected**: the text brought to the code: it would accept what the faults do: a later round goes out unsearched and nobody is told; a full-reading round, the dearest kind, is spent on text left stale that the search would have named.
- **Reopens**: a broken or unbuilt search binary holds up later spec rounds whose feature directories carried no old value at all (526 T57); a round sent on `REVIEW_ROUND_OK` is refused for an old value its full re-read was dispatched to judge, and the session must add `STALE_TERMS_OK` to get the reading it asked for (527 T48); a passage that comes back with more lines or fewer proves to have no old line to give each new one, or a line the search names after such a passage proves to have come from the subject's own old line (527 T51, 527 T56).

## A search that did not run is said (2026-12-25, 526 T57)

- **Weighed**: what a later round does where the search fails: a gate that is missing, not built or refuses its arguments printed nothing,
  and the round went out as if no candidate stood.
- **Rejected**: a refusal. A broken binary would hold every later round, of features that carry no old value too.
- **Taken**: `searched_before_sent` - the round goes out and its dispatch says that it was not searched, on the words
  of 526 T57's line. It is logged as `mode-3-preamble-unsearched`, apart from the clean rounds and from the escapes that the trigger counts.
- **Reopens**: a later round that went out unsearched finds a value left beside its subject, its notice not acted on.

## A criterion is found where its requirement stands in a part (2026-12-25, S1762)

- **Weighed**: `criterion_left_behind` read each `spec.md` alone, and requirements written `- **FR-001**` alone. A requirement in a part, or
  written `**FR-001 - Title.**` as in 503, could be rewritten and its criterion never named.
- **Taken**: `spec.md` and its parts read as one spec, in every form the spec lint takes, a citation anywhere in the criterion and a range
  counted. Of an id in two files the longer text is the requirement, so a section moved whole to a part is not rewritten.
- **Rejected**: each file compared with itself alone: the criteria stand in `spec.md` and the requirements in the parts.
- **Reopens**: criteria named for a requirement only moved or wrapped again.

## A full reading is searched too (2026-12-26, S1465, built in S1377)

- **Weighed**: the code brought to the text, as the close-out of 526 T48 settled: a round sent on `REVIEW_ROUND_OK` was never searched.
- **Taken**: `searched_before_sent` holds a full reading as any later round. `STALE_TERMS_OK` beside the other escape sends it.
- **Reopens**: full readings refused again and again for old values they were sent to judge.

## A rewritten line answers for its own old lines (2026-12-26, S1467)

- **Weighed**: `rewritten_line_spared` was carried out over the whole replaced passage, so a stale line rewritten beside one that named the
  subject was not listed.
- **Taken**: the rule's words stand and the code follows them. The passage is read word by word, and a new line came from the old lines its
  kept words stood on. Over 168 past commits that changed a `spec.md`, the search named 504 lines against 502: two more, none lost.
  One of the two is false, its own old line having named the subject in words not kept: the case the close-out of 526 T48 said would
  reopen this. Taken all the same, at one false line in 168 commits.
- **Rejected**: old line n for new line n: a passage may come back with more lines or fewer.
- **Reopens**: lines named after a rewrite whose own old line named the subject, more than the one in 168 commits.

## A changed line is paired with the old lines it came from (2026-12-28, S2086)

- **Weighed**: old line n of a passage was paired with new line n, so a changed value was not searched for where the passage came back with a
  line more or fewer. Three ways to pair, replayed on the 535 changes to a `spec.md` since 2026-11-20, each with its directory, beside the 1,837
  lines named before, in 208 of the changes.
- **Taken**: each new line with each old line it came from, one by one, as `rewritten_line_spared` reads them. It names 2,840 lines in 224 changes:
  1,040 more, 448 of them from one edit, and 37 fewer. They come from 115 edits; one line of each was read, and most hold the dropped word
  by chance. They are no worse than those named before: at most four lines an edit, 32 of 153 (21%) were gone from their file three
  commits later, against 101 of 535 (19%). The guard shows two and refuses once however many there are, so the cost is 16 more refusals
  in 535 changes. That most candidates are false, before this and after, is S1430's to rule on.
- **Rejected**: the old lines joined into one: 462 lines more, a term of one beside a word dropped from another. Only the old line that
  shares most words: 112 lines lost. Only a term itself kept in place: 412 lost.
- **Reopens**: refusals whose every candidate comes from a passage of another length, all false.

## Only a criterion left behind refuses (2026-12-28, S1430)

- **Weighed**: a further attempt after 451 T54 and 451 T73, not enough because each cut the lines named and hardly the refusals, one false
  line being enough to refuse. What the search reads, and whether it still refuses, on a replay of the 67 refusals since 2026-11-28 (the 62 of the task and
  five after it). 66 had an earlier dispatch to compare with, and 58 were rebuilt with a candidate, 968 in all.
- **Measurements**: the past refusals rebuilt from git, and each way of refusing priced on them.
  - `measurements/results/2026-12-28T20-30-00Z/` - after four refusals a line was mended before the next dispatch: 463 on 11-28, 496 on
    12-18, 495 on 12-19 and 531 on 12-27. All four named a criterion left behind. In 531's the line mended held a dropped word, and its
    criterion was right as it stood, so there the criterion carried the refusal by chance. Of the 58, 19 named a criterion; after none of
    the other 39 was a line mended. The next dispatch came a median of 11 seconds after a refusal: the lines had been read before it.
- **Taken**: `searched_before_sent` refuses on a criterion alone, 19 of the 58, and tells a round of the other lines. This departs from
  253's FR-002, by which any candidate refused. `records_not_searched` takes the `.jsonl` logs, the archive and the done files, which
  held 223 of the 968 candidates and none that was mended.
- **Rejected**: narrowing the files alone, since all 58 are then still refused; only the changes made in the spec, which loses 531's
  mended line; only old values within 15 characters of the subject, which still refuses 47; only a
  criterion whose requirement was rewritten by much, since the mended ones gained 3 to 65 words and the others 3 to 356; no refusal at all, which loses the four.
- **Reopens**: a later round spent on an old value its dispatch had told of; or, of 20 refusals on a criterion, fewer than 2 after which
  a line is mended (a GUESS).
