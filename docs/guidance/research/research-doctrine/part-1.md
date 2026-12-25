# The research doctrine, as the GM ruled it - part 1 of 4

Part 1 of [research-doctrine.md](../research-doctrine.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T37).

## The historical grounding bookends

A feature that changes what a generator asserts about the world - the settlement and compound engines above all, and any
later generator that draws or states how a place was farmed, built or lived in - has historical-grounding work at both
ends: an analysis BEFORE it is built, and a check of the ARTIFACT after. This does not bend, because the failure it
stops is silent: a historically impossible map looks fine, passes every check, and is caught only if a human happens to
ask about it. No check holds it; the plan template asks it.

**Before any design**, the feature's `research.md` states, for each element the feature adds or changes:

1. **What the historical reality was**, China first with Japan corroborating, in enough detail to be checked: not
   "terraces existed" but what determined their placement, their extent and their season.
2. **Whether the proposed design matches it**, said outright. A design that does not match is changed or dropped at this
   point, not built and revisited.
3. **What determines the element in reality** - topography, season, tenure, economy. A generator usually gets the
   EXISTENCE of a thing right and its GOVERNING VARIABLE wrong.

A feature that cannot state its grounding is not ready to build.

**An existing finding that answers the question is a valid research pass**, and is cited. **A grounding claim already
written into a rule or a governing document is not**: it is an input to the research, never a substitute for it. Such a
claim once said dike-ponds replaced rice across whole districts, and a feature was specified to delete the overlay on its
word; the research found a scatter of dike-ponds among rice was the normal state (feature 010).

**Before "done"**, the feature examines the RENDERED picture - not the code and not the intent - and confirms that each
element still matches those findings. This is a step of its own: passing the checks proves that a map agrees with itself,
never that it is historically true. The case behind it: an overlay once colored about a third of the paddy plots yellow for
rape in flower. It passed every check and its comment cited the real rotation, and it was wrong, since rice and rape are
the two halves of one rotation in the SAME plot and never stand together. Only looking at the picture and asking what
season it showed could find that.

## Calibrated liberty: one reading chosen within a range (GM 2026-07-19)

Honesty about thin evidence is not paralysis. A favorable reading MAY be chosen on purpose where all three of these hold
together:

1. the research shows the thing is **plausibly true**;
2. the **degree** to which it was true is genuinely unclear, or varies by region; and
3. a particular reading within that range **serves the project** (legibility, visual variation, playability).

What it costs is disclosure: the choice, its plausible range, and the reason it was picked, said to be no historical one, are
written in the feature's `research.md` and beside the rule in the code. It never invents a range the research does not
support, and never calls a clear finding unclear: no convenience makes rice and rape stand in one field at once. Where
the record shows distinct FORMS the knob takes precedence (the ladder below); this is for one element whose degree lies
along a continuum and needs one figure to draw.

## What the record is for, in the GM's words (2026-08-26)

> one of my goals is to be able to create HTML versions of these maps. After all, the maps themselves begin as coordinates, which get rendered into SVG, which get converted to png image files, but that could easily also be extended to render an HTML version ... a player might hover over a brush land and then see it highlighted and then be able to click on it to learn more about it. This would allow us to do things like explain why is there a brush land here, what is meant by these glyphs that are being rendered, and so forth. And then, of course, this would be most useful when rendering city maps where players might highlight a type of building and then see every building of that type highlighted and then be able to click on it to learn more about that type of building ... a tannery or a dojo or a Samurai country estate ... Why are they placed where they are on the map? What are some interesting historical facts about them?

And the same day:

> it is very important that all decisions that we make about how maps are rendered be captured so that we can communicate both what is historically accurate and what deviates as well as the things that we had to make guesses about because there simply are not firm numbers about such things.

A decision not recorded when it is made cannot be recovered later. The rule that follows from this is
[the doctrine's](../research-doctrine.md) "WHAT THE RECORD IS FOR".

## China first, then Japan

Rokugan's **land** - its geography, terrain, agriculture, demographics, settlement patterns and transport - is inspired
more by CHINA (especially the Song/Ming rice-growing south our population density anchors to) than by Japan. When a map
or geography question could go either way, the Chinese answer is the guiding star; the Japanese answer is the tiebreaker,
used when the Chinese reality is ambiguous or strongly region-dependent.

- **Research and record BOTH.** Japanese rural life is often the better documented, and much transfers (both are wet-rice
  monsoon-Asian societies). Record the Japanese findings; where the two DIFFER, resolve to the Chinese reality and say so.
- **The division of labor:** the physical and economic layer follows China - valley-bottom paddy with terraced or dry
  margins, nucleated villages, pond-and-canal irrigation (the *beitang* and comb doctrine), wheelbarrow, porter and boat
  transport, road and settlement scale. The cultural surface stays Japanese - clan and personal names, the samurai caste,
  *kami* and their shrines (torii, Inari, Benten), *minka* architecture vocabulary, the title block's Japanese terms. Draw
  a Japanese-flavored society on a Chinese-shaped land.
- **Already applied this way:** the nucleated village form (Knapp: rice-south villages of ~30-60 households), the COMB
  irrigation default (Chinese canal doctrine and *beitang* pond systems), demographics and budgets anchored to Song/Ming.
- **The GM's setting canon overrides the historical default.** China-first governs the UNDECIDED questions; where the GM
  has established canon that diverges, the canon wins. The worked example: artificial transport canals are ubiquitous in
  Ming China but in Rokugan are a LION-lands feature only (other clans use natural water or land), so they are a tunable
  exception, not the Empire-wide rule ([`research/contents.json#ways`](../../../../research/contents.json#ways)).

## Do not put a question to the GM that our documentation or history already answers

**GM 2026-08-24**, `specs/503-top-level-tidy/rulings-2026-08-24.md`, "Do not put a question to the GM that our documentation or history already answers (2026-08-24)"; the filter cuts such a question (`GM_ESCALATIONS_FILTERED.answered_question_cut`). Said while declining to rule on the paddy-tint question, because the code's own doctrine already
stated what the color meant: a session had read its documentation, found it clear, and queued a ruling anyway - which
costs the GM a decision they had effectively already made and stalls the work until they make it twice. The check is one
line before you write the question: **does something we have already written answer this?** If it does, follow it and
say in the commit that you did. The documentation can be stale, wrong, or older than a constraint; then the departure is
the thing to raise, with the reason, not the original question.

**GM 2026-08-18**, after three questions were escalated as "rulings wanted" and two of them turned out to be settled in
the vernacular-architecture literature the moment anyone searched. So the ladder above
starts one rung earlier - OUR DOCS, then the record, then a knob or the easier route - and no rung is skipped:

1. **Research it** - real sources, China first and Japan as tiebreaker (above). Write the finding into
   [`research/`](../../../../research/) whether or not it changes code, so the next session does not pay for the same search.
2. **If the research is decisive, implement the answer.** No knob, no ruling; write down that it was decisive, so a later
   reviewer who finds the result surprising reads the finding instead of re-opening it.
3. **If two forms are supportable, add a KNOB** rolled per settlement from the map's own seed, so that its value depends on
   the seed and the knob's name alone (`roll` in `rust/phases/src/pyrand.rs`). Its range and the evidence for it are
   recorded where the knob lives. Two attested forms are a gift, not an obstacle: they are a place two maps can honestly differ.
4. **If the record is silent or contradicts itself, take a knob or whatever is easier to build, and say which.** It is not put to the
   GM (2026-10-25): *"if our research findings do not indicate that things were any particular way, then we can either make it a
   tunable knob, or we can just do whatever is algorithmically easier."* What stays the GM's is taste, canon and what only they
   can price (`.claude/agents/escalation-check.md`); such an ask states what was searched, what was found, and why it is
   still unsettled.

**The worked example** is the back-rank lane question: the research came back decisive on one axis and two-formed on the
other in the same pass. *Access* is non-negotiable ("every house in the nucleated village is accessible via the
interconnected system of narrow lanes and alleys"), while the *form* of that access is two-shaped - accretive alleys off
the spine, or a planned back lane behind the plots. One axis became a requirement and the other a knob
([`research/contents.json#homesteads`](../../../../research/contents.json#homesteads)).

**A corollary**, from the same day's ruling on the twin detector: when a knob and the geometry disagree, that is a placer
bug, not an axis-selection question - fix the drawing to match what was rolled. And a check measures WHAT WAS DRAWN,
never the knob (the GM, 2026-08-24, `specs/503-top-level-tidy/rulings-2026-08-24.md`, "Do not put a question to the GM that our documentation or history already answers (2026-08-24)"): the placer honors the knob, the check measures the drawing, and their
disagreement is the bug report.

## The record is written per entry, and the pages are assembled (feature 258, GM 2026-09-20)

The GM asked whether the record's HTML pages should be split into per-entry files that a script
assembles back into the same documents, because editing a file of hundreds of kilobytes costs tokens.
The measurement said yes and moved the reason: reads of `research/` by the SESSION are 0.56% of all tool
output and 90% of them already ask for a window, but one research page was **23% to 98% of everything
that entered a checking agent's context** - a median of 68% over seventeen recorded runs - to check one
entry (`specs/258-split-the-record-into-per-entry-files/research.md` R2, R3).

So a question is `research/questions/NNNN-<heading id>.html` (feature 303), its footnotes are the `.notes.html` beside it,
a source is `research/sources/NNNN-<key>.html`, and `make record` writes the pages a reader opens. The
operative rules - how to find an entry without reading a page, how to add a question or a footnote, what
to hand a check - are in `research/CLAUDE.md`.

Three things worth knowing beyond the mechanics:

- **Footnote numbers are allocated at assembly, in document order, and are typed nowhere.** Before this,
  16 of 19 pages carried their references out of order, because a note added mid-page either renumbers
  everything after it by hand or is appended out of order. Two defects fell out of allocating rather
  than typing: 4 references carried no `id` at all, and 2 pages carried a duplicated one.
- **Byte-identity is what made the split checkable, and it is not enough by itself.** Splitting and
  rejoining is lossless wherever you cut, so a splitter that cut through an HTML comment would assemble
  back byte for byte while writing fragments that correspond to nothing - which is exactly the trap
  `SOURCES.html` carries, an 8,042-byte comment holding two whole `<h2>` groups no reader sees. The
  tests assert the section count and the heading ids as well as the bytes.
- **The rule that a check reads the fragment lives in the agent CONTRACTS**, because a defined agent
  launches without this repository's `CLAUDE.md` files (feature 256). It is the whole saving; an agent
  that still opens the page collects nothing from the split.

## Every cited source is archived, privately (feature 309, GM 2026-10-02)

The GM asked for *"backup copies of all of the content we are referencing"*, against *"websites going offline, failing
to be maintained"* and *"changing URLs in a website redesign"*: every web page and every PDF the record cites, *"even
things which seem at low risk of going away, like wikipedia pages"*, a web page *"whole ... with images and css and such
and not just the html content"*. A citation is a verbatim quote from a page the reader can open; a page that dies or is
edited under its quote leaves the footnote uncheckable, so the record keeps its own copy of every cited page.

The copies live in the private repository `EliAndrewC/diagram-research`, private on purpose: *"If someone's copyrighted
work goes offline then having a private copy allows me to contact the author and ask whether they are okay with me
hosting a copy publicly, but for now I just want an archive."* Nothing from it is linked or copied anywhere public. The
host keeps one working copy of it, pushed straight to GitHub - no clone of it per session (the GM). The GM's own
downloaded files in `academic-sources/` that copy a cited source are archived beside its captures. The mechanism, the
fallback order for a dead or a refused page and the measurements: `specs/309-source-archive/`; the operative rule:
`research/downloads.md`.

<!-- PROCESS: ARCHIVE_READ_BEFORE_WEB.local_before_web -->
**Amendment (the GM, 2026-10-02).** The download directory is a queue, `specs/309-source-archive/request.md`, "Amendment 1 (GM, 2026-10-02, verbatim)". Sources read
and not cited are archived too, since a paper checked for one fact may be wanted later for another (`specs/309-source-archive/request.md`, "Amendment 1 (GM, 2026-10-02, verbatim)") - every page a session
reads, the earlier reads included (the GM's choice). Then, the same day, the GM held that backfill and moved the
uncited pages to their own feature (312): a page not worth keeping is recorded with why and never stored, and a page kept
gets a write-up like any cited source; until it lands, a page is archived when it is cited. And the research pass looks in the archive first: *"our research
procedure should include a step where we first check to see if we already have something, rather than going out and
trying to find it on the internet"* - `make archive-inbox`, then `make archive-find`, before any search.
