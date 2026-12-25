#!/usr/bin/env bash
# TOOL_RECORD: git's credential helper, refusing nothing - the push it serves is recorded by sync-with-main (feature 406, D163)
# GIT_ASKPASS helper: answer git's HTTPS credential prompts from $GITHUB_TOKEN (feature 130), else from a github-credentials file.
#
# PROCESS: SECRET_NEVER_COMMITTED.token_through_environment
# The container has no SSH key and no ssh-agent, so GitHub is reached over HTTPS with the
# fine-grained PAT from development-secrets.ini. The token is handed to git through this helper and
# an environment variable - never on the command line (visible in /proc) and never written into
# .git/config. Username is the fixed `x-access-token` GitHub expects for a token.
# In the develop branch layout every tree under /diagram/.worktrees/ shares /diagram's config: the credential is per process, set by
# the caller's environment in each worktree, and /diagram's `origin` is never changed for it (463 T072, plan step 4's S4). It prints
# the credential to git and nothing else, and never logs it.
#
# WITH NO TOKEN, THE CREDENTIAL FILE THROUGH THE LAYOUT (feature 463 T86): a tree with no secrets file answers from the
# `github-credentials` store (git credential-store's format) of its own git directory, else of the common git directory
# `l7r-gate.sh layout common` names - `/diagram/.git`, where a worktree's own git directory holds none (the container's helper reads
# only the tree's own; the cutover's step 8 put the file in /diagram/.git, migration.md). Both are
# looked up with git's inherited GIT_DIR dropped, so a git run on another `--git-dir` (state-sync's mirror) still finds the tree's.
if [ -n "${GITHUB_TOKEN:-}" ]; then
  case "$1" in
    *sername*) echo "x-access-token" ;;
    *) echo "$GITHUB_TOKEN" ;;
  esac
  exit 0
fi
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
unset GIT_DIR GIT_WORK_TREE GIT_COMMON_DIR GIT_INDEX_FILE
own=$(git rev-parse --absolute-git-dir 2>/dev/null </dev/null)
common=$("$HERE/gates/l7r-gate.sh" layout common 2>/dev/null </dev/null)
for dir in "$own" "$common"; do
  file="$dir/github-credentials"
  [ -n "$dir" ] && [ -s "$file" ] || continue
  # the store's line for github.com: https://<user>:<password>@github.com, each part percent-encoded
  line=$(grep -m1 -E '^https://[^:@/]+:[^@/]+@github\.com/?$' "$file") || continue
  cred=${line#https://}; cred=${cred%@github.com*}
  case "$1" in
    *sername*) part=${cred%%:*} ;;
    *) part=${cred#*:} ;;
  esac
  printf '%b\n' "${part//%/\\x}"
  exit 0
done
echo "git-askpass-token: GITHUB_TOKEN is not set and no github-credentials file is in this tree's git directory or the common one" >&2
exit 1
