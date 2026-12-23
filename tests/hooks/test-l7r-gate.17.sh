#!/usr/bin/env bash
# test-l7r-gate.17.sh - A SHELL SUITE WAITS FOR NO COMPILE OF THE TOOLS (516; scripts/hooks/lib/suite-build.sh): develop's build is kept,
# staging is one Rust commit past it, and a fake suite in a tree standing there calls the real launchers; a fake cargo logs each build.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
for v in $(compgen -e | grep '^L7R_'); do unset "$v"; done
M="$TMP/main" B="$TMP/main/.worktrees/b1" K="$TMP/main/.worktrees/check" TOOLS="$TMP/tools"
mkdir -p "$M/scripts/gates" "$M/scripts/hooks" "$M/tests/hooks" "$M/docs/settings" "$M/.cargo" "$M"/rust/{gate,guard,mode_a}/src "$TMP/home"
cp "$ROOT/scripts/gates/l7r-gate.sh" "$M/scripts/gates/"; cp -r "$ROOT/scripts/hooks/lib" "$ROOT/scripts/hooks/l7r-guard.sh" "$M/scripts/hooks/"
echo 'fn a() {}' | tee "$M"/rust/{gate,guard}/src/lib.rs > /dev/null; : > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; : > "$M/.cargo/config.toml"
printf 'T=${BASH_SOURCE[0]%%/tests/hooks/*}\n"$T/scripts/gates/l7r-gate.sh" x; "$T/scripts/gates/l7r-gate.sh" mode-a z; "$T/scripts/hooks/l7r-guard.sh" w < /dev/null\n' > "$M/tests/hooks/test-fake.sh"
printf '{\n  "hand-in-base": {\n    "state": "staged"\n  }\n}\n' > "$M/docs/settings/switches.json"  # the tools on, or the launcher's look turns them off
git init -q -b main "$M"; git -C "$M" add -A; git -C "$M" commit -qm base; git -C "$M" branch develop; good=$(git -C "$M" rev-parse HEAD)
git -C "$M" worktree add -q --detach "$B"; echo 'fn b() {}' | tee -a "$B"/rust/{gate,guard}/src/lib.rs > /dev/null; git -C "$B" commit -qam other
git -C "$M" branch staging "$(git -C "$B" rev-parse HEAD)"; git -C "$M" worktree add -q --detach "$K" staging
mkdir -p "$TOOLS/good.$good" "$TOOLS/staging"; ln -s "good.$good" "$TOOLS/good"; echo "$good" > "$TOOLS/good.$good/commit"
printf '%s\nfailed\n' "$(git -C "$M" rev-parse staging)" > "$TOOLS/staging/at"  # no look at staging owed
echo "$M" | tee "$TOOLS/on" "$TOOLS/good.$good/clone" > /dev/null
for b in l7r-gate l7r-guard l7r-rust; do printf '#!/usr/bin/env bash\necho "kept %s $*"\n' "$b" > "$TOOLS/good.$good/$b"; chmod +x "$TOOLS/good.$good/$b"; done
mkdir -p "$TOOLS/store/l7r-mode-a.k"; sed s/l7r-gate/l7r-mode-a/ "$TOOLS/good.$good/l7r-gate" > "$TOOLS/store/l7r-mode-a.k/l7r-mode-a"; chmod +x "$TOOLS/store/l7r-mode-a.k/l7r-mode-a"
printf '#!/usr/bin/env bash\necho "$*" | grep -o "l7r_[a-z]*" | tail -n 1 >> "%s"\nexit 1\n' "$TMP/built" > "$TMP/cargo"; chmod +x "$TMP/cargo"
export HOME="$TMP/home" L7R_TOOLS_DIR="$TOOLS" L7R_TOOLS_WAIT_SECS=1 L7R_TOOLS_CARGO="$TMP/cargo" L7R_GATE_TARGET="$TMP/target" L7R_GUARD_TARGET="$TMP/target" L7R_GATE_CARGO="$TMP/cargo" L7R_GUARD_CARGO="$TMP/cargo" L7R_BUILD_SLOT_DIR="$TMP/slots"
# suite <tree> [<VAR=value>...]: what the fake suite ran, then what was built, then whether other code was told. This suite would be the
# outermost one, so the fake one starts off it (`setsid -f`); `kept` lets its fixture's seams through, which a real suite's call never has
suite() {
  local t=$1; shift; rm -rf "$TMP/out" "$TMP/done" "$TMP/target" "$TMP/built" "$TMP/other"
  env L7R_SUITE_BUILD=kept L7R_SUITE_OTHER="$TMP/other" "$@" setsid -f bash -c 'bash "$1/tests/hooks/test-fake.sh" > "$2/out" 2>&1; : > "$2/done"' - "$t" "$TMP" < /dev/null
  for _ in $(seq 600); do [ ! -e "$TMP/done" ] || break; sleep 0.1; done
  echo "$(grep '^kept' "$TMP/out" | paste -sd, -)|$(sort -u "$TMP/built" 2>/dev/null | paste -sd, -)|$([ -e "$TMP/other" ] && echo other)"
}
ran='kept l7r-gate x,kept l7r-mode-a z,kept l7r-guard w'
is "staging's newer Rust, not built: the kept programs, no cargo, and the runner told to stamp nothing" "$ran||other" "$(suite "$B")"
is "L7R_SUITE_BUILD=own, the whole hooks-test's: the tree's own of each" "|l7r_gate,l7r_guard,l7r_mode|" "$(suite "$B" L7R_SUITE_BUILD=own)"
is "a fixture's seams and no word: its own build" "|l7r_gate,l7r_guard,l7r_mode|" "$(suite "$B" L7R_SUITE_BUILD=)"
is "the correctness tier's tree: what it promotes is built" "|l7r_gate,l7r_guard,l7r_mode|" "$(suite "$K")"
echo 'fn c() {}' >> "$B/rust/gate/src/lib.rs"
is "an uncommitted edit of the gate: the gate built, the others kept" "kept l7r-mode-a z,kept l7r-guard w|l7r_gate|other" "$(suite "$B")"
git -C "$B" commit -qam own; is "its commit, on neither branch: built" "kept l7r-mode-a z,kept l7r-guard w|l7r_gate|other" "$(suite "$B")"
git -C "$B" checkout -q --detach develop; is "a kept build of the tree's own code: the engine alone is other code" "$ran||other" "$(suite "$B")"
git -C "$B" checkout -q --detach staging; rm -rf "$TMP/target" "$TMP/built"
is "L7R_GATE_STALE_OK with no binary, under no suite: a kept build" "kept l7r-gate x," "$(L7R_GATE_STALE_OK=1 "$B/scripts/gates/l7r-gate.sh" x 2>&1),$(cat "$TMP/built" 2>/dev/null)"
[ "$FAILED" -eq 0 ] && echo "$(basename "$0"): all passed"
exit "$FAILED"
