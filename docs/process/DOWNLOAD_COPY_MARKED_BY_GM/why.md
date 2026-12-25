The GM works down the list in a file of their own, ticking boxes as they download, and the marks stand nowhere else until they are
ingested. So the file they mark is a copy, the list the sessions add to is another, in source control, and only two commands pass
anything between them.

## `sync_alone_writes`

A session's write to the copy could lose a mark. It would also be taken for the GM's: ingest compares the copy with the list as it
stood at the last sync, and reads any difference in the copy as an edit the GM made. The hook knows the file by its path.

- It covers the Edit and Write tools and a shell command, the ways a session writes a file. `make downloads-sync` passes because
  the hook sees the `make` command and not the write inside it.
- Reading the copy, searching it or copying it elsewhere passes. No source gives a reason beyond the rule being about writes.
- The canonical list is no concern of the hook: a session may write it, and `list_appended` holds it at the push.
- The escape opens this rule alone, and only from a shell command: an Edit or a Write has nowhere to carry it, so a repair the GM
  asks for is made from the shell. It wants a reason (`docs/process/GUARD_ESCAPE_STATES_REASON/`), and nothing checks that the
  words are the GM's.

The hook asks where a shell command's writes land, not how they are spelled: a redirect of any kind, `sed -i` or `perl -pi` in any
order of options, `tee`, `truncate`, `dd of=`, `cp`, `mv`, `rsync`, `rm`, a git restore, a path relative to a `cd` or held in a
variable the command sets. A file of the copy's name put into its folder counts, and so does the folder moved or removed, a glob the
copy matches, and a script whose text the command itself hands a shell: `bash -c` with its arguments, `eval`, a heredoc, an `echo`
piped to it.

What it does not see is what the call's text does not hold: a variable set outside the command, a script run from a file or piped from
one, the files a source glob matches. Nor does it know a program that writes by an option or a language of its own (`sponge`, `ed`,
`sort -o`). Those are gaps, not permission: the rule refuses them too.

## `blocked_page_asked_for`

Some publishers answer an automated fetch with a refusal and serve the same page to a person, open-access papers among them. A
refusal therefore says nothing about whether a reader can open the page, and the GM can try it by hand.

- It covers a source that matters to the record, since each one costs the GM a download by hand. No source draws that line more
  closely: whether one matters is the session's to judge.
- It ends at the asking and the reading. What a footnote may then quote and link is `docs/process/CITATION_QUOTES_ITS_SOURCE/`.

## `list_appended`

The GM goes down the list in order, so everything above where they stopped is done. An entry put in the middle would be one they
never see, and one moved up from below would be missed the same way. Numbers are how a mark in the copy finds its entry in the
list, so none is used twice: `make download-add` takes the next one under a lock that every tree on the machine shares.

- The push holds the order, the numbers and the mark lines, not an entry's text: a session may mend that by hand, a pointer to a
  page that moved, say. An entry's removal is refused even when it is done with, since its marks say so.
- It compares with `origin/main`'s list, and checks the list by itself alone where main has none.
- It judges the list, not how it was written: an entry added by hand at the end, whole and rightly numbered, passes. No source
  explains why the command itself is not required there.

## `both_links`

The GM fetches each entry by hand, from a browser that may open a page the container could not. An address that is wrong or dead,
with nothing beside it, leaves them hunting for the work; with the search beside it, it costs one more click.

- `make download-add` looks for the two lines and a web address in each. It cannot tell whether the search finds the one work, or is
  a Google search at all: that is the session's to see to.
- The push does not look for the links, so an entry added to the list by hand without them passes there.
- An entry older than the rule is not brought to it: the GM had worked through that part of the list, and asked for the form from
  then on.

## `marks_ingested_first`

A sync replaces the whole file, so a mark not yet recorded in the canonical list would be gone. The command compares the copy's
fingerprint with those recorded at the import, the last sync and the last ingest, and any other is refused. That covers an edit to
the text as well as a tick, because the GM edits entries too. A copy that is absent has nothing to lose, and is written.

An ingest does not always clear the way. It leaves pending an edit to the text until told `KEEP="<ids>"` or `DROP="<ids>"`, and
marks that contradict each other until `MARK="<id>=<state>"` says which the GM meant; the sync refuses until none is left.
`research/downloads.md` is the procedure.

## `list_committed_first`

The sync records the commit it wrote from, and the next ingest compares the copy with the list at that commit, to tell the GM's
changes from a session's. A list with changes not yet committed is at no commit, so there would be nothing true to compare with.
It covers the list's own folder alone, the one thing the sync copies.
