# The research record's rules, in full - with the GM's words and the incidents behind them - part 1 of 4

Part 1 of [research-record-rules.md](../research-record-rules.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## What proves a cheaper check is still a good check (feature 260)

Not "it reports the same findings". `record-format` does not reproduce its own tail: three runs on one
entry agreed on eight terms and differed on three, in both directions - including the run that read
MORE (`F259/research.md` R5, `F260/research.md` R2). Features 258 and 259 both wrote that
bar into their specs and 259 landed with it recorded as unmet.

**The bar is: every candidate the prepass raised was ruled on.** `make record-prepass` names the words -
the ones no glossary term defines and the record rarely uses - and the check's report must carry a
verdict for each. That is checkable against the list. What the model notices beyond the list is
welcome and is not part of the bar, because it is the part that varies.

Two things this does NOT cover, so that nobody reads it as covering them: the list is word-level and
cannot see a multi-word term, and it does not raise a word the record uses often. And the rule for a
TIER downgrade - whether a check may run on a cheaper model - is a different decision, and its bar is
not this one: the new tier is re-run on known findings, **three runs a leg** (root `CLAUDE.md`,
`docs/process/feature-work.md`; GM 2026-09-21). That rule fixes its target in advance the way this one
does, so it was never broken the way "the same findings" was; what it was missing was the count, since
one run of a judging agent is not a stable oracle (feature 256).

## The glossary is one file per word (feature 259)

`l7r/diagram/interactive/assets/glossary/<range>/NNNN-<term>.json`, one term each, about 154 bytes, in the folder of its
number's ten thousand (`20000/20700-lined canal.json`; `make reserve` files it there). The
assembled `assets/glossary.json` and the derived `research/assets/glossary.js` are written by
`make glossary` and never hand-edited; `research/assets/glossary-variants.txt` is the derived index -
one tab-separated line per variant, and the term that owns it.

    grep -i '^towpath' research/assets/glossary-variants.txt   is this word defined, and by which term
    ls l7r/diagram/interactive/assets/glossary/*/*-towpath.json   is it a term itself (the filenames are the terms)

Never list the whole folder: about 4,000 names is over 60 KB of context, and every answer above is one line.

A word in prose is usually a VARIANT, and only the index maps it to its term - a grep over the term
files answers with candidates, because a definition may mention a word another term owns. Adding a term
is a new file with a free prefix between its neighbors, then `make glossary`; the prefixes are what
keep the assembled order, and the order decides which definition wins where two terms claim one variant.

## The record is written PER ENTRY, and the pages are assembled (feature 258)

The GM, 2026-09-20, `F258/request.md`, "The first message - the design question"

| what you want | where it is |
|---|---|
| a source's registry entry | `research/sources/010-works-cited/<range>/NNNN-<key>.html`, the range its number's ten thousand (`40000`) - one file, about 1.2 KB |
| a question | `research/questions/NNNN-<heading id>.html`, how our maps draw it beside it as `.drawing.html` (feature 303) |
| a page's footnotes | `<its file>.notes.html`, beside it |
| its tags, the sections | the marker after its heading; `research/tags.json`, `research/contents.json` (feature 303) |
| the page a reader opens | `research/site/q/<heading id>.html`, and `research/site/all.html` for the whole record - BUILT by `make record`, never committed (feature 301) |

**Finding one, without reading a page.** There is no index to consult and none to keep in step:

    find research/sources -name '*-fei-1939*'   a source, by its key
    grep -rl "dike-pond" research/contents.json#water        a question, by something it says
    ls research/contents.json#water                          a page's questions, in order

Do not list all of `research/sources/` - it is over 5,000 entries. Do not open a built page to edit it: the guard will
re-aim an Edit at the one fragment holding its text, and refuse where none or several do.

**Editing.** Open the fragment, edit it, run `make record` at the repository root. The gate and the push
both run `make record CHECK=1`, which builds the whole site in memory and refuses a record that does not build.

**Adding a question**: a free prefix between its neighbors - they count by ten, so there are nine - and
the file begins with its `<h2 id="...">`, which is the record's anchor.

**Adding a footnote**: no number, anywhere. In the prose,
`<sup class="fn" data-note="<key>"></sup>`; in the `.notes.html` beside it,
`<li data-note="<key>">...</li>`. `make record` allocates every number in document order and writes the
reference, the note, the back link and the hover script. A key is unique within its page; where a page
cites one work several times they are `fei-1939`, `fei-1939-2`, and so on.

**Checking one entry**, which is what the split is for:

    make check-bundle Q=<NNNN>     one question, copied OUT of the repository
    make check-bundle KEY=<registry key>                    one source, for source-applicability: a long page as an EXCERPT
                                                            (its front and a window around each passage the record quotes)
    make check-bundle KEY=<registry key> WHOLE=1            one source, for source-reader: the whole page, a long one in parts

The bundle holds the fragment, its notes, the prepass (`make record-prepass`), the quote-verbatim report
(`make quote-verbatim`), the registry entries the notes cite and the glossary's variant index, each written
inline in one `MANIFEST.md` under its origin, so a check reads one file in one turn. Dispatch `quote-check`, `record-format`, `source-applicability` or
`source-reader` naming that MANIFEST and nothing under `/diagram`; `check-bundle-hooks` refuses a
dispatch that points into the repository and prints the command. **Why copies** (feature 250, research
R1): an agent that reads a file here gets every `CLAUDE.md` above it attached - this file among them,
about 28,400 tokens - which `omitClaudeMd` does not stop; on the measured runs that was 55-65% of a
check's context. **The report is compact**: counts on its first line, then only what the session must act on, a pass in one
line (the harness refuses a subagent's report file, so the reply is the report).

**Two sessions per page** (feature 250 D7, and research R2's recommendation 2). A session's cost is its turns times its context, and every
report, file and tool result stays in the context for every later turn: on the measured slice the main
session was 87% of the input and ended at 324,000 tokens a turn. So a research feature is worked a page
at a time, each page in two FRESH sessions - one locates, reads and writes, the next checks and applies - started
from written briefs (`make page-session BRIEF="<1> <2>" TASKS="<feature> T<n>"` runs them in order), and the briefs and the handoff
between them, not the context, carry the state. **A running queue shows on the status line** (the GM, 2026-11-24: a
window waiting on a queue looked frozen, since a detached session is no subagent and the interface lists none): in a
session standing in the queue's clone, `pages #<n> <brief> · active 20s ago`, `· QUIET 9m` once the running session and
its subagents have written nothing for five minutes, `· DEAD 9m (its runner is gone: start it again)` when a queue
silent a minute has no runner process left (2026-11-24: a machine crash left a queue's log reading QUIET), nothing when no
queue is live. It is `_pages` in the user-level
`~/.claude/hooks/usage_cap.py`, read from the queue's run log and the session's transcript, redrawn every
`statusLine.refreshInterval` seconds (`~/.claude/settings.json`); `bash ~/.claude/hooks/test-usage-cap.sh` holds it. `make notes Q= KEYS=` prints a few notes and the
paragraphs carrying them; a re-check names only the notes that moved (`make check-bundle ... NOTES=<key,key>`).

**At most four questions and ten new registry keys to a write session** (feature 274, its research R1). After
feature 250 the cost per thing checked held (median 1.02 M), but the largest context doubled to 246 K, and it was the
write sessions: median 74 turns, a cost that follows the turn count (r = 0.92) and grows roughly with the square of
the length; one 272 write session cost 24.5 M over 109 turns. So the runner counts the questions every brief ASSIGNS
(`l7r-gate brief-load`, `rust/gate/crates/pages/src/brief_load.rs`, which reads `## Your items`, `**Your questions:**` and `**Your pairs**` and never a
do-not-edit paragraph) and refuses one over four, or one assigning nothing, naming the split; a brief that is not a
group's writing declares `<!-- page-load: kind=<kind> -->`, one of `check`, `assertions`, `split` and `handover`, and
is not capped. Keys are not known before writing, so `make reserve` refuses a write session's eleventh registry key
with the continuation: the session writes its unreached items to `$L7R_CONTINUE`, commits and stops, and the runner
queues that brief next, before the group's checks. Escapes: `WRITE_CAP_OK='<reason>'`, `KEY_CAP_OK='<reason>'`,
each logged. **A brief's `Blocks:` line** (451 T243, the GM 2026-11-25, `F451/request.md`, "2026-11-25: the task time breakdown (451 T243)"): a brief carries `Blocks: <feature>
T<n>` when that task's next step waits on the page's result (research deciding which of two implementations to build),
`Blocks: standalone S<n>` for a standalone one, `Blocks: none` when it runs beside other work; the runner writes it on the session's
`Phase` line, and `make task-time` books the session's time as blocking that task. A brief without the line is refused (S1720), unless the start says it, `BLOCKS="<the same>"`, as for the general brief; a
continuation, and a brief a `then:` step prints, take the line of the session before them. A `research-pass` dispatch needs the line too. **Coordination files by line**: 619 whole reads of the claims file, 418 of handoffs and 388 of checks
reports carried about 60 M tokens (5%), so a session reads its own lines with `make lines FILE= KEY=` and adds one
with `make append FILE= LINE=`. And a headless page session carries `docs/instructions/page-session-rules.md` in
place of the root CLAUDE.md (about 5,200 tokens a turn).

This file auto-loads when a research entry is being written or changed - which is exactly when the
rule below applies. The entry's presentation is [`STYLE.md`](../../../../research/STYLE.md), the citing rules the record's
`CLAUDE.md`, and the record a reader browses is the built site (the research README was retired by the GM on 2026-10-01);
this file carries the one thing
that is not a format rule: who the reader is.

## Who the record is for, and how it is organized for them (GM 2026-09-05, feature 180)

The reader this record ultimately serves is not the next session - it is the person looking at an
interactive map. The GM describes them in `F180/request.md`, "The GM's request, verbatim": casual RPG
enthusiasts who want to learn a little more about why these settlements are the way they are. They are curious, not
scholarly, and should not meet an overwhelming wall of text before they reach what they came for.

**So the record is organized as QUESTIONS**, and the reader reaches it through a chain with one step per
level of curiosity:

1. **The map.** They hover a feature and click it; the modal says what it is and why it stands there.
2. **"See references."** The references modal lists the questions we asked while working out that kind
   of feature - the headings of the research sections its explanation was written from, each a link.
3. **The answer.** A question links to its section of the research PAGE, locally from the map
   (since feature 301 the question's own small page in the built site, `../../../research/site/<page>/<anchor>.html`;
   from feature 194 the anchor on its research page, and before that the GitHub rendering of the Markdown),
   where the well-formatted markdown gives the finding, the decision it drove and any disclosed liberty.
4. **The sources.** Each section's footnotes carry the works it rests on, and every key in [`SOURCES.html`](../../../../research/sources/)
   carries the URL where the work can be read (`docs/guidance/research/research-doctrine.md`, "And the sources"), so a reader who truly wants to
   check can - which shows the map rests on actual research and lets them read the public source linked
   (the same request).

The sources are deliberately one click further out than the questions. A reader who stops at step 2 has
learned what was looked into; one who stops at step 3 has the answer; the works themselves are for the
reader who asks for them.

**What this asks of an entry:**

<!-- PROCESS: RECORD_PAGE_WRITTEN_FOR_READER.heading_is_question -->
- **Its heading is the question a reader might ask from the map**, and the answer may follow in the same
  line - *"How close does a farmhouse stand to the paddy? Up against it - but never on the bund"*, *"Is
  every farmhouse reached by a lane, and in what FORM?"*. A heading is the line the reader sees on the
  modal, so write it for them. **The bookkeeping is never in the heading** (GM 2026-09-07, `F503/rulings-2026-09-07.md`, "Its heading is the question a reader might ask from the map (2026-09-07)"): the date, the feature and the task - *"researched 2026-08-27, feature 133 T41"* - go in an HTML
  comment on the line after the heading, `<!-- researched 2026-08-27, feature 133 T41 -->`, where a session parsing
  the page reads it and a reader never sees it. The 28 headings that carried one were converted on 2026-09-07 and
  their anchors recomputed (`interactive/sources.py` `github_anchor` of the clean text); `question_text` still
  strips a dated tail defensively. The map's class entries name a heading by PREFIX (`_names`), so a converted
  heading still matches an entry that quotes the old tail.
- **Its anchor is stable** (the rule since the record began): the modal links to the
  heading's anchor (GitHub's rule, kept), so a rename must fix its inbound links - the rule files, and the class entries
  in `interactive/classes.py` that quote the heading.
- **A class's explanation names the entries it was written from** (`interactive/classes.py`, the `entry`
  field), and that pointer is the whole of what puts a question on a modal: the page resolves it at
  write time, so a new section reaches every map the moment a class entry names it. Nothing is re-typed.
- **The questions the GM has said they will add** are of this kind (their words are in `F180/request.md`, "The GM's request, verbatim"). Each is a research entry with its citations first, and only then a line on a modal. Feature
  180 added none of them - it shows only the questions the record already held (the same request); the GM will say at a later time which new
  questions they want added to what is shown.

## Five labels, and the GM's line between two of them (GM 2026-09-05, feature 183; the fifth GM 2026-11-25, feature 451 T236)

Every map is also a page where a reader clicks a feature to learn what it is, why it stands there and how far it is true to
history (GM 2026-08-26; `docs/guidance/research/research-doctrine.md`, "WHAT THE RECORD IS FOR"), so every decision carries a label.
An entry's finding, and the class explanation written from it, carries one of FIVE labels: **accurate**, **deviation**,
**convention**, **guess** (searched, the record silent), **unresearched** (not yet searched: a best guess drawn
meanwhile, owing no search and no note until `make research-backlog`'s backlog reaches it; the GM, `F451/request.md`, "2026-11-25, a research backlog: UNRESEARCHED, no search before a guess"). The GM's rule for the two in the middle, verbatim (its words are the rule; `F183/request.md`, "The GM's request, verbatim"): a deviation is *"our
fictional setting being different from the actual history and historical places it is based on"*; a map
drawing convention is *"rendering glyphs on a map which are differently scaled or differently colored than
what the features would be in order to make the map more readable and legible to human eyes."* So the
oversized wellhead, the 6 ft hokora, the stand-level bamboo glyph, the dark bund beads and a stream drawn
by rank are CONVENTIONS; a hamlet with no headman, the 6:4 dike reading and the 30 ft trunk road are
DEVIATIONS. A convention's modal note is written in the GM's form - *"Note: we have rendered the bund
beans as larger and darker in color than they actually are, in order to make them visible on the map at this scale"* (the same request) - and ends with the real size or
color from the record, or says in so many words that it was searched for and not found. Write the word
the same way in the entry, the rule file, the code comment and the map's notes: since feature 183 the
record says "a map drawing convention" wherever it used to say "a deviation for legibility", on the GM's
word (2026-09-05, the same request).
