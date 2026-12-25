# The research record's rules, in full - with the GM's words and the incidents behind them - part 2 of 4

Part 2 of [research-record-rules.md](../research-record-rules.md), which lists every part; split by its own headings within the 20,000-byte bar (484 T05).

## Every reference is a link (GM 2026-09-06, feature 190)

The GM, `specs/190-source-keys-are-links/request.md`, "The GM's request, verbatim". So a key in a
research file is never bare. Write it as a link, and the target follows from the key's CITATION LINE in
`SOURCES.html` (the entry's first paragraph, the one that names the work and its URL):

- a document we READ - the citation line carries a URL and no not-read marker - links to that URL, the FIRST
  one on the line: `` [`wang-ochiai-2022`](https://doi.org/10.1080/13467581.2021.1972810) ``;
- a document we did NOT read - the line says `SUMMARY-ONLY` or `URL: none`, or records its URL as `unfetched`
  with no `READ` beside it - links to its registry entry, `` [`ma-2024-desire-paths`](../../../../research/sources/010-works-cited/6140-ma-2024-desire-paths.html) ``
  (`../SOURCES.md#...` from `cities/`), because the entry is where "we could not read it" is said, and a link
  to the page would present an unread source as a read one.

The key stays the link text (the registry, the tests and the class entries name keys). A document named in
prose without a key - *"Wikipedia 'Desire path'"* in an older `**Sources (read):**` paragraph or a body
sentence - is linked the same way, by looking its key up; and so is a citation by AUTHOR SURNAME in a finding's
body (*"Sugiura counts a firewood SHED on 0.76"*, *"that is Tabayashi's rule"*; GM 2026-09-06: *"Yes link them
too"*), at its first mention in a section, later mentions in the same section staying plain. A read document with
no entry gets one first (the `source-reader` reads the page - since feature 255 from the full text `make source-pages OUT=<dir> URL=<u>` saved before it was dispatched, grepped rather than fetched as an extract; the entry records the URL and the READ date) and is
never linked to a URL nobody fetched; before a key is coined the registry is searched by URL, percent-decoded, and
by the whole entry - six "unregistered" documents in feature 190 were registered under keys the prose did not
suggest. A `**Pointers, not read:**` item with no entry, a page named only as silent or unreadable, and an
unregistered summary-only or withdrawn item stay plain; a REGISTERED name is linked whatever label surrounds it.
The site's build refuses a bare key in a note, or one linked to the wrong kind of target (`rust/gate/crates/research/src/record/rules.rs`, 496 T26). The one-off conversion (459 keyed sites, 202
prose-named citations, 32 new entries; five review rounds and the GM's ruling) is recorded in
`specs/190-source-keys-are-links/`.

## A reference QUOTES the passage it rests on, and the quote is checked (GM 2026-09-06, feature 194)

The GM, `specs/194-quoted-footnotes-html-record/request.md`, "Feature 194 - the GM's request, verbatim (2026-09-06, via /goal)". So the citation form is a FOOTNOTE that quotes:

- after the assertion, `<sup class="fn"><a id="fnref-n" href="#fn-n">n</a></sup>` - one per assertion, even where a paragraph carries several (`specs/194-quoted-footnotes-html-record/request.md`, "Feature 194 - the GM's request, verbatim (2026-09-06, via /goal)"); a sentence that rests on two sources
  carries two;
- on the page's CITATIONS PAGE (feature 211, below; it was the page's own foot until then), in `<section class="footnotes"><ol>`, `<li id="fn-n"><a href="url"><code>key</code></a> -
  「the quoted passage」 (one clause on what it bears on when that is not plain) <a class="fnback" href="../<name>.html#fnref-n">back</a></li>` -
  and when the passage is not English, **the quote is the English translation, marked as one** (GM 2026-09-07, feature
  202, `specs/202-quote-the-translation/request.md`: *"for foreign language things we want to quote the English translation rather than the original
  text but we also want to note that it is a translation"*): `「English translation」 (translated; original: 「原文」)` - since feature 292 (GM 2026-09-29) the language is the original's own and this
  project is presumed the translator, so only another translator is named (the GM's browser, a machine translation saved
  on a date), and English is presumed, so the source's own English carries no marker; the original follows the note as the anchor a checker finds on the page, never as a
  second quote; a translation is this project's own English and follows house style (the guard's 「」 exemption
  cannot tell it from an original - held by hand); a source's own English needs no note. The same form holds in body
  prose and in a `SOURCES.html` entry. The record's 472 foreign-language passages were converted on 2026-09-07
  (`specs/202-quote-the-translation/`) - the key linked by feature 190's rule, the
  passage VERBATIM from the page, or PASSAGES when one is not enough - verbatim INCLUDING the source's own spelling and dashes: the house-style guard holds quoted spans (「」, “”, a straight-quoted span in prose) out of its corrections (GM 2026-09-06, `specs/503-top-level-tidy/rulings-2026-09-06.md`, "A reference QUOTES the passage it rests on, and the quote is checked (2026-09-06)"), and a `quote-check` reports a hyphen for a dash or an Americanized spelling as `DIFFERS`. A SUMMARY-ONLY source is NOT cited (feature 195, below); the
  GM's own notes (`URL: none`) quote the note. Nothing is quoted from memory.
- a section carries no `<p><strong>Sources:</strong> ...</p>` roster (feature 292): its sources are the keys its footnotes cite.

## A citation LINKS to a page where its quote can be READ - or there is no citation (GM 2026-09-06, feature 195)

<!-- PROCESS: CITATION_QUOTES_ITS_SOURCE.readable_page -->

The GM: *"If we are linking to online sources whose content which is quotable from public sources does not support our claims then we should not cite it. For example, even if a given source is "known" to support a point we are making, if we are not able to simultaneously quote a relevant passage with a quote which actually backs up our assertion and then link to a page on the public internet where that quote can be read, then we should NOT be claiming that the source supports us."* Two halves, both or neither: the quoted passage that backs the assertion, and a link to a page on
the public internet where that passage can be read. So a footnote is one of THREE forms:

- **CITATION**: `<a href="https://..."><code>key</code></a> - 「passage」 (gloss)`, the link an `http(s)` page on which the
  passage can be read - the paper's public PDF rather than its abstract page, the full-text view rather than a library
  landing page, the original-language page rather than an English rendering that is on no page. A paywalled or
  login-walled text, a search summary, an abstract that does not carry the passage: none is such a page.
- **ABSENCE**: `no publicly readable source (searched YYYY-MM-DD: what was tried; the passage the record carried came from
  the registry entry key, which is no longer cited)` - no key link (not even a bare `<code>` one), no URL. The assertion stands, honestly
  labeled as resting on nothing a reader can check (`docs/guidance/research/research-doctrine.md`: an unlabeled guess is the one failure); the
  registry entry stays as the record of the search, marked *Not cited* and labeled SUMMARY-ONLY where only a summary was seen, and it says what was
  searched and what was seen. An absence note that has been searched to
  exhaustion - **two independent passes on different dates, each naming the tools it used, the second naming one the
  first lacked** - may carry `settled DATE` beside its search and leave the backlog; it re-opens on anything that
  changes what can be read. Settling is never obligatory, and a note left open costs nothing but an honest number:
  feature 232's second pass found readable sources for 90 of 162 notes a first pass had called absent.

- **GROUNDS**: `no source is owed: <reason>` - no key, no link, no passage, because there is nothing to find
  (GM 2026-09-12, feature 235: *"what can we do in the future to not label things like decisions that we have made as 'absent'? ...
  something being 'absent' implies that there is a action that we need to take ... if we're counting things that are not actually
  problems in a category that is meant to denote problems, then we're just gonna keep getting confused"*). The reason comes from a CLOSED
  list of six - `measured on our own maps`, `the record's own silence`, `follows from the definitions`,
  `physical necessity`, `a drawing convention`, `this project's decision` - and a note may name more than one where
  a sentence rests on more than one. **Two things it may never carry**: a claim about how a place was built,
  farmed, planted, governed or lived in, and a sentence the record labels a GUESS about the physical world. Both
  owe a citation or an absence note however they are dressed (a sentence labeled UNRESEARCHED owes neither until the
  backlog reaches it, feature 451 T236, and a grounds note on it is still misused), and that prohibition is the whole guard - without it
  a hard research question can be relabelled a decision and the backlog flatters itself. Only two of the six are
  exemplified in today's record; the rest are vocabulary for the future, and using one on an existing note takes a
  written argument at that note's page. Where a note converts FROM an absence note, its recorded search is kept in
  an HTML comment: a reader owed no source has no use for it, and it is the evidence the question was asked before
  the note left the backlog.

<!-- PROCESS: CITATION_QUOTES_ITS_SOURCE.gm_notes_excepted -->
The one exception, by KEY, RULED by the GM (2026-09-07, `specs/503-top-level-tidy/rulings-2026-09-07.md`, "Quote what you cite (2026-09-07)"): the GM's own campaign notes (`l7r.md`, `budgets.md`; today `l7r-median-domain`) are canon,
not a source claimed to support a historical point - they keep their registry link: *"it is correct to make L7R setting notes an exception to the citation rule, so that should indeed be a
documented exception"*. Nothing else is carved out: not a
`URL: none` print-only book, not a page that has gone away, not a SUMMARY-ONLY entry. This superseded the 2026-08-27
SUMMARY-ONLY citation clause; the 2026-09-06 sweep that brought the record under it - 780
footnotes, every one without a recorded SEEN verdict re-fetched - is `specs/195-cite-only-what-can-be-read/`.

<!-- PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.blocked_page_asked_for -->
**A page the container cannot fetch is not thereby unreadable.** mdpi.com, Wiley, Springer, ScienceDirect and others
refuse automated fetches while serving a person; when a source matters, the GM downloads it (2026-09-07, `specs/503-top-level-tidy/rulings-2026-09-07.md`, "A page the container cannot fetch is not thereby unreadable (2026-09-07)") into `l7r/academic-sources/`,
mounted here at `/host-l7r-repo/academic-sources/`, and `make archive-inbox` moves it into the source archive once it is
pushed (feature 309; `make archive-find` names the copy). The session reads the copy (an Opus reader per paper, passages
verbatim with page or section), the footnote links the PUBLIC page and says the copy was read, and the quote-check runs
against the copy. A paywalled full text whose abstract is public is cited for the abstract's words only. **Whether a page is public is the GM's
test, not the container's**: the GM has no academic subscription, so a page they can open is open to anyone (GM 2026-09-07, `specs/503-top-level-tidy/rulings-2026-09-07.md`, "A page the container cannot fetch is not thereby unreadable (2026-09-07)") - a 403 to an automated fetch says nothing about
a reader. The Wiley Biological Flora page behind `packer-2017-phragmites` was confirmed public that way. What the paper
does NOT say is written down where the claim stands - the first six papers read this way (feature 195 T07) supported
about half of what the record had attributed to them, and the rest is labeled GUESS now.

<!-- PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.list_appended -->
<!-- PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.both_links -->
<!-- PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.sync_alone_writes -->
**A source the GM is to fetch by hand goes on the download list, in the GM's format, appended at the END** (feature 242,
GM 2026-09-14). Whenever a session has a source, page or document for the GM to look at or download - a `source-reader`
that could not fetch a page a person can open, a `quote-check` NOT-READABLE, a dead link with a likely copy elsewhere, a
paper only a library holds - it is saved in MARKDOWN in the canonical list `research/to-download/` with `make
download-add FILE=<draft>` (feature 313; the GM's `academic-sources/TO-DOWNLOAD.md` is their marked copy, written only by
`make downloads-sync`), one entry per work, appended at the end and never inserted into the middle, so the GM can work down the list and know that everything above where they stopped is done.
Each entry carries: a heading naming the work (author or publisher, title, and what it is about where the title does not
say); a clickable link to **the URL the session believes the document lives at** - its best guess, kept even when the
fetch failed there or the address could not be verified, because the GM's browser may succeed where the container did
not; a clickable **Google-search link as the backup**, whose query is chosen so that the search uniquely identifies the
resource (the title plus whatever it takes - author, host, a distinctive phrase, the file name - for the work to be the
first result and no other work to match), URL-encoded so the link is live; **what rests on it** - which footnotes on which
pages the record would lose if the work did not say what it is thought to say; and **what blocked the fetch, or why the
item is on the list where nothing blocked it**. BOTH links on every entry, always: the GM (2026-09-14), `specs/242-cite-the-unfootnoted-assertions/request.md`, "The GM's addition on the download list's FORMAT (2026-09-14)". A wrong or dead
direct link then costs them one extra click rather than a hunt. A list handed over only in a chat message is not saved.
Since feature 313 it is enforced: the list is in this repository, `make download-add` checks an entry's parts and appends
it, the push refuses an entry lost, moved or inserted, and `download-copy-hooks` refuses a write to the GM's copy.

Two checks hold it. The record's build (`make record CHECK=1`, at the push) holds part of the mechanical half: every reference
resolves, every definition is referenced, and every cited key has its registry entry and write-ups. A note's form is only counted
(`make footnote-census`; 496 T26). The **`quote-check` agent** (`.claude/agents/quote-check.md`, Opus at medium effort, AFTER `make quote-verbatim Q=<NNNN> [NOTES=<ids>]` has checked every passage against its page character for character with no model and its report is named in the prompt - feature 251; verification not
judgment - the sibling of `source-reader`) holds the half a test cannot: per footnote, is the quote VERBATIM on
the page (or DIFFERS / NOT-ON-PAGE), does it SUPPORT the assertion it is attached to (or PARTIAL /
DOES-NOT-SUPPORT), and per section, which assertions carry no footnote. Run it in the background on every new or
changed research entry before the feature lands, and record its verdicts in the feature's tasks (a physical
task's `source-reader confirmed` box is `quote-check confirmed` from here). The page renders the footnotes with
the ACOUP hover (`html/`, below): hover a reference and the note appears beside it.


**A spreadsheet's cell, and a page of Morisada or Gamble (GM 2026-10-19, feature 407).** Asked whether a cell of a public
.xls download counts as a readable page (the Bochum Zhili wage and freight rows of 0260 and 0275), and whether Morisada and
Gamble notes may link their exact page rather than the volume (the registry's first URL), the GM, `specs/407-cite-the-page-itself/request.md`, "The GM's words, verbatim (2026-10-19, answering the money session's open items)".
The permission is for those two works and for spreadsheet files of any work; a general "link the page the passage is on"
for every source was not asked and is not built. Such a link stands in a notes file only, and only to a URL on the key's citation
line; nothing checks it.
