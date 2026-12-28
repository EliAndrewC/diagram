A session that tidies a document, corrects a spelling or rewraps a paragraph can pass through the GM's words without noticing whose
they are, and the damage is to his writing, in a file he trusts to hold it verbatim. The house style makes that likelier: it asks
for American spellings, and his prose has British ones. The refusal does not mend the call and let it through, since only he may
change his words.

`blocks_kept`: a block is an excerpt as he wrote it, so one that differs from his notes today is not brought into line with them.
The edit is made on the file's text in memory and each block compared before and after, because an edit that begins in the session's
text can run on into his. A block that comes through whole passes, even moved within the file. The rule is of the file the call
names: a NotebookEdit names its file by another field, so a notebook is not judged, and no source gives a reason for that.

`shell_write_refused`: what a command leaves in a file is not known before it runs, so it is judged by the files it writes and not
by what it would change; that is why it refuses more than an Edit does, and why the Edit tool is the way to the session's own text.
An append and a git discard are the routine writes to such files, one adding after the standing text and the other putting the
committed text back. A file under `/tmp` that no repository holds is a session's own copy, none of the project's text.
A checkout of an older commit's text is a change and is refused, and so is removing the file. A file named by a
glob is found. A file named by a substitution or by `xargs`, and what a `make` target or a script file writes, are not seen; no
source gives a reason for stopping there beyond that the command's words do not show the file. Also not seen are a patch on stdin and
git's `pull`, `reset`, `revert`, `clean` and whole-tree `checkout`, none of which was found to write a held file in real use. A
merge or a cherry-pick is left to the coordinator guard, which judges it as a carry. A directory copied whole
(`cp -r`, `rsync`) and what a `find` deletes are not seen either: those want a reading of their own.

A directory removed or moved, by a file tool or by git, and one a file is copied or moved into, are judged by what git says lies there.
What git ignores and what lies outside a work tree are not held, being builds and scratch. A whole checkout goes freely, since its
repository keeps what was committed; the one whose `.git` the other work trees stand on does not.

A git write that names a directory (`git checkout <old rev> -- <dir>`), a stash or a patch does not say which files it takes, so git
is asked before it runs, and it is refused where one of them holds a block. To judge by the directory alone would refuse every
`git stash pop` in this repository, which always holds blocks somewhere. A patch the command makes by `git diff` or `git show` is asked of git with the same words, and a loop's patches are
each read. Where git cannot say, as with a patch a substitution names, one something else writes, or a revision fetched
on the same line, every file the write can reach counts, since it may change any of them. Paths git reads from
a file (`--pathspec-from-file`) are not seen. A bare `git stash pop` after a stash of the same command is judged
by the stash that stood before: its own stash brings back what was there, but one that took nothing leaves the older to be popped.

`block_bounds`: rules and code name the marker in prose, in code spans and in strings, always further along a line, while each real
block opens at a line's start. A block left open is its opening line and the quoted lines after it, since his quoted lines are what
marks his words there.

`own_text_outside`: words of a session's inside the markers would be read as his. The guard holds half of it: a closed block
with words put into it no longer stands whole, so `blocks_kept` refuses the edit. A block a session writes new is not judged, and neither is a
quoted line added under a block left open; no source gives a reason for stopping at either.

`gm_instruction_escape`: he does sometimes tell a session to change a block, and a hook cannot hear him say it. The reason puts
his instruction where the change is read. That the reason is truly his is not checked. The floor of two words and eight characters
is the one every escape shares (`F170/spec.md`, FR-001), chosen by judgment and not measured. The
token is read only where the call would be refused without it: reports and code name it in their own text, and an edit that leaves
every block whole needs no permission.
