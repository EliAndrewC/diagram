A session never edits the GM's own writing between his SOURCE markers

- `blocks_kept`: an Edit or a Write that leaves any block of the file changed or dropped is refused, judged against the file on
  disk, wherever the edit begins. Edit your own text beside a block and keep the block byte for byte.
- `shell_write_refused`: a Bash command that may change the standing text of a file holding a block is refused, whatever part of
  the file it means to change, and so is one that removes or moves a directory such a file lies in. An append (`>>`) and a git
  discard pass, and so does a scratch file under `/tmp` that no repository holds. A patch is judged by the files it names,
  one the command makes by `git diff` by what git says that diff takes. For your own text in that file, use the Edit tool.
- `block_bounds`: a block opens where `<!-- SOURCE: GM NOTES` stands at the start of a line, spaces before it allowed, and ends at
  the next `<!-- END SOURCE -->`. One with another opening before its closing, or with no closing after it, is left open: it is its
  opening line and the quoted (`>`) lines after it. The marker named in prose opens none.
- `own_text_outside`: what a session writes stands outside the markers.
- `gm_instruction_escape`: `SOURCE_EDIT_OK`, for a change to a block that the GM told you to make and no other case. In an Edit or
  a Write, `SOURCE_EDIT_OK: <what he told you>` in the new text, where one the replaced text already held does not count; in Bash,
  `SOURCE_EDIT_OK="<what he told you>"` before the command. It is read only where the call would be refused without it.
  The reason is two words or more and eight characters, else the call is refused; the use is recorded.
