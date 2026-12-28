## The page trusted to stay, or copied (2026-10-02, 309)

- **Weighed**: a link alone, against a copy of every page cited.
- **Taken**: `every_page`, `kept_private` and `one_working_copy`. The GM asked for them: 309 request.md.
- **Rejected**: a public copy, for other people's rights in the pages.
- **Reopens**: a public archive that holds the same pages and can be relied on.

## A page of the research guide, or a decision (2026-12-26, S1900)

- **Weighed**: `ARCHIVE_READ_BEFORE_WEB` and `CITATION_QUOTES_ITS_SOURCE`, against a decision of its own.
- **Taken**: its own.
- **Rejected**: the first is about reading what is held and would stand if only some pages were; the second would stand with no copies at all.
- **Reopens**: the archive given up.
- **Measurements**: the archive's rows
  - `2026-12-26T12-50-31Z`: 7,401

## A copy counts once it is pushed (2026-12-28, S2008)

- **Weighed**: a row called archived when its copy is committed on this machine, against one that waits until the push goes through.
- **Taken**: the second, for `every_page`: a run of `make archive-sources` writes each row `pending-upload` and settles them after its push.
  The next run pushes what waits before it fetches.
- **Rejected**: a push after every page, since a run takes hundreds and pushes them by the batch.
- **Reopens**: a row that says archived with no copy in the private repository, or one left waiting for good.
