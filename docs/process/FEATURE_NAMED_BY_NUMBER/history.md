## Open and closed folders, and no reference by path (2026-12-19, 498 request.md; 498 FR-006, FR-008, FR-012)

- **Weighed**: `specs/` as one flat list, or features and standalone tasks in an open and a closed folder; and whether references by path
  allow that.
- **Rejected**: the closed standalone tasks split into subfolders, the session's proposal: the GM expected no trouble from tens of
  thousands of files in one directory.
- **Rejected**: a feature's directory named by its number alone: the lookup needs only the number, and the words serve a reader.
- **Taken**: `folder_follows_state`, the layout as the GM drew it, and `number_not_path`, the proposal on his words in 498's request.
- **Reopens**: a listing of a closed folder that has become slow.

## One lookup for both layouts (2026-12-19, 498 T01, T02)

- **Weighed**: each tool changed to the new layout at the move, or every tool asking one lookup that reads both before it.
- **Rejected**: each tool changed at the move: a builder's tree cut before it goes on in the old layout (498 FR-010).
- **Taken**: `one_lookup`.
- **Reopens**: the last tree, branch and waiting hand-in of the old layout gone, when the reading of it is to be removed.

## The check, at the push alone (2026-12-23, 498 T09, T25)

- **Weighed**: the check in every builder's first tier or once at the landing; and which paths are left, 498 FR-007 and FR-009's exceptions
  as 498 T09's plan section reads them.
- **Rejected**: the first tier: a step every builder pays for starts at no (498 T09's plan section, its first decision).
- **Rejected**: a line in the builders' file: `builder-step-check` refused it, since the check names each replacement and one fix-up mends a
  batch (`docs/process/audits/spec-paths-check.md`).
- **Rejected**: a decision's `refs.json` left whole, as the replay left it: only what it copies from a file left as written is, since no one
  could answer that refusal (498 T09's plan section).
- **Taken**: `number_not_path` and `left_as_written`. A replay of the rule over develop's 1,348 commits from 2026-12-22 found 699 new
  references in 150 of them, most in research features' briefs, which are now told the rule.
- **Reopens**: 2 of the last 50 landed tasks refused for a line that names nothing by path or is to be left as written; or more than half of
  them in a batch red by it, which moves it to the first tier. Both are GUESSES, and the second a bound from above: a red batch counts
  every task in it.

## A path that differs by its folder alone (2026-12-24, 498 T10, commit f37f10c65b)

- **Weighed**: a reference whose feature has changed folder taken as a new one, or as the one the change took out.
- **Rejected**: a new one: a feature that closes takes its rows of the md-size baseline along, and each would be refused.
- **Taken**: the same reference, in `left_as_written`'s line only moved.
- **Reopens**: a new reference let through because an old one of another folder paid for it.

## The wrong folder, asked of the whole tree (2026-12-24, 498 T10, T30)

- **Weighed**: the folder settled only by the change that turns a state, or asked of everything; and at which moment.
- **Rejected**: every hand-in and filing settling the whole tree: reading every feature's state took 90 s, each time (2026-12-24,
  `open-features --check` over 441 features; 498 T30's plan section).
- **Taken**: `wrong_folder_refused` beside `folder_follows_state`, in a row the push already runs, which has read every state.
- **Reopens**: a refusal that meets hand-ins which did not cause it.

## An ident of its own (2026-12-25, 528 T44)

- **Weighed**: which decision owns this: `FEATURE_TASK_CAP`, `TASK_IS_ITS_OWN_FILE`, made in the same task, or an ident of its own; and
  whether the reference and the folder are two decisions.
- **Rejected**: `FEATURE_TASK_CAP`: its `old_reference_followed` serves a task given a new number, where here the number stands and the
  folder changes.
- **Rejected**: `TASK_IS_ITS_OWN_FILE`: what a task is written as can change with no change to how it is referred to.
- **Rejected**: two decisions: the number is asked for because the folder moves, so each is weighed with the other.
- **Taken**: this ident, each rule as the code and its sources have it; no behavior changed.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-25T07-30-00Z/` - of develop's 1,898 commits since the check landed, 145 (8%) wrote 788 new paths, most of
    them in the plans, tasks and findings of features; each task file stands in the folder its header says, and no feature has moved yet.
- **Reopens**: a rule on where a feature stands or how it is referred to found in the code that this card does not hold.

## The old layout is read no more (2026-12-26, 498 T14; 498 FR-010, SC-006)

- **Weighed**: when the lookup may stop finding a feature that stands in `specs/` itself, and what else goes with it.
- **Rejected**: the turning of work cut before the move taken out too: a parked or ended ref's work still goes through it (498 T11).
- **Rejected**: an old path in a text refused: records keep theirs, and the number in one is enough (498 FR-006).
- **Taken**: `one_lookup` and `folder_follows_state` with no word of a layout. The two commands of 498's plan D4 found no work in flight
  that lacks the move.
- **Reopens**: nothing foreseen.

## A feature's saved measurements left as written (2026-12-26, 503 T68)

- **Weighed**: the measurements that now stand with a feature or a standalone task judged as its other files are, against left as a
  decision's are.
- **Taken**: `left_as_written` covers them: they are the same runs' files, moved, and a script of one opens the path it names.
- **Reopens**: a saved script run again and found to open a path its feature has left.

## The feature pointer's readers ask the lookup too (2026-12-26, S1183)

- **Weighed**: a further attempt after 498 T01, T02, T03, T04 and T05, not enough because a plain bug: each moved other paths onto the
  lookup, or the push's reading of `.tooling/feature.json` alone, and six readers went on joining the pointer's path as written.
- **Rejected**: the landing's first pass mended alone: five other readers held the same fault, each shown by a test red on the old code.
- **Taken**: `one_lookup` as it stands; the six ask `lookup::pointed`. No tool refuses a reader written later that joins the path itself.
- **Reopens**: a reader of the pointer found to join its path as written.

## A whole id is read wherever a task is named in prose (2026-12-28, S1935)

- **Weighed**: a further attempt after S2095, S1859, S1311 and S2117, not enough because other: each taught its own reader the whole id
  and left the rest, which wanted a space between feature and task. The hand-in of 498 T14 so asked which rule had changed, though the
  entry stood (2026-12-26).
- **Rejected**: `capture.rs` mended alone: 25 more patterns, an ejection and a held task held the same fault.
- **Rejected**: the whole id rewritten to the spaced form before each reading, as S2095 did: a place in the text then moves.
- **Taken**: `number_not_path` as it stands; each such pattern reads both forms, and `refs.json` lists a task once, as `498 T14`.
- **Reopens**: a new reader that knows one form alone.

## The next reader that knows one form alone is refused (2026-12-28, S2290)

- **Weighed**: a further attempt after S1935, not enough because nothing enforced the rule: it mended the 26 patterns there were, and a
  new one could be written the day after. One shared reader in their place, or a scan that refuses such a pattern.
- **Rejected**: the shared reader: the patterns differ in what stands around the id (a run of ids, a decision's label, a clause), so each
  would go on writing its own around it, and nothing would make a new tool ask it.
- **Rejected**: the scan in a builder's first tier: a reader found at the landing has misread nothing yet, and one fix-up mends it.
- **Taken**: `whole_id_read`. Three readers S1935 left were brought to it: a builder's brief that opens `F449.T271`, a page session's, and
  the names of earlier attempts in a review's answers.
- **Reopens**: a pattern refused that reads no feature's task, or a reader of the spaced form alone that the scan did not see.
