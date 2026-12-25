#!/usr/bin/env bash
# Tracked files holding a string of a known secret's form (names only), then the commits that added a file of a secrets file's name.
P='gh[pousr]_[A-Za-z0-9]{36}|github_pat_[A-Za-z0-9_]{40,}|sk-ant-[A-Za-z0-9_-]{30,}|AKIA[A-Z0-9]{16}|-----BEGIN [A-Z ]*PRIVATE KEY-----'
echo "tracked files holding a secret's form: $(git grep -lE -e "$P" | wc -l)"
git grep -lE -e "$P"
echo "files added under a secrets file's name:"
git log --diff-filter=A --format='%h %ad' --date=short --name-only -- '*development-secrets.ini*' '*.env' '*github-credentials*' '*builder-keys*' | sed '/^$/d'
