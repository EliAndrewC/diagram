#!/usr/bin/env bash
# Tests for scripts/git-hooks/pre-commit (477 T665): a commit's staged Rust files formatted with
# their crate's edition and staged again, through `core.hooksPath` set to the relative scripts/git-hooks in a scratch repository and
# a linked worktree of it, as the real common config sets it.
# Run: tests/hooks/test-pre-commit.sh   (exit 0 = all green)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/../../scripts/git-hooks/pre-commit"
PASS=0; FAIL=0
T=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$T"' EXIT
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null

ok() { if eval "$2"; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; echo "          err: $(cat "$T/err" 2>/dev/null)"; FAIL=$((FAIL+1)); fi; }
g() { git -c user.name=T -c user.email=t@example.invalid -c init.defaultBranch=main "$@"; }

# a scratch repository: the hook at scripts/git-hooks/pre-commit, core.hooksPath relative, one 2021 crate `k` and one 2015 crate
# `old` (an `async` identifier is good 2015 Rust and no 2021 Rust), and a loose .rs no crate owns
UNFORMATTED='fn  main( ){let x=1;println!("{}",x);}'
setup() {
  R=$T/r; rm -rf "$R" "$T/w"
  g init -q "$R"
  mkdir -p "$R/scripts/git-hooks" "$R/k/src" "$R/old/src" "$R/loose"
  cp "$HOOK" "$R/scripts/git-hooks/pre-commit"; chmod +x "$R/scripts/git-hooks/pre-commit"
  printf '[package]\nname = "k"\nedition = "2021"\n' > "$R/k/Cargo.toml"
  printf '[package]\nname = "old"\n' > "$R/old/Cargo.toml"
  printf 'fn main() {}\n' > "$R/k/src/main.rs"
  g -C "$R" add -A && g -C "$R" commit -q --no-verify -m base
  g -C "$R" config core.hooksPath scripts/git-hooks
}
commit() { g -C "${2:-$R}" commit -q -m "$1" 2>"$T/err"; RC=$?; }
at_head() { git -C "${2:-$R}" show "HEAD:$1"; }

echo "case 1: an unformatted staged file is committed formatted, the working file too"
# PROCESS: RUST_FORMATTED_ON_COMMIT.staged_formatted
setup
printf '%s\n' "$UNFORMATTED" > "$R/k/src/main.rs"; g -C "$R" add k/src/main.rs; commit one
ok "the commit went through" '[ "$RC" = 0 ]'
ok "HEAD holds it formatted" '[ "$(at_head k/src/main.rs)" = "$(printf "fn main() {\n    let x = 1;\n    println!(\"{}\", x);\n}")" ]'
ok "the working file matches HEAD" 'git -C "$R" diff --quiet HEAD -- k/src/main.rs'
ok "it names the file it formatted" 'grep -F "formatted and staged again: k/src/main.rs" "$T/err" >/dev/null'

echo "case 2: the crate's edition is used - a 2015 crate's async identifier formats, where 2021 would refuse it"
# PROCESS: RUST_FORMATTED_ON_COMMIT.staged_formatted
setup
printf 'fn  f( ){let async=1;}\n' > "$R/old/src/lib.rs"; g -C "$R" add old/src/lib.rs; commit two
ok "the commit went through" '[ "$RC" = 0 ]'
ok "HEAD holds it formatted" 'at_head old/src/lib.rs | grep -Fx "    let async = 1;" >/dev/null'

echo "case 3: a .rs no crate owns is left as staged, said nothing of"
# PROCESS: RUST_FORMATTED_ON_COMMIT.staged_formatted
setup
printf '%s\n' "$UNFORMATTED" > "$R/loose/x.rs"; g -C "$R" add loose/x.rs; commit three
ok "the commit went through" '[ "$RC" = 0 ]'
ok "HEAD holds it unformatted" '[ "$(at_head loose/x.rs)" = "$UNFORMATTED" ]'
ok "nothing said" '[ ! -s "$T/err" ]'

echo "case 4: a file rustfmt cannot read is committed as staged, the commit not refused"
# PROCESS: RUST_FORMATTED_ON_COMMIT.never_refuses
setup
printf 'fn main( {\n' > "$R/k/src/main.rs"; g -C "$R" add k/src/main.rs; commit four
ok "the commit went through" '[ "$RC" = 0 ]'
ok "HEAD holds it as staged" '[ "$(at_head k/src/main.rs)" = "fn main( {" ]'
ok "it says rustfmt cannot format it" 'grep -F "k/src/main.rs: rustfmt cannot format it" "$T/err" >/dev/null'

echo "case 5: a partly staged file commits its staged part formatted, the unstaged edit kept in the working file"
# PROCESS: RUST_FORMATTED_ON_COMMIT.staged_text_only
setup
printf '%s\n' "$UNFORMATTED" > "$R/k/src/main.rs"; g -C "$R" add k/src/main.rs
printf '%s\nfn  g( ){}\n' "$UNFORMATTED" > "$R/k/src/main.rs"; commit five
ok "the commit went through" '[ "$RC" = 0 ]'
ok "HEAD holds the staged part formatted, without the unstaged fn" \
   'at_head k/src/main.rs | grep -Fx "    let x = 1;" >/dev/null && ! at_head k/src/main.rs | grep -F "fn g" >/dev/null'
ok "the working file keeps the unstaged fn, formatted" 'grep -Fx "fn g() {}" "$R/k/src/main.rs" >/dev/null'
ok "its only unstaged change is that fn" '[ "$(git -C "$R" diff -U0 -- k/src/main.rs | grep "^[-+][^-+]")" = "+fn g() {}" ]'

echo "case 6: a linked worktree runs its own checkout's hook through the relative path"
# PROCESS: RUST_FORMATTED_ON_COMMIT.set_in_every_tree
setup
g -C "$R" worktree add -q "$T/w"
printf '%s\n' "$UNFORMATTED" > "$T/w/k/src/main.rs"; g -C "$T/w" add k/src/main.rs; commit six "$T/w"
ok "the commit went through" '[ "$RC" = 0 ]'
ok "the worktree's HEAD holds it formatted" 'at_head k/src/main.rs "$T/w" | grep -Fx "    let x = 1;" >/dev/null'

echo "case 7: a formatted file and a commit with no Rust in it pass untouched and silent"
# PROCESS: RUST_FORMATTED_ON_COMMIT.staged_formatted
setup
printf 'fn main() {}\n// a comment\n' > "$R/k/src/main.rs"; printf 'notes\n' > "$R/README"; g -C "$R" add -A; commit seven
ok "the commit went through" '[ "$RC" = 0 ]'
ok "nothing said" '[ ! -s "$T/err" ]'
ok "HEAD holds the file as written" '[ "$(at_head k/src/main.rs)" = "$(printf "fn main() {}\n// a comment")" ]'

echo "case 8: a commit -a formats through the temporary index"
# PROCESS: RUST_FORMATTED_ON_COMMIT.staged_formatted
setup
printf '%s\n' "$UNFORMATTED" > "$R/k/src/main.rs"; g -C "$R" commit -q -a -m eight 2>"$T/err"; RC=$?
ok "the commit went through" '[ "$RC" = 0 ]'
ok "HEAD holds it formatted" 'at_head k/src/main.rs | grep -Fx "    let x = 1;" >/dev/null'
ok "the tree is clean after" '[ -z "$(git -C "$R" status --porcelain)" ]'

echo "case 9: with no rustfmt on the PATH and HOME set elsewhere, the account's installed rustfmt formats"
# PROCESS: RUST_FORMATTED_ON_COMMIT.staged_formatted
setup
# the PATH without the directories that hold a rustfmt, as an agent's shell and the lane's processes have it
BARE=; IFS=: read -ra dirs <<< "$PATH"
for d in "${dirs[@]}"; do [ -x "$d/rustfmt" ] || BARE=$BARE${BARE:+:}$d; done
mkdir -p "$T/nohome"
printf '%s\n' "$UNFORMATTED" > "$R/k/src/main.rs"; g -C "$R" add k/src/main.rs; PATH=$BARE HOME=$T/nohome commit nine
ok "the commit went through" '[ "$RC" = 0 ]'
ok "HEAD holds it formatted" 'at_head k/src/main.rs | grep -Fx "    let x = 1;" >/dev/null'
ok "it names the file it formatted" 'grep -F "formatted and staged again: k/src/main.rs" "$T/err" >/dev/null'

echo "case 10: an account with no installed toolchain uses the PATH's rustfmt"
# PROCESS: RUST_FORMATTED_ON_COMMIT.staged_formatted
setup
mkdir -p "$T/bin"; printf '#!/bin/sh\ncat >/dev/null\necho "// the one on the PATH, $*"\n' > "$T/bin/rustfmt"; chmod +x "$T/bin/rustfmt"
printf '%s\n' "$UNFORMATTED" > "$R/k/src/main.rs"; g -C "$R" add k/src/main.rs
PATH=$T/bin:$BARE L7R_RUSTFMT_HOME=$T/nohome commit ten
ok "the commit went through" '[ "$RC" = 0 ]'
ok "HEAD holds what that rustfmt wrote" '[ "$(at_head k/src/main.rs)" = "// the one on the PATH, --edition 2021" ]'

echo "case 11: with a rustfmt neither installed nor on the PATH the commit goes on unformatted, and says so"
# PROCESS: RUST_FORMATTED_ON_COMMIT.never_refuses
setup
printf '%s\n' "$UNFORMATTED" > "$R/k/src/main.rs"; g -C "$R" add k/src/main.rs; PATH=$BARE L7R_RUSTFMT_HOME=$T/nohome commit eleven
ok "the commit went through" '[ "$RC" = 0 ]'
ok "HEAD holds it as staged" '[ "$(at_head k/src/main.rs)" = "$UNFORMATTED" ]'
ok "it names both places it looked" \
   'grep -Fx "pre-commit: no rustfmt in $T/nohome/.cargo/bin or on the PATH - 1 staged Rust file(s) committed unformatted; make format FILE=<path> formats one" "$T/err" >/dev/null'

echo "case 12: many staged files, formatted at once, each keep their own text, and the one rustfmt cannot read is named alone"
# PROCESS: RUST_FORMATTED_ON_COMMIT.staged_formatted
setup
for i in $(seq 20); do printf 'fn  f%s( ){}\n' "$i" > "$R/k/src/m$i.rs"; done
printf 'fn (\n' > "$R/k/src/m7.rs"; g -C "$R" add k/src; commit twelve
ok "the commit went through" '[ "$RC" = 0 ]'
ok "each file holds its own text formatted" \
   'for i in $(seq 20); do [ "$i" = 7 ] || [ "$(at_head "k/src/m$i.rs")" = "fn f$i() {}" ] || { false; break; }; done'
ok "the unreadable one is committed as staged" '[ "$(at_head k/src/m7.rs)" = "fn (" ]'
ok "it alone is named unformatted" '[ "$(grep -c "rustfmt cannot format it" "$T/err")" = 1 ] && grep -F "k/src/m7.rs: rustfmt" "$T/err" >/dev/null'
ok "the 19 are named in their order" 'grep -F "staged again: k/src/m1.rs k/src/m10.rs " "$T/err" >/dev/null'
ok "the tree is clean after" '[ -z "$(git -C "$R" status --porcelain)" ]'

echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
