#!/usr/bin/env bash
# test-karo-gate.23.sh - WHAT THE SHARED TOOLS' BUILD WRITES, AND WHERE (S2854; scripts/hooks/lib/tool-refresh.sh): a move of develop that
# changes no tool source runs no cargo and copies no file, a new kept build is linked from the store, a program's own file with a test's name
# is in the key, and the targets stand on the external drive while it is there. A fake cargo logs each build; the drive is a folder.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^RUST|^MAKE|^MFLAGS$'); do unset "$v"; done
M="$TMP/main" TOOLS="$TMP/tools" H="$TMP/home" OUT="$TMP/ext"; LIB="$M/scripts/hooks/lib/tool-source.sh"
mkdir -p "$M/scripts/hooks" "$M/scripts/container" "$M/.settings" "$M/.cargo" "$M"/rust/{gate,gate/crates/rustc,guard,shop/two_words}/src "$H/.rustup/update-hashes" "$OUT" "$TOOLS"
echo 1.87 > "$H/.rustup/settings.toml"; echo h > "$H/.rustup/update-hashes/x"
cp -r "$ROOT/scripts/hooks/lib" "$M/scripts/hooks/"
for c in gate gate/crates/rustc guard shop/two_words; do echo 'fn a() {}' > "$M/rust/$c/src/main.rs"; printf '[package]\nname = "x"\n' > "$M/rust/$c/Cargo.toml"; done
: > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; : > "$M/.cargo/config.toml"; echo pin > "$M/scripts/container/sccache.pin"
mkdir "$M/.settings/project"; echo 'run = "project rust/shop/two_words"' > "$M/.settings/project/x.toml"  # a project's own program, kept under `side/`
echo word > "$M/NOTE"
git init -q -b develop "$M"
setting() { printf '{\n  "builds-outside": {\n    "default": "%s"\n  },\n  "builds-outside-at": {\n    "default": "%s"\n  }\n}\n' "$1" "$OUT" > "$M/.settings/knobs.json"; }
commit() { git -C "$M" add -A; git -C "$M" commit -qm "${1:-c}"; }
setting "b1 b2"; commit
cat > "$TMP/cargo" <<'EOS'
#!/usr/bin/env bash
tree="$*"; tree=${tree#*--manifest-path }; tree=${tree%%/rust/Cargo.toml*}; bins=
for w in karo_guard:karo-guard:guard karo_gate:karo-gate:gate karo_gate_rustc:karo-rust:gate/crates/rustc karo_shop_two_words:karo-shop-two-words:shop/two_words; do
  case "$* " in *"-p ${w%%:*} "*) bins+=" ${w#*:}" ;; esac
done
echo "ran$(for b in $bins; do printf ' %s' "${b%%:*}"; done) in $(readlink -f "$CARGO_TARGET_DIR")" >> "$CALLS"
# the drive pulled out under the build: its folder and its marker are gone, and the compile fails
[ ! -e "$PULL" ] || { rm -rf "$PULL" "$OUT_AT/l7r-tools" "$OUT_AT/.karo-drive-present"; echo "error: Input/output error" >&2; exit 101; }
mkdir -p "$CARGO_TARGET_DIR/tool"; cd "$CARGO_TARGET_DIR/tool" || exit 1
for b in $bins; do
  n=${b%%:*} s=$tree/rust/${b#*:}/src
  printf '#!/usr/bin/env bash\n[ $# -gt 0 ] || { echo "usage: %s <cmd>" >&2; exit 2; }\n# %s\n' "$n" "$(cat "$s"/*.rs | cksum)" > "$n.new"; chmod +x "$n.new"; mv "$n.new" "$n"
  echo "$PWD/$n: $(ls "$s"/*.rs | paste -sd' ')" > "$n.d"
done
EOS
chmod +x "$TMP/cargo"
export HOME="$H" CALLS="$TMP/calls" PULL="$TMP/pull" OUT_AT="$OUT" KARO_TOOLS_HOME="$H" KARO_TOOLS_DIR="$TOOLS" KARO_TOOLS_CARGO="$TMP/cargo" KARO_TOOL_PHASE_GATE=/bin/true
echo "$M" > "$TOOLS/on"; : > "$CALLS"
tip() { git -C "$M" rev-parse develop; }
refresh() { KARO_TOOLS_NO_SIDE=1 bash "$LIB" refresh "$M" "$(tip)" > "$TMP/refresh" 2>&1; }
side() { bash "$LIB" side "$M" > "$TMP/side" 2>&1; }
ran() { sed "s|$TMP/||" "$CALLS" | paste -sd, -; : > "$CALLS"; }
inode() { stat -c %i "$1"; }
one() { [ "$(inode "$1")" = "$(inode "$2")" ] && echo one || echo two; }
code() { echo "fn $1() {}" >> "$M/rust/gate/src/main.rs"; commit "$1"; }

# 1. a kept build's programs are the store's own files, linked: a copy wrote them once more
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.kept_build_linked.
refresh
is "with no drive: built in the plain folder" "ran karo-guard karo-gate karo-rust in tools/target" "$(ran)"
is "the kept gate is the store's own file" one "$(one "$TOOLS/good/karo-gate" "$(ls "$TOOLS"/store/karo-gate.*/karo-gate)")"
is "...and not cargo's, which a later build may write to" two "$(one "$TOOLS/good/karo-gate" "$TOOLS/target/tool/karo-gate")"

# 2. a move that changes no tool source: the build taken over, by links
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.kept_build_linked.
was=$TOOLS/good.$(tip); echo more > "$M/NOTE"; commit note; refresh
is "a note moved: no cargo, and the build is the new tip's" " $(tip)" "$(ran) $(cat "$TOOLS/good/commit")"
is "its gate is linked" one "$(one "$TOOLS/good/karo-gate" "$was/karo-gate")"
is "the build before keeps its own commit" "${was##*good.}" "$(cat "$was/commit")"
# scripts, where a build keeps them: linked where none moved, laid anew where one did or where the last are an older build's
shell() ( . "$LIB"; mkdir -p "$TMP/to"; tools_shell_linked "$M" "$1" "$(tip)" "$TMP/to" && one "$TMP/to/scripts/x" "$TOOLS/good.$1/scripts/x" || echo "anew $(ls "$TMP/to")"; rm -rf "$TMP/to" )
now=$(tip); mkdir -p "$TOOLS/good.$now/scripts"; echo x > "$TOOLS/good.$now/scripts/x"
is "none kept there: laid anew" "anew " "$(shell "$now")"
echo "$M" > "$TOOLS/good.$now/main-checkout"; echo again > "$M/NOTE"; commit note
is "no script moved: linked" one "$(shell "$now")"
: > "$TOOLS/good.$now/shell-of"; is "an older build's scripts stand there: laid anew" "anew " "$(shell "$now")"; rm "$TOOLS/good.$now/shell-of"
mkdir -p "$M/scripts/gates"; echo y > "$M/scripts/gates/y.sh"; commit script; is "a script moved: laid anew" "anew " "$(shell "$now")"
rm -r "$TOOLS/good.$now/scripts" "$TOOLS/good.$now/main-checkout"

# 3. a program's module named as a test file is: in the key, so its build is kept; one under `#[cfg(test)]` is not
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.one_build_serves_all.
printf 'mod git_tests;\n#[cfg(test)]\nmod own_tests;\n' >> "$M/rust/gate/src/main.rs"; echo 'fn g() {}' > "$M/rust/gate/src/git_tests.rs"; commit named
keyed() { bash -c '. "$1/scripts/hooks/lib/tool-store.sh"; tool_store_list "$1" karo-gate; grep _tests <<< "$STORE_LIST"' _ "$M" | paste -sd' '; }
refresh; is "the build of it is kept" "karo-gate built" "$(grep karo-gate "$TOOLS/store/asks.log" | tail -n 1 | cut -f3,5 | tr '\t' ' ')"
echo 'fn o() {}' > "$M/rust/gate/src/own_tests.rs"; is "the test file is not in the key" rust/gate/src/git_tests.rs "$(keyed)"
rm "$M/rust/gate/src/own_tests.rs"; ran > /dev/null

# 4. the drive there: the targets stand on it, empty at first, and every kept program stays on the laptop
# Asserts BUILD_CACHE_OUTLIVES_CONTAINER.tool_targets_outside.
: > "$OUT/.karo-drive-present"; code b; : > "$TOOLS/target/old"; refresh
is "the refresh builds on the drive" "ran karo-gate in ext/l7r-tools/target" "$(ran)"
is "nothing of the old folder is left, there or here" "" "$(ls -d "$TOOLS/target/old" "$TOOLS/target.old" "$OUT"/.karo-drive-tried* 2>/dev/null)"
is "the kept build is no link to the drive" "$TOOLS/good.$(tip)/karo-gate" "$(readlink -f "$TOOLS/good/karo-gate")"
: > "$OUT/l7r-tools/target/mark"; code c; refresh; is "the next build uses the same folder" yes "$([ -e "$OUT/l7r-tools/target/mark" ] && echo yes)"
ran > /dev/null; side; is "a project program's target is there too" "ran karo-shop-two-words in ext/l7r-tools/side/target" "$(ran)"
is "...and it is linked from the store" one "$(one "$TOOLS/side/karo-shop-two-words/karo-shop-two-words" "$(ls "$TOOLS"/store/karo-shop-two-words.*/karo-shop-two-words)")"

# 5. the drive pulled out: the kept tools answer, the next build goes on in a plain folder, and so does one it is lost under
# Asserts BUILD_CACHE_OUTLIVES_CONTAINER.tool_targets_outside.
mv "$OUT" "$OUT.away"; mkdir "$OUT"
is "the kept gate runs" "usage: karo-gate <cmd>" "$("$TOOLS/good/karo-gate" 2>&1)"
code d; refresh; is "away between two builds: built on the laptop" "ran karo-gate in tools/target $(tip)" "$(ran) $(cat "$TOOLS/good/commit")"
: > "$OUT/.karo-drive-present"; code e; refresh; is "back again: on the drive" "ran karo-gate in ext/l7r-tools/target" "$(ran)"
: > "$PULL"; code f; refresh
is "lost under the build: built again on the laptop, develop not failed" "ran karo-gate in ext/l7r-tools/target,ran karo-gate in tools/target $(tip) no" \
  "$(ran) $(cat "$TOOLS/good/commit") $([ -e "$TOOLS/failed" ] && echo failed || echo no)"
: > "$OUT/.karo-drive-present"; rm -rf "$TOOLS/side/target"; echo 'fn s() {}' >> "$M/rust/shop/two_words/src/main.rs"; commit s; : > "$PULL"; side
is "...the project program's too" "ran karo-shop-two-words in ext/l7r-tools/side/target,ran karo-shop-two-words in tools/side/target $(tip)" "$(ran) $(cat "$TOOLS/side/karo-shop-two-words/commit")"

# 6. the setting at `none`: back on the laptop, with the drive still there
# Asserts BUILD_CACHE_OUTLIVES_CONTAINER.tool_targets_outside.
: > "$OUT/.karo-drive-present"; code g; refresh; is "(on the drive)" "ran karo-gate in ext/l7r-tools/target" "$(ran)"
setting none; code h; refresh; is "none: on the laptop" "ran karo-gate in tools/target" "$(ran)"
ln -s "$TMP/far" "$TMP/link"; mkdir "$TMP/far"; rm -rf "$TOOLS/target"; mv -T "$TMP/link" "$TOOLS/target"; code i; refresh
is "a link somebody else made stays" "ran karo-gate in far" "$(ran)"
exit "$FAILED"
