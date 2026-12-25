- `laid.tsv`: each filing laid onto `develop`, by day, from the commit it leaves. Complete.
- `waited.tsv`: each reply of `make file-staged` that says a filing waits, by day and by ground, beside the replies that say one was laid.
  A wait leaves no commit, so it is read from the sessions' transcripts, which are not versioned.
- The bound: a transcript is lost or a reply cut, so the waits are at least so many. The replies kept hold a sixth of the filings
  `laid.tsv` counts, so no share of the filings that waited is read from the two.
