#!/usr/bin/env bash
# test-karo-gate.14.sh - the fourteenth shard of karo-gate.sh's suite: ONE PROGRAM PER AREA (499 T38; the split 499 T31 measured,
# scripts/gates/karo-gate.sh's `gate_program`). A verb is handed to its area's program, built from that area's crates alone, so an edit
# of one area's crate rebuilds that area's program and no other; the lane's verbs are its own program's; a verb no area takes, and
# hooks-test's fresh karo-gate, stay karo-gate's.
# Over a fake cargo that writes each binary with its `.d` as cargo does, as shard 13's.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^RUST|^MAKE|^MFLAGS$'); do unset "$v"; done
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t

cd "$TMP" || exit 1
A="$TMP/a"; mkdir -p "$A/scripts/gates" "$A/scripts/hooks" "$A/.cargo"
cp "$ROOT/scripts/gates/karo-gate.sh" "$A/scripts/gates/"; cp -r "$ROOT/scripts/hooks/lib" "$A/scripts/hooks/"
mkdir -p "$A/rust/gate/src" "$A/rust/guard/src"; : > "$A/rust/Cargo.lock"; : > "$A/.cargo/config.toml"; echo '[workspace]' > "$A/rust/Cargo.toml"
echo gate > "$A/rust/gate/src/main.rs"; echo guard > "$A/rust/guard/src/lib.rs"; : > "$A/rust/guard/Cargo.toml"
# three areas' crates and their programs, as the gate's: each program names its own crate by path, and the binary names both
for c in checks measure lane; do
  mkdir -p "$A/rust/gate/crates/$c/src" "$A/rust/gate/programs/$c/src"
  echo "$c" > "$A/rust/gate/crates/$c/src/lib.rs"; printf '[package]\nname = "karo_gate_%s"\n' "$c" > "$A/rust/gate/crates/$c/Cargo.toml"
  echo "$c" > "$A/rust/gate/programs/$c/src/main.rs"
  printf '[package]\nname = "karo_gate_program_%s"\n[dependencies]\nkaro_gate_%s = { path = "../../crates/%s" }\n' "$c" "$c" "$c" > "$A/rust/gate/programs/$c/Cargo.toml"
done
printf '[package]\nname = "karo_gate"\n[dependencies]\na = { path = "programs/checks" }\nb = { path = "programs/measure" }\nc = { path = "programs/lane" }\n' > "$A/rust/gate/Cargo.toml"
git init -q "$A" && git -C "$A" add -A && git -C "$A" commit -qm base
H="$TMP/home"; mkdir -p "$H/.rustup/update-hashes"; echo 1.87 > "$H/.rustup/settings.toml"; echo h > "$H/.rustup/update-hashes/x"
# the fake cargo: the binary its package names, its `.d` listing the sources it was built from
cat > "$TMP/cargo" <<'EOS'
#!/usr/bin/env bash
tree="$*"; tree=${tree#*--manifest-path }; tree=${tree%%/rust/Cargo.toml*}; bins=
case "$* " in
  *"-p karo_gate "*) bins="karo-gate:gate/src/main.rs:gate/crates/checks/src/lib.rs:gate/crates/measure/src/lib.rs" ;;
  *"--bin karo-gate-checks "*) bins="karo-gate-checks:gate/programs/checks/src/main.rs:gate/crates/checks/src/lib.rs" ;;
  *"--bin karo-gate-lane "*) bins="karo-gate-lane:gate/programs/lane/src/main.rs:gate/crates/lane/src/lib.rs" ;;
  *"--bin karo-gate-measure "*) bins="karo-gate-measure:gate/programs/measure/src/main.rs:gate/crates/measure/src/lib.rs" ;;
esac
[ -n "$bins" ] || exit 101
n=${bins%%:*}; echo "$n" >> "$CALLS"
mkdir -p "$CARGO_TARGET_DIR/tool"; cd "$CARGO_TARGET_DIR/tool" || exit 1
printf '#!/usr/bin/env bash\necho "%s $1"\n' "$n" > "$n"; chmod +x "$n"
srcs=; IFS=: read -ra parts <<< "${bins#*:}"; for p in "${parts[@]}"; do srcs+=" $tree/rust/$p"; done
echo "$PWD/$n:$srcs" > "$n.d"
EOS
chmod +x "$TMP/cargo"
export CALLS="$TMP/calls" KARO_TOOLS_HOME="$H" KARO_TOOLS_DIR="$TMP/tools" KARO_GATE_CARGO="$TMP/cargo" KARO_TOOL_PHASE_GATE=/bin/true
run() { KARO_GATE_TARGET="$TMP/target" "$A/scripts/gates/karo-gate.sh" "$@" 2> "$TMP/err"; }
built() { tr '\n' ',' < "$CALLS" 2>/dev/null; : > "$CALLS"; }

# 1. each verb runs its area's program, built once
is "check: the checks program" "karo-gate-checks check" "$(run check)"
is "measure: the measure program" "karo-gate-measure measure" "$(run measure)"
is "each built once" "karo-gate-checks,karo-gate-measure," "$(built)"
is "fresh: none built again" "karo-gate-checks check,karo-gate-measure measure," "$(run check),$(run measure),$(built)"

# Asserts CRATE_SPLIT_BY_ITS_USERS.program_per_area.
# 2. THE CASE (499 T38): an edit of the checks crate rebuilds the checks program alone; the measure program runs as it was built
sleep 0.05; echo edit >> "$A/rust/gate/crates/checks/src/lib.rs"
is "the other area's program: not built" "karo-gate-measure measure," "$(run measure),$(built)"
is "the edited area's program: built" "karo-gate-checks check,karo-gate-checks," "$(run check),$(built)"

# 3. the lane's verbs, the steps the task and land programs ask among them, are the lane program's (D1 of T38's plan review)
is "lane-step: the lane program" "karo-gate-lane lane-step,karo-gate-lane," "$(run lane-step),$(built)"
is "lane: the lane program, built once" "karo-gate-lane lane," "$(run lane),$(built)"

# 4. a verb no area takes runs karo-gate, and the run's fresh karo-gate (hooks-test's) answers an area's verb itself
is "a verb no area takes: karo-gate" "karo-gate x" "$(run x)"
built > /dev/null
is "the run's fresh karo-gate takes an area's verb" "karo-gate check," "$(KARO_GATE_FRESH_ALL=1 KARO_GATE_FRESH="$TMP/target/tool/karo-gate" run check),$(built)"
# a guard's ask after its first names the tree's own karo-gate fresh (`karo_os::tool`'s GATE_FRESH), which an edit since left stale:
# the area's program answers, never that binary
is "a guard's named karo-gate: the area's program" "karo-gate-checks check," "$(KARO_GATE_FRESH="$TMP/target/tool/karo-gate" run check),$(built)"
# THE LANE'S RUNNER NAMES DEVELOP'S KEPT karo-gate TO EVERY BUILDER IT STARTS (S134): that build answers a plain call, but where the tree is
# to build its own - asked by the setting, or no kept build answers - its area's program is built, not the whole gate
mkdir -p "$TMP/tools/good.1"; ln -s good.1 "$TMP/tools/good"
printf '#!/usr/bin/env bash\necho "kept $1"\n' > "$TMP/tools/good.1/karo-gate"; chmod +x "$TMP/tools/good.1/karo-gate"
is "a kept karo-gate named: it answers" "kept check," "$(KARO_GATE_FRESH="$TMP/tools/good.1/karo-gate" run check),$(built)"
for at in good good.1; do
  sleep 0.05; echo edit >> "$A/rust/gate/crates/checks/src/lib.rs"
  is "...as $at, the tree's own build asked: the area's program" "karo-gate-checks check,karo-gate-checks," \
    "$(KARO_GATE_OWN_BUILD=1 KARO_GATE_FRESH="$TMP/tools/$at/karo-gate" run check),$(built)"
done
is "...asked for a verb no area takes: the tree's own karo-gate" "karo-gate x,karo-gate," "$(KARO_GATE_OWN_BUILD=1 KARO_GATE_FRESH="$TMP/tools/good.1/karo-gate" run x),$(built)"
sleep 0.05; echo edit >> "$A/rust/gate/crates/checks/src/lib.rs"
is "...and no kept build answers: the area's program" "karo-gate-checks check,karo-gate-checks," "$(KARO_GATE_FRESH="$TMP/tools/good/karo-gate" run check),$(built)"
rm -r "$TMP/tools/good" "$TMP/tools/good.1"

# 5. THE STORE KEYS EACH PROGRAM APART (scripts/hooks/lib/tool-store.sh): the builds above were kept, each under its own key, so a
# fresh target at the commit, and a second tree, are served both programs, none built
B="$TMP/b"; git clone -q "$A" "$B"; git -C "$A" checkout -q -- .; rm -rf "$TMP/target"; built > /dev/null
run2() { KARO_GATE_TARGET="$TMP/target-${1##*/}" "$1/scripts/gates/karo-gate.sh" "${@:2}" 2> "$TMP/err"; }
run2 "$A" check > /dev/null; run2 "$A" measure > /dev/null
is "the first tree is served both" "" "$(built)"
is "the second is served both" "karo-gate-checks check,karo-gate-measure measure," "$(run2 "$B" check),$(run2 "$B" measure),$(built)"
is "keyed apart" "3" "$(cut -f3 "$TMP/tools/store/asks.log" | sort -u | grep -c '^karo-gate-')"

# 6. THE CRATES A COMMAND'S KEPT BUILD IS COMPARED BY ARE ALL ITS PROGRAM CALLS (S1819, `tools_crate_of`): `reviews` was compared by its one
# crate, so a tree that edited `review_owed` ran a build without the edit, as the same code. Read from this tree's own programs: an area's
# verb calls every crate its manifest names; a verb of `rest`, which takes the verbs of many crates, those its own arm names
PROGRAMS="$ROOT/rust/gate/programs"
missed() {  # verb crate...: each of the crates that `tools_command_paths` leaves out for the verb
  local v=$1 d; shift
  . "$ROOT/scripts/hooks/lib/tool-source.sh"
  tools_command_paths "$ROOT" karo-gate "$v" || { echo "no paths"; return; }
  # read from no pipe: under `pipefail` a `grep -q` that ends first fails the `printf` before it, now and then
  for d in "$@"; do grep -qxF "$ROOT/rust/gate/crates/$d" <<< "$(printf '%s\n' "${TOOLS_PATHS[@]}")" || printf '%s ' "$d"; done
}
named() { awk '/^\[/ { on = /^\[dependencies/ } on' "$PROGRAMS/$1/Cargo.toml" | sed -n 's|.*path = "\.\./\.\./crates/\([^"]*\)".*|\1|p'; }
for v in reviews:reviews lane:lane lane-step:lane land:land tick:land backup-push:land task-add:task builder-done:task queue:task check:checks measure:measure; do
  is "${v%%:*}: every crate its program calls is compared" "" "$( (missed "${v%%:*}" $(named "${v##*:}")) )"
done
# `<verb> <crate>...` a line, from `pub use <project>_gate_<crate>::{<names>}` and the arms' `"<verb>" => ...<name>::`
arms() {
  awk '/^pub use [a-z0-9]+_gate_/ { c = $3; sub(/^[a-z0-9]+_gate_/, "", c); sub(/[:;].*/, "", c); l = $0
         sub(/^pub use [a-z0-9]+_gate_[a-z_]*(::)?/, "", l); gsub(/[{},;]| as /, " ", l); n = split(l, a, " "); for (i = 1; i <= n; i++) of[a[i]] = c; next }
       /^fn / { on = /^fn arm_/ }
       !on { next }
       /^        "[a-z-]+" =>/ { verb = $1; gsub(/"/, "", verb); verbs[++k] = verb }
       /^        _ =>/ { verb = "" }
       verb != "" { l = $0; while (match(l, /[a-z_]+::/)) { w = substr(l, RSTART, RLENGTH - 2); if (w in of && !((verb, of[w]) in seen)) { seen[verb, of[w]]; got[verb] = got[verb] " " of[w] } l = substr(l, RSTART + RLENGTH) } }
       END { for (i = 1; i <= k; i++) print verbs[i] got[verbs[i]] }' "$PROGRAMS/rest/src/lib.rs"
}
read -r _ first < <(arms | grep '^plan '); is "the arms are read: plan's crates" "plan_procedure checks" "$first"
while read -r verb crates; do
  is "$verb: every crate its arm calls is compared" "" "$( (missed "$verb" $crates) )"
done < <(arms)

[ "$FAILED" = 0 ] && echo "all green" || { echo "RED"; exit 1; }
