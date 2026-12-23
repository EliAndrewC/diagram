A blocked site is an AI-generated one: its text is rewritten by a machine from other sources, with no provenance a reader can follow and
many invented facts. A fact found through it can be found another way, so there is nothing to gain by opening it. The ban was once a
written rule alone, and citations of such a site had to be taken out by hand. The other half of the decision is for the honest page that
was already read and did not answer: without a record of what it was read for, the next pass on the topic reads it again.

`blocked_fetch_refused` works on the domain, because the whole site is unfit. It matches the domain and its subdomains, never a name that
merely ends in the same letters. On a Bash command it sees `curl`, `wget`, `lynx`, `w3m`, `xh`, `http`, `https`, `python -m urllib`, and
`make source-pages`, `archive`, `archive-sources`, `reserve`, `source-outcome` and `quote-verbatim`, so that the make target is refused
before it starts. The scripts ask the same list themselves. It does not see a fetcher not listed here, a URL built from a shell variable,
or a blocked site named in a web search's results; no source gives a reason for stopping at these. A URL inside a script written in the
command is refused too, since the script may fetch it. It has no escape because a domain leaves the list only as it joined, by the GM's
edit.

A list the hook cannot trust (not JSON, or an entry with no approval) is refused by every script, but the hook then lets each fetch pass
and says nothing. That is a fault of the hook, not a limit of the rule, and its repair is filed (`history.md`).

`blocked_never_stored` reaches the lists a later session searches for leads, so that a blocked site is not met there as a possible source.
A refused fetch is therefore not logged as an attempt.

`blocked_never_cited` reads the same links the archive counts as cited, an entry's comments among them. A source forbidden for any other
reason is on `research/banned-citations.json`, matched by URL pattern and refused at the citation alone: it may share a domain with
allowed pages, so its site can still be read.

`gm_adds_a_domain` makes the block a category that sites join, not a rule about one site. The `source-filter` agent proposes a domain with
its verdict.

`every_read_recorded` covers cited and uncited sources alike, since one source is read for many questions. A `WebFetch` gives its prompt
as what was sought and a shell fetch its command, each cut at 300 characters (`SOUGHT_CHARS`, a convention no measurement sized); their
question is written `unknown`, as neither names one. The hook does not log a make target, which logs itself, nor a fetch named only inside
a script in the command, a URL with no `http://` or `https://` in a shell command, or a fetch run in the main checkout, where nothing is
written. `make quote-verbatim` and `make archive-sources` log no attempt: they check or copy a page already cited and seek nothing new in it.
A log that cannot be written never stops the read.

`earlier_attempts_told` never refuses, because a page that failed one question may answer another. Where a page has several attempts the
hook shows the first and names `make attempts` for the rest, and where a command fetches several pages it may show the first page's alone;
that cut is `GUARD_MESSAGE_TERSE.list_capped`'s. `make archive` records its attempt and tells of none; no source gives a reason for that.

`judged_page_needs_reason` can refuse because `make source-pages` knows the question. It stops at the same question, and at the two
outcomes that close one: `partial`, `unreadable` and `unknown` leave it open. A read with `QUESTION=none` is not held. The hook only
tells, since a `WebFetch` names no question.
