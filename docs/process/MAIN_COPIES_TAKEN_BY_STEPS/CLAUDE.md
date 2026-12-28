What main holds as copies of the branch's own changes is merged back as the branch has it, with no false conflict

A batch that puts a change out lands the rest on `main` as new commits, copies of those `staging` and `develop` hold.

- `branch_side_kept`: main's commits the branch lacks are read in order. A run of copies is joined with the branch's own files kept whole.
- `own_commits_merged`: a run of commits main alone holds is merged as ever, from the copy before it. Where that conflicts, the taking
  stops, the branch does not move, and the conflict is filed as a repair.
- `copy_known_by_pick`: a commit is a copy where each change it brings has the author, the author's time and the subject of one the branch
  holds.
- `reverted_is_no_copy`: a change the branch has reverted is main's own, until a hand-in of its repair has put it back.
- `one_commit_at_end`: the steps end in one merge commit of the two tips. Where main holds no copy, one merge is made and no steps.
- `every_taking_asks`: `staging`'s taking of main, a batch's fix-up merged into `staging` and the lane's candidate all go by this. The
  candidate alone falls back to git's one merge where the steps stop.
- `one_conflict_one_repair`: while a taking of main is under way, validation forms no batch on a `develop` that conflicts with main. It is
  under way while `staging` holds a main that `develop` lacks, or the repair of a stopped taking of any tip of main is open. While
  such a repair is open, no builder is offered the repair of a snapshot that did not merge with main.
- `unverified_moves_nothing`: a taking whose end does not verify, its tree not clean, its first parent not the tip or a file of main's not
  held, moves no branch. Instead: nothing, since the runner's next step takes main again (`make lane-start` where the runner stopped);
  where it ends so twice, file the fault with its words (`make task-add BUGFIX="showstopper <day>"`).

Nothing else is refused, and there is no escape.
