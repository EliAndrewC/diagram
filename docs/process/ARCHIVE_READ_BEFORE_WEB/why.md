A page the archive holds is there whole, as text; a `WebFetch` of the same page gives a model's summary of it. So the archived copy is both
the cheaper read and the exact one, which a character-for-character check of a quotation needs. The cost of not asking was in what a
check could see, not in tokens: most of the agents' web fetches were of pages already held, many of them PDFs read through a summary.

`local_before_web` covers a research pass, a search for how a place was built, farmed, planted or lived in, whoever runs it: a session, a
headless page session, or the `research-pass` or `source-reader` agent. A web search outside research, for a tooling question say, is not
covered. The line follows the GM's ruling, which placed the step in the research procedure (`history.md`, 2026-10-02); no source gives a
reason for stopping there. Why it has no guard is weighed in `history.md`, 2026-10-10, the entry on web
searches. It names one command for both ways of searching, by meaning and by text, because each found sources the other missed.

`held_page_read_first` is a refusal because the refusal carries the route: it reaches every agent, defined or ad hoc, and the ad-hoc
agents that fetched held pages had been told nothing of the archive. What it sees:

- `WebFetch` alone, on an `http` or `https` URL. The fetches measured were that tool's. A shell fetch is told by `held_fetch_told` and
  not refused; no source gives a reason for that difference. The scripts' own reads are `live_first_in_scripts`'s.
- A URL with a row in `research/archive/` of the tree the session works in and, in the main checkout's store, a `text.txt` or a
  `page-cache-text.txt` that is not empty. The second is the text the page cache held, kept where the site gave no page or one that would
  not render; where both are there, both are named, since the served one can be an empty results page. With no text the refusal has no path to give, so the fetch passes.
- The URL as the archive names it: a `#` fragment or closing punctuation does not hide a held page. Another address of the same page is
  another URL, and passes: the archive files each page under an id made from its URL as cited, and the guard looks up that id alone. No
  source gives a reason for stopping there.

`second_fetch_live` needs no reason stated because the second fetch is itself the statement: the actor has been shown the archived copy
and wants the live page, as a check that the link is still public does. The guard does not see whether the archived text was opened
between the two. It compares the URL as written, so the same page asked with another fragment is refused once more.

`each_actor_first` is drawn at the agent, not the session, so that the route reaches every agent with no change to its instructions.

`held_fetch_told` gives the archive's rule a tool on the fetches its hook reads: a `WebFetch`, and a Bash command that runs `curl`,
`wget`, `lynx`, `w3m`, `xh`, `http`, `https`, `python -m urllib`, or `make source-pages`, `archive`, `archive-sources`, `reserve`,
`source-outcome` or `quote-verbatim`. The hook is the one that refuses blocked sites, and the notice reads the same commands. It does
not see a request a script makes for itself, a fetcher not listed here, a shell URL written without `http://` or `https://`, or a
fetch run in the main checkout; no source gives a reason for stopping at these. A URL built from a shell variable is passed over too,
since it is no page anyone can open. It counts a row of the archive as a copy only where the row names a capture or a downloaded file: a
row can record that the page could not be reached, and a notice of a copy that is not there sends the reader to nothing. A copy with no
readable text is told of here, though the refusal passes it. The cut to the first of several URLs is
`GUARD_MESSAGE_TERSE.list_capped`'s, which keeps a guard's message short.

`live_first_in_scripts` puts the live page first, the other way round from the guard, because a citation is readable only where its live
link answers, which the archive cannot show. It covers the three readers the card names, those built on the page cache's one reader
(`CachedPages`), and no other script; no source gives a reason for stopping there. A copy in the page cache stands for the live page for
seven days (`MAX_AGE_DAYS`), unless `REFRESH=1` asks for a new fetch. The figure is the page cache's, which has no ident: its plan chose
it, and no measurement sized it. Its reasons there: nearly all the saving is in the first day, so a longer age buys little, and a week
spans a feature's write-then-check cycle and bounds how stale a check of a quotation can be. The archive stands behind both for the pages
a script cannot read. The code falls short in cache-only mode: a page the archive holds and the page cache does not comes back
NOT-CACHED, with no archived text. The fault is filed. A bot-check page counts as one: it is the host's challenge served in the page's
place, so it is never saved, and one saved earlier is passed over. A site on the blocked list is not asked for at either place, since
such a site is never read, cited or archived.

`archive_confirms_only` stops at confirming because extracting a PDF's text can split words, so a passage missing from it proves nothing.
Nor does it show that a reader can open the page: a quotation found only in the archive is READABLE when the live link answered, and has
no readability verdict (`-`) when it did not. The code falls short in one case: where a footnote's first link is read live without the
passage and a later link is read from the archive without it, the verdict is NOT-ON-PAGE, not the NOT-CHECKED the rule gives. The fault
is filed.
