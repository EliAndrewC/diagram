#!/usr/bin/env bash
# test-karo-gate.20.sh - THE SEARCH PROGRAM AND THE BROWSER PROGRAM ARE BUILT ONCE, FOR DEVELOP (the GM, 2026-12-24; `tools_side_build` in
# scripts/hooks/lib/tool-refresh.sh): after the refresh every hook needs, off its lock, only where their own sources moved; and every tree
# runs that build, but one whose own work is on the program. A fake cargo logs each build.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap ': > "$TMP/go"; rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^RUST|^MAKE|^MFLAGS$'); do unset "$v"; done
M="$TMP/main" B="$TMP/main/.worktrees/b1" L="$TMP/main/.worktrees/light1" K="$TMP/main/.worktrees/check" TOOLS="$TMP/tools" H="$TMP/home"
mkdir -p "$M/scripts/gates" "$M/scripts/hooks" "$M/scripts/container" "$M/.settings" "$M/.cargo" "$M"/rust/{gate,gate/crates/rustc,guard,embed,browser}/src "$H/.rustup/update-hashes"
echo 1.87 > "$H/.rustup/settings.toml"; echo h > "$H/.rustup/update-hashes/x"  # the toolchain the store's key names
cp "$ROOT/scripts/gates/karo-gate.sh" "$M/scripts/gates/"; cp -r "$ROOT/scripts/hooks/lib" "$ROOT/scripts/hooks/karo-guard.sh" "$M/scripts/hooks/"
pkg() { printf '[[package]]\nname = "%s"\nversion = "%s"\n' "$1" "$2"; }
for c in gate gate/crates/rustc guard embed browser; do n=karo_${c##*/}; [ "$n" != karo_rustc ] || n=karo_gate_rustc; echo 'fn a() {}' > "$M/rust/$c/src/main.rs"; printf '[package]\nname = "%s"\n' "$n" > "$M/rust/$c/Cargo.toml"; done
for n in karo_gate karo_gate_rustc karo_guard l7r_embed l7r_browser; do pkg "$n" 0.1.0; done > "$M/rust/Cargo.lock"
: > "$M/rust/Cargo.toml"; : > "$M/.cargo/config.toml"; echo pin | tee "$M/scripts/container/onnxruntime.pin" > "$M/scripts/container/chromium.pin"
git init -q -b main "$M"; git -C "$M" add -A; git -C "$M" commit -qm base; git -C "$M" branch staging; git -C "$M" checkout -q -b develop
for t in "$B" "$L" "$K"; do git -C "$M" worktree add -q --detach "$t"; done
cat > "$TMP/cargo" <<'EOS'
#!/usr/bin/env bash
tree="$*"; tree=${tree#*--manifest-path }; tree=${tree%%/rust/Cargo.toml*}; bins= out=tool
case " $* " in *" dev "*) out=debug ;; esac
for w in karo_guard:karo-guard:guard karo_gate:karo-gate:gate karo_gate_rustc:karo-rust:gate/crates/rustc l7r_embed:l7r-embed:embed l7r_browser:l7r-browser:browser karo_shop_two_words:karo-shop-two-words:shop/two_words; do
  case "$* " in *"-p ${w%%:*} "*) bins+=" ${w#*:}" ;; esac
done
echo "$out$(for b in $bins; do printf ' %s' "${b%%:*}"; done)" >> "$CALLS"
[ -z "${SAYS:-}" ] || echo "compiled$bins"
case "$bins" in *embed*|*browser*) [[ ! -e "$HOLDS" || $bins != *$(cat "$HOLDS")* ]] || while [ ! -e "$GO" ]; do sleep 0.05; done ;; esac
case "$bins" in *"$(cat "$BREAKS" 2>/dev/null || echo none)"*) echo "error: x" >&2; exit 101 ;; esac
mkdir -p "$CARGO_TARGET_DIR/$out"; cd "$CARGO_TARGET_DIR/$out" || exit 1
for b in $bins; do
  n=${b%%:*}; v=$(grep -c 'fn' "$tree/rust/${b#*:}/src/main.rs")
  rm -f "$n"; printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] && exit 0\n[ $# -gt 0 ] || { echo "usage: %s <cmd>" >&2; exit 2; }\necho "%s %s$v $*"\n' "$n" "$n" "$out" | sed "s/\$v/$v/" > "$n"; chmod +x "$n"
  echo "$PWD/$n: $tree/rust/${b#*:}/src/main.rs" > "$n.d"
done
EOS
chmod +x "$TMP/cargo"
export HOME="$H" CALLS="$TMP/calls" HOLDS="$TMP/holds" GO="$TMP/go" BREAKS="$TMP/breaks" KARO_TOOLS_HOME="$H" KARO_TOOLS_DIR="$TOOLS" KARO_TOOLS_CARGO="$TMP/cargo" \
  KARO_GATE_CARGO="$TMP/cargo" KARO_GUARD_CARGO="$TMP/cargo" KARO_TOOL_PHASE_GATE=/bin/true KARO_TOOLS_WAIT_SECS=40 KARO_BUILD_SLOT_DIR="$TMP/slots"
gate() { local t=$1; shift; KARO_GATE_TARGET="$TMP/t-${t##*/}" "$t/scripts/gates/karo-gate.sh" "$@" 2> "$TMP/err" < /dev/null; }
built() { sort "$CALLS" 2>/dev/null | paste -sd, -; : > "$CALLS"; }
settle() { for _ in $(seq 400); do flock -n "$TOOLS/side/lock" true 2>/dev/null && return 0; sleep 0.05; done; return 1; }  # no side build runs
tip() { git -C "$M" rev-parse develop; }
move() { echo "${2:-fn b() {\}}" >> "$M/$1"; git -C "$M" commit -qam "$1"; }
refresh() { flock "$TOOLS/lock" bash "$M/scripts/hooks/lib/tool-source.sh" refresh "$M" "$(tip)" > "$TMP/refresh" 2>&1; }
side() { refresh; flock "$TOOLS/side/lock" bash "$M/scripts/hooks/lib/tool-source.sh" side "$M" > "$TMP/side" 2>&1; }
at() { cat "$TOOLS/side/$1/commit" 2>/dev/null; }

# 1. develop's refresh, then the two: the refresh ends, its lock free, while they still compile
mkdir -p "$TOOLS"; echo "$M" > "$TOOLS/on"; : > "$HOLDS"; refresh
is "the refresh ended with the three kept" "$(tip)" "$(cat "$TOOLS/good/commit")"
for _ in $(seq 200); do grep -q embed "$CALLS" && break; sleep 0.05; done
is "the search program compiles, after the three every hook needs" "tool l7r-embed" "$(tail -n 1 "$CALLS")"
is "...and holds the refresh's lock back from nobody" free "$(flock -n "$TOOLS/lock" echo free)"
is "...nor a call of the gate" "karo-gate tool1 x" "$(gate "$L" x)"
: > "$GO"; sleep 0.1; settle; rm -f "$HOLDS" "$GO"
is "each of the two built once and kept, of develop's commit" "$(tip) $(tip)" "$(at l7r-embed) $(at l7r-browser)"
is "...by the build that makes them fast" 2 "$(grep -cxE 'tool [a-z0-9]+-(embed|browser)' "$CALLS")"; built > /dev/null

# 2. every tree runs that build and compiles none: the coordinator's clone, a light one, promotion's check tree, a builder's
for t in "$M" "$L" "$K" "$B"; do is "${t##*/} runs the kept ones" "l7r-embed tool1 find x,l7r-browser tool1 crop y" "$(gate "$t" embed find x),$(gate "$t" browser crop y)"; done
is "print-fresh names the kept one" "$TOOLS/side/l7r-embed/l7r-embed" "$(KARO_GATE_PRINT_FRESH=1 gate "$B" embed)"
settle; is "nothing compiled" "" "$(built)"

# 3. only where their own sources moved
move rust/gate/src/main.rs; refresh; sleep 0.3; settle
is "the gate's sources moved: the refresh alone compiles" "tool karo-gate" "$(built)"
pkg karo_new 0.1.0 >> "$M/rust/Cargo.lock"; git -C "$M" commit -qam lock; side; is "another crate's line in the lockfile: neither of the two" "" "$(built | tr , '\n' | grep -E 'embed|browser')"
is "...and it is not asked again: kept as this commit's" "$(tip)" "$(at l7r-embed)"
move rust/embed/src/main.rs '// said'; side; is "a comment: none of the two" "" "$(built | tr , '\n' | grep -E 'embed|browser')"
move rust/embed/src/main.rs; side
is "the search program's own sources moved: it alone compiles, once" "tool l7r-embed" "$(built | tr , '\n' | grep -E 'embed|browser')"
is "...and every tree runs the new one" "l7r-embed tool2 x,l7r-browser tool1 x" "$(gate "$L" embed x),$(gate "$L" browser x)"
settle; is "...none compiled for it" "" "$(built)"

# 4. a build that fails leaves the last kept one, says so once, and is not tried again within the hour
move rust/browser/src/main.rs; echo browser > "$BREAKS"; side; built > /dev/null
is "the last kept browser goes on" "l7r-browser tool1 x" "$(gate "$L" browser x)"
settle; built > /dev/null; gate "$L" browser x > /dev/null; settle; is "not tried again at each call" "" "$(built)"
is "...the line said" 1 "$(grep -c "l7r-browser of develop's .* the last kept one goes on" "$TOOLS/side/build.log" "$TMP/side" | awk -F: '$2 > 0 { n = 1 } END { print n + 0 }')"
rm -f "$BREAKS"; touch -d '2 hours ago' "$TOOLS/side/failed.l7r-browser"; gate "$L" browser x > /dev/null; sleep 0.3; settle
is "an hour on, a call starts it again" "l7r-browser tool2 x,no" "$(gate "$L" browser x),$([ -e "$TOOLS/side/failed.l7r-browser" ] && echo yes || echo no)"

# 5. a builder's tree whose own work is on the program builds its own, the cheap way; the other program is the kept one still
git -C "$B" checkout -q --detach develop; built > /dev/null; echo 'fn c() {}' >> "$B/rust/embed/src/main.rs"
is "its own edit: the cheap build, none for anybody else" "l7r-embed debug3 x,debug l7r-embed,l7r-browser tool2 x" "$(gate "$B" embed x),$(built),$(gate "$B" browser x)"
git -C "$B" commit -qam own; is "its commit, on neither branch" "l7r-embed debug3 x" "$(gate "$B" embed x)"

# 6. none kept: a call waits for the build and runs it; where that fails it is refused, and no tree compiles one
settle; rm -rf "$TOOLS/side" "$TOOLS/store"; built > /dev/null
is "none kept: waited for" "l7r-embed tool2 x" "$(gate "$L" embed x)"
settle; rm -rf "$TOOLS/side" "$TOOLS/store"; move rust/gate/src/main.rs; exec 8> "$TOOLS/lock"; flock 8; built > /dev/null
is "none kept and the refresh still at work: not waited for" "l7r-embed tool2 x,$(tip)" "$(timeout 30 "$L/scripts/gates/karo-gate.sh" embed x 2> "$TMP/err" < /dev/null 8>&-),$(at l7r-embed)"
exec 8>&-; settle; refresh
settle; rm -rf "$TOOLS/side" "$TOOLS/store"; echo browser > "$HOLDS"
is "the search program kept, the browser's still compiling: not waited for" "l7r-embed tool2 x" "$(timeout 30 "$L/scripts/gates/karo-gate.sh" embed x 2> "$TMP/err" < /dev/null)"
: > "$GO"; settle; rm -f "$HOLDS" "$GO"
settle; rm -rf "$TOOLS/side" "$TOOLS/store"; echo embed > "$BREAKS"; built > /dev/null
gate "$L" embed x > /dev/null; is "it fails: refused, saying where" "1 1" "$? $(grep -c "$TOOLS/side/l7r-embed/l7r-embed, and none is there" "$TMP/err")"

# 7. its Phase line names what cargo compiled, as the refresh's does (499 T62; test-karo-gate.5.sh)
printf '#!/usr/bin/env bash\nwhile [ $# -gt 1 ]; do [ "$1" = --cargo-json ] && cat "$2" >> "%s/said"; shift; done\n' "$TMP" > "$TMP/phase-gate"; chmod +x "$TMP/phase-gate"
settle; rm -f "$BREAKS" "$TOOLS"/failed "$TOOLS"/side/failed.*
move rust/embed/src/main.rs; SAYS=1 KARO_TOOL_PHASE_GATE="$TMP/phase-gate" side; settle
is "its Phase line names what cargo compiled" "compiled l7r-embed:embed" "$(grep embed "$TMP/said")"
is "...and the file is gone after" "" "$(ls "$TOOLS/side/target" | grep cargo.json)"
# 7b. a program that the project's list starts by `project <folder>` (F532.T24) is kept beside the two, built anew where the crates it is
# built on moved; a builder's tree builds one that develop does not hold yet, or that its own work is on, and none for an edit of those crates.
# Catches a listed program that no refresh builds, which every hook that asks for it would then skip for good
settle; built > /dev/null; git -C "$B" checkout -q --detach develop
mkdir -p "$B/rust/shop/two_words/src" "$B/.settings/project"; echo 'fn a() {}' > "$B/rust/shop/two_words/src/main.rs"
printf '[package]\nname = "karo_shop_two_words"\n[dependencies]\nkaro_gate = { path = "../../gate" }\n' > "$B/rust/shop/two_words/Cargo.toml"; pkg karo_shop_two_words 0.1.0 >> "$B/rust/Cargo.lock"
echo 'owed = "scripts/gates/karo-gate.sh project rust/shop/two_words reviews owed"' > "$B/.settings/project/reviews.toml"
is "not on develop yet: the builder's tree builds its own" "karo-shop-two-words debug1 reviews x,debug karo-shop-two-words" "$(gate "$B" project rust/shop/two_words reviews x),$(built)"
git -C "$B" add -A; git -C "$B" commit -qm shop; git -C "$M" merge -q --ff-only "$(git -C "$B" rev-parse HEAD)"; side
is "on develop: built with the others and kept" "tool karo-shop-two-words,$(tip)" "$(built | tr , '\n' | grep shop),$(at karo-shop-two-words)"
for t in "$M" "$L" "$K" "$B"; do is "${t##*/} runs the kept one" "karo-shop-two-words tool1 reviews x" "$(gate "$t" project rust/shop/two_words reviews x)"; done
is "a hook's ask too" "karo-shop-two-words tool1 x" "$(KARO_GATE_HOOK=1 gate "$L" project rust/shop/two_words x)"
settle; built > /dev/null; echo 'fn z() {}' >> "$B/rust/gate/src/main.rs"
is "a builder's edit of a crate it is built on: none built" "karo-shop-two-words tool1 x," "$(gate "$B" project rust/shop/two_words x),$(built)"
git -C "$B" checkout -q -- rust/gate; move rust/gate/src/main.rs; side
is "...that edit on develop: built anew, the two others not" "tool karo-shop-two-words" "$(built | tr , '\n' | grep -E 'embed|browser|shop')"
# Catches a verb new on develop, asked of the kept build of before it while the new one is owed, which answers it with its usage, read as
# the project's refusal (F532.T86); the gate is refreshed, and the list moved, before the programs kept beside it are built
# Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
settle; move rust/shop/two_words/src/main.rs 'fn v() { "boxes" }'; KARO_TOOLS_NO_SIDE=1 refresh
is "a verb the kept one lacks: the build that has it is waited for" "karo-shop-two-words tool2 reviews boxes" "$(gate "$M" project rust/shop/two_words reviews boxes)"
is "...and it is the kept one" "$(tip)" "$(at karo-shop-two-words)"
for f in "" shop rust/shop ../x/y rust/shop/two_words/src; do gate "$L" project $f > /dev/null; is "no package's folder [$f]: refused" "2 1" "$? $(grep -c 'usage: project rust/<folder>/<package>' "$TMP/err")"; done
settle; rm -rf "$TOOLS/side/karo-shop-two-words"*; echo shop > "$BREAKS"; KARO_GATE_HOOK=1 gate "$L" project rust/shop/two_words x > /dev/null
is "none kept: a hook's ask is skipped, as with any tool not built" 75 "$?"
settle; rm -f "$BREAKS" "$TOOLS"/side/failed.*; built > /dev/null
# 8. it ends by having what later builds replaced removed from its own target, as the refresh does (S1826)
# Asserts DISK_SWEPT_BY_AGE.tools_replaced
is "its own target is swept last" 1 "$(tail -n 1 "$TMP/side" | grep -c -- "^karo-guard .* --scratch-sweep replaced $TOOLS/side/target$")"
settle; [ "$FAILED" -eq 0 ] && echo "$(basename "$0"): all passed"
exit "$FAILED"
