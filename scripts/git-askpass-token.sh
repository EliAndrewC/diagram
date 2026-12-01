#!/usr/bin/env bash
# TOOL_RECORD: git's credential helper, refusing nothing - the push it serves is recorded by sync-with-main (feature 406, D163)
# GIT_ASKPASS helper: answer git's HTTPS credential prompts from $GITHUB_TOKEN (feature 130).
#
# The container has no SSH key and no ssh-agent, so GitHub is reached over HTTPS with the
# fine-grained PAT from development-secrets.ini. The token is handed to git through this helper and
# an environment variable - never on the command line (visible in /proc) and never written into
# .git/config. Username is the fixed `x-access-token` GitHub expects for a token.
# It reads no path, so it answers alike in the session clone and in the develop branch layout, whose trees share /diagram's
# config: the credential is per process, set by the caller's environment in each worktree, and /diagram's `origin` is never
# changed for it (463 T072, plan step 4's S4). It prints the token and nothing else, and never logs it.
case "$1" in
  *sername*) echo "x-access-token" ;;
  *) echo "${GITHUB_TOKEN:?GITHUB_TOKEN is not set}" ;;
esac
