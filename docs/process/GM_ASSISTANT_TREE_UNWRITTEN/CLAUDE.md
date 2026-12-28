No session of this repository writes in gm-assistant's main working tree.

- `no_main_tree_write`: an Edit, Write or NotebookEdit of a file in `/host-l7r-repo/gm-assistant`'s main tree, or a Bash command
  that writes there, is refused.
- `two_routes`: the refusal names what to do instead: make the edit in a separate copy of gm-assistant, made by that repository's
  own procedure and in its layout, or hand the wording over on an issue there.
- `judged_by_landing`: a Bash command is judged by the files it would write, never by a mention: a redirection, `tee`, `sed -i`,
  the destination of `cp`, both ends of `mv`, a deletion, and the other forms why.md lists, which are the only ones read. A
  read, a search or a copy out of the tree passes. An inline Python program is judged by its code.
- `script_judged_after`: a file of the main tree that a command left changed, uncommitted, is told after it, where it started a script or
  wrote files it does not name, and it or its script names gm-assistant or it started there. Undo what the command wrote, by the
  commands the message gives.
- `other_places_pass`: gm-assistant's separate trees, under its `.worktrees/` or its older trees' directory, and the rest of
  `/host-l7r-repo` are not this rule's.
- `git_writes_left`: a git write there is `docs/process/HOST_REPO_NO_GIT_WRITES/`'s to refuse. A file that a git command's
  redirect or output option fills there is `no_main_tree_write`'s.
- `escape_bash_only`: `GM_TREE_OK: <reason>` in a Bash command passes it, only where the GM has said to write there or to undo
  what `script_judged_after` told of; with no reason it is refused. An Edit, Write or NotebookEdit has no escape.
