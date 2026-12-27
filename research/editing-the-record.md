# Editing, checking and reading for the record - the how-to

**Load this file when:** you write or edit a question or edit a registry entry, split a question over its size, add a term, check a page, run a write session, read a source page for the record, or meet a blocked, banned or uncited source.

(moved VERBATIM from research/CLAUDE.md on 2026-10-17, feature 383 amendment 6, plan D44: the CLAUDE.md keeps one line per rule and an index; the
sections from "A question has a size" on followed on 2026-12-23, 503 T79)

<!-- PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.anchor_stable -->
**Editing.** Edit the file, then `make record` (and `make glossary` for a term) at the repository root;
`make record CHECK=1` builds in memory and names every refusal (a link that lands nowhere, an id used twice, a note
nothing cites, a question with no tags or tags no section takes). **A new question**: `make reserve KIND=question
KEY=<heading id>` gives it the next number and a stub; write its heading and FILL ITS TAGS from `research/tags.json` -
subjects (the first is primary and decides its section), settings, one level (foundational, subtype, detail, counts and
measurements); its home is the first section of `contents.json` whose rule takes those tags. Its drawing page is the
same stem's `.drawing.html` and states no tags (it inherits them); a second drawing page of one question is a stem of its
own saying `<!-- about: NNNN-<slug> -->`. **Renaming or renumbering one** - a retitled heading, a new number - is `make
fragment-move FROM=<file> TO=<file>`, which moves every file of the stem and rewrites every pointer to it. **Regrouping
the record** is an edit to `contents.json` alone; no question file moves. **A footnote**: no number anywhere - `<sup
class="fn" data-note="<key>"></sup>` in the prose, `<li data-note="<key>">...</li>` in that page's `.notes.html`; repeats
of one work are `key`, `key-2`, ... A reference resolves in its own page's notes only.
**A link** inside the record is written from `questions/`: another question as `NNNN-<slug>[.drawing].html[#id]`, an id
on the same page as `#id`, the registry as `../SOURCES.html#<key>`.
**A term**: a new file with a free prefix; the prefix order decides which term wins a shared variant. The
assembled `assets/glossary.json` is written by `make glossary`, and the site's `glossary.js` by `make record`; neither
is hand-edited.

**Is a word defined?** `grep -i '^towpath' research/assets/glossary-variants.txt` answers, naming the term that owns it: a word in prose is
usually a variant, and only this index maps it to its term. `ls map-data/interactive/assets/glossary/*/*-towpath.json` asks whether it is a term
itself. Never list the folder whole; it holds thousands of names.
**The setting's canon** is searched with `make canon TERMS="a|b|c"`, every term in one call.

**Checking** (feature 250). `make check-bundle Q=<NNNN>` (a question's number - both its pages - or one page's file
name; `KEY=<k>` for a registry entry; `NOTES=<key,key>` to re-check only those)
copies what ONE check reads out of the repository into one `MANIFEST.md`; dispatch the check naming that MANIFEST and
nothing under `/diagram`; four or more of one check go as one `check-wave` workflow where it takes the type, a unit per MANIFEST
([`docs/process/reviews.md`](../docs/process/reviews.md)). `make notes Q= KEYS=` prints a few notes and the paragraphs carrying them; `IN=<section or
tag>` runs a prepass over a whole section. For a source, `KEY=<k>` gives a long page as an excerpt (its
front, and a window around each passage the record quotes), for `source-applicability`; `KEY=<k> WHOLE=1` gives all of it, in parts, for
`source-reader`. The reading of a source goes to `source-reader`, each claim word for word with its pointer: it answers READ with the
passage, NOT-FOUND or CONTRADICTED, and the note is written from the passage. A report's findings are applied in ONE turn - every turn re-reads the whole
context. Which checks a change owes: [`record-checks.md`](record-checks.md).

<!-- PROCESS: RESEARCH_SESSION_LOAD_CAPPED.four_questions, RESEARCH_SESSION_LOAD_CAPPED.ten_keys -->
**Write sessions.** Over the cap (four questions, ten new registry keys) the runner names the split (`<g>a-write.md`,
`<g>b-write.md`); at the eleventh key, finish the question in hand, write the unreached items to `$L7R_CONTINUE` as a
brief of the same shape, commit and stop. Escapes, logged: `WRITE_CAP_OK='<reason>'`, `KEY_CAP_OK='<reason>'`.
A running queue shows on the status line, in a session that stands in the queue's clone: `active 20s ago`; `QUIET 9m`, the session and its
subagents having written nothing for five minutes; `DEAD 9m`, its runner gone: start it again. It is `_pages` in
`~/.claude/hooks/usage_cap.py`, which reads the queue's run log.

<!-- PROCESS: PAGE_FETCH_CHECKED_FIRST.every_read_recorded -->
<!-- PROCESS: PAGE_FETCH_CHECKED_FIRST.earlier_attempts_told -->
<!-- PROCESS: PAGE_FETCH_CHECKED_FIRST.judged_page_needs_reason -->
**Every page read is on the sources-consulted ledger and the attempts log** (features 288, 312). `make source-pages
OUT=<dir> URL=<u> QUESTION=<NNNN, or none> SOUGHT="<what you look for>"` prints each page's earlier reads, its earlier
ATTEMPTS (`research/source-attempts.jsonl`: what each read sought and what came of it) and the filter's verdict on it -
BEFORE it fetches; it refuses a read with no `SOUGHT=`, and a page already judged `not-found` or `not-applicable` for the
same question unless `REREAD="<what changed>"` says why. It caches each page (`REFRESH=1` fetches a copy under seven days
old again). Record every outcome with `make source-outcome URL=<u> OUTCOME=cited:<key>|rejected:<why>|nothing-found|unreadable
[QUESTION=<NNNN>]` (`make reserve KIND=registry KEY=<k> URL=<u>` marks its source `cited:<k>` itself); `make attempts
URL=<u> | KEY=<k> | Q=<NNNN>` and `make sources-consulted URL=<u>` look a page up without fetching it. A WebFetch or a shell
fetch is recorded too, by `rust/guard/run_state/src/guards/blocked_fetch_hooks.rs`, which shows its earlier attempts and says when the archive
already holds a copy. A URL cited any other way is archived with `make archive URL=<u>` ([`downloads.md`](downloads.md)).

<!-- PROCESS: PAGE_FETCH_CHECKED_FIRST.blocked_fetch_refused -->
<!-- PROCESS: PAGE_FETCH_CHECKED_FIRST.blocked_never_stored -->
<!-- PROCESS: PAGE_FETCH_CHECKED_FIRST.blocked_never_cited -->
<!-- PROCESS: PAGE_FETCH_CHECKED_FIRST.gm_adds_a_domain -->
**Blocked and banned sources** (feature 312, the GM 2026-10-02). A domain on `research/blocked-domains.json` (AI-generated
sites; Grokipedia the first) is refused at every fetch route and every store, and the build refuses a citation of one; a
pattern on `research/banned-citations.json` is refused at the citation only. Only the GM adds an entry, with the approval
recorded in it.

**The uncited sources** (feature 312). A page read and never cited is judged once by the `source-filter` (`make uncited
DO=...`): not kept, with its reasons, as a line of `research/not-kept.jsonl` - never archived; or kept, archived and written
up in `research/sources/040-uncited-works/` exactly as a cited work is (no `Used for:` line), checked by
`source-applicability`, and shown in the record's "Uncited sources". When a footnote first cites one, `make cite-uncited
KEY=<k>` moves it to the works cited; the build refuses a footnote citing it where it stands. A footnote citing a source no
one can wholly read (`paywalled`, `gm-partial`, `never-read`) stands only on a passage `quote-check` confirmed in the
readable part, recorded in `research/partial-confirmations.jsonl` - the push and `make quick` refuse it otherwise
(`l7r-gate check partial-citations`).

<!-- PROCESS: CHECKS_DECIDE_THEN_FREEZE.page_frozen -->
<!-- PROCESS: CHECKS_DECIDE_THEN_FREEZE.round_edits_alone -->
<!-- PROCESS: CHECKS_DECIDE_THEN_FREEZE.silent_check_closed -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read -->
<!-- PROCESS: DEFECT_IS_WRONG_OUTCOME.outside_note_filed -->
**A check round, as the tooling holds it (feature 375).** A pop-up owed only because a page it names moved is TRIAGED first
(`make modal-triage`, one ad-hoc opus agent, `make modal-triaged`), as claims are (`make claims-triage`). While a check on a
page or pop-up runs, the page is frozen; when the round returns, its EDIT blocks go in (`make apply-edits`) and nothing
else until the checks are answered. Record each answer with `make record-checked ... REPLY=<the reply>`: a finding on a block
the change did not write - the check lists it under `OUTSIDE THE CHANGE` - is filed as an open row of the feature, not fixed in
this change. A check's third round on one page goes to the `round-arbiter`, not the GM; `make check-closed` closes a check
that went silent.

## A question has a size (feature 250 D14, GM 2026-09-26)

A question's PROSE stays under 20,000 bytes (`l7r-gate check question-size`; `make quick` fails on one a
change touched; `make question-sizes` lists all). Its HTML comments count, since a check's bundle reads them (474 T06); its notes and originals do not: they are bounded where they
are read (`make check-bundle ... FOR=quote-check` splits them into bundles of at most 12,000 bytes, one agent each). One
over it is split along its topics: a finding stays with the decision it drove; each part is its own question with its
heading and notes; the joins POINT at each other, never restate each other's evidence; the source page keeps a sentence
pointing to where the moved section lives, in the one form the triage follows: `<a class="moved" href="NNNN-<slug>.html">`
(a plain link makes the moved blocks owed as removed, and `check question-size` refuses it). Never trim a claim to fit (451 T184, the GM 2026-11-23: *"no edit to maintain
entry size should ever be substantive"*): a size edit that drops a number, label, qualifier, quoted passage or name the
page no longer holds is refused. A page that is one indivisible topic gets its own limit in `research/size-limits.json`,
only with the `size-exception` check's INDIVISIBLE verdict.

## Who the record is for (GM 2026-09-05, feature 180)

The reader is a casual RPG enthusiast at the map, not the next session. They go map -> modal -> "See
references" (the QUESTIONS we asked) -> the answer on the research page -> the sources. So:

<!-- PROCESS: RECORD_PAGE_WRITTEN_FOR_READER.heading_is_question -->
- **A title names the topic in plain English** ([`STYLE.md`](STYLE.md), section 1). The
  bookkeeping (date, feature, task) is an HTML comment on the next line, never in the heading.
<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.entry_resolves -->
<!-- PROCESS: MODAL_ENTRY_DRIFT_CHECKED.silence_declared -->
- **An anchor is stable**: a renamed heading owes its inbound links - the class entries' `Entry:` tags
  (`l7r-gate check entry-headings`, `rust/gate/crates/registry/src/headings.rs`, fails the gate on one that resolves to nothing). A section deliberately not
  written is `research/contents.json#<section> (no dedicated entry - recorded as silent)`.
- A class's explanation names the entries it was written from; that pointer is all that puts a question on a
  modal. The pointer is exactly the questions the modal's statements rest on (`map-data/interactive/modals/references.md` M14), and
  `modal-research` checks it both ways and searches the record for a question that answers what the modal leaves open.

## Written for the reader (GM 2026-09-07, feature 209)

1. **A term the reader would not know is a glossary tooltip** - one glossary for the map and the record, each
   definition written from the record's own text; nothing is wrapped by hand.
<!-- PROCESS: RECORD_PAGE_WRITTEN_FOR_READER.session_note_hidden -->
2. **A note for a session is an HTML comment**: the `Grounds:` and `Evidence:` fields, a feature, a task, a spec,
   a test, a make target, an engine identifier, a fetch verdict. Visible: a source key's link, a decision and the
   alternatives it declined - told as the project's choice, never as a GM ruling (feature 292, GM 2026-09-29: the
   ruling, its date and the file that holds the words go in an HTML comment beside it) - the honest label on a claim (a GUESS; that a search
   found nothing - its date and terms are a comment).
<!-- PROCESS: RECORD_PAGE_WRITTEN_FOR_READER.history_not_told -->
3. **No history of the document in the document**: no "used to say", no correction dates, no "re-sourced by".
   A changed finding is REWRITTEN; git holds the old wording. An absence note's provenance ("the passage came from
   `key`") is an HTML comment inside its `<li>`.
4. **A question a reader would not think to ask says why it is here** (GM 2026-10-02, feature 311): an intro paragraph,
   `<p class="intro">`, first after the heading - what Rokugan or the map has, and that the research below shows what the
   historical record holds instead. It cites nothing and adds no claim the findings below do not carry. The rule and its
   form: `STYLE.md` section 2; the **`intro-check`** agent judges it.

<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.change_owes -->
The **`record-format`** agent (after
`make record-prepass`) holds these - VOCABULARY, SESSION NOTE, HISTORY - on the questions whose visible words
`make record-owed` says changed. The registry is not under rules 2 and 3.

## The record IS HTML (feature 194)

The record is hand-authored HTML: the questions under `research/questions/`, the registry's fragments under
`research/sources/`; a page's heading id is its anchor and its file's slug. `make record` builds the site from them
(`rust/gate/crates/research/src/record/site.rs`): each page's `<head>` links the site's copy of `assets/record.css`, `site.css`, `glossary.js`,
`nav.js`, `site.js`, `theme.js` and `record.js`. These rule files stay Markdown. The page mechanics are in
[`../map-data/interactive/CLAUDE.md`](../map-data/interactive/CLAUDE.md).

## The record is the ONE home per topic (GM 2026-09-12, feature 229)

Per question a page holds the finding, the decision it drove (what was chosen and why, the alternatives declined - the
GM's ruling, its date and the file that holds the words in an HTML comment, feature 292), and - for a rule no generator yet encodes - the
**specification**, `<p class="spec"><strong>The rule the map follows:</strong> ...</p>` (or a `<div class="spec">` holding a list), in real feet at the tier's scale
(the pixel figure in a comment beside it), naming no engine identifier or check in its visible text, and - where it rests
on no finding - saying which it is: a convention, a calibration against the drawn exhibits, or a guess; it is retired once
a generator encodes the rule with its reasoning. A rule the engine encodes with its reasoning is not written twice; a
reason its code comment lacks goes on the page, and the comment points at the anchor. Nothing names a retired
`settlements/*.md` rule file.

How the maps DRAW a thing is its own page, the question's `.drawing.html`; `make record` writes the links between the two, both ways
(`rust/gate/crates/research/src/record/xref.rs`).
