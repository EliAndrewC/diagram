#!/usr/bin/env bash
# test-karo-gate.22.sh - A BUILDER'S COPY OR BUILD KEEPS OFF /tmp (S2817): the launcher over a fake cargo, in copies named as a task's scratch is.
# Asserts WHO_MAY_WRITE_WHERE.builder_confined.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); OWN=/tmp/999-t$$-copy
CACHE=$(getent passwd "$UID" | cut -d: -f6)/.cache/l7r-cargo-target; IN=999-t$$-kept
trap 'rm -rf "$TMP" "$OWN"; rm -f "$CACHE/$IN" "$CACHE/$IN-wt"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
has() { case "$3" in *"$2"*) printf 'ok    %s\n' "$1" ;; *) printf 'FAIL  %s\n      wanted [%s] in\n      [%s]\n' "$1" "$2" "$3"; FAILED=1 ;; esac; }
for v in $(compgen -e | grep -E '^KARO_|^CARGO_|^RUST|^MAKE|^MFLAGS$'); do unset "$v"; done
printf '#!/usr/bin/env bash\nexit 1\n' > "$TMP/cargo"; chmod +x "$TMP/cargo"
export KARO_TOOLS_HOME="$TMP/home" KARO_GATE_CARGO="$TMP/cargo" KARO_TOOL_PHASE_GATE=/bin/true; mkdir -p "$TMP/home" "$TMP/ext"
copy() {
  mkdir -p "$1/scripts/gates" "$1/scripts/hooks" "$1/.settings" "$1/rust/gate"
  cp "$ROOT/scripts/gates/karo-gate.sh" "$1/scripts/gates/"; cp -r "$ROOT/scripts/hooks/lib" "$1/scripts/hooks/"
  printf '{\n  "builds-outside-at": {\n    "takes": "folder",\n    "default": "%s"\n  }\n}\n' "$TMP/ext" > "$1/.settings/knobs.json"
}
ask() { local at=$1; shift; OUT=$(env "$@" "$at/scripts/gates/karo-gate.sh" x 2>&1 < /dev/null); }
# the repository's own list still has the row in the form the launcher reads
is "the setting reads from the real list" 1 "$(tr -d '\n' < "$ROOT/.settings/knobs.json" | grep -cE '"builds-outside-at":[^}]*"default": *"/')"

# 1. a copy in /tmp: refused naming the drive's folder while its marker is there, else the repository's own
git init -q "$TMP/main"; copy "$OWN"; git init -q "$OWN"; mkdir -p "$OWN/.git/objects/info"
echo "$TMP/main/.git/objects" > "$OWN/.git/objects/info/alternates"
ask "$OWN"; has "no drive: the repository's folder" "make it as $TMP/main/.git/karo-tmp-kept/builders/${OWN#/tmp/} " "$OUT"
touch "$TMP/ext/.karo-drive-present"
ask "$OWN"; is "a copy in /tmp is refused" 1 $?; has "...naming the drive's folder" "make it as $TMP/ext/scratch/${OWN#/tmp/} " "$OUT"
ask "$OWN" KARO_GATE_HOOK=1; case $OUT in *"in /tmp"*) said=1 ;; *) said=0 ;; esac; is "a hook's query is not refused so" 0 "$said"

# 2. a target folder in /tmp, of a tree that stands elsewhere; a fixture's place passes
copy "$TMP/tree"
for v in CARGO_TARGET_DIR KARO_GATE_TARGET; do
  ask "$TMP/tree" "$v=/tmp/532-t92-target"; has "$v in /tmp is refused" "make it as $TMP/ext/scratch/532-t92-target " "$OUT"
done
ask "$TMP/tree" KARO_GATE_TARGET="$TMP/t"; case $OUT in *"in /tmp"*) said=1 ;; *) said=0 ;; esac; is "a fixture's target passes" 0 "$said"

# 3. a copy in the large scratch, and a worktree inside it, build in the same scratch under the copy's name
for at in "$IN" "$IN/.worktrees/$IN-wt"; do
  copy "$TMP/ext/scratch/$at"; ask "$TMP/ext/scratch/$at"
  is "${at##*/} builds beside the copy" "$TMP/ext/scratch/$IN-target/${at##*/}-build" "$(readlink "$CACHE/${at##*/}")"
done
rm -f "$CACHE/$IN" "$CACHE/$IN-wt"; K="$TMP/main/.git/karo-tmp-kept/builders/$IN"; copy "$K"; ask "$K"
is "the same in the repository's own folder" "$K-target/$IN-build" "$(readlink "$CACHE/$IN")"
[ "$FAILED" = 0 ] && echo "test-karo-gate.22: all passed"
exit "$FAILED"
