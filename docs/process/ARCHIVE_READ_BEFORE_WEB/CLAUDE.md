The record and its source archive are read before the web; the live page only when it is wanted

- `local_before_web`: a research pass searches the record and the source archive before any web search or fetch. No guard refuses a
  web search made without it; the pass's instructions carry it.
- `held_page_read_first`: an actor's first `WebFetch` of a URL the archive holds readable text of is refused. The refusal gives the
  archived text's path (`text.txt`; a PDF's extracted text) and its capture date, and writes an `archive-first` guard-log line.
- `second_fetch_live`: the same actor's next `WebFetch` of the same URL passes, and so does each one after it.
- `each_actor_first`: an actor is a session and an agent id; each is refused once a page.
- `held_fetch_told`: a `WebFetch`, or a Bash command that runs a fetcher or a source make target, of a page the archive has a copy of is
  told of `make archive-find URL=<url>`. It is a notice: it refuses nothing. Where one command fetches several URLs it may show the
  first URL's lines alone and name the command that prints the others'.
- `live_first_in_scripts`: `make quote-verbatim`, `make source-pages` and a check bundle's `pages/` take the live page first (or its
  saved copy in the page cache), and the archive's text when the page cannot be read: a PDF, a refused host, a bot-check page.
  A bundle reading the page cache alone gives the saved copy, reads the archive only behind a saved bot-check page, and marks any
  other page NOT-CACHED, for the agent to fetch.
- `archive_confirms_only`: a quotation a script finds in the archive's text is VERBATIM; one it does not find there is NOT-CHECKED, for
  a check by hand, never a failure.

**Escape**: for `held_page_read_first`, fetch the same URL again, where the live page itself is wanted: is the link still public, has it
changed. No token and no reason is asked. For `live_first_in_scripts`, `REFRESH=1` fetches the live page again where the saved copy, up
to seven days old, may be out of date. The other rules have none.

**Instead**: `make research-search Q="<question>" TERMS="a|b" KEY=<key>` before a search; `make archive-find URL=<url>` before a fetch; on
a refusal, `Read` the path it names.

Owners: blocked sites, and the earlier attempts at a page told before a fetch, have no ident yet
(502 T68 is to give them one).
