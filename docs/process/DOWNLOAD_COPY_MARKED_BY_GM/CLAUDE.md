The GM's copy of the download list is written only by its sync, and a session adds to the canonical list, at its end

- `sync_alone_writes`: the GM's copy of the list, `/host-l7r-repo/academic-sources/TO-DOWNLOAD.md`, is theirs to mark, and `make
  downloads-sync` alone writes it. The hook `download-copy-hooks` refuses an Edit, a Write or a shell command that writes it; a
  read passes. Instead: a new source goes to the canonical list (`list_appended`). The escape, for a repair of the copy the GM
  asks for: `DOWNLOAD_COPY_OK="<the GM's words>"` in the shell command.
- `blocked_page_asked_for`: a page that refuses the container's fetch is not thereby unreadable. When a source matters and only a
  person can open it, the session asks the GM for it (`list_appended`) and reads the copy they save, before it says the source
  cannot be read. Held by this text alone: nothing refuses a session that does not ask.
- `list_appended`: a session adds a source only the GM can fetch to the canonical list, `research/to-download/` (its `part-NNN.md`
  files), with `make download-add FILE=<draft.md>`, which numbers the entry and appends it at the end. The push refuses a list
  that, against `origin/main`'s, lost, moved or inserted an entry, used a number twice, has an entry without its mark lines, or gave
  a new entry a number that is not numeric or not above the highest on main. No escape: add the entry with `make download-add`,
  or put back what was moved or taken out.
- `both_links`: every new entry carries two links: the address the session believes the work is at, kept even where the fetch failed
  there, and `- Fallback:`, a Google search that finds that work and no other. `make download-add` refuses a draft entry lacking
  either. No escape: add the missing link to the draft.
- `marks_ingested_first`: `make downloads-sync` refuses while the copy holds anything not yet ingested, naming the entries. No
  escape: `make downloads-ingest`, then sync.
- `list_committed_first`: `make downloads-sync` refuses while the canonical list has uncommitted changes. No escape: commit the
  list, then sync.
