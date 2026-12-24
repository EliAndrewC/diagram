Work reaches GitHub's main only when it lands, and a feature with open tasks cannot land. Until then its commits stood in one place, a
directory on one disk: on the day the rule was asked for, one feature held 34 such commits. No work had been lost; the rule is against
a damaged disk or a deleted directory.

`backed_up_at_stop`: the stop is the moment because a session is then finishing work. A refused stop is backed up like a landed one,
being the case that most needs it. The step runs as the script's exit trap, so that it follows every way a stop can end and hands the
exit code on unchanged. It stops at commits because the stop-work procedure commits first: an uncommitted change is on no
backup. It reaches only a tree that runs one of these commands. Under the staged tiers a session files with `make file-staged` and a
builder hands in with `make builder-done`, neither of which runs this step: that work stands on `staging`, whose own backup push
belongs to no decision yet.

`saved_without_landing`: for a time when landings are held back and the work should still be off the machine, without paying for the
landing's tests. It ends with exit code 0 even where the backup failed, so its line is the only sign; no source gives a reason for that.

`remote_branch_only`: one branch a tree, named for its directory, keeps the list on GitHub readable; a local one would go against
`NO_LOCAL_BRANCHES`. The repository is public, and the GM accepts that work in progress is seen there. The name is taken to be one
tree's at a time, so a tree remade under an old name meets the old tree's backup, which is `fast_forward_only`'s case.

`fast_forward_only`: a force would overwrite silently the one copy of another tree's work. The resolving command is the GM's because it
merges the old backup's commits into this tree's HEAD, so they would land on main with this tree's work, an unfinished feature's
perhaps among them.

`deleted_once_on_main`: to keep the branches seen on GitHub few enough to follow. The sweep runs at the stop because the fetch it needs
has been made there already, and because a tree abandoned after its work landed runs no stop of its own. It reads `backup/` names
alone: `staging` and `develop` stand on GitHub as branches of the tools. A tip main does not hold is kept whatever its age, since it
may be the only copy; so work that reached main as other commits leaves its backup standing, and removing that one is a hand's.
The delete is git's conditional one, `--force-with-lease` on the tip judged, so that a newer backup pushed meanwhile is kept; it
overwrites nothing. The code falls short in one case: a tree's own backup that main holds is kept, and called not backed up, while
HEAD itself lacks that tip and main lacks HEAD. That is a fault of the code, filed.

`failure_is_one_line`: a backup is a help to the stop, never a condition of it, so a GitHub that refuses or cannot be reached must not
turn a landing red. `SYNC_BACKUP_SECS` bounds each call to GitHub, not the step: a push takes seconds, and 120 s is far past that while
still ending a stuck stop. It is a GUESS, set with no slow GitHub timed. On no answer the line gives the bound alone as the reason, since
the bound is what ended the call.

`off_in_tool_trees`: those landings run in a tree of the tool's own, whose commits are a session's, backed up at that session's stop.
Such a tree also keeps one fixed name for unrelated landings, so the tip a refused one leaves is `fast_forward_only`'s case for every
landing after it. It is no way out for a session's own tree.

`guards_pass_it`: both guards watch for shapes near these, a branch being made and a push being forced, so test cases hold that the
plain forms pass. A delete typed with `--force-with-lease` is refused, as `HISTORY_NEVER_REWRITTEN` says; only the script's own run
uses it, which no guard sees. The plain delete is not checked against main: typed by hand, it removes a backup main does not hold.
