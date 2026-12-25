While a batch is checked, the branch goes on building on its own commits. Once main holds the same changes under other commits, one merge
meets lines both sides changed and stops in files where nothing is in dispute. Such a stop held back every builder's start until
someone merged by hand what the branch already held.

- `branch_side_kept`: the branch holds the change and whatever was built on it since, so its side lacks nothing.
- `own_commits_merged`: a fix-up made in the batch, or the landing's own records, are on main alone and would be lost if the branch's side
  were kept for them too. A conflict there is a real one.
- `copy_known_by_pick`: a cherry-pick keeps these three and gives a new id. A commit of the branch's own with the same three as another
  would read as a copy; no source weighs that.
- `reverted_is_no_copy`: the branch's history holds such a change but its files do not, so keeping its side would drop it. The revert is
  what is asked, not the putting out: a change `develop` already held is put out of a batch with nothing reverted.
- `one_commit_at_end`: the history reads as it did when one merge was made. A copy at main's tip is not asked at the end whether the
  branch holds its files, since the branch may have changed those lines since.
- `every_taking_asks`: each of these merges main onto a branch that may hold copies. Why the candidate alone falls back is unexplained, no
  source giving a reason.
