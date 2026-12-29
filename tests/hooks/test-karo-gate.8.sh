#!/usr/bin/env bash
# test-karo-gate.8.sh - the eighth shard of karo-gate.sh's suite: A BUILD IS OWED WHERE A FILE THE BINARY WAS BUILT FROM MOVED (489 T63;
# `stale` in scripts/gates/karo-gate.sh). A scratch tree whose fake cargo writes each binary with cargo's own list of its sources beside
# it (`<binary>.d`): a test, a guide or a crate outside the list runs the binary there is, its id and time brought up to date; a listed
# source, a manifest that says something else, the lockfile, or a list that cannot vouch for the binary builds as before.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset KARO_GATE_FRESH KARO_GATE_PRINT_FRESH KARO_GATE_TOOLS KARO_GATE_STALE_OK KARO_GATE_NO_BUILD KARO_GATE_HOOK KARO_GATE_OWN_BUILD KARO_TOOLS_DIR KARO_BUILD_SLOT_DIR

C="$TMP/tree"; mkdir -p "$C/scripts/gates" "$C/scripts/hooks/lib" "$C/rust/gate/src" "$C/rust/gate/crates/core" "$C/rust/guard/src" "$C/rust/guard/shared"
cp "$ROOT/scripts/gates/karo-gate.sh" "$C/scripts/gates/"
cp "$ROOT/scripts/hooks/lib/"*.sh "$C/scripts/hooks/lib/"
for f in Cargo.toml Cargo.lock gate/Cargo.toml gate/CLAUDE.md gate/src/main.rs gate/src/tests.rs gate/crates/core/lib.rs guard/src/lib.rs guard/shared/lib.rs; do echo a > "$C/rust/$f"; done
git init -q -b main "$C" && git -C "$C" add -A && git -C "$C" commit -qm base
cat > "$TMP/cargo" <<'EOF'
#!/usr/bin/env bash
echo built >> "$CALLS"
[ -n "${BREAK:-}" ] && exit 101
[ -n "${EDIT_MEANWHILE:-}" ] && { sleep 0.05; echo meanwhile > "$EDIT_MEANWHILE"; sleep 0.05; }
t=$CARGO_TARGET_DIR/tool; mkdir -p "$t"
# the one binary asked for, as cargo builds it
b=karo-gate own=" $LISTED/rust/gate/src/main.rs"; case " $* " in *" karo-rust "*) b=karo-rust own= ;; esac
printf '#!/usr/bin/env bash\necho "ran $*"\n' > "$t/$b"; chmod +x "$t/$b"
echo "$t/$b:$own $LISTED/rust/gate/crates/core/lib.rs $LISTED/rust/guard/shared/lib.rs" > "$t/$b.d"
EOF
chmod +x "$TMP/cargo"
export CALLS="$TMP/calls" LISTED="$C" KARO_GATE_TARGET="$TMP/target" KARO_GATE_CARGO="$TMP/cargo"
BIN="$TMP/target/tool/karo-gate"
gate() { "$C/scripts/gates/karo-gate.sh" "$@" 2>/dev/null; }
# said <gate words>...: what the call printed and the builds it made
said() { local out; : > "$CALLS"; out=$(gate "$@"); echo "$out, $(wc -l < "$CALLS" | tr -d ' ') built"; }
# edit <file>: written now, past the last build's start whatever the clock's grain
edit() { sleep 0.03; echo b >> "$C/rust/$1"; sleep 0.03; }
# built: the tree as committed, both binaries built from it
built() { git -C "$C" checkout -q -- .; git -C "$C" clean -qfd; rm -rf "$TMP/target"; sleep 0.03; gate x > /dev/null; gate rust x > /dev/null; }

# 1. a file no binary was built from: the binary there is, no build
built
is "nothing moved: no build" "ran x, 0 built" "$(said x)"
for f in gate/src/tests.rs gate/CLAUDE.md guard/src/lib.rs gate/src/new_tests.rs; do
  edit "$f"
  is "$f, in no list: no build" "ran x, 0 built" "$(said x)"
done
is "karo-rust: a guard source it does not build on: no build" "ran y, 0 built" "$(said rust y)"
# its id names the tree as it stands, as the empty build wrote it (451 T197), and the next call's walk finds nothing newer
blob=$(git -C "$C" hash-object "$C/rust/gate/src/tests.rs")
case $(cat "$BIN.build.json") in *"\"rust/gate/src/tests.rs\": \"$blob\""*) got=named ;; *) got=$(cat "$BIN.build.json") ;; esac
is "its id names the uncommitted test at its blob" named "$got"
is "the binary is stamped past the test" "" "$(find "$C/rust" -newer "$BIN")"
git -C "$C" add -A; git -C "$C" commit -qm tests; edit gate/CLAUDE.md; git -C "$C" commit -qam guide
is "a guide committed: no build" "ran x, 0 built" "$(said x)"
is "its id names the new commit" "{\"commit\": \"$(git -C "$C" rev-parse HEAD)\", \"dirty\": {}}" "$(cat "$BIN.build.json")"
edit gate/src/tests.rs
is "print-fresh: the binary named, no build" "$BIN, 0 built" "$(KARO_GATE_PRINT_FRESH=1 said)"
edit gate/src/tests.rs
is "a hook's query: it runs, not skipped as unbuilt" "ran x, 0 built" "$(KARO_GATE_HOOK=1 said x)"

# 2. whatever the binary was built from: built
for f in gate/src/main.rs guard/shared/lib.rs gate/Cargo.toml Cargo.toml Cargo.lock; do
  built; edit "$f"
  is "$f edited: built" "ran x, 1 built" "$(said x)"
done
built; edit gate/src/tests.rs; gate x > /dev/null; edit gate/src/main.rs
is "a listed source edited after a test was: built" "ran x, 1 built" "$(said x)"
built; mkdir -p "$C/.cargo"; sleep 0.03; echo b > "$C/.cargo/config.toml"
is "cargo's configuration edited: built" "ran x, 1 built" "$(said x)"
built; edit gate/src/main.rs; BREAK=1 gate x > /dev/null; edit gate/src/tests.rs
is "a build that failed, then a test edited: built" "ran x, 1 built" "$(said x)"

# 2b. A MANIFEST OR CARGO'S CONFIGURATION IS READ BY WHAT IT SAYS (S161): a comment, a blank line or white space owes no build, a word does,
# and so does any edit of a file whose text the reader cannot be sure of. Catches a comment that sends a build to a wide slot, and a changed
# word, or a changed file put back over a red build, read as nothing moved
# put <file> <text>: the file written now, whole
put() { mkdir -p "$(dirname "$C/$1")"; sleep 0.03; printf '%b' "$2" > "$C/$1"; sleep 0.03; }
said_at() { built; put "$1" "$2"; gate x > /dev/null; }  # built with <file> saying <text>
for f in rust/Cargo.toml rust/gate/Cargo.toml .cargo/config.toml; do
  said_at "$f" '[a]\nk = "v"\n'
  put "$f" '# why\n\n[a]\n  k = "v" # a note\r\n'
  is "$f, a comment alone: no build" "ran x, 0 built" "$(said x)"
  put "$f" '# why\n[a]\nk = "w"\n'
  is "$f, a word: built" "ran x, 1 built" "$(said x)"
done
said_at rust/Cargo.toml "[a]\nk = \"a#b\"\nl = '#c'\n"
put rust/Cargo.toml "[a]\nk = \"a#d\"\nl = '#c'\n"
is "a # inside a string is no comment: built" "ran x, 1 built" "$(said x)"
put rust/Cargo.toml "[a]\nk = \"a#d\"\nl = '#e'\n"
is "nor inside a single-quoted one: built" "ran x, 1 built" "$(said x)"
for text in 'k = """\n# text\n"""\n' "k = '''\n# text\n'''\n" 'k = "a\\\\b" # c\n' 'k = "open # c\n' 'build = "b.rs"\n'; do
  said_at rust/gate/Cargo.toml "$text"
  is "a text not read (${text%%\\n*}), untouched: no build" "ran x, 0 built" "$(said x)"
  put rust/gate/Cargo.toml "$text# why\n"
  is "a text not read (${text%%\\n*}), written: built" "ran x, 1 built" "$(said x)"
done
built; put rust/gate/build.rs 'x'; put rust/gate/Cargo.toml 'a\n'; gate x > /dev/null; put rust/gate/Cargo.toml '# why\na\n'
is "a crate with a build script: built" "ran x, 1 built" "$(said x)"
built; put rust/gate/crates/new/Cargo.toml '# why\n'
is "a manifest there was none of: built" "ran x, 1 built" "$(said x)"
built; rm "$BIN.began.said"; put rust/Cargo.toml '# why\na\n'
is "no record of what they said: built" "ran x, 1 built" "$(said x)"
built; put rust/Cargo.toml 'b\n'; BREAK=1 gate x > /dev/null; put rust/Cargo.toml 'a\n'
is "a word that built red, put back: built" "ran x, 1 built" "$(said x)"
built; put rust/Cargo.toml '# why\na\n'; edit gate/src/main.rs; BREAK=1 gate x > /dev/null; touch -d '-1 hour' "$C/rust/gate/src/main.rs"
mkdir -p "$C/.git"; (cd "$C" && find rust/gate/src/main.rs -printf '%T@ %C@ %p\n' | sed -E 's/([.][0-9]{9})0 /\1 /g') > "$C/.git/given-times"  # the case's own old time, no file put back
is "a comment beside a source that built red: the record stands" "ran x, 0 built" "$(said x)"

# 3. a list that cannot vouch for the binary: built
built; rm "$C/rust/guard/shared/lib.rs"
is "a listed source gone: built" "ran x, 1 built" "$(said x)"
built; rm "$BIN.d"; edit gate/src/tests.rs
is "no list: built" "ran x, 1 built" "$(said x)"
built; rm "$BIN.began"; edit gate/src/tests.rs
is "no build's start kept: built" "ran x, 1 built" "$(said x)"
cp -r "$C" "$TMP/other"
built; LISTED="$TMP/other"; rm "$BIN"; gate x > /dev/null; LISTED="$C"; edit gate/src/tests.rs
is "a list that names another tree's sources: built" "ran x, 1 built" "$(said x)"

# 4. a source edited while its build runs is not in it: the next call builds
built; edit gate/src/main.rs
EDIT_MEANWHILE="$C/rust/gate/crates/core/lib.rs" gate x > /dev/null
is "a source edited during the build: built again" "ran x, 1 built" "$(said x)"
is "and then not again" "ran x, 0 built" "$(said x)"

[ "$FAILED" -eq 0 ] && echo "test-karo-gate.8.sh: all passed"
exit "$FAILED"
