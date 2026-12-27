# The research doctrine, as the GM ruled it - part 4 of 4

Part 4 of [research-doctrine.md](../research-doctrine.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T37).

## The research rules of the root CLAUDE.md, in full

(moved VERBATIM from the root CLAUDE.md on 2026-10-17, feature 383 amendment 6, plan D44: the root keeps one line per rule and an index)

The full record with the GM's rulings is `docs/guidance/research/research-doctrine.md`; the
operative form of the citation rules (the footnote shape, the notes and the works cited) is `research/CLAUDE.md`, which
auto-loads when a session edits the record; the archive and the download list are `research/downloads.md`.

<!-- PROCESS: RESEARCH_WAITS_ON_SWITCH.starts_refused -->
<!-- PROCESS: RESEARCH_WAITS_ON_SWITCH.escape_with_reason -->
<!-- PROCESS: RESEARCH_WAITS_ON_SWITCH.stage_end_lists -->
- A question about how a place was built, farmed, planted or lived in is a RESEARCH question. Run
  the search pass (the `research-pass` agent runs one) before asking the GM and before writing "guess". Where the
  record is silent on a choice, take a knob or the easier route and say which; an ask that does reach the GM says what was searched and found. A NEW rendering decision may
  instead be drawn as a best guess labeled `UNRESEARCHED` (not yet searched), with no search and no absence note, onto the
  backlog `make research-backlog` lists by stage, each port stage's end working the items it touched; a search still runs first
  where other code builds on the decision or a guess is likely visibly wrong (the GM, 2026-11-25, feature 451 T236, `F451/request.md`, "2026-11-25, a research backlog: UNRESEARCHED, no search before a guess"). While the research switch is `deferred` (feature 451 T244, `make switches`), no search runs unasked: every new
  decision is drawn UNRESEARCHED, a port stage's end lists the items it touched (`make research-backlog STAGE=`) without
  searching them, and a search pass or page session runs only with `RESEARCH_OK="<reason>"`.
<!-- PROCESS: ARCHIVE_READ_BEFORE_WEB.local_before_web -->
- The search pass searches the RECORD and the ARCHIVE before the web (features 309, 447): `make archive-inbox` first (the GM's
  downloads in `academic-sources/` archived, then removed - what is left there is unprocessed), then `make research-search
  Q="<question>" TERMS="a|b" KEY=<key>`, which searches both, before any web search, then `make archive-find URL=<url>` before a
  page is fetched. Every cited page is archived in the PRIVATE repository `EliAndrewC/diagram-research`; never
  link or copy it anywhere public.
- Geography resolves China first, Japan as tiebreaker, and the GM's canon overrides both (`docs/guidance/research/research-doctrine.md`).
- Where the research supports more than one form, it becomes a knob with per-settlement variance
  rolled from the map's seed, never a choice. A degree along a continuum is calibrated liberty; a
  choice between distinct forms is a knob.
<!-- PROCESS: ROOM_GIVEN_BEFORE_PACKING.room_first -->
<!-- PROCESS: ROOM_GIVEN_BEFORE_PACKING.within_research -->
<!-- PROCESS: ROOM_GIVEN_BEFORE_PACKING.own_number_moves -->
<!-- PROCESS: ROOM_GIVEN_BEFORE_PACKING.never_forced -->
- **Room before packing** (GM 2026-10-12): when features will not fit, the FIRST route is more room - a larger homestead,
  wider spacing - while the map stays within the research, never hours of packing (make the homesteads slightly bigger, as things were spread out in premodern times: `F503/rulings-2026-10-12.md`, "Room before packing (2026-10-12)"; that quote stood only here and in
  `.claude/agents/round-arbiter.md`, no request.md holds it; his recorded words for the rule are 2026-10-21's, in
  `F405/request.md`, Amendment 8: *"adding more space between farms is fine as long as it's in
  line with our research"*). Where a placer admits no candidate the answer is that room, never a relaxed rule, a dropped
  feature or a refused map ([`MAP_RULE_KEPT_BY_ITS_PLACER`](../../../process/MAP_RULE_KEPT_BY_ITS_PLACER/CLAUDE.md), [`ROOM_GIVEN_BEFORE_PACKING`](../../../process/ROOM_GIVEN_BEFORE_PACKING/CLAUDE.md)). A number set only to implement against
  (an UNRESEARCHED or convenience size, reach or band) is a knob to move, never a target to defend; the round arbiter asks this
  of every ruling. So is a `GUESS` (searched, the record silent) and a `CONVENTION`, and a number no claim states at all: `make
  tunables` lists the first three, `make tunables INLINE=1` the last (feature 417 T28; the GM, 2026-10-25, `F417/request.md`, "Feature 417 - the GM's request, verbatim (2026-10-24)"). A fixing pass that moves one
  says so at the point of change.
<!-- PROCESS: RESEARCH_CLAIMS_CHECKED.closes_checked -->
- A `research record` feature closes only with its findings checked against the code (feature 378, GM 2026-10-10, `F378/request.md`),
  by a task of its own after the research tasks: each
  question whose findings it changed is cited (its findings page, not only its drawing page) by a `Research:` claim of
  the code that decides it, checked by
  `impl-drift`, or, where no code decides it, recorded as implemented nowhere with what was searched (`implementation-check.md`). A DRIFTED claim is a result shown by `make
  claims-report`, its note naming `fix: claim` or `fix: code`; a drift with no visible effect and no finding contradicted is
  fixed by restating the claim (the tolerance rule, `docs/process/feature-work/part-2.md`); the code is fixed only if the feature's spec asks. `make impl-check F=<n>` says what is owed, and the
  feature closes once it reports nothing or an open standalone task holds what it reports, which the closing tick files (`make impl-check F=<n> FILE=1` by hand): a
  claim still to write for a builder, a claim that owes only its `impl-drift` check for the session, held from the builders.
- Every rendering decision is recorded in one of five classes - historically accurate, deliberate
  deviation, map drawing convention, guess (searched, silent), unresearched (not yet searched) - in `research/` (the finding, with its sources), the operative doc (the
  rule), the point of change (the pointer) and the feature's spec under "Decisions Recorded". An
  unlabeled guess is the one failure.
- Record the why of every research-driven rule and magic number beside the rule. Record a decision to
  ACCEPT a limitation with what it costs, the alternatives that were priced, and who chose.
<!-- PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.list_appended -->
<!-- PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes -->
- A citation is a footnote at the assertion quoting the passage verbatim from a public page the
  reader can open, in English translation marked as one. A source that cannot be read is not cited;
  the claim may stand with an absence note saying what was searched. The GM's own campaign notes are
  canon, not evidence, and need no citation. A source only the GM can fetch is appended to the canonical
  download list `research/to-download/` with `make download-add FILE=<draft>` (feature 313); the GM's
  `academic-sources/TO-DOWNLOAD.md` is their marked copy, written only by `make downloads-sync`.
<!-- PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.source_named -->
<!-- PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.pointer_resolves -->
<!-- PROCESS: RESEARCH_POINTER_NAMES_FRAGMENT.anchor_stable -->
- The record is HTML under `research/`, each heading the question a reader would ask from the map,
  each entry written for a casual reader: glossary tooltips for terms, session notes in HTML
  comments, nothing about what the entry used to say. A modal's explanation is written from a research
  section its `Entry:` names. It is written PER ENTRY and BUILT into the site a reader opens
  (features 258, 301, 303): a question is one stem in one flat directory, `research/questions/NNNN-<heading id>.html`
  with how our maps draw it beside it as `.drawing.html`, each page's footnotes in the `.notes.html` beside it; a
  source is `research/sources/010-works-cited/<range>/NNNN-<key>.html`, tagged (period of its evidence, region, kind) from `research/source-tags.json`
  and grouped by `research/source-sections.json` (feature 305). Each question carries TAGS (subjects - the first primary - settings,
  one level) from `research/tags.json`, and `research/contents.json` declares the sections, their order and the tag
  rule each takes: a question lives in the first section that takes it, ordered by level then number, so regrouping
  is an edit to `contents.json` alone. `make record` builds `research/site/` - a page per question with its notes
  numbered from 1 at its foot, a page per section of each half and per tag, and the whole record on one page
  (`all.html`) - never committed, built on main by render-sync. A POINTER to the research - a code comment, a doc, a
  spec, an `Entry:` - names the FILE (`research/questions/NNNN-<heading id>.html`, or
  `research/contents.json#<section>` for a whole section), never a built page; `l7r-gate check research-pointers`
  holds it at the gate's preflight and the push, and `make fragment-move FROM= TO=` renames a question with every pointer to it.
  Find a question with a glob on its heading id or a grep over `research/questions/` - there is no index - and never
  edit a built page; footnote numbers are allocated at build and are typed nowhere.
- Reading and checking are dispatched to agents, in the background: `source-reader` (read what you
  cite), `quote-check`, `record-format`, `source-applicability` (judged BEFORE a source's numbers
  reach a map or a rule). What is mechanical runs FIRST, as a script, and its output goes
  in the agent's prompt: `make source-pages OUT=<dir> URL=<u>` before `source-reader` (the page itself, saved
  to grep, where a fetch gives an extract), `make quote-verbatim Q=<NNNN> [NOTES=<ids>]` before `quote-check` (is the
  passage on the page, character for character), `make record-prepass Q=<NNNN>` (or `IN=<section>`) before
  `record-format`, `make size-table PLAN=<svg>` before `size-audit`. `make source-pages` also prints each page's
  earlier reads from the sources-consulted ledger and saves it once in the host's page cache; record every page's
  outcome with `make source-outcome` (feature 288).
- A record check reads a BUNDLE: `make check-bundle Q=<NNNN>` (or `KEY=<k>`) copies what it
  needs, prepass output included, OUT of the repository, and the dispatch names its `MANIFEST.md` - an
  agent reading a file here is handed every `CLAUDE.md` above it, ~28,000 tokens (feature 250). The agent's
  reply is compact: counts first, then only what to act on. A research page is worked in two fresh sessions, write then
  check-and-apply, from briefs (`make page-session BRIEF="<1> <2>" TASKS="<feature> T<n>"`); `make notes` prints only the notes you name.
  A write session takes at most four questions and ten new registry keys (feature 274: its cost grows with the square
  of its length); the runner refuses a larger brief unless it declares `<!-- page-load: kind=check|assertions|split|handover -->`,
  and `make reserve`'s eleventh key sends the rest to a continuation brief. Coordination files are read by line
  (`make lines`) and written without reading (`make append`); a page session loads `docs/instructions/page-session-rules.md`
  in place of this file.

### Added since 2026-10-17

(moved VERBATIM from the root CLAUDE.md on 2026-12-04 by feature 470 T101, which slimmed the root to what every session needs every time; lines this section already held in fuller form were not repeated)

- Whether a finding APPLIES to a case, form or map is the record's and the reviewers' to rule, never the GM's; where the record is
  silent on a choice, take a knob or the algorithmically easier route and say which (GM 2026-10-25; `escalation-check` tests 4-5).
- **A defect is a wrong outcome, not a difference** (`docs/process/feature-work/part-2.md`; GM 2026-11-19): a claim the code does not
  literally match where the behavior is fine is fixed by restating the claim, not the code.
<!-- PROCESS: RESEARCH_CLAIMS_CHECKED.switch_decides -->
<!-- PROCESS: RESEARCH_CLAIMS_CHECKED.phase_task_clean -->
- **The claims switch is at `report`** (feature 445, the GM 2026-10-28): a claims finding refuses no landing and files no task while
  it is checked and listed by `make claims-report`; only an owed claim or a form problem refuses - except a feature-444 phase task (a Rust stage), refused while any finding is open in a file its delta changes (444 FR-021). `make claims-clean REASON=` throws
  it to the long-run rule - no landing while the report lists an open finding - when the claims feature after the rewrite closes.
