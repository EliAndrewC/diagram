#!/usr/bin/env bash
# test-karo-gate.17.sh - A SHELL SUITE WAITS FOR NO COMPILE OF THE TOOLS (516; scripts/hooks/lib/suite-build.sh): develop's build is kept,
# staging is one Rust commit past it, and a fake suite in a tree standing there calls the real launchers; a fake cargo logs each build.
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.suite_waits_no_compile.
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi; }
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
for v in $(compgen -e | grep '^KARO_'); do unset "$v"; done
M="$TMP/main" B="$TMP/main/.worktrees/b1" K="$TMP/main/.worktrees/check" TOOLS="$TMP/tools"
mkdir -p "$M/scripts/gates" "$M/scripts/hooks" "$M/tests/hooks" "$M/.settings" "$M/.cargo" "$M"/rust/{gate,guard,building_maps}/src "$TMP/home"
cp "$ROOT/scripts/gates/karo-gate.sh" "$M/scripts/gates/"; cp -r "$ROOT/scripts/hooks/lib" "$ROOT/scripts/hooks/karo-guard.sh" "$M/scripts/hooks/"
echo 'fn a() {}' | tee "$M"/rust/{gate,guard}/src/lib.rs > /dev/null; : > "$M/rust/Cargo.toml"; : > "$M/rust/Cargo.lock"; : > "$M/.cargo/config.toml"
printf 'T=${BASH_SOURCE[0]%%/tests/hooks/*}\n"$T/scripts/gates/karo-gate.sh" x; "$T/scripts/gates/karo-gate.sh" building-maps z; "$T/scripts/hooks/karo-guard.sh" w < /dev/null\n' > "$M/tests/hooks/test-fake.sh"
git init -q -b main "$M"; git -C "$M" add -A; git -C "$M" commit -qm base; git -C "$M" branch develop; good=$(git -C "$M" rev-parse HEAD)
git -C "$M" worktree add -q --detach "$B"; echo 'fn b() {}' | tee -a "$B"/rust/{gate,guard}/src/lib.rs > /dev/null; git -C "$B" commit -qam other
git -C "$M" branch staging "$(git -C "$B" rev-parse HEAD)"; git -C "$M" worktree add -q --detach "$K" staging
mkdir -p "$TOOLS/good.$good"; ln -s "good.$good" "$TOOLS/good"; echo "$good" > "$TOOLS/good.$good/commit"
echo "$M" | tee "$TOOLS/on" "$TOOLS/good.$good/clone" > /dev/null
for b in karo-gate karo-guard karo-rust; do printf '#!/usr/bin/env bash\necho "kept %s $*"\n' "$b" > "$TOOLS/good.$good/$b"; chmod +x "$TOOLS/good.$good/$b"; done
E=l7r-building-maps; P=${E//-/_}  # the engine's program and its package
ALL=$(printf '%s\n' "$P" karo_gate karo_guard | sort | paste -sd, -)  # in the order `suite` gives them, whatever the tools are called
mkdir -p "$TOOLS/store/$E.k"; sed "s/karo-gate/$E/" "$TOOLS/good.$good/karo-gate" > "$TOOLS/store/$E.k/$E"; chmod +x "$TOOLS/store/$E.k/$E"
printf '#!/usr/bin/env bash\necho "$*" | sed -n "s/.* -p \\([a-z0-9_]*\\).*/\\1/p" >> "%s"\nexit 1\n' "$TMP/built" > "$TMP/cargo"; chmod +x "$TMP/cargo"
export HOME="$TMP/home" KARO_TOOLS_DIR="$TOOLS" KARO_TOOLS_WAIT_SECS=1 KARO_TOOLS_CARGO="$TMP/cargo" KARO_GATE_TARGET="$TMP/target" KARO_GUARD_TARGET="$TMP/target" KARO_GATE_CARGO="$TMP/cargo" KARO_GUARD_CARGO="$TMP/cargo" KARO_BUILD_SLOT_DIR="$TMP/slots"
# suite <tree> [<VAR=value>...]: what the fake suite ran, then what was built, then whether other code was told. This suite would be the
# outermost one, so the fake one starts off it (`setsid -f`); `kept` lets its fixture's seams through, which a real suite's call never has
suite() {
  local t=$1; shift; rm -rf "$TMP/out" "$TMP/done" "$TMP/target" "$TMP/built" "$TMP/other"
  env KARO_SUITE_BUILD=kept KARO_SUITE_OTHER="$TMP/other" "$@" setsid -f bash -c 'bash "$1/tests/hooks/test-fake.sh" > "$2/out" 2>&1; : > "$2/done"' - "$t" "$TMP" < /dev/null
  for _ in $(seq 600); do [ ! -e "$TMP/done" ] || break; sleep 0.1; done
  echo "$(grep '^kept' "$TMP/out" | paste -sd, -)|$(sort -u "$TMP/built" 2>/dev/null | paste -sd, -)|$([ -e "$TMP/other" ] && echo other)"
}
ran='kept karo-gate x,kept l7r-building-maps z,kept karo-guard w'
is "staging's newer Rust, not built: the kept programs, no cargo, and the runner told to stamp nothing" "$ran||other" "$(suite "$B")"
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built.
is "KARO_SUITE_BUILD=own, the whole hooks-test's, neither tool changed: both kept, the engine built" "kept karo-gate x,kept karo-guard w|$P|other" "$(suite "$B" KARO_SUITE_BUILD=own)"
is "...with a reason: the tree's own of each" "|$ALL|" "$(suite "$B" KARO_SUITE_BUILD=own OWN_BUILD_OK="a reason here")"
echo 'fn o() {}' | tee -a "$B"/rust/{gate,guard}/src/lib.rs > /dev/null
is "...both tools changed: the tree's own of each" "|$ALL|" "$(suite "$B" KARO_SUITE_BUILD=own)"
git -C "$B" checkout -q -- rust
is "a fixture's seams and no word, no suite's call: a builder's tree builds the engine alone" "kept karo-gate x,kept karo-guard w|$P|" "$(suite "$B" KARO_SUITE_BUILD=)"
is "the correctness tier's tree: the kept tools, the engine it promotes built alone" "kept karo-gate x,kept karo-guard w|$P|other" "$(suite "$K")"
echo 'fn c() {}' >> "$B/rust/gate/src/lib.rs"
is "an uncommitted edit of the gate: the gate built, the others kept" "kept l7r-building-maps z,kept karo-guard w|karo_gate|other" "$(suite "$B")"
git -C "$B" commit -qam own; is "its commit, on neither branch: built" "kept l7r-building-maps z,kept karo-guard w|karo_gate|other" "$(suite "$B")"
git -C "$B" checkout -q --detach staging; mkdir -p "$B/rust/guard/shared/base/src"; echo '"x" "w"' > "$B/rust/guard/shared/base/src/new.rs"
is "an uncommitted edit of a shared crate: every program kept" "$ran||other" "$(suite "$B")"
is "...by a run told to judge the tree's code: both tools kept" "kept karo-gate x,kept karo-guard w|$P|other" "$(suite "$B" KARO_SUITE_BUILD=own)"
rm -r "$B/rust/guard/shared"; mkdir -p "$B/rust/guard/questions/src/guards"; echo 'fn g() {}' > "$B/rust/guard/questions/src/guards/a_hooks.rs"
printf 'T=${BASH_SOURCE[0]%%/tests/hooks/*}\nfor g in $GUARDS; do "$T/scripts/hooks/karo-guard.sh" --only "$g" PostToolUse < /dev/null; done; "$T/scripts/hooks/karo-guard.sh" messages store\n' > "$B/tests/hooks/test-fake.sh"
is "a suite over another guard's edit: the kept guard, its store of messages too" "kept karo-guard --only b-hooks PostToolUse,kept karo-guard messages store||other" "$(suite "$B" GUARDS=b-hooks)"
is "a suite over that guard's edit: the guard built" "kept karo-guard messages store|karo_guard|other" "$(suite "$B" GUARDS=a-hooks)"
# WHICH GUARD A SUITE'S RUN JUDGED IS SAID (S24): the tree's own before its build, the kept one after a run that left out an edit of guard code
told() { (. "$B/scripts/hooks/lib/suite-build.sh"; suite_guard_said "$1" "$2" guard-messages "$3") | sed "s/^guard-messages: //" | cut -d' ' -f1-9 | paste -sd'|' -; }
is "a run over that guard's edit: its own build said beforehand, nothing after" "this tree changes the code of a-hooks itself, so|" "$(told "$B" a-hooks before)|$(told "$B" a-hooks after)"
is "a run over another guard's edit: the kept guard said after, with the command that judges the tree's" \
  "|the suite of b-hooks ran the kept guard, so|  to judge it: KARO_SUITE_BUILD=own make guard-messages SUITE=b-hooks" "$(told "$B" b-hooks before)|$(told "$B" b-hooks after)"
is "asked for the tree's own, or in a tree no builder works in: nothing" "|" "$(KARO_SUITE_BUILD=own told "$B" b-hooks after)|$(told "$K" b-hooks after)"
# OUTSIDE A SUITE NO CALL OF A BUILDER'S TREE BUILDS THE GUARD, whatever it edited (the GM, 2026-12-23), but a print-fresh call after an edit
# of its own code: that build is the cheap one, of a name nothing stores or shares, and its failure holds no other call back
guard() { "$B/scripts/hooks/karo-guard.sh" "$@" 2> "$TMP/err" < /dev/null; }
rm -rf "$TMP/target" "$TMP/built"
is "over an edit of a guard, an unmarked call: the kept guard, said, none built" "kept karo-guard w,1," "$(guard w),$(grep -c '^karo-guard: a kept build, ' "$TMP/err"),$(cat "$TMP/built" 2>/dev/null)"
KARO_GUARD_PRINT_FRESH=1 guard > /dev/null
is "its own build failed: the next call still runs the kept guard" "karo_guard,kept karo-guard w" "$(cat "$TMP/built"),$(guard w)"
cat > "$TMP/cargo-ok" <<'EOC'
#!/usr/bin/env bash
echo "$2 $3 ${*: -3}" >> "$CARGO_TARGET_DIR/asked"; mkdir -p "$CARGO_TARGET_DIR/debug"
printf '#!/usr/bin/env bash\n[ "$1" = --self-check ] || echo "cheap $*"\n' > "$CARGO_TARGET_DIR/debug/karo-guard"; chmod +x "$CARGO_TARGET_DIR/debug/karo-guard"
EOC
chmod +x "$TMP/cargo-ok"; rm -rf "$TMP/target"
fresh=$(KARO_GUARD_CARGO="$TMP/cargo-ok" KARO_GUARD_PRINT_FRESH=1 guard)
# `--examples`: made from the tree's test build, with the features the tests are compiled with (S160)
# Asserts TOOL_BUILD_SHARED_BY_CONTENT.builder_build_cheap.
is "a print-fresh call: the cheap build, of the dev profile, from the tests' own" "$TMP/target/karo-guard.cheap,--profile dev --bin karo-guard --examples" "$fresh,$(cat "$TMP/target/asked" 2>/dev/null)"
is "none under the tree's shared name, none in the store" "no,0" "$([ -e "$TMP/target/karo-guard.good" ] && echo yes || echo no),$(ls "$TOOLS"/store/karo-guard.*/karo-guard 2>/dev/null | wc -l)"
is "the run that names it runs it" "cheap w" "$(KARO_GUARD_FRESH="$fresh" guard w)"
is "the setting its line names: the tree's own, the cheap one" "yes,cheap w" "$(guard w > /dev/null; grep -q "KARO_GUARD_OWN_BUILD=1 builds and runs the tree's own" "$TMP/err" && echo yes),$(rm "$fresh"; KARO_GUARD_OWN_BUILD=1 KARO_GUARD_CARGO="$TMP/cargo-ok" guard w)"
is "a call that names none: the kept guard still" "kept karo-guard w" "$(guard w)"
# THE TESTS' COMPILER CACHE IS ITS BUILD'S TOO (S1947): their wrapper where it is there; with a kept karo-rust that knows the step, its
# settings, and that server stopped after
# Asserts RUST_BUILD_SETTINGS.unchanged_from_cache.
cat > "$TMP/cargo-says" <<EOC
#!/usr/bin/env bash
echo "\${RUSTC_WRAPPER:-none} \${SCCACHE_SERVER_UDS:-none}" > "$TMP/wrapped"; exec "$TMP/cargo-ok" "\$@"
EOC
chmod +x "$TMP/cargo-says"
wrapped() { rm -f "$fresh"; KARO_GUARD_CARGO="$TMP/cargo-says" KARO_GUARD_PRINT_FRESH=1 guard > /dev/null; cat "$TMP/wrapped"; }
is "its build before any run of the tests: a plain one" "none none" "$(wrapped)"
printf '#!/bin/sh\nexec "$@"\n' > "$TMP/target/one-path.sh"; chmod +x "$TMP/target/one-path.sh"
is "...where the wrapper is, by a kept karo-rust without the step: the wrapper alone" "$TMP/target/one-path.sh none" "$(wrapped)"
rust="$TOOLS/good.$good/karo-rust"; cp "$rust" "$TMP/rust.was"
cat > "$TMP/rust.new" <<EOC
#!/usr/bin/env bash
echo "\$*" >> "$TMP/steps"; [ "\$*" != "tool-cache on" ] || printf 'RUSTC_WRAPPER=w\nSCCACHE_SERVER_UDS=s o\n'
EOC
chmod +x "$TMP/rust.new"; cp --remove-destination "$TMP/rust.new" "$rust"
is "...by one that has it: the settings, and the server stopped" "w s o|tool-cache on|tool-cache off s o" "$(wrapped)|$(grep ^tool-cache "$TMP/steps" | paste -sd'|' -)"
cp --remove-destination "$TMP/rust.was" "$rust"; rm "$TMP/target/one-path.sh"
rm -f "$TMP/built"; touch -d '+1 hour' "$TMP/target/guard.failed"
is "a failed build stamped in the tree's target: the kept guard still, not unguarded" "kept karo-guard w," "$(guard w),$(cat "$TMP/built" 2>/dev/null)"
# a suite's fixture: a copy of the scripts with no rust/, handed the real tree's target
F="$TMP/fx"; R="$HOME/.cache/l7r-cargo-target/b1"; mkdir -p "$F/scripts/hooks" "$R"; cp -r "$B/scripts/hooks/lib" "$B/scripts/hooks/karo-guard.sh" "$F/scripts/hooks/"
fx() { KARO_GUARD_TARGET="$R" "$F/scripts/hooks/karo-guard.sh" --only a-hooks Stop 2>&1 < /dev/null; }
is "a fixture with no crate: the kept guard, none built, none stamped failed" "kept karo-guard --only a-hooks Stop,,no" "$(fx),$(cat "$TMP/built" 2>/dev/null),$([ -e "$R/guard.failed" ] && echo yes || echo no)"
printf '#!/usr/bin/env bash\necho "cheap $*"\n' > "$R/karo-guard.cheap"; chmod +x "$R/karo-guard.cheap"; touch -d '+1 hour' "$R/karo-guard.cheap"
is "its real tree's own guard, built later: that one" "cheap --only a-hooks Stop" "$(fx)"
rm -r "$B/rust/guard/questions"; git -C "$B" checkout -q -- .
# THE GUARD'S OWN CODE LEFT ALONE, a crate it is built from edited: no way of asking builds it but a reason given
mkdir -p "$B/rust/guard/shared/base/src"; echo 'fn s() {}' > "$B/rust/guard/shared/base/src/new.rs"; rm -rf "$TMP/target" "$TMP/built" "$TMP/other"
is "a shared crate edited, a print-fresh call: the kept guard's path, the runner told" "$TOOLS/good.$good/karo-guard,yes" \
  "$(KARO_SUITE_OTHER="$TMP/other" KARO_GUARD_PRINT_FRESH=1 guard),$([ -e "$TMP/other" ] && echo yes)"
is "...the setting: passed over, said" "kept karo-guard w,1" "$(KARO_GUARD_OWN_BUILD=1 guard w),$(grep -c '^karo-guard: KARO_GUARD_OWN_BUILD is passed over: ' "$TMP/err")"
is "...the kept guard's line: no setting named" "1,0" "$(guard w > /dev/null; grep -c '^karo-guard: a kept build, ' "$TMP/err"),$(grep -c OWN_BUILD "$TMP/err")"
is "...bench: the kept guard, none built" "kept karo-guard bench," "$(guard bench),$(cat "$TMP/built" 2>/dev/null)"
is "...a suite's run: the kept guard said after, promotion the judge of it, whatever the run asked" \
  "|the suite of b-hooks ran the kept guard, so|  promotion judges it: a change of rust/guard/shared" "$(told "$B" b-hooks before)|$(KARO_SUITE_BUILD=own told "$B" b-hooks after)"
printf '#!/usr/bin/env bash\nprintf "%%s\\n" "$@" > "%s/phase-args"\n' "$TMP" > "$TMP/phase-gate"; chmod +x "$TMP/phase-gate"
is "...the setting with a reason: the tree's own, its Phase line saying why" "cheap w,own build asked (tool unchanged, built for: a reason here)" \
  "$(OWN_BUILD_OK="a reason here" KARO_GUARD_OWN_BUILD=1 KARO_TOOL_PHASE_GATE="$TMP/phase-gate" KARO_GUARD_CARGO="$TMP/cargo-ok" guard w),$(grep -A1 -e '--kept-why' "$TMP/phase-args" | tail -n 1)"
rm -r "$B/rust/guard/shared"; rm -rf "$TMP/target"
echo 'fn w() {}' >> "$B/rust/guard/src/lib.rs"
is "the guard's own code changed, the setting: the tree's own" "cheap w" "$(KARO_GUARD_OWN_BUILD=1 KARO_GUARD_CARGO="$TMP/cargo-ok" guard w)"
git -C "$B" checkout -q -- .; rm -rf "$TMP/target" "$TMP/built"
git -C "$B" checkout -q --detach develop; is "a kept build of the tree's own code: the engine alone is other code" "$ran||other" "$(suite "$B")"
mkdir -p "$B/rust/guard/questions/src/guards"; echo 'fn g() {}' > "$B/rust/guard/questions/src/guards/a_hooks.rs"; rm -rf "$TMP/target"
is "over an edit of a guard, the runner's own verb: the kept guard, nothing said of a guard it does not render" "kept karo-guard messages store,0" "$(guard messages store),$(grep -c 'a kept build, ' "$TMP/err")"
echo 'fn m() {}' >> "$B/rust/guard/src/lib.rs"
is "...said over an edit of that verb's own code" "kept karo-guard messages store,1" "$(guard messages store),$(grep -c 'a kept build, ' "$TMP/err")"
git -C "$B" checkout -q -- rust/guard/src/lib.rs
rm -r "$B/rust/guard/questions"
git -C "$B" checkout -q --detach staging; rm -rf "$TMP/target" "$TMP/built"
is "a tree that changes no guard code: nothing said" "|" "$(told "$B" b-hooks before)|$(told "$B" b-hooks after)"
is "KARO_GATE_STALE_OK with no binary, under no suite: a kept build" "kept karo-gate x," "$(KARO_GATE_STALE_OK=1 "$B/scripts/gates/karo-gate.sh" x 2>&1),$(cat "$TMP/built" 2>/dev/null)"
# A TREE'S OWN OLD BUILD GIVES WAY TO A NEWER KEPT ONE (S1974): a merge driver's program of four days before looked for a ledger where it
# no longer was. Catches the tree's own run though stale and older, with the runner's `good/` named beside it or not.
# Asserts HOOK_AND_GUARD_BRANCH.guard_from_develop.
own() { mkdir -p "$TMP/target/tool"; printf '#!/usr/bin/env bash\necho "own $*"\n' > "$TMP/target/tool/karo-gate"; chmod +x "$TMP/target/tool/karo-gate"; touch -d "$1" "$TMP/target/tool/karo-gate"; }
as_is() { KARO_GATE_STALE_OK=1 "$B/scripts/gates/karo-gate.sh" x 2>&1; }
own '-4 days'
is "...with a stale binary older than the kept build: the kept one, none built" "kept karo-gate x," "$(as_is),$(cat "$TMP/built" 2>/dev/null)"
is "...and the runner's build named: the kept one" "kept karo-gate x" "$(KARO_GATE_FRESH="$TOOLS/good/karo-gate" as_is)"
is "...and no build allowed, as the guard log asks: the kept one" "kept karo-gate x" "$(KARO_GATE_NO_BUILD=1 as_is)"
touch -d '-5 days' "$TOOLS/good.$good/commit"
is "...a stale binary newer than the kept build, which may hold the tree's edits: the tree's own" "own x" "$(as_is)"
# another kept build, develop's last and not in the tree's HEAD, is newer; the one nearest HEAD is older than the tree's own
last=$(git -C "$M" commit-tree -p "$good" -m last "$good^{tree}"); cp -r "$TOOLS/good.$good" "$TOOLS/good.$last"; echo "$last" > "$TOOLS/good.$last/commit"
ln -sfn "good.$last" "$TOOLS/good"; touch -d '-5 days' "$TOOLS/good.$good/commit"
is "...only a build past the tree's HEAD is newer: the tree's own" "own x" "$(as_is)"
ln -sfn "good.$good" "$TOOLS/good"; rm -r "$TOOLS/good.$last"; touch "$TOOLS/good.$good/commit"
# the sources put back to a time before the build, so that it is current though older than the kept one
find "$B/rust" "$B/.cargo" -exec touch -d '-9 days' {} +; own '+1 second'; touch -d '+1 hour' "$TOOLS/good.$good/commit"
is "...a binary the tree's sources have not passed: the tree's own, though the kept one is newer" "own x" "$(as_is)"
[ "$FAILED" -eq 0 ] && echo "$(basename "$0"): all passed"
exit "$FAILED"
