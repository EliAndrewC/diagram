# What the documents' CLAUDE.md sweep moves, part 2

The rest of [`documents-moves.md`](documents-moves.md), which says how to place a passage.

## 9. Lines 156 to 203

- **Goes to**: `research/citing.md` (new; T79 makes it, "Load this file when: you write a footnote or a registry entry").
- **Out of date in it**: `record/absence.py` is now `rust/gate/crates/research/src/record/absence.rs`. `sources.github_anchor` was never carried over from Python: only GitHub's own rule is left.
- **Placed**: 2026-12-23, `research/citing.md`, corrected. Also out of date: "the four not yet exemplified" - all six reasons are in use (`grep` over the notes, 2026-12-23), so it now says the first use on an existing note. Its last paragraph, "A check round", was already in full in `research/editing-the-record.md`.

> ## A citation links to a page where its quote can be READ - or it is not a citation (GM 2026-09-06, feature 195)
>
> A note is one of THREE forms:
>
> - **CITATION**: `<a href="https://..."><code>key</code></a> - 「passage」 (gloss)` - the link a public page on which
>   the passage can be read: the paper's public PDF, not its abstract; the full-text view, not a library landing page;
>   the original-language page, not an English rendering that is on no page. Never a paywall, a login wall or a
>   search summary.
>   A cell of a public spreadsheet (an .xls, .xlsx or .csv anyone can download) is a readable page: the note quotes the
>   cell, names its sheet and row, and may link the file itself. Any footnote may link the exact page of its passage (an
>   NDL koma, a page image) where the line's first URL does not show the quoted words - a text layer that drops them, as
>   Timkovski's djvu drops his fractions. Each such URL is first put on the key's citation line; every other link stays the
>   line's first URL (the GM, 2026-10-19, feature 407, for Morisada and Gamble; widened to any work by the round arbiter,
>   ask:420-timkovski-first-url).
> - **ABSENCE**: `no publicly readable source<!-- searched YYYY-MM-DD: what was tried -->` then what the search found,
>   visible - a list of `<span class="pass">` items (`pass sub` nested) where it is several things (feature 292, GM
>   2026-09-29: the search log is for a session, so it is a comment; the reader sees the one opening sentence
>   `record/absence.py` keeps, which `make record` puts in place of the marker, and the findings). The old form, the
>   search in visible parentheses, still reads and is converted by the sweep. An absence note supports only a stated silence
>   or a GUESS of our own - never a claim of what a named page says that no one here could read (feature 292, GM
>   2026-09-30); such a claim is read and quoted, or removed. No key, no URL; the
>   assertion stands, honestly labeled; the registry entry stays, marked *Not cited*. It may carry `settled DATE`
>   only after two independent passes on different dates, the second using a tool the first lacked, and it re-opens
>   on anything that changes what can be read. Settling is never obligatory.
> - **GROUNDS**: `no source is owed: <reason>` from a CLOSED list - `measured on our own maps`, `the record's own
>   silence`, `follows from the definitions`, `physical necessity`, `a drawing convention`, `this project's
>   decision`. NEVER for a claim about how a place was built, farmed, planted, governed or lived in, nor for a
>   labeled GUESS about the physical world - those owe a citation or an absence note. A sentence labeled UNRESEARCHED (not yet
>   searched, feature 451 T236) owes neither, nor a grounds note: its label is its honesty until a search reaches it, and a
>   GROUNDS note on it is still misused. A note may name more than one
>   reason; using one of the four not yet exemplified on an existing note takes a written argument at that note's page. A
>   note converted from an absence note keeps its search in an HTML comment.
>
> The one exception, by the GM's ruling: the GM's own campaign notes are canon and keep their registry link; the registry
> entry they open cites the notes on GitHub (feature 307, GM 2026-10-02): the file at
> `https://github.com/EliAndrewC/l7r/blob/master/setting/<file>.md`, and each quoted section followed by its heading's URL,
> its anchor by GitHub's rule (`sources.github_anchor`). The build makes every bare URL on a citation line a link that
> opens in a new tab, so a citation line is written with its URL in plain text. A page the container cannot fetch is not
> thereby unreadable: a source only the GM can fetch is read from the GM's archived copy and asked for with `make
> download-add` ([`downloads.md`](downloads.md)).
>
> The build refuses a note that resolves to nothing. The **`quote-check`** agent holds the rest -
> per note VERBATIM / SUPPORTS, per section the assertions with no footnote - after `make quote-verbatim`, on
> the units `make record-owed` names, its verdicts recorded with `make record-checked` and in the task (`quote-check
> confirmed`).
>
> **A check round** (feature 375): a pop-up or a claim owed only because a page it names moved is triaged first (the
> `claims-triage` / `modal-triage` agents), the page frozen while its check runs, a third round to the `round-arbiter` - in full in [`editing-the-record.md`](editing-the-record.md).

## 10. Lines 205 to 224

- **Goes to**: `research/editing-the-record.md`.
- **Out of date in it**: None.
- **Placed**: 2026-12-23, `research/editing-the-record.md`, whole.

> ## Written for the reader (GM 2026-09-07, feature 209)
>
> 1. **A term the reader would not know is a glossary tooltip** - one glossary for the map and the record, each
>    definition written from the record's own text; nothing is wrapped by hand.
> 2. **A note for a session is an HTML comment**: the `Grounds:` and `Evidence:` fields, a feature, a task, a spec,
>    a test, a make target, an engine identifier, a fetch verdict. Visible: a source key's link, a decision and the
>    alternatives it declined - told as the project's choice, never as a GM ruling (feature 292, GM 2026-09-29: the
>    ruling, its date and words go in an HTML comment beside it) - the honest label on a claim (a GUESS; that a search
>    found nothing - its date and terms are a comment).
> 3. **No history of the document in the document**: no "used to say", no correction dates, no "re-sourced by".
>    A changed finding is REWRITTEN; git holds the old wording. An absence note's provenance ("the passage came from
>    `key`") is an HTML comment inside its `<li>`.
> 4. **A question a reader would not think to ask says why it is here** (GM 2026-10-02, feature 311): an intro paragraph,
>    `<p class="intro">`, first after the heading - what Rokugan or the map has, and that the research below shows what the
>    historical record holds instead. It cites nothing and adds no claim the findings below do not carry. The rule and its
>    form: `STYLE.md` section 2; the **`intro-check`** agent judges it.
>
> The **`record-format`** agent (after
> `make record-prepass`) holds these - VOCABULARY, SESSION NOTE, HISTORY - on the questions whose visible words
> `make record-owed` says changed. The registry is not under rules 2 and 3.

## 11. Lines 226 to 253

- **Goes to**: `research/citing.md` (new; T79 makes it, "Load this file when: you write a footnote or a registry entry").
- **Out of date in it**: None.
- **Placed**: 2026-12-23, `research/citing.md`, whole.

> ## A question's notes stand at its foot; every cited work says what it is (feature 301)
>
> - A note is written in the notes file of the page that cites it (a note two pages cite is in both); the site's page for
>   each question carries the notes it cites, numbered from 1, then the works they cite (the GM, 2026-10-01: *"start the
>   footnotes counting at one every time ... include the footnotes and reference sources at the bottom of each individual
>   page"*); the single page numbers once through the whole record.
> - **A registry entry explains its work once**: after the citation line, `<p><em>What it is:</em> ...</p>` and
>   `<p><em>Why it applies, and its limits:</em> ...</p>`, each one to three sentences, honest about date, place
>   and method. A cited key without both fails the build; every list of works cited is derived from them.
> - **A `Used for:` line names each section it serves as a LINK**, never a page file name: `(<a
>   href="contents.json#religion-and-the-dead">Religion and the dead</a>)`, the section's id from `research/contents.json`
>   and its title as the text. The build links it to the section's page, or to its place on the single page, and refuses
>   an id that is not a section (GM 2026-10-02).
> - **Every entry is TAGGED, and its limits are its own** (feature 305, GM 2026-10-02: labels whose tooltips carry *"the
>   standardized explanation of the strengths and limitations inherent to the category of source, in addition to the
>   specific explanation"*). The entry's last line is `<!-- tags: period=a[,b]; region=x[,y]; kind=k -->`, values from
>   `research/source-tags.json`, the first of each facet primary; the GM's campaign notes carry none. PERIOD follows the
>   evidence the record takes, not the publication (a modern study of Edo registers is `premodern`); the cut-offs by region
>   are in the period explanations. `research/source-sections.json` groups every list of works by the primary tags, so
>   regrouping is an edit there alone. The labels carry the category's standard limits, so "Why it applies, and its limits"
>   states only what is SPECIFIC to the work - never "it is a tertiary article", "a tourism page citing no study", "a
>   present-day count used as an anchor", said generically. `make reserve KIND=registry KEY=<k> URL=<u> TAGS="period=..;
>   region=..; kind=.."` writes the marker; `make record CHECK=1` refuses an entry untagged, tagged with an unknown value,
>   or whose tags no section takes. A vocabulary edit is followed by `make source-tags-contract`.
> - **A source is judged before it is used**: the **`source-applicability`** agent on every write-up `make record-owed`
>   names, and BEFORE a source's numbers, claims or details reach a map or a rule (a physical task's fifth box). A
>   NOT-APPLICABLE source is recorded and listed for the GM, and the assertions resting on it keep their label until the
>   GM rules.

## 12. Lines 255 to 272

- **Goes to**: `research/editing-the-record.md`.
- **Out of date in it**: None.
- **Placed**: 2026-12-23, `research/editing-the-record.md`; `theme.js`, which the build also links, added.

> ## The record IS HTML (feature 194)
>
> The record is hand-authored HTML: the questions under `research/questions/`, the registry's fragments under
> `research/sources/`; a page's heading id is its anchor and its file's slug. `make record` builds the site from them
> (`rust/gate/crates/research/src/record/site.rs`): each page's `<head>` links the site's copy of `assets/record.css`, `site.css`, `glossary.js`,
> `nav.js`, `site.js` and `record.js`. These rule files stay Markdown. The page mechanics are in
> [`../l7r/diagram/interactive/CLAUDE.md`](../l7r/diagram/interactive/CLAUDE.md).
>
> ## The record is the ONE home per topic (GM 2026-09-12, feature 229)
>
> Per question a page holds the finding, the decision it drove (what was chosen and why, the alternatives declined - the
> GM's ruling, its date and words in an HTML comment, feature 292), and - for a rule no generator yet encodes - the
> **specification**, `<p class="spec"><strong>The rule the map follows:</strong> ...</p>`, in real feet at the tier's scale
> (the pixel figure in a comment beside it), naming no engine identifier or check in its visible text, and - where it rests
> on no finding - saying which it is: a convention, a calibration against the drawn exhibits, or a guess; it is retired once
> a generator encodes the rule with its reasoning. A rule the engine encodes with its reasoning is not written twice; a
> reason its code comment lacks goes on the page, and the comment points at the anchor. Nothing names a retired
> `settlements/*.md` rule file.
