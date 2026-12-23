#!/bin/bash
# Tests for the blocked-fetch guard (rust/guard, replayed through its link) - a blocked domain is refused at every fetch route outside Python, and every other
# fetch is recorded as an attempt with its earlier attempts shown (feature 312, FR-002, FR-017, FR-018).
# Run: tests/hooks/test-blocked-fetch-hooks.sh   (exit 0 = all green)
# GUARD_EDIT_OK: feature 312 FR-002 - a NEW guard's companion suite.
#
# Every case drives the REAL hook with a REAL payload against the REAL blocked list (Grokipedia). The attempts log is
# written under a scratch tree (`L7R_ATTEMPTS_ROOT`), and the tree the payload names is a scratch checkout's coordinator's tree,
# built in the new shape (476 T64): a worktree under the checkout's `.worktrees/`, the registry in its common directory naming it; the
# checkout itself is the mirror.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# BF_HOOK lets the proof-of-firing run this suite against a mutated copy of the guard and watch it go red.
HOOK="${BF_HOOK:-$HERE/blocked-fetch-hooks.sh}"
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
T=$(mktemp -d); trap 'rm -rf "$GUARD_LOG_ROOT" "$T"' EXIT
export L7R_ATTEMPTS_ROOT="$T/attempts" L7R_SOURCES_HOME="$T/home"
g() { git -c user.name=Test -c user.email=test@example.invalid -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }
N="$T/main"; W="$N/.worktrees/coordinator"
g init -q "$N" && echo .worktrees/ > "$N/.gitignore" && g -C "$N" add -A && g -C "$N" commit -qm base && g -C "$N" worktree add -q --detach "$W"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$W" > "$N/.git/builder-pool.json"
LOG="$L7R_ATTEMPTS_ROOT/research/source-attempts.jsonl"
PASS=0; FAIL=0
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }
call() { # call <tool> <json tool_input> [cwd] -> rc in $T/rc, stdout in $T/out
  jq -nc '{"session_id":"t-bf","tool_name":$ARGS.positional[0],"cwd":$ARGS.positional[2],"tool_input":($ARGS.positional[1]|fromjson)}' --args -- "$1" "$2" "${3:-$W}" \
    | "$HOOK" pretool >"$T/out" 2>"$T/err"; echo $? > "$T/rc"
}
rc() { cat "$T/rc"; }
lines() { [ -f "$LOG" ] && wc -l < "$LOG" | tr -d ' ' || echo 0; }

echo "1. a blocked domain is refused at every route the hook sees"
# Asserts PAGE_FETCH_CHECKED_FIRST.blocked_fetch_refused.
# Asserts PAGE_FETCH_CHECKED_FIRST.blocked_never_stored.
call WebFetch '{"url":"https://grokipedia.com/page/Kaifeng","prompt":"the walls"}'
[ "$(rc)" -eq 2 ] && ok "a WebFetch" || no "allowed" "(rc=$(rc))"
grep -q 'blocked-domains.json: grokipedia.com' "$T/err" && ok "...the message names the list and the entry" || no "no list in the message"
call WebFetch '{"url":"https://www.grokipedia.com/page/X","prompt":"x"}'
[ "$(rc)" -eq 2 ] && ok "a subdomain" || no "allowed" "(rc=$(rc))"
call Bash '{"command":"curl -sL https://grokipedia.com/page/X | head"}'
[ "$(rc)" -eq 2 ] && ok "curl" || no "allowed" "(rc=$(rc))"
call Bash '{"command":"wget -qO- grokipedia.com/page/X"}'
[ "$(rc)" -eq 2 ] && ok "wget with no scheme" || no "allowed" "(rc=$(rc))"
call Bash '{"command":"make source-pages OUT=/tmp/x URL=https://grokipedia.com/page/X QUESTION=0012 SOUGHT=y"}'
[ "$(rc)" -eq 2 ] && ok "a make fetch target" || no "allowed" "(rc=$(rc))"
[ "$(lines)" -eq 0 ] && ok "...and nothing blocked was recorded" || no "a blocked fetch was recorded"

echo "2. what is not a fetch of a blocked domain passes"
# Asserts PAGE_FETCH_CHECKED_FIRST.blocked_fetch_refused.
call Bash '{"command":"grep -rn grokipedia.com docs/guidance/research/research-doctrine.md"}'
[ "$(rc)" -eq 0 ] && ok "a grep for the domain (a mention)" || no "a mention was refused"
call Bash '{"command":"curl -sL https://notgrokipedia.com/x"}'
[ "$(rc)" -eq 0 ] && ok "a domain that merely ends with the same letters" || no "refused" "(rc=$(rc))"
call Bash '{"command":"ls -la"}'
[ "$(rc)" -eq 0 ] && ok "an ordinary command" || no "refused"

echo "3. every other fetch is an attempt, and its earlier attempts come back as context"
# Asserts PAGE_FETCH_CHECKED_FIRST.every_read_recorded.
# Asserts PAGE_FETCH_CHECKED_FIRST.earlier_attempts_told.
start=$(lines)
call WebFetch '{"url":"https://example.org/a","prompt":"the dike width"}'
[ "$(rc)" -eq 0 ] && [ "$(lines)" -eq $((start + 1)) ] && ok "a WebFetch is recorded" || no "not recorded" "(rc=$(rc), lines=$(lines))"
grep -q '"sought": "the dike width"' "$LOG" && grep -q '"route": "webfetch"' "$LOG" && ok "...its prompt as what was sought" || no "wrong line"
[ -s "$T/out" ] && no "context printed for a first read" || ok "...no context for a first read"
call WebFetch '{"url":"https://example.org/a","prompt":"the pond depth"}'
grep -q 'additionalContext' "$T/out" && grep -q 'the dike width' "$T/out" && ok "a second read is told the first" || no "no context"
call Bash '{"command":"curl -sL http://example.net/p"}'
grep -q '"route": "bash"' "$LOG" && grep -q 'curl -sL http://example.net/p' "$LOG" && ok "a curl is recorded with its command" || no "curl not recorded"
call Bash '{"command":"curl -sL -o a.pdf https://example.net/q.pdf; ls"}'
grep -q '"raw": "https://example.net/q.pdf"' "$LOG" && ! grep -q '"raw": "https://example.net/q.pdf;' "$LOG" && ok "a URL ending the command keeps no ;" || no "the ; was kept" "$(tail -1 "$LOG")"
before=$(lines)
call Bash '{"command":"for n in 3 9; do curl -sL -o x$n https://example.net/p-$n.pdf; done"}'
[ "$(lines)" -eq "$before" ] && ok "a URL built from a shell variable is not recorded" || no "recorded p-\$n" "$(tail -1 "$LOG")"
before=$(lines)
call Bash '{"command":"python3 - <<'"'"'EOF'"'"'\ns = \" curl -sL https://example.net/h\"\nEOF"}'
[ "$(lines)" -eq "$before" ] && ok "a curl named in a heredoc body is not recorded" || no "recorded a heredoc mention" "$(tail -1 "$LOG")"
call Bash '{"command":"python3 - <<'"'"'EOF'"'"'\ns = \" curl -sL https://grokipedia.com/page/X\"\nEOF"}'
[ "$(rc)" -eq 2 ] && ok "...but a blocked domain in one is still refused" || no "heredoc block passed" "(rc=$(rc))"
before=$(lines)
call Bash '{"command":"make source-pages OUT=/tmp/x URL=https://example.org/b QUESTION=0012 SOUGHT=y"}'
[ "$(lines)" -eq "$before" ] && ok "a make route records itself, not twice" || no "the hook recorded a make route"
call WebFetch '{"url":"https://example.org/c","prompt":"x"}' "$N"
[ "$(lines)" -eq "$before" ] && ok "nothing is written from outside a tree (the checkout, the mirror)" || no "written from the mirror"

echo "4. a page the archive holds is pointed at the archive first (the record's rule, feature 312 FR-005)"
# Asserts ARCHIVE_READ_BEFORE_WEB.held_fetch_told.
uid=$(printf %s https://held.org/p | sha256sum | cut -c1-12)
mkdir -p "$W/research/archive/${uid:0:2}" && echo '{"outcome": "archived", "path": "ab/x/20261001T000000Z"}' > "$W/research/archive/${uid:0:2}/$uid.json"
call WebFetch '{"url":"https://held.org/p","prompt":"x"}'
grep -q "make archive-find URL='https://held.org/p'" "$T/out" && ok "an archived page names archive-find" || no "no archive notice" "$(cat "$T/out")"

echo
echo "blocked-fetch-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
