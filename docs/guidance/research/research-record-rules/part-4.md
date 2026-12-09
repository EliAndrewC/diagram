# The research record's rules, in full - with the GM's words and the incidents behind them - part 4 of 4

Part 4 of [research-record-rules.md](../research-record-rules.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## The record is a built site, and a pointer names a fragment (feature 301, GM 2026-10-01)

The GM: *"what I probably want is a single HTML file that has a table of contents at the very top ... But then it also
gets assembled into a page structure where anything that would be a top-level table of contents entry ... will be its
own separate parent section and then maybe each of our subsections are themselves individual pages within the larger
section, which are linked on the left."* So `make record` builds `research/site/` (`record/site.rs`): the home page,
a page per part (each page of the record), a page per question and per registry entry, and `all.html`, the whole
record on one page under one table of contents - the navigation drawn on the left of every page from one `nav.js`. A
small page numbers its notes from 1 and lists, at its foot, the notes and the works it cites (*"start the footnotes
counting at one every time ... include the footnotes and reference sources at the bottom of each individual page by
including only the ones that are relevant there"*); the single page numbers once through everything. The maps link
the small pages (*"the links to our research from the interactive HTML maps should link to the smaller pages"*).

**Built, never committed.** *"We should definitely stop checking the assembled files into source control"* - and
*"I do want these files to end up on main"*: render-sync builds the site on the main checkout when a fragment, an
asset or the build's code changed (the stamp of `record/site/write.rs`, which render-sync asks through `l7r-gate record site-stale` since feature 449 T222; the Python forwarder deleted), the map renders' model. Nothing in the engine,
the tools or the tests reads a built page: they read the record through the in-memory assembly
(`sources.record_text`), so a fresh clone needs no build to work.

**A pointer names the fragment.** *"The obvious solution is to not link to the generated HTML page, but to link to the
source which is fed into and used to generate that HTML page, because that is the canonical location of the research"*.
A code comment, a doc, a spec, a modal's `Entry:` names the question's file (since feature 303
`research/questions/NNNN-<heading id>.html`, or `research/contents.json#<section>` for a whole section); `l7r-gate check research-pointers` fails the gate and the push on one that does not resolve or
that names a built page, and `make fragment-move` renames a fragment with every pointer to it - the reorder or retitle
that would otherwise strand them. The landed specs were swept too, the GM choosing on 2026-10-01 that the push's spec
check judge a landed spec on what a push CHANGES in it; a pointer there whose heading had since been retired names its
page's directory, the old heading kept as written.

## A question has a size (feature 250 D14, GM 2026-09-26)

The GM, on the fourth measured page of feature 250: *"we have control over whether our page is longer or shorter and
whether it gets split up. In fact, I could have sworn that we already had rules in place to require that research
findings be split up for precisely this reason."* Feature 258 had split the record into one file per QUESTION; nothing
bounded a question. On that page one question of 23,000 bytes (prose 9,000, notes 14,000) was what doubled the reading
of the check on it (`specs/250-close-the-record-checks/research.md` R5). The GM, asked for the size: *"I do not have a
clear sense on what the maximum size a question should grow to is. Since you have already done a bunch of
measurements, then perhaps you would be able to pick something sensible, and then we can try that out."*

**The cap is 20,000 bytes, question file plus notes file.** When it was set the record held 288 questions: median
6,750, 75th percentile 12,400, 90th 18,200, largest 56,200; 23 were over 20,000 (observed 2026-09-26; method:
`l7r-gate check question-size --report` and the size of every `NNN-*.html` with its notes). It is about 5,000 tokens, which
a check reads in one turn; it sits at the record's 90th percentile, so it touches only the unusually large; and the
first question split under it - `cities/government` 080, 38,500 bytes - came out as a 19,800-byte question that still
holds its whole argument, which is the test of a sensible cap: the smallest coherent unit fits under it.

**Since feature 292 the cap counts the prose only** (GM 2026-09-29, approving the session's proposal after asking
*"can we make the size cap not count the notes? ... the whole point of the size cap is to conserve tokens"*). Every check
and every editing session reads a question's prose whole; only the quote-check reads its notes whole, so the notes are
bounded where that check reads them - in batches of at most 12,000 bytes (`rust/gate/crates/bundle/src/record/bundle/check.rs`, `NOTES_BUDGET`: with its
excerpt of the prose, a batch stays within what the old 20,000-byte cap on prose and notes let one check read) - and the
checks that judge prose (`record-style`, `entry-drift`) are not handed the notes at all. Merged topics may therefore
carry the notes their findings need. On 2026-09-29, with the notes uncounted, no question in the record was over the
cap; the prose-only number is to be tuned from what the restyle produces.

**Its HTML comments count** (474 T06, after 0068, 0072, 0241 and 0242 sat within 20 bytes of the cap and a fix touching only
comments could trip it). The cap conserves a check's tokens, and a check's bundle copies the page whole, comments and all:
its agent reads them (`record-format` judges what belongs in one, `modal-research` reads the `Evidence:` line, a removed
claim's history stays in one). On 2026-12-01 they were 1,211,916 of the 6,338,224 bytes of the record's question and drawing
pages, 19% (every `<!--...-->` summed), so a cap on the visible words alone would leave a fifth of that read unbounded. A
comment-only change that trips the cap is split like any other; the refusal says so.

**Applied to what a change touches** at `make quick`, and to every question at `make static` (`l7r-gate check
question-size --all`, 449 T385: 0059 at 20,065 bytes and 0009 at 20,044 stood over the cap while no change touched them,
measured 2026-11-23 by `make question-sizes`): a question over the cap is split by the session working its page, which has
read it, and one no change touched is split by a page session of its own. **How to split without losing context** - the GM's concern, a reader
must not be stranded and a later check must not meet a claim it cannot verify:

- split along TOPICS, never along the entry's own parts: a finding stays with the decision it drove and the
  departures that qualify it, because a check of the decision needs its finding;
- each part is a question a reader would ask from the map, with its own `Sources:` line and its own notes - a note
  moves with the sentence that cites it, and no note is in two places;
- the sentences that join the parts POINT - a link and what the other question is about - and never restate the
  other part's evidence: a restatement is an unfootnoted claim to a check that reads one part alone (the first split
  wrote two such bridges and was corrected before it landed);
- a split that would strip a finding of what it needs to be understood is not made; the session says so instead.
- the source page keeps a POINTER where the moved section stood - a sentence and a link to the page that now holds it
  (the GM 2026-11-23: *"as long as the original page being linked to directs a reader to the other page where the full
  information can be found, then nothing needs to cascade simply because a split occurs"*).

**Never trim a claim to fit; split** (feature 451 T184, the GM 2026-11-23, told the 0009 and 0059 cuts of that day had
dropped content: *"if those size limitations are causing us to cut details that could cascade, then I think that actually
a good rule of thumb is that we should literally never do that ... no edit to maintain entry size should ever be
substantive"*). The cuts (cce80ca436) took 0009's "So every depth above is modern extension guidance.", 0059's
restatement of the lecture that intake works before the end of the Sengoku period "were mostly small, of timber frames
packed with stone", and a run of qualifiers and glosses; both pages were restored and split (0332, 0333). The same
commit also carried earlier checks' corrections (the canal sentence's "division works", an absence note's clause, the
Edo weirs' "large rivers", which their source does not state): the restore brought those back and the record checks
took them out again - a restore is checked like any other edit. `l7r-gate check question-size` (at `make quick`) treats a change as a SIZE EDIT when the page
was over its limit at the base or the words the change removed would put it back over (so a session's add-then-trim is
caught, where "the page shrank" would miss it), and refuses one that drops a claim-bearing token: a number, a label
(GUESS, attested, CONVENTION ...), a quoted passage or a proper name the page and the pages its split pointers name no longer
hold (a split's pointer is the one form the pop-up and claims triage follow, `<a class="moved" href="NNNN-<slug>.html">`;
a token behind a plain link counts as dropped, since the triage would owe its block as removed), or a negation or qualifier (not, only, mostly, every, about ...) its own block no longer holds - page-wide, those
words stand somewhere on every page. Its refusal names the split. A change near the cap that is a correction, not a fit,
passes with `SIZE_EDIT_OK="<why>"`, printed with the run. Measured on cce80ca436 (`--base cce80ca436^`): it refuses 0009
(already, often, every, about) and 0059 (the 1902 treatise's quoted passage, mostly); it also names 0097, whose section
moved to 0331 and was rewritten there from new research - the escape's case. It does not see a claim carried only in plain
words ("the transplanting period was long": of the cuts' fourteen losses it named six tokens), a scope word outside its
classes ("large rivers") or a changed term ("diversion" to "division"): telling a lossless trim from a lossy one takes a
reader, so those stay the page session's and the record checks' to catch - the rule binds every author either way.

**The one exception: a page's own limit.** A page that is one indivisible topic - every split along its topics strands a
finding from what it needs - may carry a limit of its own above the cap (the GM: *"an audit-based process that permits
us to go past the size limit when an adversarial subagent check confirms that there don't seem to be a lot of good ways
to do edits that would allow us to maintain the current amount of useful information ... so that we record a new limit
for this specific entry"*). The session runs the `size-exception` agent (`.claude/agents/size-exception.md`) on the page
and its case; on INDIVISIBLE it records the page in `research/size-limits.json` - `limit`, `date`, `verdict`
(`INDIVISIBLE - <why>`) and the `ledger` row of the pass - which the size check reads in place of the cap for that page
alone. An entry without that verdict, or with a limit not above the cap, is refused. SPLITTABLE names the split, and the
page is split.

## The record is organized by tags, in one flat directory (feature 303, GM 2026-10-01)

The record's top level was its directories: a group "Research" beside a group "Cities" that was also research, "How our
maps draw it" beside "How our maps draw cities", drawing conventions filed as research, and an order that opened on field
archetypes because its folder sorted first. The GM: *"it totally makes sense to have a research section specifically
about cities but if that is about cities then the top level section should probably be about farming settlements"*; the
settlement tiers are *"an excellent place to start since we're literally beginning with saying, hey, what are the
different types of places that we are mapping"*; and of the order within a section, *"anything with a 'foundational' tag
would get presented before anything with a 'subtype' tag or a 'detail' tag or a 'counts and measurements' tag ... running
the makefile command twice in a row will never give output HTML files in two different orders."* And then: *"are we
actually getting anything out of having a directory called cities? Or is that just literally confusing things?"*

So every question is one stem in `research/questions/` - `NNNN-<heading id>.html`, its drawing page `.drawing.html`, each
page's notes and originals beside it - with a number that is its identity and never its order. Each carries tags from
`research/tags.json` (subjects, the first primary; settings; one level), and `research/contents.json` declares the
sections, their nesting and order, and the rule over the tags each takes; a question lives in the first section that
takes it, ordered by level and then number. Regrouping is an edit to `contents.json` and nothing else - the GM's reason
for tags (*"instead of only treating the first tag as the primary one ... it is just a straightforward change"*). Every
tag has its own page in the site, so a question with one home is found under all of them; a question's home follows the
place a reader is looking at from the map, except that a section spanning settings (Estates and other compounds - the
GM's name for the building-plan section - Trades and services, Religion and the dead) takes its subject wherever it
stands. Every pointer by old path, old page or old number was rewritten (*"use the correct new number"*), with no
redirect (*"Nothing is bookmarked"*); `research/moved-303.json` keeps the mapping so the pointer check names the new
form to a late pointer. The measurements, the tag table and the decisions are in `specs/303-research-organization/`.

## Comparative money sources (GM 2026-10-18, feature 391)

The rule, in one line each, is `research/CLAUDE.md`'s section of the same name. Why it exists, in the GM's words
(dictated; "imperative sources" was dictation for "comparative sources"):

> I do actually like the idea of having [comparative] sources. Um, and while I think that in general we should not target sources like The Complete Servant, because one of my players has read this book and done a little work on it, then I think that it is worth including as a openly comparative question, as you say, along the lines of, what did a Regency English household pay its servants? In particular, we have largely avoided using European sources for things like farms and farm yield because European farming communities were just so different. That we don't want to use them as sources for the maps that we create in this project. However, these kinds of comparative sources are much more helpful when talking about money specifically, because one of the things that we are trying to accomplish with our money research is how to convey to players how much things cost, and players have read things like Charles Dickens and Jane Austen, and are familiar with shillings. And whatnot. And so this kind of comparative source can be useful not because we will use it to establish the actual value of a koku, but because if we are able to make monetary comparisons using things like purchasing power parity calculations, then that can serve as a useful way for our real-life players to get a sense of what these wages were like relative to the wages of, for example, characters in stories that they have read, like Jane Austen novels and Charles Dickens novels, etc. So we should not only do this, but we should update our research guidelines to indicate what this category is and why it exists, and also what the limits are to how we are using it, because, as I said, we would not be using sources such as the complete servant for actually determining what the value of a koku is or what things cost in our fictional setting.

What follows from it:
- **It is a source, not a method.** The purchasing-power method that converts a koku is cross-cultural method, not a
  comparative source; the category covers another society's own figures.
- **Not sought out.** A research pass does not go looking for European prices; a comparative source enters when the GM
  asks for it or approves it (*The Complete Servant* because a player read it; the English traveling players because the
  GM raised them).
- **Enforced where it can be.** The `comparative` kind marks the source and its label shows the reader the limits;
  `make record` refuses it cited by a question that is not tagged `comparative` (`record/site.rs`, `comparative_misuse`);
  `source-applicability` judges it on its own society's terms and calls its use outside a comparative question
  NOT-APPLICABLE.
