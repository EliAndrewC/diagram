# The research record's rules, in full - with the GM's words and the incidents behind them - part 3 of 4

Part 3 of [research-record-rules.md](../research-record-rules.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## Written for the reader: tooltips, comments, no history (GM 2026-09-07, feature 209)

The GM read the first entry of `homesteads.html` as a reader would and ruled three things, each *"not only a
change to this one specific section, but a general rule for how these research sections should look"*. They
are the form of every entry from here, new or revised:

1. **A term the reader would not know is a tooltip, as on the map.** *"Please apply the same kind of tooltip
   rules to our research sections that we have in our diagram HTML pages ... having a tool tip with the actual
   definition of this would be helpful."* ONE glossary serves both surfaces: `l7r/diagram/interactive/assets/glossary.json`, loaded by `glossary.py` (feature 207 made the entries data).
   Add the term there, with its variants and a definition written from the record's own text, and run
   `make glossary`, which writes `research/assets/glossary.js`; every page loads it, and `assets/record.js`
   wraps every occurrence in the visible text - headings, prose, footnotes, never a code span - in the map's
   dotted-underline `.gl` span, the definition shown in the footnote box on hover. Nothing is wrapped by hand.
   The gate holds the asset in sync and fails a term no modal and no page uses
   (`tests/interactive/test_record_format.py`).
2. **A note for a session is an HTML comment.** *"anything which is a note for you, which is to say a note
   for Claude code sessions, which are modifying these things, should be hidden in HTML comments. This
   includes, but is not limited to, references to spec kit features or the history of how things came to be
   this way ... If you feel that you actually need this because it helps you to understand what each research
   section is in reference to, then that is fine, and you can keep that sort of thing in HTML comments."* So an
   entry's `Grounds:` and `Evidence:` fields are comments on the lines after the heading (`<!-- Grounds: ... -->`,
   `<!-- Evidence: ... -->`; of `Evidence: attested` the GM: *"not especially helpful to a human reader"*), and a
   spec-kit feature, a task id, a spec directory, a test, a make target, an engine identifier - a constant, a
   function, a knob's code name, a module path - or a fetch verdict (`READ`, `SUMMARY-ONLY`, `UNFETCHABLE`) in the
   body goes into a comment beside the sentence it annotates, or is dropped when the sentence reads whole
   without it. The `Sources:` roster stays visible: it is the reader's list of the works, and each key's
   parenthetical says what the work contributed, nothing about when or how it was read. What is NOT a note for
   a session: a source key that links to its work; a GM ruling and the alternatives it declined (the decision the
   record owes its reader); the honest label on a claim - a GUESS, or a search that found nothing, with its date; an
   UNRESEARCHED, not yet searched.
3. **No history of the document in the document.** *"I do not see any purpose in recording in our research
   findings references to things which used to be in these documents that were wrong and have since been
   removed ... the commentary about the history of how this research document came to read as it does now is
   pointless. If we ever need to get that information, we can look it up in our version control history. And
   the purpose of this document is to contain information which continues to be useful in an ongoing basis for
   our project, both for future Claude Code sessions, which are using this research to drive the generation of
   our maps, and for the humans who read this document."* So no "corrected 2026-09-06: the page gives X, not
   Y", no "used to say", no "re-read with the charset honored", no "the pointer was summary-only until", no
   "carried from the 2026-07 chat research", no "feature 143 re-sourced this". When a finding changes, the entry
   is REWRITTEN to say the finding; the old wording lives in git. What stays is what continues to be useful: the
   figure, the quoted evidence, the decision and who made it, and the honest label on what the record could not
   support. The feature-195 absence note keeps its visible half - `no publicly readable source (searched
   YYYY-MM-DD: what was tried)` - and its provenance ("the passage came from `key`") is a comment in the `<li>`.

**Two checks hold it**, the same split as feature 194's. `tests/interactive/test_record_format.py` holds the
mechanical half at the gate: the fields are comments, every page loads the glossary, the asset equals its
derivation, every term is used, and the shapes of session-speak and history that recurred (a feature number, a
task id, a correction date, a fetch verdict, "used to say") are absent from the visible text. The
**`record-format` agent** (`.claude/agents/record-format.md`, Opus at medium effort, handed the listing of `make record-prepass Q=<NNNN>` in its prompt - feature 251) holds the half a
test cannot: per section, the VOCABULARY that deserves a tooltip (with a definition drafted from the record),
the SESSION NOTES still visible, and the HISTORY still visible, each quoted with the rewrite it proposes. Run
it beside `quote-check` on every new or changed entry before the feature lands, and record its verdicts in the
feature's tasks. **They stay two agents, dispatched in the same turn** (GM 2026-09-07, spec 209 D5): one fetches
and can stall, the other reads one file; one verifies characters, the other judges what a reader meets; the rule
of thumb is one agent per question you would want answered even if the other's answer never arrived. The registry (`SOURCES.html`) loads the glossary but is not under rules 2 and 3 (spec 209 D6:
its `READ` markers are read by the link classifier and its entries are the record of the search); whether it
should be is the GM's question.

## The notes live on a CITATIONS PAGE, and every cited work says what it is (GM 2026-09-07, feature 211)

The GM: *"this is making the research pages fairly long ... I think that we should have, inside to our research/
directory, a research/citations directory ... All of the citations at the end of a research file can be moved into
the citations document. We should be careful to avoid duplicating content because currently the tooltips ... display
the actual content."* So every research page had, from feature 211 to 301, a citations page beside it in a
`citations` directory of the record (one level deeper for a city page), and three things followed:

- (Feature 301, 2026-10-01, retired the WRITTEN citations pages and their derived scripts: the site carries each
  question's notes at its own foot, numbered from 1, with the works they cite - see "The record is a built site"
  below; and feature 303 gave each page its own notes file. What follows is how the notes stood from feature 211 to
  301; the write-ups' part still holds whole.)
  **The notes are on the citations page, once.** Its `<section class="footnotes"><ol>` holds every `<li id="fn-n">` -
  the key link, the quoted passage, the gloss, exactly as before; a note may run to several paragraphs (`<p>` inside
  the `<li>`) when a quotation is lengthened or explanation added. The research page keeps the references
  (`<sup class="fn"><a id="fnref-n" href="citations/<name>.html#fn-n">n</a></sup>`; `../citations/cities/<name>.html#fn-n`
  from `cities/`) and, where the notes were, one line linking to the citations page. **The hover still shows the
  note**: the research page loads `citations/<name>.js`, a DERIVED script `make citations` writes from the citations
  page (a page opened from disk cannot fetch a sibling file, so the note reaches it as a script), and
  `tests/interactive/test_citations.py` fails while the committed script differs from its derivation. Nothing is
  typed twice. **To add a footnote**: the `<li>` on the citations page (its back link `../<name>.html#fnref-n`),
  the reference on the research page, then `make citations`.
- **Every cited work is explained ONCE, in its registry entry.** Since feature 211 a `SOURCES.html` entry carries,
  after its citation line, `<p><em>What it is:</em> ...</p>` (one to three sentences: the kind of work, its authors,
  its date, what it is about) and `<p><em>Why it applies, and its limits:</em> ...</p>` (one to three sentences: why it
  is a good and valid source for what we use it to look up, and its honest limitations - the GM's examples: *"some of
  our research may be from the year nineteen hundred ... much of the land surveyed in China during that period was not
  yet industrialized ... However, we should still be honest that there were modern agricultural techniques which would
  have been employed"*; *"we use sources on Korea and Korean agriculture because we were not able to find publicly
  available sources that were more directly applicable"*). The WORKS section at the top of every citations page -
  each work its footnotes cite, in order of first citation, with its citation line and both write-ups - is DERIVED
  from those entries by `make citations` between two markers, so a work cited from two pages has one write-up
  (*"we do not want to have multiple different write ups of a single paper"*). A cited key with no write-up fails the
  gate: a new source is not cited until its entry says what it is and why it applies. Both write-ups are written for
  the reader (the rules above: tooltips, comments, no history).
- **A source is JUDGED before it is used, and when its write-up lands.** The **`source-applicability` agent**
  (`.claude/agents/source-applicability.md`, Opus at high effort) reads the work and reports whether it is
  APPLICABLE, APPLICABLE-WITH-LIMITS (each limit named) or NOT-APPLICABLE to a premodern East Asian setting modeled on
  imperial China and pre-Meiji Japan, and whether the write-up's limits are HONEST, MISSING one or OVERSTATED. It runs
  at TWO moments: whenever a source's write-ups are added or changed (every new registry key), and BEFORE a session
  integrates a new source's numbers, claims or details into a map or a rule - a `research: physical` task's fifth
  box, `source-applicability confirmed` (constitution XII; `rust/gate/crates/checks/src/checks/documents/research_boxes.rs`, from feature 211 on).
  The GM: *"whatever subagent check we create in order to justify whether a source is applicable to be used in the
  creation of our diagrams, that subagent check should also be run when we first begin to make use of the source
  prior to integrating its numbers or claims or details into our maps."* A source it finds NOT-APPLICABLE is recorded
  as such in its write-up and listed for the GM; the assertions resting on it keep their label until the GM rules
  what the map should call them (spec 211 D5). The check of the record's 319 cited sources on 2026-09-07 is
  `specs/211-citations-pages/research.md` R3.

## The record IS HTML - edit the page (feature 194, the GM's ruling through its spec review)

Since 2026-09-06 the record's files are `research/<name>.html` (`cities/<name>.html`, `SOURCES.html`, and since feature
211 `citations/<name>.html` beside each), hand-authored
and tracked; the Markdown they were converted from is gone (the GM: *"the markdown on GitHub will no longer exist
as it has been replaced with HTML"*). A page's `<head>` carries the charset, the title and two relative links -
`assets/record.css` and `assets/record.js` (the footnote hover; `../assets/` from `cities/`) - plus, on a research
page, its derived `citations/<name>.js` before `record.js` - and its body is one
`<main>`. Section ids are the record's anchors (`github_anchor` in `interactive/sources.py` - GitHub's rule, kept
when the record converted), the registry's entries are `<h3 id="<key>"><code>key</code></h3>`, and a section's
sources roster is `<p><strong>Sources:</strong> ...</p>`, which the map's modal reads. The maps' "See references"
opens these pages locally (`../../../research/<name>.html#<id>`). GitHub shows a committed `.html` as source, so
the reading path is the local page, not GitHub. The record's `CLAUDE.md` and this file stay Markdown: they are instructions,
not the record.
The mechanics of the page side - the anchor rule, the ordering, the button - are in
[`../l7r/diagram/interactive/CLAUDE.md`](../../../../l7r/diagram/interactive/CLAUDE.md), "The references modal
lists QUESTIONS".

## The record is the ONE home per topic - the rule files retired into it (GM 2026-09-12, feature 229)

The `settlements/*.md` rule files were written to tell a session how to hand-place features. Once the hamlet
tier was scripted the GM asked whether they still earned their place, and an audit of every pair found each
rule file to be, by bytes, mostly text already on its research page, already in the engine with its reasoning,
or describing the validator feature 166 deleted - with a thin layer of decision record and specification that
existed nowhere else. The GM: *"if there are ... explanations in the markdown versions of the files that explain
what we are doing, and the research is explaining why, then that would best be combined just into the research
files"*, and, on the tiers nothing scripts yet, *"moving those into the research pages as well is the right
move ... those specifications will move into the scripted generators once those exist."* So since 2026-09-12:

- **A research page holds, per question, three things**: the finding, the decision it drove (the GM's ruling
  with its date and words, the alternatives declined, a fix tried and reverted with its measurement), and - for
  a rule no generator yet encodes - the **specification** the future generator must satisfy.
- **A specification is `<p class="spec">`, opening `<strong>The rule the map follows:</strong>`**, one per rule
  or tight family, under the question whose finding grounds it. It speaks in the reader's terms - real feet at
  the tier's scale (hamlet and town 1 ft per px, village 2, city and capital 3), the pixel figure in a comment
  beside it - names no engine identifier or check in its visible text, and where the rule has no finding behind
  it says so: a convention chosen so the feature reads at map scale, a calibration against the drawn exhibits,
  or a guess. The class attribute is how the feature that scripts a tier finds every rule it owes and nothing
  else; when the generator encodes a rule with its reasoning at the point of change, the paragraph is retired.
- **A rule the engine already encodes with its reasoning is not written a second time.** The page keeps the
  finding and the decision; the number lives in the code. Where the code's comment lacked the why the rule file
  carried, the why moved onto the page and the comment points at the anchor.
- **Nothing in the tree names a retired rule file.** `tests/interactive/test_record.py` holds it - by path and by
  bare basename, judged per reference - with the same exemptions as the converted-Markdown rule (`specs/`, the
  guard replay corpus, `README.md`) plus the frozen pre-189 class fixture. The four pages this brought into
  being are `settlements.html` (the tiers, what a page states, waivers), `ways.html`, `presentation.html` (the
  drawing conventions, which say they are conventions) and `cities/sizing.html`.
- The inventory of what moved where - every decision, every specification, every finding that only a rule
  file carried, the contradictions resolved on the way - is `specs/229-rule-files-into-research/research.md`.

## When a section a modal was written FROM moves (GM 2026-09-12, feature 234)

What a map's modal says about a feature is its modal file (`interactive/assets/modals/`, feature 319; the
`Kind` class's docstring before it), written FROM a research section its `Entry:` names. The operative rule is
`docs/guidance/maps/modals.md`; this section keeps why. Nothing used to notice when that section's content moved underneath it, and the GM asked the
question that closed the gap - told to update the pigsty write-up, *"if I hadn't said that ... then
would you have done it?"*

**What is owed.** `l7r-gate record entry-owed` (`rust/gate/crates/owed/src/record/entry.rs`, feature 449 T149) names every class whose section's BODY changed while its own
explanation prose did not. `make page-check` prints that list and does not block. **The push REFUSES**
until each named pair is answered: dispatch the `entry-drift` agent at it, rewrite the prose it calls
DRIFTED - or, where the sections moved without any FINDING moving, discharge the lot with one recorded
line, `ENTRY_DRIFT_OK="<what moved, and why no modal is now wrong>"`, which `make audit` lists.

It is enforced rather than expected, on the GM's ruling: *"I don't believe that we should have any such
thing as an unenforced doctrine. If it is unenforced, then it is not a doctrine. something should either
not be considered doctrinal or it should be enforced."* Narrowing the key so it would fire less was
priced first and does not work - firing only on what a reader SEES takes 28 of 30 research-only commits to 27 of 30 (`specs/234-entry-owed-when-the-record-moves/research.md` R5), because separating "this
section now says something different" from "this section was maintained" is a judgment about meaning.

**`record-format` and `quote-check` are NOT this check.** They read a research ENTRY - whether a reader
would understand it, whether its quotations are on the page and support what they are attached to.
Neither of them ever opens a modal, so neither can tell you a modal has gone stale. They are
the changed research entry's own standing obligations and a green pass from either says nothing about
any modal.

**And a renamed heading owes its inbound links** - the rule this file already stated, now checked:
`l7r-gate check entry-headings` (`rust/gate/crates/registry/src/headings.rs`, feature 449 T149) fails the gate and the push when a class's `Entry:` resolves to no
section. A section deliberately not written is written in the declared form
`research/contents.json#<section> (no dedicated entry - recorded as silent)`, which `make audit` enumerates.
