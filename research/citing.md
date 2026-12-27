# Citing a source - footnotes and registry entries

**Load this file when:** you write a footnote or a registry entry, or label a finding.

The short form of these rules is in [`CLAUDE.md`](CLAUDE.md); why each is the rule is in the process decisions
`docs/process/CITATION_QUOTES_ITS_SOURCE/` and `docs/process/SOURCE_JUDGED_BEFORE_USE/`. How a footnote is keyed and a page fetched:
[`editing-the-record.md`](editing-the-record.md).

## Five labels (GM 2026-09-05, feature 183; the fifth GM 2026-11-25, feature 451 T236)

A finding and the modal written from it carry one of five labels: **accurate**, **deviation** (the setting
differs from the history it is based on), **convention** (a glyph drawn at another size or color so the map
reads), **guess** (searched for, the record silent: it owes its absence note), **unresearched** (not yet
searched: a best guess drawn meanwhile, owing no search and no note until the backlog, `make research-backlog`,
reaches it - the GM: *"unresearched would mean that we know we have not yet checked"*). A convention's modal note
says so in the GM's form and ends with the real size or color, or says it was searched for and not found. The word
is the same in the entry, the rule, the code comment and the map's notes; an item tag's `data-label` is
`UNRESEARCHED`, and a pop-up shows an unresearched item on its Guesses tab as it shows a guess.

## Every reference is a link (GM 2026-09-06, feature 190)

A key is never bare. A document we READ links to the first URL on its registry citation line; one we did not
read (`SUMMARY-ONLY`, `URL: none`, `unfetched` without `READ`) links to its registry entry. The key is the link
text. A work named in prose, or by its author's surname at first mention in a section, is linked the same way;
a read document with no entry gets one first (after searching the registry by URL, percent-decoded, and by the
whole entry), and nothing links to a URL nobody fetched. A new entry records the URL and its READ date. A `Pointers, not
read:` item with no entry, a page named only as silent or unreadable, and an unregistered summary-only or withdrawn item
stay plain; a REGISTERED name is linked whatever label surrounds it. The site's build refuses a bare key in a note, and one linked to the
wrong kind of target (`rust/gate/crates/research/src/record/rules.rs`); a work named in prose or by surname and not linked is
`quote-check`'s to report, as `UNLINKED-NAME`.

## A reference QUOTES what it rests on (GM 2026-09-06, feature 194)

<!-- PROCESS: CITATION_QUOTES_ITS_SOURCE.passage_quoted -->
A footnote per assertion - several a sentence when it asserts several things, two on a sentence resting on two
sources - and every note quotes the passage it rests on, VERBATIM including the source's own spelling and dashes (the
house-style guard exempts quoted spans). A foreign passage is quoted in English translation, marked: `「English」
(translated; original: 「原文」)` - the translation follows house style, the original follows the note. English is presumed
and this project is presumed the translator (feature 292, GM 2026-09-29: *"we should presume the source is in English
unless ... stated otherwise ... we should presume that all translations are done by this project unless explicitly stated
otherwise, which allows us to simply say 'translated'"*): an English passage carries no marker, and only a translation by
someone else names them (`translated by <who>`), or one that says more than its language keeps its words; the original
is the checker's anchor, never a second quote. A note quoting several passages joins them with `; ` (a passage that
introduces others ends with `:` before them); the assembly shows them as a list, nested under the introducing one.
**The original is stored apart** (feature 292, GM 2026-09-29): write the note the natural way, original inline, and `make
record` moves each `original: 「...」` run into the question's `NNNN-<id>.originals.html` beside its notes, leaving a
placeholder; the assembly puts it back, and the page shows it collapsed behind a click. No check but `translation-check`
reads an original (the quote-check meets one only where the script could not match it on the page). The same form holds
in body prose and in a registry entry (a file of `research/sources/`). A section carries no `<p><strong>Sources:</strong> ...</p>` roster;
its sources are the keys its footnotes cite. Nothing is quoted from
memory.

## A citation links to a page where its quote can be READ - or it is not a citation (GM 2026-09-06, feature 195)

<!-- PROCESS: CITATION_QUOTES_ITS_SOURCE.readable_page -->
A note is one of THREE forms:

- **CITATION**: `<a href="https://..."><code>key</code></a> - 「passage」 (gloss)` - the link a public page on which
  the passage can be read: the paper's public PDF, not its abstract; the full-text view, not a library landing page;
  the original-language page, not an English rendering that is on no page. Never a paywall, a login wall or a
  search summary.
  A cell of a public spreadsheet (an .xls, .xlsx or .csv anyone can download) is a readable page: the note quotes the
  cell, names its sheet and row, and may link the file itself. Any footnote may link the exact page of its passage (an
  NDL koma, a page image) where the line's first URL does not show the quoted words - a text layer that drops them, as
  Timkovski's djvu drops his fractions. Each such URL is first put on the key's citation line; every other link stays the
  line's first URL (the GM, 2026-10-19, feature 407, for Morisada and Gamble; widened to any work by the round arbiter,
  ask:420-timkovski-first-url).
- **ABSENCE**: `no publicly readable source<!-- searched YYYY-MM-DD: what was tried -->` then what the search found,
  visible - a list of `<span class="pass">` items (`pass sub` nested) where it is several things (feature 292, GM
  2026-09-29: the search log is for a session, so it is a comment; the reader sees the one opening sentence
  `rust/gate/crates/research/src/record/absence.rs` keeps, which `make record` puts in place of the marker, and the findings). The old form, the
  search in visible parentheses, still reads and is converted by the sweep. An absence note supports only a stated silence
  or a GUESS of our own - never a claim of what a named page says that no one here could read (feature 292, GM
  2026-09-30); such a claim is read and quoted, or removed. No key, no URL; the
  assertion stands, honestly labeled; the registry entry stays, marked *Not cited*. It may carry `settled DATE`
  only after two independent passes on different dates, the second using a tool the first lacked, and it re-opens
  on anything that changes what can be read. Settling is never obligatory.
- **GROUNDS**: `no source is owed: <reason>` from a CLOSED list - `measured on our own maps`, `the record's own
  silence`, `follows from the definitions`, `physical necessity`, `a drawing convention`, `this project's
  decision`. NEVER for a claim about how a place was built, farmed, planted, governed or lived in, nor for a
  labeled GUESS about the physical world - those owe a citation or an absence note. A sentence labeled UNRESEARCHED (not yet
  searched, feature 451 T236) owes neither, nor a grounds note: its label is its honesty until a search reaches it, and a
  GROUNDS note on it is still misused. A note may name more than one
  reason; the first use of a reason on an existing note takes a written argument at that note's page (`GROUNDS-UNARGUED`). A
  note converted from an absence note keeps its search in an HTML comment.

<!-- PROCESS: DOWNLOAD_COPY_MARKED_BY_GM.list_appended -->
<!-- PROCESS: CITATION_QUOTES_ITS_SOURCE.gm_notes_excepted -->
The one exception, by the GM's ruling: the GM's own campaign notes are canon and keep their registry link; the registry
entry they open cites the notes on GitHub (feature 307, GM 2026-10-02): the file at
`https://github.com/EliAndrewC/l7r/blob/master/setting/<file>.md`, and each quoted section followed by its heading's URL,
its anchor by GitHub's rule. The build makes every bare URL on a citation line a link that
opens in a new tab, so a citation line is written with its URL in plain text. A page the container cannot fetch is not
thereby unreadable: a source only the GM can fetch is read from the GM's archived copy and asked for with `make
download-add` ([`downloads.md`](downloads.md)).

<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.change_owes -->
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.answer_at_words_read -->
The build refuses a note that resolves to nothing. The **`quote-check`** agent holds the rest -
per note VERBATIM / SUPPORTS, per section the assertions with no footnote - after `make quote-verbatim`, on
the units `make record-owed` names, its verdicts recorded with `make record-checked` and in the task (`quote-check
confirmed`).

## A question's notes stand at its foot; every cited work says what it is (feature 301)

- A note is written in the notes file of the page that cites it (a note two pages cite is in both); the site's page for
  each question carries the notes it cites, numbered from 1, then the works they cite (the GM, 2026-10-01: *"start the
  footnotes counting at one every time ... include the footnotes and reference sources at the bottom of each individual
  page"*); the single page numbers once through the whole record.
- **A registry entry explains its work once**: after the citation line, `<p><em>What it is:</em> ...</p>` and
  `<p><em>Why it applies, and its limits:</em> ...</p>`, each one to three sentences, honest about date, place
  and method. A cited key without both fails the build; every list of works cited is derived from them.
- **A `Used for:` line names each section it serves as a LINK**, never a page file name: `(<a
  href="contents.json#religion-and-the-dead">Religion and the dead</a>)`, the section's id from `research/contents.json`
  and its title as the text. The build links it to the section's page, or to its place on the single page, and refuses
  an id that is not a section (GM 2026-10-02).
- **Every entry is TAGGED, and its limits are its own** (feature 305, GM 2026-10-02: labels whose tooltips carry *"the
  standardized explanation of the strengths and limitations inherent to the category of source, in addition to the
  specific explanation"*). The entry's last line is `<!-- tags: period=a[,b]; region=x[,y]; kind=k -->`, values from
  `research/source-tags.json`, the first of each facet primary; the GM's campaign notes carry none. PERIOD follows the
  evidence the record takes, not the publication (a modern study of Edo registers is `premodern`); the cut-offs by region
  are in the period explanations. `research/source-sections.json` groups every list of works by the primary tags, so
  regrouping is an edit there alone. The labels carry the category's standard limits, so "Why it applies, and its limits"
  states only what is SPECIFIC to the work - never "it is a tertiary article", "a tourism page citing no study", "a
  present-day count used as an anchor", said generically. `make reserve KIND=registry KEY=<k> URL=<u> TAGS="period=..;
  region=..; kind=.."` writes the marker; `make record CHECK=1` refuses an entry untagged, tagged with an unknown value,
  or whose tags no section takes. A vocabulary edit is followed by `make source-tags-contract`.
<!-- PROCESS: RECORD_CHECKS_OWED_BY_WORDS.change_owes -->
- **A source is judged before it is used**: the **`source-applicability`** agent on every write-up `make record-owed`
  names, and BEFORE a source's numbers, claims or details reach a map or a rule (a physical task's fifth box). A
  NOT-APPLICABLE source is recorded and listed for the GM, and the assertions resting on it keep their label until the
  GM rules.
