#!/usr/bin/env bash
# test-karo-gate.13.sh - the thirteenth shard of karo-gate.sh's suite: ONE BUILD OF A TOOL SERVES EVERY TREE THAT NEEDS THE SAME ONE (497
# T90; scripts/hooks/lib/tool-store.sh). Two trees of equal sources, and the shared refresh, over a fake cargo that writes each binary
# with its `.d` as cargo does: a second tree, an engine, the guard and the refresh take the kept build; a call waits for one compiling;
# an edit, a source the key lacks, one edited and put back mid-build, a flag and a failed build each still cost a build of their own.
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.one_build_serves_all.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'kill $(jobs -p) 2>/dev/null; rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^RUST|^MAKE|^MFLAGS$'); do unset "$v"; done
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t

cd "$TMP" || exit 1  # a path that comes out empty writes here, never in the tree
A="$TMP/a" B="$TMP/b"; mkdir -p "$A/scripts/gates" "$A/scripts/hooks" "$A/scripts/container" "$A/.cargo"
cp "$ROOT/scripts/gates/karo-gate.sh" "$A/scripts/gates/"; cp "$ROOT/scripts/hooks/karo-guard.sh" "$A/scripts/hooks/"; cp -r "$ROOT/scripts/hooks/lib" "$A/scripts/hooks/"
mkdir -p "$A/rust"; : > "$A/rust/Cargo.toml"; : > "$A/rust/Cargo.lock"; : > "$A/.cargo/config.toml"; echo pin | tee "$A/scripts/container/onnxruntime.pin" > "$A/scripts/container/sccache.pin"
for c in gate gate/crates/rustc guard phases embed building_maps browser; do
  mkdir -p "$A/rust/$c/src/tests"; echo "$c" > "$A/rust/$c/src/main.rs"; : > "$A/rust/$c/Cargo.toml"; echo t > "$A/rust/$c/src/tests/one.rs"
done
printf '[dependencies]\nkaro_gate_rustc = { path = "crates/rustc" }\n' > "$A/rust/gate/Cargo.toml"
git init -q "$A" && git -C "$A" add -A && git -C "$A" commit -qm base && git clone -q "$A" "$B"
# the toolchain the key names, and an account with no cargo of its own
H="$TMP/home"; mkdir -p "$H/.rustup/update-hashes"; echo 1.87 > "$H/.rustup/settings.toml"; echo h > "$H/.rustup/update-hashes/x"
cat > "$TMP/cargo" <<'EOS'
#!/usr/bin/env bash
tree="$*"; tree=${tree#*--manifest-path }; tree=${tree%%/rust/Cargo.toml*}; bins=
case "$* " in *"-p karo_guard "*) bins+=" karo-guard:guard" ;; esac
case "$* " in *"-p karo_gate "*) bins+=" karo-gate:gate" ;; esac
case "$* " in *"-p karo_gate_rustc "*) bins+=" karo-rust:gate/crates/rustc" ;; esac
case "$* " in *"--bin hamlet "*) bins+=" hamlet:phases" ;; *"--bin l7r-embed "*) bins+=" l7r-embed:embed" ;; esac
for b in $bins; do echo "${tree##*/} ${b%%:*}" >> "$CALLS"; done
[ -z "${HOLD:-}" ] || for _ in $(seq 600); do [ -e "$HOLD" ] && break; sleep 0.05; done
[ -z "${MID:-}" ] || eval "$MID"
[ -z "${BREAK:-}" ] || { echo "error: $BREAK" >&2; [ -z "${AT:-}" ] || echo "  --> $AT:1:1" >&2; exit 101; }
mkdir -p "$CARGO_TARGET_DIR/tool"; cd "$CARGO_TARGET_DIR/tool" || exit 1
for b in $bins; do
  n=${b%%:*}; also=; [ "$n" = l7r-embed ] && also=" $tree/rust/embed/src/../../../scripts/container/onnxruntime.pin"
  printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit 0\necho "%s of %s"\n' "$n" "${tree##*/}" > "$n"; chmod +x "$n"
  echo "$PWD/$n: $tree/rust/${b#*:}/src/main.rs$also${ALSO:+ $tree/$ALSO}" > "$n.d"
done
EOS
chmod +x "$TMP/cargo"
export CALLS="$TMP/calls" KARO_TOOLS_HOME="$H" KARO_TOOLS_DIR="$TMP/tools" KARO_GATE_CARGO="$TMP/cargo" KARO_GUARD_CARGO="$TMP/cargo" KARO_TOOLS_CARGO="$TMP/cargo" KARO_TOOL_PHASE_GATE=/bin/true
run() { local t=$1; shift; KARO_GATE_TARGET="$TMP/t-${t##*/}" "$t/scripts/gates/karo-gate.sh" "$@" 2> "$TMP/err"; }
guard() { KARO_GUARD_TARGET="$TMP/t-${1##*/}" KARO_GUARD_BUILD_SECS=60 "$1/scripts/hooks/karo-guard.sh" x 2> "$TMP/err" < /dev/null; }
built() { tr '\n' ',' < "$CALLS" 2>/dev/null; : > "$CALLS"; }
last() { tail -n 1 "$TMP/tools/store/asks.log" | cut -f3,5 | tr '\t' ' '; }
why() { tail -n 1 "$TMP/tools/store/asks.log" | cut -f5,8 | tr '\t' ' '; }  # the outcome and its reason (499 T86)
again() { rm -rf "$TMP/tools" "$TMP"/t-*; : > "$CALLS"; git -C "$A" checkout -q -- . ; git -C "$B" checkout -q -- .; }
again

# 1. the second tree runs the first's build, its own target holding it and its list naming its own files; then nothing is asked again
is "the first tree builds" "karo-gate of a" "$(run "$A" x)"
is "the second runs that build" "karo-gate of a" "$(run "$B" x)"
is "one build" "a karo-gate," "$(built)"
is "the log says served" "karo-gate served" "$(last)"
# 1a. THE ASK'S MAKE GOAL AND TASK (499 T33): the outermost make's goal (`-` with none) and the tree's task from its branch, `task/`
# dropped; another branch by its name, a detached HEAD `-`
two() { tail -n 1 "$TMP/tools/store/asks.log" | cut -f6,7 | tr '\t' ' '; }
is "no make, a plain branch: its name" "- $(git -C "$B" symbolic-ref --short HEAD)" "$(two)"
a0=$(git -C "$A" symbolic-ref --short HEAD); git -C "$A" checkout -q -b task/499-T33; rm -rf "$TMP/t-a"; KARO_MAKE_GOAL=builder-checks run "$A" hamlet x > /dev/null
is "a task branch under a make: its engines alone ask the store" "hamlet built builder-checks 499-T33" "$(last) $(two)"
git -C "$A" checkout -q --detach; rm -rf "$TMP/t-a"; run "$A" x > /dev/null
is "a detached HEAD" "- -" "$(two)"
git -C "$A" checkout -q "$a0"; git -C "$A" branch -q -D task/499-T33
is "its list names its own tree" "$TMP/b/rust/gate/src/main.rs" "$(cut -d' ' -f2 "$TMP/t-b/tool/karo-gate.d")"
is "its id names its own commit" "$(git -C "$B" rev-parse HEAD)" "$(sed 's/.*"commit": "\([0-9a-f]*\)".*/\1/' "$TMP/t-b/tool/karo-gate.build.json")"
n=$(wc -l < "$TMP/tools/store/asks.log"); run "$B" x > /dev/null
is "fresh now: the store is not asked" "$n" "$(wc -l < "$TMP/tools/store/asks.log")"
is "print-fresh names the tree's own binary" "$TMP/t-b/tool/karo-gate" "$(KARO_GATE_PRINT_FRESH=1 run "$B")"

# 2. every program: an engine (with the file it compiles in from outside its crate), karo-rust, the guard
run "$A" hamlet x > /dev/null; run "$A" embed x > /dev/null; run "$A" rust x > /dev/null; guard "$A" > /dev/null; built > /dev/null
is "the hamlet engine" "hamlet of a" "$(run "$B" hamlet x)"
is "the embedder, its pin keyed" "l7r-embed of a" "$(run "$B" embed x)"
is "karo-rust" "karo-rust of a" "$(run "$B" rust x)"
is "the guard" "karo-guard of a" "$(guard "$B")"
is "none built" "" "$(built)"

# 2a. THE LOCKFILE AND THE MANIFEST KEYED FOR WHAT A BINARY READS OF THEM (501 T97): another crate's block, a comment, the lints and a
# dev profile re-key nothing; a library's version, the crate's own block and the tool profile do
pkg() { printf '[[package]]\nname = "%s"\nversion = "%s"\n%s\n' "$1" "$2" "${3:-}"; }
lib='source = "registry"'
both() { for t in "$A" "$B"; do printf '%s' "$1" > "$t/rust/Cargo.lock"; printf '%s' "$2" > "$t/rust/Cargo.toml"; printf '[package]\nname = "l7r_embed"\n' > "$t/rust/embed/Cargo.toml"; done; }
served() { rm -rf "$TMP/t-b"; run "$B" embed x > /dev/null; built; }
base=$(pkg l7r_embed 0.1.0 'dependencies = ["ort"]'; pkg karo_other 0.1.0; pkg ort 1.0 "$lib")
both "$base" $'[profile.tool]\nincremental = true\n'; run "$A" embed x > /dev/null; built > /dev/null
both "$(pkg l7r_embed 0.1.0 'dependencies = ["ort"]'; pkg karo_other 0.1.0 'dependencies = ["ort"]'; pkg karo_new 0.1.0; pkg ort 1.0 "$lib")" \
  $'# said\n[profile.tool]\nincremental = true\n[workspace.lints.clippy]\nall = "deny"\n[profile.dev.package."*"]\nopt-level = 2\n'
is "another crate's lines moved: the kept build" "" "$(served)"
both "${base/1.0/1.1}" $'[profile.tool]\nincremental = true\n'; is "a library moved: a build" "b l7r-embed," "$(served)"
both "${base/\"ort\"]/\"ort 1.0\"]}" $'[profile.tool]\nincremental = true\n'; is "its own block moved: a build" "b l7r-embed," "$(served)"
both "$base" $'[profile.tool]\nincremental = false\n'; is "the tool profile moved: a build" "b l7r-embed," "$(served)"
git -C "$A" checkout -q -- .; git -C "$B" checkout -q -- .; rm -rf "$TMP/t-a" "$TMP/t-b"; run "$A" x > /dev/null; run "$B" x > /dev/null; built > /dev/null

# 2b. A FILE COMPILED IN FROM OUTSIDE ITS CRATES (S1845, `tools_outside`): the compiler cache's pin, which the crate of the Rust checks
# reads, is in the key of both programs built on it, so its build is kept, and an edit of it alone owes one. Catches the store
# refusing each such build, and a tree running on with the binary of the old pin
export ALSO=scripts/container/sccache.pin; rm -rf "$TMP/t-a" "$TMP/t-b"
echo other | tee "$A/scripts/container/sccache.pin" > "$B/scripts/container/sccache.pin"
run "$A" x > /dev/null; is "a build that read the pin: kept" "karo-gate built" "$(last)"
run "$A" rust x > /dev/null; is "and the Rust checks'" "karo-rust built" "$(last)"
is "a second tree: served both" "karo-gate of a,karo-rust of a" "$(run "$B" x),$(run "$B" rust x)"; built > /dev/null
sleep 0.03; echo newer > "$B/scripts/container/sccache.pin"
is "the pin alone edited: both built anew" "karo-gate of b,karo-rust of b,b karo-gate,b karo-rust," "$(run "$B" x),$(run "$B" rust x),$(built)"
unset ALSO; git -C "$A" checkout -q -- .; git -C "$B" checkout -q -- .; rm -rf "$TMP/t-a" "$TMP/t-b"; run "$A" x > /dev/null; run "$B" x > /dev/null; built > /dev/null

# 3. an edited source is built by its tree, and kept for the next that holds the same; an edit of a test alone is no new content
echo edit >> "$B/rust/gate/src/main.rs"
is "edited: its own build" "karo-gate of b" "$(run "$B" x)"
echo edit >> "$A/rust/gate/src/main.rs"
is "the same edit elsewhere: that build" "karo-gate of b" "$(run "$A" x)"
git -C "$A" checkout -q -- .
is "put back: the first build again" "karo-gate of a" "$(run "$A" x)"
is "one build of the edit" "b karo-gate," "$(built)"
echo t2 > "$A/rust/phases/src/tests/one.rs"; rm -rf "$TMP/t-a"
is "a test edited: the kept build" "hamlet of a " "$(run "$A" hamlet x) $(built)"
echo 1.88 > "$H/.rustup/settings.toml"; rm -rf "$TMP/t-a"; run "$A" hamlet x > /dev/null
is "the toolchain moved: built" "a hamlet," "$(built)"
echo 1.87 > "$H/.rustup/settings.toml"

# 4. the shared refresh: the three from the store where they are kept; only the one missing is built
again; run "$A" x > /dev/null; run "$A" rust x > /dev/null; built > /dev/null
sha=$(git -C "$B" rev-parse HEAD)
bash "$B/scripts/hooks/lib/tool-source.sh" refresh "$B" "$sha" > "$TMP/refresh" 2>&1
is "the refresh builds the guard alone" "src karo-guard," "$(built)"
is "and keeps all three" "karo-gate of a,karo-rust of a,karo-guard of src" "$("$TMP/tools/good/karo-gate"),$("$TMP/tools/good/karo-rust"),$("$TMP/tools/good/karo-guard")"
got="$(guard "$B") $(built)"; is "a tree's guard is then the refresh's" "karo-guard of src " "$got"
# its two reds under the lane's load (499 T86) left no log behind: a red prints the store's, which says why each ask went as it did
[ "$got" = "karo-guard of src " ] || sed 's/^/      asks.log  /' "$TMP/tools/store/asks.log"

again; mv "$B/scripts/hooks/lib/tool-store.sh" "$TMP/aside"
timeout 30 bash "$B/scripts/hooks/lib/tool-source.sh" refresh "$B" "$sha" > "$TMP/refresh" 2>&1
is "its library missing: the refresh ends and says so, never loops, develop not stamped failed for it" "1 1  no" "$? $(grep -c "a library beside it is missing" "$TMP/refresh") $(built) $([ -e "$TMP/tools/failed" ] && echo yes || echo no)"
mv "$TMP/aside" "$B/scripts/hooks/lib/tool-store.sh"

# 5. a build under way is waited for, not built beside; where it fails, the waiting call builds and says its own error
waits() { for _ in $(seq 400); do grep -q "waiting for" "$TMP/err-b" 2>/dev/null && return 0; sleep 0.05; done; return 1; }
begun() { for _ in $(seq 400); do [ -s "$CALLS" ] && return 0; sleep 0.05; done; return 1; }
again; HOLD="$TMP/go" run "$A" x > "$TMP/out-a" & a=$!; begun
KARO_GATE_TARGET="$TMP/t-b" "$B/scripts/gates/karo-gate.sh" x > "$TMP/out-b" 2> "$TMP/err-b" & b=$!
waits; is "the second call says it waits" 0 $?
: > "$TMP/go"; wait $a $b
is "both run the one build" "karo-gate of a,karo-gate of a,a karo-gate," "$(cat "$TMP/out-a"),$(cat "$TMP/out-b"),$(built)"
is "logged as waited" "karo-gate waited" "$(last)"
again; rm -f "$TMP/go" "$TMP/err-b"; BREAK=x HOLD="$TMP/go" run "$A" x > /dev/null & a=$!; begun
KARO_GATE_TARGET="$TMP/t-b" "$B/scripts/gates/karo-gate.sh" x > "$TMP/out-b" 2> "$TMP/err-b" & b=$!
waits; : > "$TMP/go"; wait $a $b
is "the first failed: the second builds" "karo-gate of b,a karo-gate,b karo-gate," "$(cat "$TMP/out-b"),$(built)"

# 6. a call in line for a build slot leaves the line when another keeps its binary, its place marked by no Hold
again; S="$TMP/slots"; mkdir -p "$S"
bash -c 'exec 9> "$1" && flock 9 && exec sleep 60' _ "$S/slot-0" & held=$!
for _ in $(seq 200); do flock -n "$S/slot-0" true 2>/dev/null || break; sleep 0.05; done
KARO_BUILD_SLOT_DIR="$S" KARO_BUILD_SLOTS=1 KARO_BUILD_SLOTS_ROOM=0 KARO_BUILD_TOKENS=0 KARO_BUILD_SLOT_POLL=0.05 KARO_GATE_TARGET="$TMP/t-b" \
  "$B/scripts/gates/karo-gate.sh" x > "$TMP/out-b" 2> "$TMP/err-b" & b=$!
for _ in $(seq 200); do [ -e "$TMP/t-b/tool/.store-look.karo-gate" ] && break; sleep 0.05; done
run "$A" x > /dev/null; wait $b; kill $held
is "it ran the other's build, the slot still held" "karo-gate of a,a karo-gate," "$(cat "$TMP/out-b"),$(built)"
is "and wrote no Hold mark" no "$([ -e "$S/holds.jsonl" ] && echo yes || echo no)"

# 6b. a call in line for its compiler token holds no binary's lock: another tree builds the same meanwhile, and it takes that build
again; S="$TMP/slots-token"; mkdir -p "$S"
bash -c 'exec 9> "$1" && flock 9 && exec sleep 60' _ "$S/token-0" & held=$!
for _ in $(seq 200); do flock -n "$S/token-0" true 2>/dev/null || break; sleep 0.05; done
KARO_BUILD_SLOT_DIR="$S" KARO_BUILD_SLOTS=1 KARO_BUILD_TOKENS=1 KARO_BUILD_TOKENS_RESERVED=0 KARO_BUILD_TOKENS_EXPRESS=0 KARO_BUILD_SLOT_POLL=0.05 \
  KARO_GATE_TARGET="$TMP/t-b" timeout 40 "$B/scripts/gates/karo-gate.sh" x > "$TMP/out-b" 2> "$TMP/err-b" & b=$!
for _ in $(seq 200); do [ -e "$S/token-want" ] && break; sleep 0.05; done
is "it stands in the token line" yes "$([ -e "$S/token-want" ] && echo yes || echo no)"
KARO_BUILD_SLOTS=0 KARO_GATE_TARGET="$TMP/t-a" timeout 10 "$A/scripts/gates/karo-gate.sh" x > "$TMP/out-a" 2> "$TMP/err"
is "another tree builds at once, not behind it" "0,karo-gate of a" "$?,$(cat "$TMP/out-a")"
wait $b; kill $held 2>/dev/null
is "and it runs that build, the token still held" "karo-gate of a,a karo-gate," "$(cat "$TMP/out-b"),$(built)"
is "with no Hold mark, and its slot let go" "no,free" "$([ -e "$S/holds.jsonl" ] && echo yes || echo no),$(flock -n "$S/slot-0" echo free)"
# its token free, the call builds as any: the mark written, the binary kept
again; KARO_BUILD_SLOT_DIR="$S" KARO_BUILD_SLOTS=1 KARO_BUILD_TOKENS=1 KARO_BUILD_TOKENS_RESERVED=0 KARO_BUILD_TOKENS_EXPRESS=0 run "$B" x > "$TMP/out-b"
is "a token taken: built, marked once and kept" "karo-gate of b,1,karo-gate built" "$(cat "$TMP/out-b"),$(grep -c '"ev":"Hold"' "$S/holds.jsonl"),$(last)"

# 7. what is never kept: a source the key lacks, one edited and put back while it compiled, a build under a compiler flag (the guard's)
again; echo x > "$A/outside.rs"; ALSO=outside.rs run "$A" x > /dev/null
is "a source outside the key: run, not kept" "karo-gate unkept" "$(last)"
is "and the log says which source" "unkept unkeyed outside.rs" "$(why)"
is "so the other tree builds" "karo-gate of b" "$(run "$B" x)"
again; M="$A/rust/gate/src/main.rs"; MID="cp '$M' '$TMP/m'; echo y >> '$M'; cat '$TMP/m' > '$M'" run "$A" x > /dev/null
is "edited and put back mid-build: not kept" "karo-gate unkept" "$(last)"
is "and the log says which file moved" "unkept moved rust/gate/src/main.rs" "$(why)"
# THE LOOK SPLITS BEFORE FROM AFTER, on the file clock's own tick (501 T25): a file written just before it is no move - the refresh looks
# milliseconds after its checkout, and its build was left unkept - and one written the moment it is taken is
looks() ( # <when: before or after>: the guard's source written just before the look or just after it, ten times; how many read as moved
  TOOLS=$TMP/tools when=$1 n=0 f=$A/rust/guard/src/main.rs; . "$A/scripts/hooks/lib/tool-store.sh"
  mkdir() { command mkdir "$@"; [ "$when" = after ] || echo guard > "$f"; }  # the last step before the look: the write lands beside it
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    tool_store_open "$A" "$TMP/t-look/tool" karo-guard
    [ "$when" = before ] || echo guard > "$f"
    [ -n "$STORE_ON" ] && [ -z "$(tool_store_newer karo-guard)" ] || n=$((n + 1))
  done
  echo "$n"
)
again; is "written just before the look: not moved" 0 "$(looks before)"
is "written just after it: moved" 10 "$(looks after)"
# EACH REASON NAMED (499 T86): the toolchain moved mid-build, a source list cargo wrote that the store does not read, a store that
# takes no copy; and a kept build whose copy out fails, said `unserved` where the store used to go off without a word
again; MID="echo 1.89 > '$H/.rustup/settings.toml'" run "$A" x > /dev/null; echo 1.87 > "$H/.rustup/settings.toml"
is "the key moved mid-build: not kept, said" "unkept key" "$(why)"
again; ALSO='a\ b' run "$A" x > /dev/null; is "a source list with an escape: not kept, said" "unkept no-list" "$(why)"
# (the store's place for the key held by a directory no remove empties: the build is not put there)
again; run "$A" x > /dev/null; k=$(ls -d "$TMP"/tools/store/karo-gate.*/); rm "$k/karo-gate"; mkdir -p "$k/x/y"; chmod a-w "$k/x"; rm -rf "$TMP/t-a"
run "$A" x > /dev/null; chmod u+w "$k/x"; is "a store that takes no copy: not kept, said" "unkept copy" "$(why)"
# (a kept build missing the tree it was built in, the line its source list is rewritten by: until 499 T86 the call ended, exit 1, silent)
again; run "$A" x > /dev/null; rm "$(ls -d "$TMP"/tools/store/karo-gate.*/)tree"
is "a kept build not copied out: built, said" "karo-gate of b,unserved copy" "$(run "$B" x),$(grep unserved "$TMP/tools/store/asks.log" | cut -f5,8 | tr '\t' ' ')"
again; run "$A" x > /dev/null; is "a kept build's line names no reason" "served -" "$(run "$B" x > /dev/null; why)"
again; RUSTFLAGS=-g guard "$A" > /dev/null
is "the guard under a flag: the store is not asked" no "$([ -e "$TMP/tools/store/asks.log" ] && echo yes || echo no)"
again; BREAK=x run "$A" x > /dev/null; is "a failed build: refused" "1 karo-gate failed" "$? $(last)"
# A FAILED BUILD SAYS WHY (499 T29: 70 `failed` lines to 2026-12-21 named none): cargo's exit and the first file it names; the guard's
# exit or its limit; the refresh's own reason
is "the gate's failure: cargo's exit" "failed cargo exit 101" "$(why)"
again; BREAK=x AT=gate/src/main.rs run "$A" x > /dev/null; is "and the first file cargo names" "failed cargo exit 101: rust/gate/src/main.rs" "$(why)"
again; BREAK=x guard "$A" > /dev/null; is "the guard's failure: cargo's exit" "karo-guard failed,failed cargo exit 101" "$(last),$(why)"
again; rm -f "$TMP/go"
HOLD="$TMP/go" KARO_GUARD_TARGET="$TMP/t-a" KARO_GUARD_BUILD_SECS=1 KARO_GUARD_DETACHED_SECS=1 "$A/scripts/hooks/karo-guard.sh" x > /dev/null 2>&1 < /dev/null
for _ in $(seq 200); do grep -q failed "$TMP/tools/store/asks.log" 2>/dev/null && break; sleep 0.05; done
is "the guard past its limit: said so" "failed limit 1 s" "$(why)"
again; BREAK=x bash "$B/scripts/hooks/lib/tool-source.sh" refresh "$B" "$sha" > /dev/null 2>&1
is "the refresh's failure: its reason, on each of the three" "3 did not build (cargo exit 101; $TMP/tools/build.log)" \
  "$(grep -c failed "$TMP/tools/store/asks.log") $(cut -f8 "$TMP/tools/store/asks.log" | sort -u)"
# A BUILD THAT OUTLIVES ITS CALLER (499 T29): from `/` and with the tools' own temporary directory, never the caller's, which a hooks
# suite removes when it ends
got=$(cd "$TMP/a" && . "$B/scripts/hooks/lib/tool-source.sh"; TOOLS=$TMP/tools TMPDIR=$TMP/gone tools_detached bash -c 'echo "$PWD $TMPDIR"')
is "a detached build: from /, in the tools' own temporary directory" "/ $TMP/tools/tmp" "$got"

# 8. a kept binary cut short (a container killed mid-write) is built again; one unused for hours goes, but for the newest few, and past
# the most kept the least used go (501 T19); a fixture asks no store
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.kept_by_last_use.
again; run "$A" x > /dev/null; built > /dev/null; : > "$(ls -d "$TMP"/tools/store/karo-gate.*/)karo-gate"
is "a kept binary cut short: built" "karo-gate of b" "$(run "$B" x)"
kept() { ls -d "$TMP"/tools/store/karo-gate.*/ | wc -l; }
edit() { echo "$1" >> "$A/rust/gate/src/main.rs"; run "$A" x > /dev/null; }
export KARO_TOOLS_STORE_KEEP=2
for i in 1 2 3; do edit "$i"; done
is "past the count but used in the last hours: all four kept" 4 "$(kept)"
touch -d '7 hours ago' "$TMP"/tools/store/karo-gate.*/; edit 4
is "used 7 hours ago: kept" 5 "$(kept)"
touch -d '9 hours ago' "$TMP"/tools/store/karo-gate.*/; edit 5
is "unused for 9 hours: gone, but for the newest two" 2 "$(kept)"
for i in 6 7; do edit "$i"; done; KARO_TOOLS_STORE_MOST=3 edit 8
is "past the most kept: gone, however lately used" 3 "$(kept)"
unset KARO_TOOLS_STORE_KEEP
echo '1 8 2' > "$TMP/tools/store/keep"; edit 9
is "the store's own setting, read by every tree: two at most" 2 "$(kept)"
echo '1 8 none' > "$TMP/tools/store/keep"; edit 10
is "a setting that does not read: passed over" 3 "$(kept)"
again; (unset KARO_TOOLS_DIR; HOME="$H"; run "$A" x > /dev/null)
is "a seam with no tools directory: no store" no "$([ -e "$H/.cache/l7r-tools/store" ] && echo yes || echo no)"

# 8a. what the manifests say is kept beside a served build too (S161): a comment written after owes no build, a word does. Catches a
# tree whose binary another built asking for a build, or a slot, on a comment
again; printf '[workspace]\n' | tee "$A/rust/Cargo.toml" > "$B/rust/Cargo.toml"; run "$A" x > /dev/null; run "$B" x > /dev/null; built > /dev/null
sleep 0.03; echo '# why' >> "$B/rust/Cargo.toml"; n=$(wc -l < "$TMP/tools/store/asks.log"); run "$B" x > /dev/null
is "a comment over a served build: no build, no ask" ",$n" "$(built),$(wc -l < "$TMP/tools/store/asks.log")"
sleep 0.03; printf '[profile.tool]\nincremental = false\n' >> "$B/rust/Cargo.toml"; run "$B" x > /dev/null
is "a word over it: a build" "b karo-gate," "$(built)"
again

# 9. THE KEY HOLDS WHAT THE REAL TREE'S TOOLS READ: every file compiled in by path (`include_str!`, `#[path]`) from outside its own crate's
# closure is listed for each binary that compiles it, or that binary is built by every tree, unkept. Each area's program too (S1845)
programs="karo-gate karo-guard karo-rust l7r-building-maps hamlet l7r-browser l7r-embed"
for d in "$ROOT"/rust/gate/programs/*/src/main.rs; do d=${d%/src/main.rs}; programs+=" karo-gate-${d##*/}"; done
miss=$(. "$ROOT/scripts/hooks/lib/tool-store.sh"
  for b in $programs; do
    tool_store_list "$ROOT" "$b" || { echo "$b: no list"; continue; }
    (cd "$ROOT" && grep '\.rs$' <<< "$STORE_LIST" | xargs grep -oE '^[^/]*(include_(str|bytes)!\(|include!\(|#\[path = )"[^"]+"' /dev/null) | while IFS=: read -r f m; do
      m=${m%\"}; p=$(realpath -ms --relative-to="$ROOT" "$ROOT/${f%/*}/${m##*\"}")
      [ -e "$ROOT/$p" ] && ! grep -qxF "$p" <<< "$STORE_LIST" || continue
      # one that its closing test module alone names is compiled into no tool
      tools_untested < "$ROOT/$f" | grep -qF "${m##*\"}" && echo "$b: $f reads $p"
    done
  done | grep -vE 'reads .*(/tests/|tests\.rs$|_tests\.rs$)')
is "every file the tools compile in is in their key" "" "$miss"

# 9a. AND THE LAUNCHERS LOOK AT EACH OF THEM (S1845): what a launcher calls its program's sources, as its read recorder writes them, holds
# every keyed file, or an edit of one it leaves out runs the binary there was. The real tree's launchers over a stand-in binary
looked() { # <binary> <launcher> <word>...: the keyed files under none of the paths the launcher names
  local b=$1 T="$TMP/look-$1" launcher=$2; local bin="$T/tool/$b"; shift 2
  [ "$b" != karo-guard ] || bin=$T/$b.good
  mkdir -p "$T/tool"; printf '#!/bin/sh\nexit 0\n' > "$bin"; chmod +x "$bin"; : > "$T/log"
  env -u KARO_TOOLS_DIR KARO_GUARD_TARGET="$T" KARO_GUARD_FRESH="$bin" KARO_GATE_TARGET="$T" KARO_GATE_FRESH="$bin" KARO_TEST_DEP_LOG="$T/log" \
    "$ROOT/$launcher" "$@" > /dev/null 2>&1 < /dev/null
  (. "$ROOT/scripts/hooks/lib/tool-store.sh"; tool_store_list "$ROOT" "$b"; [ -s "$T/log" ] || echo "$b: the launcher named nothing"
   awk -F'\t' -v b="$b" -v root="$ROOT/" 'NR == FNR { p = $3; if (index(p, root) == 1) p = substr(p, length(root) + 1); at[p]; next }
     { p = $0; while (!(p in at) && sub(/\/[^\/]*$/, "", p)); if (!(p in at)) print b ": " $0 }' "$T/log" - <<< "$STORE_LIST")
  # a path named that is gone, a package moved: the launcher records no look then, and a source put back by mv runs the old build (S2822)
  awk -F'\t' '$2 == "c-tree" { print $3 }' "$T/log" | while IFS= read -r p; do [ -e "$p" ] || echo "$b: names $p, which is not there"; done
}
miss=$(G=scripts/gates/karo-gate.sh
  looked karo-gate $G --version; looked karo-guard scripts/hooks/karo-guard.sh x; looked karo-rust $G rust x; looked l7r-building-maps $G building-maps x
  looked hamlet $G hamlet x; looked l7r-browser $G browser x; looked l7r-embed $G embed x
  for v in checks:check measure:measure reviews:reviews lane:lane land:land task:task-add rest:stamp; do looked "karo-gate-${v%%:*}" $G "${v##*:}"; done)
is "every keyed file is among its launcher's sources, and each source it names is there" "" "$miss"
exit "$FAILED"
