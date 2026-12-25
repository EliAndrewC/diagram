The house style's two mechanical rules, hyphens only and American spellings, each map a wrong form to exactly one right one,
so the hook makes the change itself: a refusal would cost the session a model round trip to type what the hook already knows
(`corrected_not_refused`). The other house-style rules (what "people" means, they/their for an office-holder) need judgment
and no regex decides them, so this decision stops at these two. The code still joins two lines at a dash that ends or opens
one (`hyphens_only`). The word table, `house_style_words.tsv`, is a file of its own because the hook and the delta check
both read it, so the two never disagree on a word (`american_spellings`, `delta_fails_quick`).

An edit still holding a hit after the correction is refused (`corrected_not_refused`): the correction left a word it could
not place, and a person has to look. No rule here but `spec_commit_read` has an escape token: text that must keep another's
spelling goes in a quotation span instead (`quotations_held`), and a word the hook warned on and left is the writer's to
correct by hand.

A quotation keeps its own spelling (`quotations_held`): correcting it would edit someone else's words, the GM ruled. A code
span names a token rather than using a word. A straight quote counts as a quotation only in prose files: in a command or code
it is shell or string quoting, and under a quoted heredoc the whole payload is quoted, which would let the exemption swallow
the rule.

The GM's verbatim request files hold the GM's own words, so no tool rewrites them: a hit there is refused or warned on so
that a person decides (`gm_words_reported`); the writer leaves the GM's words as written. Why a Bash write there is
warned on and run, where an edit is refused, is unexplained: no source gives a reason for these files. That the files may not
be edited at all is `GM_SOURCE_BLOCKS_UNEDITABLE`'s rule (`docs/process/GM_SOURCE_BLOCKS_UNEDITABLE/`), not this one's.

The files that state the rule must name the British words to say what is wrong (`rule_files_exempt`), and a fixture under
`tests/hooks/fixtures/` is a verbatim record of real commands, some of them spelling sweeps, so correcting one would falsify
the measurement it reproduces. A copied table of registered names (`mimetypes.tsv`) is a quotation of another's text, so
neither the hook nor the delta check reads it. For a Bash call the code still asks the exemption of the names in the command
and not of the file written (`rule_files_exempt`, `bash_corrected`). `/host-l7r-repo` holds the GM's setting notes, `l7r.md`
is the chief of them, and `gm-request.md` is the older name of a request file: the GM's own writing, which the root
`CLAUDE.md` holds out of the house style. The delta check passes the request files because the hook leaves their words as
written; a `.worktrees` path is another tree's copy of a file. The `measure/` dumps of the two patterns the card names pass
because they alone are a source's own cells, a quotation by construction. Text landing outside the project owes the
project's style nothing, and Claude Code's own memory index under `~/.claude/projects/` uses an em-dash in its format
(`outside_left`). Where the write lands is read by the same walk the main-tree guard uses, and only resolved targets are
judged: where every one is outside, the command is left even if it also holds a program heredoc that could write into the
project. That project write goes uncorrected by the hook and is left to `delta_fails_quick`. A named path is a file: its
extension keeps the letters after it (`.jsonl`, `.pyc`) and no `/` may follow, so a temporary directory named `run.py8Q`
names no file there. Why a command with no resolved target is judged by `.md`, `.py`, `.sh`, `.toml` and `.json` files alone
is unexplained: no source gives a reason.

A write through Bash (an `echo >>`, a heredoc) reaches a file just as an Edit does, so it is corrected too
(`bash_corrected`). A command also carries words it only looks for or names, and correcting those breaks a command that was
right: a search would look for the other spelling, a sweep's word list would stop matching the words it hunts, a file name
would stop naming its file (`names_left`). The code does not yet hold `git -C <dir> grep`. The classes left are the ones
found by replaying real commands through the hook, not imagined ones. A heredoc whose file lands outside the project is held
whole, since a reply recorded there is a quotation of the agent that wrote it. The code does not yet hold a heredoc whose
target is typed with a leading `~` when the same command also writes a project file.

A command that is itself the spelling fix is left as typed (`fix_warned`): correcting it could replace a word with itself
and make the fix silently do nothing. The GM named the sed shape; a command carrying both spellings of a word is the same
shape written another way. The code does not yet see `xargs -n 1 sed` as the sed shape.

The delta check (`delta_fails_quick`) catches what reached a file by any other route. It reads untracked files because
the failures that prompted it were new files written through heredocs, which a diff against the base does not show; the
code still skips, with no message, an untracked file of 2,000,000 bytes or more, a figure no source explains. It judges
a quotation from the whole file, since a line inside a multi-line `<blockquote>` or 「」 carries no opening mark of its
own. It passes a moved line, so that splitting a file at the 1,000-line bar never becomes a sweep of other people's
spellings. The code also passes a copy: a line the base already held, whose original stays in place, which the
moved-line test misses. A word with a capitalized word on each side is the middle of a proper name, and Americanizing it
would misname a real person (a source's compiler, “Mary Neighbour Parent”, was reported); both neighbors are asked, so a
sentence opening on a British word is still reported. It runs on every `make quick`. Why it checks no dash is
unexplained: no source gives a reason.

A tool that writes an agent's words into a file - a reviewer's reply into a record, a ruling, an edit applied to a page - is no
Edit, Write or Bash call, so the hook never sees it, yet the delta check reads what it wrote. The tool therefore writes in the
house style itself, through the hook's own table and spans (`tool_writes_corrected`), and a recorded reply keeps a quotation's
words as an edit would. A review-ledger row's verdict cell needs no correction, since it holds one of a fixed set of verdict
words and never the reply's prose. A JSON record is no prose file, where the delta check holds a straight quote, so a
straight-quoted British word in a record would turn `make quick` red: `americanize_record` and `americanize_json` correct the
record's strings inside straight quotes too, its keys left as written because they name a field rather than say anything. Why
`record americanize` keeps a straight-quoted span is unexplained: no source gives a reason. A tool's new words in a page that
quotes a source carry no quote mark of their own, so only the written range is corrected and the quotations are read over the
whole page.

A shell copy into a spec agent's own directory passes the hook uncorrected, and its British word then fails `make quick` at
the lane's first check, where a bisection may blame another task and land nothing. The commit is read where it is made
instead (`spec_commit_read`): each line it adds, by the delta check's own spans, so the two agree on what is a quotation.
Unlike the hook it refuses rather than corrects, since the commit is already staged and its text is the agent's to fix.
It does not take the delta check's passes for a line the base held or for the middle of a proper name, because it was asked
for on the terms that only text inside quotation marks keeps another's spelling: a name that keeps its spelling is quoted, or
escaped with its reason.

An exemption widens what the hook leaves alone, so its effect on real commands is shown before it lands: `make hookbench`
replays the frozen window of commands (`tests/hooks/fixtures/command-window-2026-09-13.json`: 560 real commands, every unique
one of fourteen days that carried a British spelling or a forbidden dash, frozen 2026-09-13) through the hook in process and
prints the verdicts that change against `<ref>` (`exemption_replayed`). Nothing refuses an exemption change made without it.
