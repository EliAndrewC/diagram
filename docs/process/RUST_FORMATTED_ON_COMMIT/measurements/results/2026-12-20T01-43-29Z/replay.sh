#!/usr/bin/env bash
# The text one commit holds of one file, staged in a scratch repository that has the hook: what the hook says, and the lines it changes.
# Usage, from the tree's top: replay.sh <commit> <path> <the crate's directory>
set -u
TOP=$PWD; C=$1 F=$2 K=$3
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
R=$T/r; git init -q "$R"; mkdir -p "$R/scripts/git-hooks" "$R/$(dirname "$F")"
git show "$C:scripts/git-hooks/pre-commit" > "$R/scripts/git-hooks/pre-commit"; chmod +x "$R/scripts/git-hooks/pre-commit"
git show "$C:$K/Cargo.toml" > "$R/$K/Cargo.toml"; git show "$C:$F" > "$R/$F"
git -C "$R" config core.hooksPath scripts/git-hooks
git -C "$R" add -A; git -C "$R" -c user.name=T -c user.email=t@example.invalid commit -q -m probe
diff <(git -C "$TOP" show "$C:$F") <(git -C "$R" show "HEAD:$F")
