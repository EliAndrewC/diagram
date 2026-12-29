## A pointer names the source of a page (2026-10-01, 301)

- **Weighed**: what a link to the research should name once the built pages left the repository (301's request; 301 D5). 2,507 links in
  about 430 files named one (301 research R5).
- **Taken**: the source file, checked at the gate and the push (`source_named`, `pointer_resolves`, `asked_before_main`), as the GM asked in
  301's request.
- **Taken**: landed features' specs are swept and asked like any file, the GM choosing it in his twelfth message of 301's request; the push's
  spec check then judges a landed spec by what the push changes.
- **Rejected**: leaving the 38 landed specs that held old links as they were written: the check would not cover every file (301's spec).
- **Rejected**: bringing the 14 of them that failed the spec check up to today's rules, about 250 findings, none about a link (301 research R7).
- **Rejected**: guessing the target of an old link that matched no file exactly; each went to a list for review (301 D5).
- **Reopens**: the built pages being committed again.

## A rename carries its pointers (2026-10-01, 301)

- **Weighed**: how a question is renamed without stranding what points at it (301 D5).
- **Taken**: one command that moves the files and rewrites the pointers in the same change (`anchor_stable`).
- **Rejected**: letting it write over a question that has the target name; it refuses such a move (301 D5).
- **Reopens**: a pointer the command left behind.

## The flat layout, and what it retired (2026-10-01, 303)

- **Weighed**: what becomes of the page directories, page names and page numbers when every question takes one number of its own (303 D8a).
- **Taken**: every old form is refused with its new name, read from the mapping the migration wrote (`retired_refused`)
  (303's spec).
- **Taken**: what is left out is the GM's words, a README, the mapping, a recorded verdict and the commands kept as they ran
  (`records_not_asked`), and a test's own record is set apart (`test_record_apart`) (303 D8a).
- **Taken**: a `PAGE=`/`SECTION=` pair whose number names no question passes in a landed spec and is refused elsewhere (`retired_refused`)
  (303 D8a).
- **Rejected**: a redirect from the old path (303's spec): the old form stays wrong.
- **Reopens**: a second change of the record's layout, which needs a mapping of its own.

## A quantity after a page's name (2026-10-25, commit dfc180399a)

- **Weighed**: a rent of "buildings 220.5 monme" refused as an old page's name and number; no task records it, the
  commit does.
- **Taken**: a number with a decimal is a quantity (`retired_refused`).
- **Reopens**: another quantity in prose read as a page's number.

## Only a path from the root is a pointer (2026-12-01, 467 T28)

- **Weighed**: the crate directory `rust/gate/crates/research/src/` read as a retired page directory, which turned a batch red, with more
  lines naming it to come (467 T28).
- **Taken**: a pointer is matched as a path from the repository's root (`root_read`).
- **Taken**: a worktree's directory is a root too, once the pool's trees stood there (463 T044, commit f19ddeaa62).
- **Rejected**: rewording each line that names such a directory: the first repair only dropped a slash, and the next such line would be red
  again (467 T28).
- **Reopens**: a true line refused for a directory that is not the record's.

## The parts of the download list are a current directory (2026-12-08, 477 T202)

- **Weighed**: 19 pointers to `research/to-download/` refused as a retired page directory when the list was split into parts (commit
  213f075f77).
- **Taken**: the check lists it among the record's current directories (`retired_refused`).
- **Rejected**: renaming the folder, which 13 files already named (commit 213f075f77).
- **Reopens**: a new directory of the record; it goes on the same list.

## The parts of a split request (2026-12-09, 477 T294)

- **Weighed**: a `request.md` cut into parts, so that the GM's words stand in files of other names (477 T294).
- **Taken**: the parts are left out as `request.md` is (`records_not_asked`).
- **Reopens**: the GM's words kept in a third place.

## A filing of specs is asked (2026-12-23, 501 T32)

- **Weighed**: a filing of specs alone reached develop asked by few of the checks the landing's first pass then refused a whole batch on;
  a wrong pointer was among the refusals seen, in 2 runs (501 T32's plan section).
- **Taken**: the filing is asked by the check's own reading, for what it brings (`asked_before_main`).
- **Rejected**: holding a filing for a finding that already stood: the first pass refuses that whatever the filing does (501 T32).
- **Reopens**: a filing that turns a batch red by a wrong pointer.

## A session's record may name a page not landed (2026-12-23, 511 T63)

- **Weighed**: one line of a handoff naming question 0456, still in its checks, turned a batch red after 26 minutes, with another task's
  work in it; two more such links stood in an `arbiter.jsonl` (511 T63).
- **Taken**: `specs/*/briefs/` and `specs/*/arbiter.jsonl` are not asked (`records_not_asked`).
- **Rejected**: refusing the filing that carries such a link, the task's first cure: it would stop true words about a page still in its
  checks (511 T63).
- **Reopens**: a reader misled by a dead link in one of those records.

## The conversion, and what the code does less (2026-12-24, 524 T46)

- **Weighed**: the old text beside the check as it stands. It refuses every built page; the check passes the built site's.
  The old text puts the self-test first at the gate as at the push; the gate's preflight runs none.
  The old text has every pointer resolve, and 303 D8a sets apart only a test's own record; the check passes the tools' own code in the
  same directories.
- **Taken**: the card keeps the rule as decided (`source_named`, `asked_before_main`, `test_record_apart`) and the code's faults are
  filed as 524 T72, 526 T10 and 526 T19.
- **Rejected**: writing the check's reading of the site as the rule: no ruling made it.
- **Measurements**: the first run of its self-assessment.
  - `measurements/results/2026-12-24T16-28-38Z/` - 21 batches red by the check in three weeks, none on a pointer stranded by a rename;
    and one finding standing on develop, a test's made-up question, filed as 524 T71.
- **Reopens**: the trigger in `ident.json`.

## Where the code and the text disagreed at the close-out (524 T46, drift run 1)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `research_pointers.rs` (524 T72): a path into the built site passes: `old_page` and `old_directory` skip any path whose head is in `CURRENT_DIRS`, which holds "site", and the first SELFTEST row expects `research/site/q/x.html` to give no finding. `The record is a built site, and a pointer names a fragment (feature 301, GM 2026-10-01)` in `part-4.md` (526 T08): lines 29-31 say a landed spec's pointer whose heading was retired "names its page's directory", which is neither a question's file nor a section and is a form the check now refuses. `resolved` in `research_pointers.rs` (526 T09): it judges only what `forms.question` matched, and that pattern's `(?![\w.-])` matches nothing when a full stop follows, so an unquoted path of a question's file ending a sentence is never looked up. `retired` in `research_pointers.rs` (526 T09): a retired fragment path followed by a full stop is missed: `old_fragment` ends in `(?![\w.-])`, and `old_directory`, `old_page` and `old_numbers` do not match such a path either.
- **Taken**: the text stands, decided before the conversion (`source_named`, `retired_refused`, `pointer_resolves`), and the code is to follow, filed as 524 T72, 526 T08, 526 T09.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, a doc or comment linking `research/site/<page>.html` lands and names nothing in a fresh clone; a session that writes a page directory in a spec as told here is refused at the gate or the push; a wrong write passes, a dead question pointer at the end of a sentence reaches main unreported; a wrong write passes, an old page-directory path that ends an unquoted sentence lands with no replacement named.
- **Reopens**: pages under `research/site/` are committed, or a tracked document must link a built page because no question file or section holds what it points to (524 T72); a landed spec cites a heading since retired, and neither a question's file nor a section of contents.json can stand for it, only its old page's directory (526 T08); names such as `NNNN-<id>.html.<more>` prove common in tracked files and true, so that reading a question's name before a full stop refuses correct lines (526 T09); old three-digit fragment names followed by a full stop turn up in tracked files as true names of something other than a retired page's fragment (526 T09).

## Where the code and the text disagreed at the close-out (524 T46, drift run 2)

- **Weighed**: the code brought to the text, against the text to the code, for what process-drift found. `resolved` in `research_pointers.rs` (526 T21): `if fixture { return Vec::new(); }` is asked by directory, so the tools' own non-test code there is not asked either, while the list's comments give a reason for tests and self-tests alone. `cheap_steps` in `preflight.rs` (526 T22): the preflight runs `check research-pointers <root>` alone, with no `--selftest` before it and no reason stated.
- **Taken**: the text stands, decided before the conversion (`pointer_resolves`, `test_record_apart`, `asked_before_main`), and the code is to follow, filed as 526 T21 and 526 T22, the same faults the conversion's entry files as 526 T19 and 526 T10.
- **Rejected**: the text brought to the code: it would accept what the faults do: a wrong write passes, a dead question pointer in a comment of those tools' own code lands unreported; a wrong write passes, a check that has stopped refusing anything is taken for a clean tree at the preflight and a dead pointer goes on to the push.
- **Reopens**: the record tools' non-test sources must themselves name question files of a scratch record, so that test text and tool text in those directories cannot be told apart (526 T21); every fault that makes the pointer check stop refusing is shown to turn another step of the same gate run red, so its self-test in the preflight could catch nothing more (526 T22).

## A pointer that ends its sentence, and a question's name with no number (2026-12-25, 526 T09)

- **Weighed**: the two faults drift run 1 filed as 526 T09: an unquoted path before a full stop was read by neither the question's form nor
  the retired page's, and a name under `research/questions/` with no number was never looked up.
- **Taken**: a full stop ends a path unless a word follows it, in the question's form, the retired page's and the retired directory's, which
  had the same fault (`pointer_resolves`, `retired_refused`).
- **Taken**: a name with no number is looked up, save a template of code, which holds a brace, a `$` or a backslash (`pointer_resolves`).
- **Taken**: six test files whose scratch records name questions by no number go on the list, each file by itself and no directory
  (`test_record_apart`).
- **Taken**: `docs/process/claims-index.json` is not asked, as a reviewer's recorded verdict: its note on this fault quotes a dead path
  (`records_not_asked`).
- **Rejected**: rewording that note, which would change what a reviewer said.
- **Reopens**: a true line refused for a full stop or for a name with no number.

## The self-test runs first in the preflight too (2026-12-25, 526 T22, with 526 T10)

- **Weighed**: the fault the conversion and drift run 2 both filed: the gate's preflight asked the check with no self-test before it.
- **Taken**: the preflight runs the self-test just before the check and stops the gate where it fails, as the push does
  (`asked_before_main`).
- **Rejected**: keeping the self-test's outcome by the gate's build, as the push does: it reads a few lines over a small
  record of its own, so there is nothing worth saving.
- **Reopens**: the self-test grows slow enough to be felt in the preflight.

## The tests under a listed directory, not the directory (2026-12-25, 526 T21)

- **Weighed**: the list of test places read by directory, so that a dead pointer in the record tools' own code there passed (526 T19 and
  526 T21, one fault filed twice). Of 508 pointers there (measured 2026-12-25, `git grep`) all were test text, most of it in files whose path says so.
- **Taken**: a listed directory allows a test's file, known by its path, and an inline test module; a listed file is allowed whole
  (`test_record_apart`). The two self-tests built into the tools moved to a `selftest.rs` each.
- **Rejected**: asking the tools' comments alone: a refusal's text or a usage line names a question to a reader as a comment does.
- **Reopens**: a test's true line refused because neither its path nor a module's margin says it is a test.

## A page of the built site refused, and a source's file looked up (2026-12-26, S1401, filed as 524 T72)

- **Weighed**: a further attempt after 301, not enough because its check skipped every path under the site's directory, and its self-test
  expected a built page to pass (found by drift run 1). And whether a source's own file is a pointer to look
  up, which the rule did not say and no check asked.
- **Taken**: such a page is refused, save in the build's code, its tests and a short list of documents that say where the site is built
  (`source_named`).
- **Taken**: a file under `research/sources/` is a source's own, as 301 counts a registry entry a fragment, and is looked up; the refusal
  names where an entry of the same key stands now (`source_named`, `pointer_resolves`).
- **Taken**: the 65 pointers left behind when the registry was split into folders were rewritten to today's paths, and the logs, the
  review ledger among them, are not asked (`records_not_asked`).
- **Rejected**: refusing the site's directory too: documents must say where the site is, and a directory is no page.
- **Measurements**: none kept; the check run over the tree on 2026-12-26 named 566 lines before the lists and the rewriting, 454 of them in
  one page the old engine's build left.
- **Reopens**: an entry moved in the registry turns batches red by the pointers it leaves in closed features.

## The sources a filing's copy knows, and the tests that moved (2026-12-29, F532.T75, with S2143's five)

- **Weighed**: a filing's copy held the questions' names and none of `research/sources/`, so a pointer to a source that stands was a finding
  (shown 2026-12-29 by the check on such a copy). And 42 pointers refused on `develop`: 32 in tests that moved to `rust/maps/`, 5 of S2143
  in other tests, 5 in the lines a count of ties printed.
- **Taken**: the copy takes the names of both folders (`asked_before_main`, `pointer_resolves`).
- **Taken**: the two packages under `rust/maps/` whose tests moved go on the list, and S2143's three files each by itself (`test_record_apart`).
- **Taken**: that count's folder is not asked, as words kept as they were run (`records_not_asked`).
- **Rejected**: every `measurements/` folder passed over: a report there may be a document that a reader follows.
- **Reopens**: tests that move to a new package again and turn the check red.
