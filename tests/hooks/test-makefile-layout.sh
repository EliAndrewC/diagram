#!/usr/bin/env bash
# Tests for the Makefile's two recipes that read the layout resolver (feature 476 T54, step 11 unit R-S1, the twin of 463 T069's S1):
#   guard: refuses a make run in the main checkout - the tree `l7r-gate.sh layout main-checkout` names - and nowhere else; the
#   old shape's arms (a tree holding .clones/ is main, a path under .clones/ never is) are gone, and its refusal sends the reader to
#   CLAUDE.md's 'Worktrees', the section CLAUDE.md now heads, never 'Session clones'.
#   builder-done: the switch record's home and the coordinator's tree from `layout switch-home` and `layout coordinator`; with no
#   answer it is refused naming the fix, where it once fell back to the common directory's parent (the old shape's switch home).
# And make tiers (495 T35): a read of the knobs is asked unbuilt of the tools' kept build, a set of one as before.
# Run: tests/hooks/test-makefile-layout.sh   (exit 0 = all green)
#
# The world is the new shape: a main checkout $M (holding a .clones/ directory, as /diagram does while its live entries wait for
# their units) and its coordinator's tree $M/.worktrees/coordinator, each with this tree's Makefile and a stub gate launcher
# (scripts/gates/l7r-gate.sh) answering `layout <name>` as $T/rc says (0: the new shape's answers; 1: no answer, as with no binary)
# and logging any other call to $T/calls with the launcher's own path and its L7R_GATE_TOOLS and L7R_GATE_STALE_OK. It never answers `layout shape` (exit 2, as
# once 476 T72 drops it): since 476 T96 the guard asks main-checkout alone, red before it, when the guard refused nothing here.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC="$HERE/../.."
PASS=0; FAIL=0
T=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$T"' EXIT
unset GIT_DIR GIT_WORK_TREE DIAGRAM_ALLOW_MAIN L7R_GATE_STALE_OK L7R_GATE_TOOLS SET REASON
export GIT_CONFIG_NOSYSTEM=1
ok() { if eval "$2"; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; echo "          rc=$RC out: $OUT"; FAIL=$((FAIL+1)); fi; }
g() { git -c user.name=t -c user.email=t@example.invalid -c init.defaultBranch=main "$@"; }

M="$T/diagram" C="$T/diagram/.worktrees/coordinator"
g init -q "$M"
mkdir -p "$M/scripts/gates" "$M/docs/settings" "$M/.clones/.tools"
cp "$SRC/Makefile" "$M/"
cat > "$M/scripts/gates/l7r-gate.sh" <<EOF
#!/usr/bin/env bash
if [ "\$1" = layout ]; then
  rc=\$(cat "$T/rc" 2>/dev/null || echo 0); [ "\$rc" = 0 ] || exit "\$rc"
  case \$2 in main-checkout) echo "$M" ;; switch-home | coordinator) echo "$C" ;; *) exit 2 ;; esac
  exit 0
fi
[ "\$1 \${2:-}" = "measure gatecost" ] || case \$1 in log | measure) exit 0 ;; esac
echo "\$0\${L7R_GATE_TOOLS:+ TOOLS=\$L7R_GATE_TOOLS} STALE_OK=\${L7R_GATE_STALE_OK:-} \$*" >> "$T/calls"
EOF
chmod +x "$M/scripts/gates/l7r-gate.sh"
printf '.worktrees/\n.clones/\n' > "$M/.git/info/exclude"
g -C "$M" add -A && g -C "$M" commit -qm base
g -C "$M" worktree add -q --detach "$C" && mkdir -p "$C/docs/settings"

run() { local d=$1; shift; OUT=$(cd "$d" && make --no-print-directory "$@" 2>&1); RC=$?; }
answer() { echo "$1" > "$T/rc"; rm -f "$T/calls"; }
staged() { printf '{"hand-in-base": {"state": "%s"}}\n' "$1" > "$C/docs/settings/switches.json"; }

echo "case 1: make guard in the main checkout - refused, sent to CLAUDE.md's 'Worktrees'"
answer 0; run "$M" guard
ok "refused: exit nonzero" '[ "$RC" != 0 ]'
ok "names the main tree" 'case $OUT in *"ran from the MAIN tree ($M)"*) true ;; *) false ;; esac'
ok "sends the reader to CLAUDE.md, section 'Worktrees'" 'case $OUT in *"CLAUDE.md, section '"'"'Worktrees'"'"'"*) true ;; *) false ;; esac'
ok "never to 'Session clones' or a .clones/ workspace" 'case $OUT in *"Session clones"* | *".clones/"*) false ;; *) true ;; esac'
ok "names where work runs, a tree under .worktrees/" 'case $OUT in *"/diagram/.worktrees/"*) true ;; *) false ;; esac'

echo "case 2: make guard in the coordinator's tree runs, and with DIAGRAM_ALLOW_MAIN=1 in the main checkout"
answer 0; run "$C" guard
ok "the coordinator's tree: exit 0" '[ "$RC" = 0 ] && [ -z "$OUT" ]'
OUT=$(cd "$M" && DIAGRAM_ALLOW_MAIN=1 make --no-print-directory guard 2>&1); RC=$?
ok "the GM's override: exit 0" '[ "$RC" = 0 ]'

echo "case 3: a .clones/ directory is no mark of main - a tree the resolver does not name runs with one"
answer 0; mkdir -p "$C/.clones"; run "$C" guard; rmdir "$C/.clones"
ok "exit 0" '[ "$RC" = 0 ]'

echo "case 4: make builder-done reads the switch home and the coordinator from the resolver"
answer 0; staged staged; run "$C" builder-done T=T9 F=999 MSG=subject
ok "at staged, the coordinator's launcher hands in, STALE_OK" \
   '[ "$(cat "$T/calls" 2>/dev/null)" = "$C/scripts/gates/l7r-gate.sh STALE_OK=1 land --hand-in T9 999" ]'
answer 0; staged origin; run "$C" builder-done T=T9 F=999 MSG=subject
ok "at origin, the tree's own launcher" '[ "$(cat "$T/calls" 2>/dev/null)" = "$C/scripts/gates/l7r-gate.sh STALE_OK= land --hand-in T9 999" ]'

echo "case 5: make builder-done with no resolver answer - refused naming the fix, nothing handed in"
answer 1; staged staged; printf '{"hand-in-base": {"state": "origin"}}\n' > "$M/docs/settings/switches.json"
run "$C" builder-done T=T9 F=999 MSG=subject
ok "exit nonzero" '[ "$RC" != 0 ]'
ok "no hand-in call (the old fallback read the main checkout's switches and handed in)" '[ ! -e "$T/calls" ]'
ok "names the resolver's question and its fix" \
   'case $OUT in *"layout switch-home"*"scripts/gates/l7r-gate.sh layout switch-home"*) true ;; *) false ;; esac'

echo "case 6: make tiers reads the knobs unbuilt (495 T35: a tree on staging ahead of develop built l7r-gate for it, 4.9 min)"
answer 0; run "$C" tiers
ok "a read: the tools' kept build, else the tree's own as it stands" \
   '[ "$(cat "$T/calls" 2>/dev/null)" = "$C/scripts/gates/l7r-gate.sh TOOLS=1 STALE_OK=1 lane tiers" ]'
answer 0; run "$C" tiers SET=builders=4 REASON=why
ok "a set judges and writes: neither" \
   '[ "$(head -1 "$T/calls" 2>/dev/null)" = "$C/scripts/gates/l7r-gate.sh STALE_OK= lane tiers set builders=4 --why why" ]'

echo "case 7: make help reads the gate's cost unbuilt (495 T36: 14 builds, 1,216 s, on 2026-12-18 and 19)"
answer 0; run "$C" help
ok "the tools' kept build, else the tree's own as it stands" \
   '[ "$(cat "$T/calls" 2>/dev/null)" = "$C/scripts/gates/l7r-gate.sh TOOLS=1 STALE_OK=1 measure gatecost done" ]'

echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
