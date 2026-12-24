# The research doctrine, as the GM ruled it

*Project reference, split out of [`../CLAUDE.md`](../../../CLAUDE.md) so it is loaded on demand rather
than in every session's context. CLAUDE.md keeps the six rules in one line each; this file is the
full record with the GM's words. The operative form of the citation rules - the footnote shape, the
notes and the works cited - is
[`research/CLAUDE.md`](../../../research/CLAUDE.md), which
auto-loads when a session edits the record, and the download list's is [`research/downloads.md`](../../../research/downloads.md).*

**Load this file when:** a research task raises a question the one-liners do not settle - what
counts as a readable source, when a guess may be recorded, how a two-form finding becomes a knob.

---

- **Record the "why" of every research-driven rule (REQUIRED).** When historical (or setting)
  research leads us to a concrete generation rule, automated check, or magic number - "every
  farmhouse had a work yard," "~30% of farms had a storehouse," "threshing was per-household, not
  communal" - we capture the *reasoning* alongside the *rule*. Encoding the finding into a check or
  generator is necessary but not sufficient: a bare `count >= 0.3 * n` teaches a future reader
  nothing about why 0.3. So write the finding down where the rule lives - a research section, or a
  comment next to the check - covering what the research found, the decision it drove, and any
  deliberate departures from literal reality (features drawn larger than true scale for legibility
  while keeping *relative* sizes roughly honest). This protects against having to redo the research
  when memory fades or the context window rolls over, and applies to any generator, not just
  the settlement engine. A finding that led us to REJECT a design is written down too, so that no
  later pass designs it again.
- **And the sources.** Every research finding names its sources, wherever it is first written down -
  `research/`, a feature's `research.md` or anywhere else - registered by key in
  `research/sources/` with what each was used for and the URL where it can be read (`URL: none -
  <why>` when there is none), because the interactive map owes its reader the source behind each
  claim. Primary and scholarly work first, then serious references (and an encyclopedia article's
  own references over the article); never an AI-generated encyclopedia such as Grokipedia -
  machine-rewritten, no editorial community, no provenance a reader can follow; a web-search summary
  is a pointer to sources, never a source.
- **Read what you cite.** A source is cited only after the page or paper itself has been fetched
  and read - a search summary or another page's paraphrase can state the opposite of what the source
  found. A claim taken from a summary of a source that could not be read is NOT cited (GM
  2026-09-06: *"If we are linking to online sources whose content which is quotable from public
  sources does not support our claims then we should not cite it. For example, even if a given
  source is "known" to support a point we are making, if we are not able to simultaneously quote a
  relevant passage with a quote which actually backs up our assertion and then link to a page on the
  public internet where that quote can be read, then we should NOT be claiming that the source
  supports us."*) - the claim may still be asserted, its footnote an ABSENCE note (no key, no link,
  what was searched and when), the registry entry kept as the record of the search. Dispatch the
  reading to the `source-reader` agent, in the background: give it each claim verbatim with its
  pointer and it returns READ with a quote, SUMMARY-ONLY, CONTRADICTED or NOT-FOUND; the session then
  writes the entry from the quotes.
<!-- PROCESS: CITATION_QUOTES_ITS_SOURCE.passage_quoted -->
<!-- PROCESS: CITATION_QUOTES_ITS_SOURCE.gm_notes_excepted -->
- **Quote what you cite** (GM 2026-09-06, `specs/194-quoted-footnotes-html-record/request.md`, "Feature 194 - the GM's request, verbatim (2026-09-06, via /goal)"). A citation is a FOOTNOTE at the assertion carrying the key, its link and the
  quoted passage(s) verbatim, one per assertion, several in a sentence that makes several; the
  quote is confirmed to be on the page by a SCRIPT (`make quote-verbatim`, feature 251: a model reads
  tokens, not characters, and blurs exactly the hyphen-for-a-dash the record must keep), and the
  `quote-check` agent, handed its report, confirms the quote supports the assertion and that every
  relevant assertion has one, before the entry lands. A foreign-language passage is quoted in
  English translation, marked as one (GM 2026-09-07, `specs/202-quote-the-translation/request.md`, "The GM's request, verbatim (2026-09-07, session "Diagram html")" - the note names the language and the translator, the original follows the note as
  the checker's anchor). The one exception is the GM's own campaign notes, canon rather than
  evidence (GM 2026-09-07, `specs/503-top-level-tidy/rulings-2026-09-07.md`, "Quote what you cite (2026-09-07)").
- **The record is HTML**, hand-authored as one stem per question (`research/questions/NNNN-<heading id>.html`, how
  our maps draw it as its `.drawing.html`, each page's notes beside it; feature 303), tagged and grouped by
  `research/tags.json` and `research/contents.json`, and BUILT by `make record` into the site a reader opens (feature 301, GM 2026-10-01):
  `research/site/`, a page per question with its notes numbered from 1 and the works it cites at its foot, and
  the whole record on one page - never committed, built on main by render-sync. The maps link each question's
  small page, and every pointer to the research names its fragment (`l7r-gate check research-pointers`).
  Every cited work's registry entry says what it is and why it applies with its honest limits - two
  write-ups, written once and derived into the works list at the foot of every page that
  cites the work. Every work carries TAGS - the period of its evidence, its region, its kind - from
  `research/source-tags.json`, and the build groups the works by them (`research/source-sections.json`) and shows each tag
  as a label whose tooltip is the category's standard strengths and limits, so a write-up states only the limits
  specific to its work (feature 305, GM 2026-10-02, `specs/305-source-tags/request.md`, "Message 1 (2026-10-02)") - and a source is judged by the `source-applicability` agent when its write-ups
  land and BEFORE a session integrates its numbers into a map (GM 2026-09-07, `specs/211-citations-pages/request.md`, "The GM's request, verbatim").
<!-- PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.list_appended -->
<!-- PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.both_links -->
- **A source only the GM can fetch goes on the download list, in THEIR format, appended at the
  end** (GM 2026-09-14, `specs/242-cite-the-unfootnoted-assertions/request.md`, "The GM's addition on the download list's FORMAT (2026-09-14)"):
  the canonical list `research/to-download/` through `make download-add` (feature 313; the GM's
  `academic-sources/TO-DOWNLOAD.md` is their marked copy, synced from it), one markdown entry per work with the guessed
  direct link AND the uniquely identifying Google-search link, what rests on it and what blocked it,
  never handed over only in a chat message; the full shape is in the research directory's
  `CLAUDE.md`, "A source the GM is to fetch by hand".
- **WHAT THE RECORD IS FOR - the reader who will click on it** (GM 2026-08-26).
  Every map has an interactive HTML rendering: a player hovers a feature, sees it highlighted,
  clicks it and learns what it is, why it is there (the GM's own account of that reader: part 1, "What the
  record is for, in the GM's words"), and whether that is **historically accurate**, a
  **deliberate deviation** (the SETTING differing from the history it is based on - Legend of the
  Five Rings canon; showing a feature type on the sheet - the near samurai estate; a priced
  trade-off), a **map drawing convention** (a glyph drawn at a different scale or color than the
  feature would have, so the map reads to a human eye - the oversized well, the dark bund beads; GM
  2026-09-05, `specs/183-deviation-versus-drawing-convention/request.md`, "The GM's request, verbatim"), a **guess** made because the record, searched, has no firm number, or an
  **unresearched** best guess drawn before any search (feature 451 T236, the GM 2026-11-25, `specs/451-time-retro-and-efficiency/request.md`, "2026-11-25, a research backlog: UNRESEARCHED, no search before a guess"). On a city map,
  highlight every tannery and learn that a tannery stands by water because hides are soaked. So every
  rendering decision - glyph, size, placement rule, distance, density - is recorded in one of those
  five classes, in `research/` (the finding), the operative doc (the rule) and at the point of change
  (the pointer), and listed in the feature's spec under "Decisions Recorded". An unlabeled guess is
  the one failure: the reader must never be told a guess is a finding.
- **The reader reaches the record by QUESTION** (GM 2026-09-05): the audience is casual RPG enthusiasts curious why these settlements are the way they are (`specs/180-references-as-questions/request.md`, "The GM's request, verbatim"), so a modal's "See references" lists the research headings the feature was written
  from - the questions we asked - each linking to its section on the public GitHub rendering of
  `research/`, where the sources are; the third-party works themselves are one click further out,
  never in the reader's face. A research heading is therefore written as the question a reader would
  ask from the map, and its anchor is stable.
<!-- PROCESS: RECORD_PAGE_WRITTEN_FOR_READER.session_note_hidden -->
<!-- PROCESS: RECORD_PAGE_WRITTEN_FOR_READER.history_not_told -->
- **The entry itself is written for that reader** (GM 2026-09-07): a term they would not know is a
  glossary tooltip exactly as on the map (one glossary, `rust/gate/crates/research/src/glossary.rs`, derived into the
  site's `glossary.js` by `make record`); anything addressed to a session - `Grounds:`,
  `Evidence:`, a feature number, a task id, an engine identifier, a fetch verdict - is an HTML
  comment; and nothing in the entry says what it used to say or when it was corrected (*"we can look
  it up in our version control history"*). The `record-format` agent checks all three on every
  question whose visible words changed (`make record-owed`, feature 311) beside `quote-check`, the
  mechanical shapes raised for it by `make record-prepass`. The sensibility in full: the research directory's `CLAUDE.md`, "Who the record is for".
<!-- PROCESS: DECISION_RECORDED_WHERE_MADE.accepted_limit_recorded -->
- **Record a decision to ACCEPT a limitation, and the alternatives that were declined (REQUIRED)**
  (GM 2026-08-17, `specs/503-top-level-tidy/rulings-2026-08-17.md`, "Record a decision to ACCEPT a limitation, and the alternatives that were declined (2026-08-17)"). The rule above covers a decision that produced a
  rule; this covers the other kind - where we looked at something imperfect and deliberately chose
  to leave it. Undocumented, those are indistinguishable from bugs, and the next session "fixes"
  them. So write down **what was accepted, what it costs in observable terms, which alternatives were
  priced, and who chose** - the rejected options matter as much as the chosen one, because they are
  what stops the question being reopened from scratch. Worked example:
  [`research/contents.json#water`](../../../research/questions/0068-how-wide-canals-and-ditches-are-the-ladder-of-channel-widths.drawing.html)
  "How our maps draw channel widths" - the GM asked why a channel did not visibly narrow, the
  honest answer was that at true scale it cannot, two legibility multipliers were priced against
  keeping true size, and the ruling plus both declined numbers are recorded where the next reader
  will meet the map.
- **RESEARCH BEFORE YOU ASK FOR A RULING (REQUIRED)** (GM 2026-08-18). A question
  about how a place was actually built, farmed or lived in is a RESEARCH question. Run the search
  pass FIRST: *"This is a category of question which should ALWAYS be based on historical research
  when possible, so I should only be asked for a ruling on this kind of question when a research pass
  has already been done and has turned out to be inconclusive."* A record silent on a choice is no
  question for the GM either (the knob ladder's last rung, below). An ask that does reach them, on
  taste or canon, says what was searched, what was found, and why it does not settle the matter. This binds the
  review loop hardest, because that is where these surface: a reviewer writing *"this wants a
  one-line ruling"* has identified a QUESTION, not delegated it.
- **A GUESS IS THE LAST RESORT - RUN THE RESEARCH PASS FIRST, ALWAYS (REQUIRED)** (GM 2026-08-26).
  Not only before asking the GM: before making ANY decision about how a place was built, farmed,
  planted or lived in whose answer you do not know - from the GM, a reviewer, a test or your own
  doubt, however small. The "guess" label is for a record that was searched and found silent. *"if a
  question came up where we had to make this kind of a decision and we didn't know what the research
  would show, we should just always do the research. because that is the kind of project that this is."*
  **Restated 2026-11-25 (feature 451 T236): a RESEARCH BACKLOG.** Told that of eight hamlet searches in
  two days two changed what is drawn, the GM, `specs/451-time-retro-and-efficiency/request.md`, "2026-11-25, a research backlog: UNRESEARCHED, no search before a guess": *"maybe the procedural change here is to not stop and kick off research. In all of these situations
  right away, but rather to have some kind of research backlog. Where we make a best guess about what to render, and then note it
  as being something that is unresearched ... unresearched would mean that we know we have not yet checked"*; offered the rule, *"yes please"*. So a NEW rendering decision may be drawn as a best guess
  labeled **UNRESEARCHED** with no search and no absence note - on its page item (`data-label="UNRESEARCHED"`)
  or its code claim (`<label> - UNRESEARCHED`) - and the research is a backlog, not a stop: `make
  research-backlog [STAGE=]` lists every UNRESEARCHED claim and page item by the code it belongs to, and each
  port stage's end searches the ones it touched. A GUESS still means searched and silent, and still owes its
  absence note. The search still runs FIRST where the decision is foundational (other code builds on it) or a
  guess is likely visibly wrong; and still before the GM is asked.
  <!-- PROCESS: RESEARCH_WAITS_ON_SWITCH.starts_refused -->
  <!-- PROCESS: RESEARCH_WAITS_ON_SWITCH.thrown_with_reason -->
  <!-- PROCESS: RESEARCH_WAITS_ON_SWITCH.escape_with_reason -->
  **Restated 2026-11-25 (feature 451 T244): a RESEARCH SWITCH.** The GM, `specs/451-time-retro-and-efficiency/request.md`, "2026-11-25: the task time breakdown (451 T243)". So `docs/settings/switches.json` carries `research`, `open` (the rules above) or `deferred` (`make
  research-deferred REASON=` / `make research-open REASON=`, `make switches` shows it). While it is
  `deferred`: every new decision is drawn UNRESEARCHED, the foundational and likely-wrong ones too; a port
  stage's end LISTS the backlog it touched (`make research-backlog STAGE=<stage>`) and does not search it; a
  `research: physical` task's boxes are answered `deferred: UNRESEARCHED` on their line, left unticked, which
  the tick accepts only while deferred; and a `research-pass` dispatch or `make page-session` is refused by
  `research_switch_hooks.rs`, `RESEARCH_OK="<reason>"` letting one through, recorded.
<!-- PROCESS: MAPS_FOLLOW_RESEARCH_UNASKED.research_followed -->
<!-- PROCESS: MAPS_FOLLOW_RESEARCH_UNASKED.firm_decision_stands -->
- **MULTIPLE SUPPORTABLE ANSWERS BECOME A KNOB, NOT A CHOICE (REQUIRED)** (GM 2026-08-18). Where the
  research shows a thing was genuinely done more than one way, do NOT pick the reading you prefer:
  make it a **tunable knob with per-settlement variance**, rolled from the map's own seed like every
  other knob. The reason is a project goal rather than a historical one - these maps exist for
  players who must tell one settlement from another at a glance: *"One of our goals in this map
  generation project is to be able to produce settlements which are within historical norms while
  being as different from one another as is justifiable by our historical research."* Every place the record permits two forms is a place two maps can honestly
  differ, and picking one throws that away permanently. The ladder: research it; if decisive,
  implement what it says; if it supports two forms, add the knob; if it is silent, or contradicts
  itself, take a knob or the easier route and say which, never a ruling of the GM's (part 1, the
  ladder). ("Calibrated liberty", part 1, covers a DEGREE along a continuum - how large, how dense,
  how often - never a choice between distinct FORMS.)
- **A FORM ATTESTED ONLY IN MODERN SOURCES IS ELIMINATED FROM THE PREMODERN MAPS (REQUIRED)** (GM
  2026-09-28: *"We should eliminate anything which is only modern"*; and of the dike crops, that nothing appearing only on modern lists stays, `specs/280-modern-only-sweep/request.md`, "The GM's request (verbatim)"). A form earns a place on a map, or a value in a
  knob, only when a premodern source attests it; one read only in a modern manual, survey or listing is
  not drawn, however well documented its modern practice. The rule applies to what the GM once asked for
  as well: the duck pen at a fish pond was drawn because the GM chose it and retired when the record found
  it modern (269 B32), and the cane, banana and vegetable dikes left the dike-crop knob while the attested
  tea dike joined it (269 B34). The same reasoning holds a modern COUNT off the premodern maps: the GM kept
  hamlets without a shrine of their own because the modern counts reflect *"a wealthier and even
  post-industrial society"* (269 B35). Where animals lived in the premodern place - ducks herded in the
  fields rather than penned at the ponds - the write-up of that place says so.

## Parts

This file is split by its own headings into 4 parts, each within the 20,000-byte bar (484 T37); a section is read in the part that holds it:

- [part-1.md](research-doctrine/part-1.md): The historical grounding bookends; Calibrated liberty; What the record is for, in the GM's words; China first, then Japan; Do not put a question to the GM that our documentation or history already answers; The record is written per entry, and the pages are assembled (feature 258, GM 2026-09-20); Every cited source is archived, privately (feature 309, GM 2026-10-02)
- [part-2.md](research-doctrine/part-2.md): What enforces each citation rule (feature 312, FR-005)
- [part-3.md](research-doctrine/part-3.md): What enforces each citation rule (feature 312, FR-005) (continued)
- [part-4.md](research-doctrine/part-4.md): The research rules of the root CLAUDE.md, in full
