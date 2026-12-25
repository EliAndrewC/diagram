Git history is never rewritten: no session rebases, squashes, amends or force-pushes

- `force_push_refused`: `git push --force`, `-f`, `--force-with-lease`, `--mirror` or a refspec opening with `+`, to any branch, is
  refused before it runs. A push refused as behind takes a merge and a second push: `scripts/sync-with-main.sh done`, or `git pull
  --no-rebase origin main` and push again.
- `rewrite_refused`: `git rebase`, `git pull --rebase`, `git merge --squash` (a pull's `--squash` too) and `git commit --amend` are
  refused, on a commit not yet pushed too. Instead: `scripts/sync-with-main.sh sync-in` or `git merge --no-edit <ref>` to bring work
  in or combine it, and another commit to mend one.
- `rebase_abort_passes`: `git rebase --abort`, with no other word after it, runs; every other form of `git rebase` is refused.
- `git_however_spelled`: git is read by its path, behind a leading backslash, behind a wrapper such as `env`, `sudo` or `xargs`,
  after a `VAR=value` word, in quotes, and in the string of `sh -c`. Its options are read as git reads them: bundled (`-fu`),
  shortened (`--am`), quoted, or given before the subcommand by `-c <key>=<value>`.
- `mention_passes`: a commit message, a quoted string or a heredoc that only names one of these commands is not refused.
- `no_escape`: no token opens any refusal here. Where only a rewrite would do, stop and ask the GM. A rewrite the GM orders is still
  refused to a session: the session prepares and checks it, and the GM pushes it.
