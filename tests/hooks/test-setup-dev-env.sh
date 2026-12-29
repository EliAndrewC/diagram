#!/usr/bin/env bash
# Tests for scripts/container/setup-dev-env.sh's git-config section (feature 475 T02, from 463 T83): the main checkout's repo-local
# settings and the committer identity, the main checkout read from `karo-gate.sh layout main-checkout` with a fallback to the script's
# own tree (463 T069), in the develop branch layout (476 T54, step 11: the old shape's world, a separate clone beside the main one,
# removed with its cases).
# Case 8 holds keep-commands.sh beside it, which the setup hands to dpkg (S1531).
# Run: tests/hooks/test-setup-dev-env.sh   (exit 0 = all green)
#
# The seam is `setup-dev-env.sh --git-config`: that section alone - no apt, no sudo, no download, no ~/.bashrc - and no container
# check, since it installs nothing. NOTHING HERE TOUCHES THE REAL CONTAINER'S CONFIG: HOME, XDG_CONFIG_HOME and the global git config
# are a scratch home's, the system config is off, and the script runs from a copy in a scratch main checkout $M and its coordinator's
# tree $M/.worktrees/coordinator, whose scripts/gates/karo-gate.sh is a stub answering the layout question as each case says. sudo,
# apt-get, curl and rustup on PATH are stubs that log a call and fail, so a run that ever left the section fails a case instead of
# installing anything.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SETUP="$HERE/../../scripts/container/setup-dev-env.sh"
PASS=0; FAIL=0
T=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$T"' EXIT
unset GIT_CONFIG_GLOBAL GIT_DIR GIT_WORK_TREE GIT_AUTHOR_NAME GIT_AUTHOR_EMAIL GIT_COMMITTER_NAME GIT_COMMITTER_EMAIL
export GIT_CONFIG_NOSYSTEM=1

ok() { if eval "$2"; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; echo "          out: $(cat "$T/out" 2>/dev/null)"; FAIL=$((FAIL+1)); fi; }

mkdir -p "$T/bin"
for c in sudo apt-get curl rustup; do
  printf '#!/bin/sh\necho "%s $*" >> "%s/forbidden"\nexit 1\n' "$c" "$T" > "$T/bin/$c"; chmod +x "$T/bin/$c"
done
export PATH="$T/bin:$PATH"

g() { git -c user.name="Tip Author" -c user.email=tip@example.invalid -c init.defaultBranch=main "$@"; }

# a fresh scratch home and layout per case: $M the main checkout holding the script's copy and the resolver stub, $C its coordinator's
# tree (a linked worktree, as every tree under /karo/.worktrees/ is). The stub's answer is $T/answer (its output) and $T/rc (its
# exit), its call logged.
setup() {
  rm -rf "$T/home" "$T/m" "$T/forbidden" "$T/asked" "$T/answer" "$T/rc"
  export HOME="$T/home" XDG_CONFIG_HOME="$T/home/.config"; mkdir -p "$HOME"
  M="$T/m" C="$T/m/.worktrees/coordinator"
  g init -q "$M"
  mkdir -p "$M/scripts/container" "$M/scripts/gates"
  cp "$SETUP" "$M/scripts/container/setup-dev-env.sh"
  cat > "$M/scripts/gates/karo-gate.sh" <<EOF
#!/bin/sh
echo "\$* TOOLS=\${KARO_GATE_TOOLS:-} STALE_OK=\${KARO_GATE_STALE_OK:-} NO_BUILD=\${KARO_GATE_NO_BUILD:-} pwd=\$(pwd -P)" >> "$T/asked"
[ -f "$T/answer" ] && cat "$T/answer"
exit \$(cat "$T/rc" 2>/dev/null || echo 1)
EOF
  chmod +x "$M/scripts/gates/karo-gate.sh"
  printf '.worktrees/\n' > "$M/.git/info/exclude"
  g -C "$M" add -A && g -C "$M" commit -qm base
  g -C "$M" worktree add -q --detach "$C"
}
answer() { printf '%s\n' "$1" > "$T/answer"; echo "${2:-0}" > "$T/rc"; }
run() { bash "${1:-$C}/scripts/container/setup-dev-env.sh" --git-config >"$T/out" 2>&1; RC=$?; }
cfg() { git -C "$1" config --local --get "$2"; }
shared_identity() {
  mkdir -p "$HOME/.claude"
  printf '[user]\n\tname = Shared Name\n\temail = shared@example.invalid\n' > "$HOME/.claude/gitconfig"
}

echo "case 1: run from the coordinator's tree, the resolver names the main checkout - its config is set"
setup; answer "$M"; shared_identity; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the resolver was asked layout main-checkout, unbuilt, from the script's tree" \
   'grep -Fx "layout main-checkout TOOLS=1 STALE_OK=1 NO_BUILD=1 pwd=$C" "$T/asked" >/dev/null'
ok "the main checkout's receive.denyCurrentBranch is updateInstead" '[ "$(cfg "$M" receive.denyCurrentBranch)" = updateInstead ]'
ok "the main checkout's identity is the shared one" \
   '[ "$(cfg "$M" user.name)" = "Shared Name" ] && [ "$(cfg "$M" user.email)" = shared@example.invalid ]'
ok "~/.gitconfig includes ~/.claude/gitconfig" 'grep -F "path = ~/.claude/gitconfig" "$HOME/.gitconfig" >/dev/null'
ok "merge.directoryRenames is set in the scratch home's global config" '[ "$(git config --global --get merge.directoryRenames)" = true ]'
ok "the main checkout's core.hooksPath is the relative scripts/git-hooks" '[ "$(cfg "$M" core.hooksPath)" = scripts/git-hooks ]'
ok "the coordinator's tree reads it from the common config" '[ "$(git -C "$C" config --get core.hooksPath)" = scripts/git-hooks ]'
ok "the main checkout prints a file's name that is not ASCII as it is" '[ "$(cfg "$M" core.quotePath)" = false ]'
# red before 494 T93: the driver was set by each run of sync-with-main.sh, never here
# Asserts PLAN_MERGED_BY_SECTION.set_for_every_tree.
ok "the main checkout's plan.md merge driver is set, git's own merge behind it" \
   'cfg "$M" merge.plan.driver | grep -F "land --merge-plan %O %A %B %P || git merge-file" >/dev/null'
# Asserts UNFINISHED_CARRY_LANDS_NOTHING.keyed_files_by_key.
ok "the main checkout's keyed files' merge driver is set, git's own merge behind it" \
   'cfg "$M" merge.keyed.driver | grep -F "land --merge-keyed %O %A %B %P; rc=" >/dev/null'
# Asserts DISK_SWEPT_BY_AGE.git_cleaned_nightly.
ok "git starts no cleanup of its own behind a commit until 200,000 loose objects" '[ "$(git -C "$C" config --get gc.auto)" = 200000 ]'
ok "an origin that is not GitHub's is said and left as it is" 'grep -F "NOTE - origin of $M is" "$T/out" >/dev/null && [ -z "$(cfg "$M" remote.origin.url)" ]'
ok "nothing was installed: no sudo, apt-get, curl or rustup call" '[ ! -e "$T/forbidden" ]'
ok "no ~/.bashrc was written" '[ ! -e "$HOME/.bashrc" ]'

echo "case 2: a second run changes nothing but a cleanup setting made by hand - the include is not added twice"
git -C "$M" config gc.auto 30000
run
ok "a gc.auto set by hand is set again" '[ "$(cfg "$M" gc.auto)" = 200000 ]'
ok "exit 0" '[ "$RC" = 0 ]'
ok "one include line" '[ "$(grep -cF "path = ~/.claude/gitconfig" "$HOME/.gitconfig")" = 1 ]'
ok "receive.denyCurrentBranch not set again" '! grep -F "set receive.denyCurrentBranch" "$T/out" >/dev/null'
ok "the merge driver not set again" '! grep -F "set the plan-review.json" "$T/out" >/dev/null'
ok "core.hooksPath not set again" '! grep -F "set core.hooksPath" "$T/out" >/dev/null'
ok "core.quotePath not set again" '! grep -F "set core.quotePath" "$T/out" >/dev/null'

echo "case 3: no resolver answer (no binary: exit 1) from the coordinator's tree - its repo-local config is the main checkout's"
setup; answer "" 1; shared_identity; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the main checkout's receive.denyCurrentBranch is updateInstead" '[ "$(cfg "$M" receive.denyCurrentBranch)" = updateInstead ]'
ok "the main checkout's identity is the shared one" '[ "$(cfg "$M" user.email)" = shared@example.invalid ]'
ok "nothing went to a per-worktree config" '[ ! -e "$M/.git/worktrees/coordinator/config.worktree" ]'

echo "case 4: no resolver answer, run from the main checkout itself (the SessionStart hook's /karo)"
setup; answer "" 1; shared_identity; run "$M"
ok "exit 0" '[ "$RC" = 0 ]'
ok "the main checkout's receive.denyCurrentBranch is updateInstead" '[ "$(cfg "$M" receive.denyCurrentBranch)" = updateInstead ]'
ok "the main checkout's identity is the shared one" '[ "$(cfg "$M" user.email)" = shared@example.invalid ]'

echo "case 5: an empty answer with exit 0 - the script's own tree, the main checkout's config"
setup; answer "" 0; shared_identity; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the main checkout's receive.denyCurrentBranch is updateInstead" '[ "$(cfg "$M" receive.denyCurrentBranch)" = updateInstead ]'

echo "case 6: no ~/.claude/gitconfig - the identity comes from the main checkout's tip author, answered or not"
setup; answer "$M"; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the named main checkout's identity is its tip author's" \
   '[ "$(cfg "$M" user.name)" = "Tip Author" ] && [ "$(cfg "$M" user.email)" = tip@example.invalid ]'
ok "no ~/.gitconfig include without the shared file" '! grep -F "claude/gitconfig" "$HOME/.gitconfig" >/dev/null 2>&1'
setup; answer "" 1; run
ok "with no answer, the main checkout's identity is its tip author's" '[ "$(cfg "$M" user.email)" = tip@example.invalid ]'

echo "case 7: an identity already set and no shared file - kept"
setup; answer "$M"; git -C "$M" config user.email kept@example.invalid; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the set address is kept" '[ "$(cfg "$M" user.email)" = kept@example.invalid ]'

echo "case 9: the programs kept beside the keys are linked into ~/.local/bin, and without them nothing is done"
priv() { bash "$C/scripts/container/setup-dev-env.sh" --private-programs >"$T/out" 2>&1; RC=$?; }
setup; priv
ok "no private folder: exit 0, nothing said, nothing made" '[ "$RC" = 0 ] && [ ! -s "$T/out" ] && [ ! -e "$HOME/.local" ]'
mkdir -p "$HOME/.config/l7r/bin"
for n in l7r-claude-account l7r-key-spend; do printf '#!/bin/sh\necho "%s runs"\n' "$n" > "$HOME/.config/l7r/bin/$n"; chmod 700 "$HOME/.config/l7r/bin/$n"; done
priv; priv
ok "both run by name from ~/.local/bin, a second run changing nothing" \
   '[ "$("$HOME/.local/bin/l7r-claude-account")" = "l7r-claude-account runs" ] && [ "$("$HOME/.local/bin/l7r-key-spend")" = "l7r-key-spend runs" ]'
ok "both are links" '[ -L "$HOME/.local/bin/l7r-claude-account" ] && [ -L "$HOME/.local/bin/l7r-key-spend" ]'
rm "$HOME/.local/bin/l7r-key-spend"; echo own > "$HOME/.local/bin/l7r-key-spend"; priv
ok "a real file of the name is left as it is" '[ "$RC" = 0 ] && [ "$(cat "$HOME/.local/bin/l7r-key-spend")" = own ]'
ok "nothing was installed" '[ ! -e "$T/forbidden" ]'

echo "case 8: keep-commands.sh, which dpkg runs before and after an install - a name the install moved is put back and said (S1531)"
# the real update-alternatives over scratch folders; `alt` registers a program for a name, the higher number taking it
KEEP="$HERE/../../scripts/container/keep-commands.sh"
UA=$(command -v update-alternatives); A="$T/alt"; mkdir -p "$A/etc" "$A/admin" "$A/bin" "$A/prog"
printf '#!/bin/sh\nexec "%s" --altdir "%s/etc" --admindir "%s/admin" --log /dev/null "$@"\n' "$UA" "$A" "$A" > "$T/bin/update-alternatives"
chmod +x "$T/bin/update-alternatives"
alt() { : > "$A/prog/$2"; update-alternatives --install "$A/bin/$1" "$1" "$A/prog/$2" "$3" >/dev/null 2>&1; }
to() { readlink "$A/etc/$1"; }
keep() { KEEP_COMMANDS_STATE="$A/kept" sh "$KEEP" "$1" >"$T/out" 2>&1; RC=$?; }
alt awk mawk 5; alt pager less 5; alt java java25 5; keep before
ok "before: exit 0, nothing said" '[ "$RC" = 0 ] && [ ! -s "$T/out" ]'
alt awk gawk 10; alt nw new 5; alt java java26 10; update-alternatives --remove java "$A/prog/java25" >/dev/null 2>&1
ok "the install moved awk (the fault of r720)" '[ "$(to awk)" = "$A/prog/gawk" ]'
keep after
ok "exit 0" '[ "$RC" = 0 ]'
# Asserts CONTAINER_MISSING_PROGRAM_SUDO.names_kept.
ok "awk is mawk again" '[ "$(to awk)" = "$A/prog/mawk" ]'
ok "it says which name, what took it and where it is back" 'grep -F "\`awk\` $A/prog/gawk for every tree; put back to $A/prog/mawk" "$T/out" >/dev/null'
ok "a name new with the package, one unmoved and one whose old program is gone are left, unsaid" \
   '[ "$(to nw)" = "$A/prog/new" ] && [ "$(to java)" = "$A/prog/java26" ] && [ "$(wc -l < "$T/out")" = 1 ]'
keep before; alt awk busybox 20; keep after
ok "a name once put back stays through the next install, nothing said" '[ "$(to awk)" = "$A/prog/mawk" ] && [ ! -s "$T/out" ]'
update-alternatives --set awk "$A/prog/gawk" >/dev/null 2>&1; keep before; keep after
ok "a name moved on purpose, outside an install, stays moved" '[ "$(to awk)" = "$A/prog/gawk" ] && [ ! -s "$T/out" ]'
keep after
ok "with no list from before, exit 0 and nothing said" '[ "$RC" = 0 ] && [ ! -s "$T/out" ]'
alt ed vi 5; keep before; alt ed nano 10
printf '#!/bin/sh\ncase "$1" in --set) exit 2;; esac\nexec "%s" --altdir "%s/etc" --admindir "%s/admin" --log /dev/null "$@"\n' "$UA" "$A" "$A" > "$T/bin/update-alternatives"
keep after
ok "a name it cannot put back is said with the command that does, exit 0" \
   '[ "$RC" = 0 ] && grep -F "Put it back: sudo update-alternatives --set ed $A/prog/vi" "$T/out" >/dev/null'

# GNU time, which `measure crate-split` runs by its path, was in no list here, so a rebuilt container lacked it and develop's check was
# red (r742). Catches it leaving the check, the test before the install or the packages, and a check by name, which bash's keyword passes.
ok "GNU time is verified and looked for by its path" '[ "$(grep -v "^ *#" "$SETUP" | grep -cE "\[ (! )?-x /usr/bin/time \]")" = 2 ]'
ok "GNU time is among the packages installed" 'grep -E "apt-get install .* time( |\$)" "$SETUP" >/dev/null'
ok "GNU time is never asked for by its name" '! grep -v "^ *#" "$SETUP" | grep -F "command -v time" >/dev/null'

echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
