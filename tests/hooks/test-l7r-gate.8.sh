#!/usr/bin/env bash
# test-l7r-gate.8.sh - the eighth shard of l7r-gate.sh's suite: A BUILD IS OWED WHERE A FILE THE BINARY WAS BUILT FROM MOVED (489 T63;
# `stale` in scripts/gates/l7r-gate.sh). A scratch tree whose fake cargo writes each binary with cargo's own list of its sources beside
# it (`<binary>.d`): a test, a guide or a crate outside the list runs the binary there is, its id and time brought up to date; a listed
# source, a manifest, the lockfile, or a list that cannot vouch for the binary builds as before.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
unset L7R_GATE_FRESH L7R_GATE_PRINT_FRESH L7R_GATE_TOOLS L7R_GATE_STALE_OK L7R_GATE_NO_BUILD L7R_GATE_HOOK L7R_GATE_OWN_BUILD L7R_TOOLS_DIR L7R_BUILD_SLOT_DIR

C="$TMP/tree"; mkdir -p "$C/scripts/gates" "$C/scripts/hooks/lib" "$C/rust/gate/src" "$C/rust/gate/crates/core" "$C/rust/guard/src" "$C/rust/guard/shared"
cp "$ROOT/scripts/gates/l7r-gate.sh" "$C/scripts/gates/"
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
b=l7r-gate own=" $LISTED/rust/gate/src/main.rs"; case " $* " in *" l7r-rust "*) b=l7r-rust own= ;; esac
printf '#!/usr/bin/env bash\necho "ran $*"\n' > "$t/$b"; chmod +x "$t/$b"
echo "$t/$b:$own $LISTED/rust/gate/crates/core/lib.rs $LISTED/rust/guard/shared/lib.rs" > "$t/$b.d"
EOF
chmod +x "$TMP/cargo"
export CALLS="$TMP/calls" LISTED="$C" L7R_GATE_TARGET="$TMP/target" L7R_GATE_CARGO="$TMP/cargo"
BIN="$TMP/target/tool/l7r-gate"
gate() { "$C/scripts/gates/l7r-gate.sh" "$@" 2>/dev/null; }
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
is "l7r-rust: a guard source it does not build on: no build" "ran y, 0 built" "$(said rust y)"
# its id names the tree as it stands, as the empty build wrote it (451 T197), and the next call's walk finds nothing newer
blob=$(git -C "$C" hash-object "$C/rust/gate/src/tests.rs")
case $(cat "$BIN.build.json") in *"\"rust/gate/src/tests.rs\": \"$blob\""*) got=named ;; *) got=$(cat "$BIN.build.json") ;; esac
is "its id names the uncommitted test at its blob" named "$got"
is "the binary is stamped past the test" "" "$(find "$C/rust" -newer "$BIN")"
git -C "$C" add -A; git -C "$C" commit -qm tests; edit gate/CLAUDE.md; git -C "$C" commit -qam guide
is "a guide committed: no build" "ran x, 0 built" "$(said x)"
is "its id names the new commit" "{\"commit\": \"$(git -C "$C" rev-parse HEAD)\", \"dirty\": {}}" "$(cat "$BIN.build.json")"
edit gate/src/tests.rs
is "print-fresh: the binary named, no build" "$BIN, 0 built" "$(L7R_GATE_PRINT_FRESH=1 said)"
edit gate/src/tests.rs
is "a hook's query: it runs, not skipped as unbuilt" "ran x, 0 built" "$(L7R_GATE_HOOK=1 said x)"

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

[ "$FAILED" -eq 0 ] && echo "test-l7r-gate.8.sh: all passed"
exit "$FAILED"
