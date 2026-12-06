#!/usr/bin/env bash
# Tests for scripts/container/setup-dev-env.sh's git-config section (feature 475 T02, from 463 T83): the main checkout's repo-local
# settings and the committer identity, the main checkout read from `l7r-gate.sh layout main-checkout` with a fallback to the script's
# own tree (463 T069), in both shapes.
# Run: tests/hooks/test-setup-dev-env.sh   (exit 0 = all green)
#
# The seam is `setup-dev-env.sh --git-config`: that section alone - no apt, no sudo, no download, no ~/.bashrc - and no container
# check, since it installs nothing. NOTHING HERE TOUCHES THE REAL CONTAINER'S CONFIG: HOME, XDG_CONFIG_HOME and the global git config
# are a scratch home's, the system config is off, and the script runs from a copy in a scratch repository whose scripts/gates/
# l7r-gate.sh is a stub answering the layout question as each case says. sudo, apt-get, curl and rustup on PATH are stubs that log
# a call and fail, so a run that ever left the section fails a case instead of installing anything.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SETUP="$HERE/../../scripts/container/setup-dev-env.sh"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
unset GIT_CONFIG_GLOBAL GIT_DIR GIT_WORK_TREE GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL
export GIT_CONFIG_NOSYSTEM=1

ok() { if eval "$2"; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; echo "          out: $(cat "$T/out" 2>/dev/null)"; FAIL=$((FAIL+1)); fi; }

mkdir -p "$T/bin"
for c in sudo apt-get curl rustup; do
  printf '#!/bin/sh\necho "%s $*" >> "%s/forbidden"\nexit 1\n' "$c" "$T" > "$T/bin/$c"; chmod +x "$T/bin/$c"
done
export PATH="$T/bin:$PATH"

g() { git -c user.name="Tip Author" -c user.email=tip@example.invalid -c init.defaultBranch=main "$@"; }

# a fresh scratch home and repository per case: $R the repository holding the script's copy and the resolver stub, $M another
# checkout the stub may name as the main one. The stub's answer is $T/answer (its output) and $T/rc (its exit), its call logged.
setup() {
  rm -rf "$T/home" "$T/r" "$T/m" "$T/forbidden" "$T/asked" "$T/answer" "$T/rc"
  export HOME="$T/home" XDG_CONFIG_HOME="$T/home/.config"; mkdir -p "$HOME"
  R="$T/r" M="$T/m"
  g init -q "$R"; g init -q "$M"
  mkdir -p "$R/scripts/container" "$R/scripts/gates"
  cp "$SETUP" "$R/scripts/container/setup-dev-env.sh"
  cat > "$R/scripts/gates/l7r-gate.sh" <<EOF
#!/bin/sh
echo "\$* TOOLS=\${L7R_GATE_TOOLS:-} STALE_OK=\${L7R_GATE_STALE_OK:-} NO_BUILD=\${L7R_GATE_NO_BUILD:-} pwd=\$(pwd -P)" >> "$T/asked"
[ -f "$T/answer" ] && cat "$T/answer"
exit \$(cat "$T/rc" 2>/dev/null || echo 1)
EOF
  chmod +x "$R/scripts/gates/l7r-gate.sh"
  g -C "$R" add -A && g -C "$R" commit -qm base
  echo m > "$M/f"; g -C "$M" add f && g -C "$M" commit -qm base
}
answer() { printf '%s\n' "$1" > "$T/answer"; echo "${2:-0}" > "$T/rc"; }
run() { bash "$R/scripts/container/setup-dev-env.sh" --git-config >"$T/out" 2>&1; RC=$?; }
cfg() { git -C "$1" config --local --get "$2"; }
shared_identity() {
  mkdir -p "$HOME/.claude"
  printf '[user]\n\tname = Shared Name\n\temail = shared@example.invalid\n' > "$HOME/.claude/gitconfig"
}

echo "case 1: the resolver names a main checkout - its config is set, not the script's own tree's"
setup; answer "$M"; shared_identity; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the resolver was asked layout main-checkout, unbuilt, from the script's tree" \
   'grep -Fx "layout main-checkout TOOLS=1 STALE_OK=1 NO_BUILD=1 pwd=$(cd "$R" && pwd -P)" "$T/asked" >/dev/null'
ok "the main checkout's receive.denyCurrentBranch is updateInstead" '[ "$(cfg "$M" receive.denyCurrentBranch)" = updateInstead ]'
ok "the main checkout's identity is the shared one" \
   '[ "$(cfg "$M" user.name)" = "Shared Name" ] && [ "$(cfg "$M" user.email)" = shared@example.invalid ]'
ok "the script's own tree is left alone" '[ -z "$(cfg "$R" receive.denyCurrentBranch)" ] && [ -z "$(cfg "$R" user.email)" ]'
ok "~/.gitconfig includes ~/.claude/gitconfig" 'grep -F "path = ~/.claude/gitconfig" "$HOME/.gitconfig" >/dev/null'
ok "merge.directoryRenames is set in the scratch home's global config" '[ "$(git config --global --get merge.directoryRenames)" = true ]'
ok "nothing was installed: no sudo, apt-get, curl or rustup call" '[ ! -e "$T/forbidden" ]'
ok "no ~/.bashrc was written" '[ ! -e "$HOME/.bashrc" ]'

echo "case 2: a second run changes nothing - the include is not added twice"
run
ok "exit 0" '[ "$RC" = 0 ]'
ok "one include line" '[ "$(grep -cF "path = ~/.claude/gitconfig" "$HOME/.gitconfig")" = 1 ]'
ok "receive.denyCurrentBranch not set again" '! grep -F "set receive.denyCurrentBranch" "$T/out" >/dev/null'

echo "case 3: no resolver answer (no binary: exit 1) - the script's own tree is the main checkout"
setup; answer "" 1; shared_identity; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the own tree's receive.denyCurrentBranch is updateInstead" '[ "$(cfg "$R" receive.denyCurrentBranch)" = updateInstead ]'
ok "the own tree's identity is the shared one" '[ "$(cfg "$R" user.email)" = shared@example.invalid ]'
ok "the other checkout is left alone" '[ -z "$(cfg "$M" receive.denyCurrentBranch)" ]'

echo "case 4: an empty answer with exit 0 (a binary built before 463 T076) - the script's own tree"
setup; answer "" 0; shared_identity; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the own tree's receive.denyCurrentBranch is updateInstead" '[ "$(cfg "$R" receive.denyCurrentBranch)" = updateInstead ]'
ok "the other checkout is left alone" '[ -z "$(cfg "$M" receive.denyCurrentBranch)" ]'

echo "case 5: no ~/.claude/gitconfig - the identity comes from the main checkout's tip author, in either shape"
setup; answer "$M"; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the named main checkout's identity is its tip author's" \
   '[ "$(cfg "$M" user.name)" = "Tip Author" ] && [ "$(cfg "$M" user.email)" = tip@example.invalid ]'
ok "no ~/.gitconfig include without the shared file" '! grep -F "claude/gitconfig" "$HOME/.gitconfig" >/dev/null 2>&1'
setup; answer "" 1; run
ok "with no answer, the own tree's identity is its tip author's" '[ "$(cfg "$R" user.email)" = tip@example.invalid ]'

echo "case 6: an identity already set and no shared file - kept"
setup; answer "$M"; git -C "$M" config user.email kept@example.invalid; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the set address is kept" '[ "$(cfg "$M" user.email)" = kept@example.invalid ]'

echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
