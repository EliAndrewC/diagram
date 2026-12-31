#!/bin/bash
# Tests for the new-file guard (rust/guard, replayed through its link) - a new glossary file or registry entry takes a reserved prefix (feature 265 FR-010).
# Run: tests/hooks/test-new-file-hooks.sh   (exit 0 = all green)
# GUARD_EDIT_OK: feature 265 FR-010 - a NEW guard's companion suite.
#
# Every case drives the REAL hook with a REAL payload in a world of the new shape (476 T67): a checkout, the coordinator's tree under
# its `.worktrees/`, the registry naming it (`layout-world.sh`); the ledger is the checkout's, the layout resolver's main checkout.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# NEW_FILE_HOOK lets the proof-of-firing run this suite against a mutated copy of the guard.
HOOK="${NEW_FILE_HOOK:-$HERE/new-file-hooks.sh}"
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$GUARD_LOG_ROOT" "$T"' EXIT
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }

. "$HERE/layout-world.sh"; layout_world "$T" || exit 1
M="$LW_MAIN"; C="$LW_COORD"
G="$C/map-data/interactive/assets/glossary"; R="$C/research/sources/010-works-cited"
mkdir -p "$G" "$R/00000" "$M/.tooling"   # the registry split into number folders, the glossary not yet
echo '{}' > "$G/0100-old.json"; : > "$R/0100-old-key.html"
# the reservation through the gate's own verb (feature 449 T145: `reserve-prefix.py` is `karo-gate record reserve` for make and the shell)
. "$HERE/fixture-lists.sh"; fixture_lists "$C" || exit 1  # under_make, and this project's lists (S3176)
under_make "$HERE/../../scripts/gates/karo-gate.sh" record reserve registry reserved-key --root "$C" --mirror "$M" >/dev/null
call() { # call <tool> <json tool_input> -> rc in $T/rc
  jq -nc '{"session_id":"t-new-file","cwd":$ARGS.positional[2],"tool_name":$ARGS.positional[0],"tool_input":($ARGS.positional[1]|fromjson)}' --args -- "$1" "$2" "$C" \
    | "$HOOK" pretool 2>"$T/err"; echo $? > "$T/rc"
}
rc() { cat "$T/rc"; }

echo "1. a new prefixed file with no reservation is refused, with the command"
call Write "{\"file_path\":\"$G/0200-hitoyado.json\",\"content\":\"{}\"}"
[ "$(rc)" -eq 2 ] && ok "a Write creating an unreserved glossary file" || no "allowed" "(rc=$(rc))"
grep -q 'make reserve KIND=glossary KEY="hitoyado"' "$T/err" && ok "...the message names make reserve for it" || no "no command" "$(cat "$T/err")"
call Write "{\"file_path\":\"$R/00000/0200-suzhou-enwiki.html\",\"content\":\"x\"}"
[ "$(rc)" -eq 2 ] && grep -q 'KIND=registry KEY="suzhou-enwiki"' "$T/err" && ok "a Write creating an unreserved registry entry" || no "allowed" "(rc=$(rc))"
call Bash '{"command":"G=map-data/interactive/assets/glossary && cat > \"$G/00000/0300-wakato.json\" <<EOF\n{}\nEOF"}'
[ "$(rc)" -eq 2 ] && ok "a heredoc redirect into a new glossary file through a shell variable" || no "allowed" "(rc=$(rc))"

echo "2. what passes"
call Write "{\"file_path\":\"$G/0100-old.json\",\"content\":\"{}\"}"
[ "$(rc)" -eq 0 ] && ok "rewriting a file that already exists" || no "refused" "(rc=$(rc))"
f=$(cd "$R" && ls */*-reserved-key.html)
call Write "{\"file_path\":\"$R/$f\",\"content\":\"x\"}"
[ "$(rc)" -eq 0 ] && ok "writing the stub make reserve created" || no "refused" "(rc=$(rc))"
rm -f "$R/$f"
call Write "{\"file_path\":\"$R/$f\",\"content\":\"x\"}"
[ "$(rc)" -eq 0 ] && ok "a reserved prefix whose stub was removed (the ledger holds it)" || no "refused" "(rc=$(rc))"
# GUARD_EDIT_OK: feature 265 FR-010 - the plan review's collision: another key on a reserved prefix is refused
pfx=${f%%-*}   # its number folder with it: `00000/0110`
call Write "{\"file_path\":\"$R/$pfx-a-different-key.html\",\"content\":\"x\"}"
[ "$(rc)" -eq 2 ] && ok "a DIFFERENT key on a reserved prefix is refused (a number taken by hand that collides)" || no "the colliding key was allowed" "(rc=$(rc))"
call Write "{\"file_path\":\"$C/research/fields/0300-q.html\",\"content\":\"x\"}"
[ "$(rc)" -eq 0 ] && ok "a file outside the two directories" || no "refused" "(rc=$(rc))"
# GUARD_EDIT_OK: feature 265 FR-010 - plan review round 2: a known path outside the two directories is not guessed
call Bash '{"command":"echo {} > research/fields/0600-probe.json; echo x > /tmp/0600-foo.html"}'
[ "$(rc)" -eq 0 ] && ok "a redirect to a known prefixed path outside the two directories" || no "refused" "(rc=$(rc))"
call Bash '{"command":"echo done > /tmp/out.txt; ls 0400-x.json"}'
[ "$(rc)" -eq 0 ] && ok "a command that only mentions a prefixed name" || no "refused" "(rc=$(rc))"

# GUARD_EDIT_OK: feature 265 - a five-digit registry prefix (they passed 9990) is read whole, not as its last four
call Bash "{\"command\":\"echo x > $R/10990-five-digit-key.html\"}"
[ "$(rc)" -eq 2 ] && grep -q 'KEY="five-digit-key"' "$T/err" && ok "a five-digit prefix, unreserved, is refused by its own key" || no "five-digit" "(rc=$(rc)) $(cat "$T/err")"
# GUARD_EDIT_OK: feature 303 - a new question's stem takes a reserved number; another file of a stem that exists passes
Q="$C/research/questions"; mkdir -p "$Q"; printf x > "$Q/0243-the-last.html"
call Write "{\"file_path\":\"$Q/0244-a-new-question.html\",\"content\":\"x\"}"
[ "$(rc)" -eq 2 ] && grep -q 'KIND=question KEY="a-new-question"' "$T/err" && ok "a Write creating an unreserved question is refused, naming make reserve" || no "question" "(rc=$(rc)) $(cat "$T/err")"
call Write "{\"file_path\":\"$Q/0243-the-last.notes.html\",\"content\":\"x\"}"
[ "$(rc)" -eq 0 ] && ok "a notes file of a question that exists passes" || no "a stem's notes were refused" "(rc=$(rc)) $(cat "$T/err")"
call Write "{\"file_path\":\"$Q/0243-the-last.drawing.html\",\"content\":\"x\"}"
[ "$(rc)" -eq 0 ] && ok "a drawing page of a question that exists passes" || no "a stem's drawing page was refused" "(rc=$(rc))"
# GUARD_EDIT_OK: feature 383 amendment 5 - a fixture record built outside the repository is not this repository's record
call Bash '{"command":"D=$(mktemp -d); mkdir -p $D/research/questions; echo x > $D/research/questions/0041-a.html"}'
[ "$(rc)" -eq 0 ] && ok "a question file under a directory the command made with mktemp" || no "refused" "(rc=$(rc)) $(cat "$T/err")"
O="$T/other"; mkdir -p "$O/research/questions"; git -C "$O" init -q 2>/dev/null
call Bash "{\"command\":\"D=$O; echo x > \$D/research/questions/0042-b.html\"}"
[ "$(rc)" -eq 0 ] && ok "a question file in ANOTHER repository, through a variable the command assigns" || no "refused" "(rc=$(rc)) $(cat "$T/err")"
call Bash "{\"command\":\"echo x > $O/research/questions/0043-c.html\"}"
[ "$(rc)" -eq 0 ] && ok "a question file in another repository, by its path" || no "refused" "(rc=$(rc)) $(cat "$T/err")"
call Bash '{"command":"Q=research/questions; echo x > $Q/0245-unreserved.html"}'
[ "$(rc)" -eq 2 ] && ok "...while one in THIS repository through an assigned variable is still refused" || no "allowed" "(rc=$(rc))"
echo "3. the escape, and the record"
call Bash '{"command":"cat > \"$G/0500-x.json\" <<EOF\n{}\nEOF\n# RESERVE_OK: restoring a file deleted in a merge"}'
[ "$(rc)" -eq 0 ] && ok "RESERVE_OK with a reason passes" || no "the escape was refused" "(rc=$(rc))"
grep -rlq 'unreserved' "$GUARD_LOG_ROOT" 2>/dev/null && ok "refusals are recorded" || no "no unreserved entry recorded"

echo "-----"
if [ "$FAIL" -eq 0 ]; then echo "all new-file-hook tests passed ($PASS)"; exit 0; fi
echo "SOME TESTS FAILED ($FAIL of $((PASS+FAIL)))"; exit 1
