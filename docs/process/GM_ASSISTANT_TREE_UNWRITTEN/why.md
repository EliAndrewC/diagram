gm-assistant's push refuses a tree with uncommitted changes. A session of this repository that edits a setting note there and
leaves it uncommitted therefore stops every gm-assistant push until somebody cleans up, which happened once. The guard on git
writes did not see it, since an edit is no git write.

`no_main_tree_write` covers the file tools and Bash because either leaves the same uncommitted change. It stops at
`/host-l7r-repo/gm-assistant`, the tree the incident was in.

- A script or program file run there is not followed, so what it writes is seen only after it, by `script_judged_after`.

`two_routes` offers what leaves the main tree clean: a separate copy holds the edit until it is committed, and an issue leaves the
edit to a gm-assistant session. Which procedure makes the copy is gm-assistant's to say, so the rule names none.

- Fault of the code: the refusal spells out a copy in the older trees' directory, and gm-assistant retired those on 2026-12-22;
  its `scripts/sync-with-main.sh` stops at once in one. Until the text is mended, take the issue:
  `python3 ~/.claude/hooks/issue_watch.py open EliAndrewC/gm-assistant "<title>" < body.md`.

`judged_by_landing` reads what a command would write so that a `grep` or `cat` of the setting notes is untouched. An inline
Python program (`python3 -c`, or one fed from a heredoc) names no target, so its code is read: one that only reads passes, and
one that can write counts as a write in the directory the shell stands in, whatever path its code names. So a program run from
another directory that opens a file of the main tree by its absolute path passes, to be told afterwards, and one standing in the tree that writes only
elsewhere is refused. The exception is a program that writes only through `sys.argv[N]`: it is judged by the path the command
passes it. No source explains why a path written in the code is not read.

Besides the card's forms, `judged_by_landing` reads every file named to `touch`, `truncate`, `mkdir`, `rmdir`, `chmod`, `chown`
or an editor (`vim`, `vi`, `nano`, `emacs`); the last argument of `ln`, `install` or `rsync`; the files of `perl -i`; `dd of=`;
and the directory `make` runs in. A command on neither list passes unseen, `patch`, `tar` and `unzip` among them. No source
explains why the list stops there.

`script_judged_after`: no reading of a command's words follows every path a program builds, while git can be asked what changed once it
has run. The write is made by then, so the message is about undoing it, and it gives the token the undoing needs, since the guard
refuses any other write there.

- The tree is looked at only for a command that names gm-assistant, itself or in its script, or that starts there: another session may
  change it in the same minutes, and its change would be laid to every script run anywhere. A script that takes the name from
  elsewhere is not told.
- Git is asked what stands uncommitted, so a file git ignores is not told: it stops no push. Nor is what git itself writes, committed or
  put back.
- A write by a command that starts no script and names what it writes in a form not read (`patch`, `tar`) is not told.

`other_places_pass` holds because an edit in a separate tree leaves the main tree clean. Both directories count, whichever
layout is in use, since a tree's file is never the main tree's in either. The project's record directories in a common git
directory (`.git/karo-*`, and a tree's own logs under `.git/worktrees/<tree>/`) pass too, being no part of a checkout. For the rest of `/host-l7r-repo`, no source says why the line
stands at gm-assistant.

`git_writes_left` keeps one guard to a git write. It holds however git is spelled (by its path, behind `timeout` or a `VAR=`), so
that the spelling never decides the answer. It stops at git's own writes: `git show HEAD:a.md > <a file there>` and `git diff
--output=<a file there>` read the repository and leave a changed file in the tree, and the git-write guard, which refuses git's
writing verbs alone, passes both.

`escape_bash_only` is for the one case neither route serves: the GM asking for a change in the main tree itself; and for undoing a script's write. The file tools
have none because the separate copy was their route.
