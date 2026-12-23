A page the archive holds is there whole, as text; a `WebFetch` of the same page gives a model's summary of it. So the archived copy is both
the cheaper read and the exact one, which a character-for-character check of a quotation needs. The cost of not asking was in what a
check could see, not in tokens: when it was measured, 946 of the agents' 1,213 web fetches were of pages already held, and 572 of those
were PDFs read through a summary.

`local_before_web` covers a search pass, which may otherwise go looking on the internet for what the project has. It has no guard: when
it was measured, all 23 main sessions that had searched the web had looked locally first, and none of the 227 searches measured matched a
record question's heading, so there was no gap for one to close. It names one command for both ways of searching, by meaning and by
text, because each found sources the other missed.

`held_page_read_first` is a refusal and not a line in each agent's instructions because the refusal carries the route: it reaches every
agent, defined or ad hoc, and the ad-hoc agents that fetched held pages had been told nothing of the archive. What it sees:

- `WebFetch` alone, on an `http` or `https` URL. The fetches measured were that tool's. A shell fetch is told by `held_fetch_told` and
  not refused; no source gives a reason for that difference. The scripts' own reads are `live_first_in_scripts`'s.
- A URL with a row in `research/archive/` of the tree the session works in and a `text.txt` that is not empty in the main checkout's
  store. With no text the refusal has no path to give, so the fetch passes.
- The URL as the archive names it: a `#` fragment or closing punctuation does not hide a held page. Another address of the same page is
  another URL, and passes.

`second_fetch_live` needs no reason stated because the second fetch is itself the statement: the actor has been shown the archived copy
and wants the live page, as a check that the link is still public does. The guard does not see whether the archived text was opened
between the two. It compares the URL as written, so the same page asked with another fragment is refused once more.

`each_actor_first` is drawn at the agent, not the session, so that the route reaches every agent with no change to its instructions.

`held_fetch_told` gives the archive's rule a tool on every route a fetch takes, shell commands with it. It counts a row of the archive as
a copy only where the row names a capture or a downloaded file: a row can record that the page could not be reached, and a notice
of a copy that is not there sends the reader to nothing. A copy with no readable text is told of here, though the refusal passes it.

`live_first_in_scripts` puts the live page first, the other way round from the guard, because a citation is readable only
where its live link answers, which the archive cannot show. A copy in the page cache stands for the live page for seven
days, the cache's own rule, unless `REFRESH=1` asks for a new fetch. The archive stands behind both for the pages a script cannot read. A
bot-check page counts as one: it is the host's challenge served in the page's place, so it is never saved, and one saved earlier is
passed over. The archive's text is never put in the page cache, which holds what was fetched. A site on the blocked list is not asked
for at either place, since such a site is never read, cited or archived.

`archive_confirms_only` stops at confirming because extracting a PDF's text can split words, so a passage missing from it proves nothing.
Nor does it show that a reader can open the page: a quotation found only in the archive is READABLE when the live link answered, and has
no readability verdict (`-`) when it did not.
