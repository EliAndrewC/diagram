A folder's `CLAUDE.md` says what is in the folder and when to open which file, and no more

It holds for every `CLAUDE.md` but the card of a process decision, `docs/process/<IDENT>/CLAUDE.md`, which has its own format.

- `what_and_when_to_open`: the guide names what is there and when to open it. For a new module it gets one line, not an account of it.
- `kept_where_needed`: any other sentence stays only where a session without it would do something wrong or have to search. What fails
  that is cut, or moved to the document it belongs to. What a tool reads out of a guide stays as the tool needs it: the root file's
  `container-mounts` line, a `PROCESS:` comment.
- `given_where_names_do_not_tell`: a folder gets a guide where its file names do not tell a session which to open. One whose names do,
  or that the guide above it or an `.md` beside it already indexes, gets none.
- `module_explains_itself`: how a module works, and why, is the comment at the top of its own file.

No check refuses a guide for breaking one of these, so there is no escape: whoever writes the guide holds to them.
