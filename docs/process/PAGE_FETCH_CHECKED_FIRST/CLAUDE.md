A page is checked before it is fetched: a blocked site is never read, and what the page was tried for before is told

- `blocked_fetch_refused`: no route fetches a URL on a domain of `research/blocked-domains.json`, or on a subdomain of one: a `WebFetch`,
  a Bash command that runs a fetcher or a source make target, or the scripts' own reads. A command that only mentions the domain passes.
- `blocked_never_stored`: such a URL is refused by the sources-consulted ledger, the page cache, the archive, the not-kept list and the
  attempts log. It is not written up as a source considered and rejected.
- `blocked_never_cited`: the record's build refuses a registry entry or a footnote that links one.
- `banned_at_citation`: a source forbidden for another reason than being written by a machine is refused where it is cited, by a pattern over
  its address in `research/banned-citations.json`. Its site can still be read.
- `gm_adds_a_domain`: each entry carries the GM's approval, its date and words; a list with an entry lacking them is refused whole. A
  session or an agent may propose a domain, never add one.
- `every_read_recorded`: `make source-pages`, `make archive`, `make archive-find`, a `WebFetch` and a shell fetch each add a line to
  `research/source-attempts.jsonl` saying what was sought. `make source-pages` refuses a read with no `SOUGHT=`.
- `earlier_attempts_told`: `make source-pages`, `make archive-find`, a `WebFetch` and a shell fetch show the page's earlier attempts and
  the uncited filter's verdict on it. It is a notice and refuses nothing.
- `judged_page_needs_reason`: `make source-pages` refuses a page already recorded `not-found` or `not-applicable` for the same question.

**Escape**: for `judged_page_needs_reason`, `REREAD="<what changed, or what is looked for now>"`, two words and eight characters or more.
The other rules have none.

**Instead**: for a blocked site, find the same fact on another page, or state its absence. To see a page's attempts without fetching it,
`make attempts URL=<url>` (or `KEY=<key>`, `Q=<NNNN>`); to record what a read gave, `make source-outcome URL=<url> OUTCOME=<outcome>`.

An archived page is `ARCHIVE_READ_BEFORE_WEB`'s: the hook that carries this decision also gives its notice, `held_fetch_told`.
