#!/usr/bin/env bash
# Which git commands that make a commit run the pre-commit hook: a scratch repository whose hook appends a line to a file.
set -u
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null
export GIT_AUTHOR_NAME=T GIT_AUTHOR_EMAIL=t@example.invalid GIT_COMMITTER_NAME=T GIT_COMMITTER_EMAIL=t@example.invalid GIT_EDITOR=true
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
R=$T/r; git init -q -b main "$R"; cd "$R" || exit 1
mkdir hooks; printf '#!/bin/sh\necho ran >> "%s/ran"\n' "$T" > hooks/pre-commit; chmod +x hooks/pre-commit
echo base > a; echo base > c; git add -A; git commit -q -m base
git checkout -q -b side; echo side > b; git add b; git commit -q -m side; echo side > c; git commit -q -am "side c"
git checkout -q main; echo main > d; git add d; git commit -q -m main
git config core.hooksPath hooks
try() { local label=$1; shift; : > "$T/ran"; "$@" >/dev/null 2>&1; printf '%s\t%s\n' "$label" "$([ -s "$T/ran" ] && echo ran || echo "not run")"; git cherry-pick --abort 2>/dev/null; git merge --abort 2>/dev/null; git reset -q --hard; }
plain() { echo "$1" >> a; git add a; shift; git commit -q "$@"; }
picked() { git cherry-pick -n side~1 && git commit -q -C side~1; }
stopped() { echo mine > c; git commit -q --no-verify -am mine; : > "$T/ran"; git cherry-pick side; echo both > c; git add c; git cherry-pick --continue; }
merged() { git merge -q --no-ff --no-edit side; }
fixed() { echo again > c; git commit -q --no-verify -am again; git checkout -q -B o side; echo other > c; git commit -q --no-verify -am other; git checkout -q main; : > "$T/ran"; git merge -q o; echo both > c; git add c; git commit -q --no-edit; }
plumbing() { git update-ref HEAD "$(git commit-tree 'HEAD^{tree}' -p HEAD -m t)"; }
try "git commit" plain 1 -m one
try "git commit --amend" plain 2 --amend -m two
try "git commit --no-verify" plain 3 --no-verify -m three
try "git cherry-pick, clean" git cherry-pick side~1
git reset -q --hard HEAD~1
try "git cherry-pick -n, then git commit" picked
try "git revert, clean" git revert --no-edit HEAD
try "git cherry-pick --continue after a conflict" stopped
git reset -q --hard HEAD~2
try "git merge, clean" merged
try "git merge, a conflict resolved by git commit" fixed
try "git commit-tree" plumbing
git --version
