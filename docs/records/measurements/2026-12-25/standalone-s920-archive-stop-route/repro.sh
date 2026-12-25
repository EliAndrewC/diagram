#!/usr/bin/env bash
# usage: repro.sh <l7r-gate binary> <scratch dir>  - each case in a repository of its own, nothing outside <scratch dir> written
GATE=$1; W=$2; AT=specs/open/features/451-x/archive; export GIT_CONFIG_GLOBAL=/dev/null
part() { # <n> <id> [<words>]
  mkdir -p $AT/tasks-done; printf '# 451-x - tasks-done.md, part %s (%s to %s), cut by `make archive-split` (451 T537); what is where: archive/INDEX.md\n\n- [x] %s done%s\n' "$1" "$2" "$2" "$2" "$3" > "$AT/tasks-done/$(printf %03d "$1")-$2-$2.md"; }
index() { # <n>:<id> ...
  local p= t= n; for a; do n=$(printf 'tasks-done/%03d-%s-%s.md' "${a%%:*}" "${a#*:}" "${a#*:}"); p+="${p:+,}\"$n\""; t+="${t:+,}\"${a#*:}\":[\"$n\"]"; done
  printf '{"bound":20000,"parts":{"tasks-done.md":[%s]},"tasks":{"tasks-done.md":{%s}}}' "$p" "$t" | jq . > $AT/index.json; echo "note of $*" > $AT/INDEX.md; }
ci() { git add -A; git commit -qm "$1"; }
world() { rm -rf "${W:?}/$1"; mkdir -p "$W/$1"; cd "$W/$1" || exit; git init -q; git config user.email t@t; git config user.name t; git config maintenance.auto false
  mkdir -p docs/settings specs/open/features/451-x; echo '{"hand-in-base": {"state": "staged"}}' > docs/settings/switches.json
  printf '# Tasks\n\n## Dependencies\n\n- [ ] T9 nine\n' > specs/open/features/451-x/tasks.md
  printf '# Feature\n\n**Status**: Draft\n**Approved**: the GM, 2026-12-01, "please build this one"\n**Affects**: tooling\n\n## Review history\n\n- Round 1: spec-fidelity FAITHFUL.\n' > specs/open/features/451-x/spec.md
  printf '# Plan\n' > specs/open/features/451-x/plan.md
  part 1 T2; index 1:T2; ci base; git checkout -q --detach; B=$(git rev-parse HEAD); }
staging() { ci "staging's"; git update-ref refs/heads/staging HEAD; git checkout -q --detach "$B"; }
file() { out=$(MSG="${1:-}" FILES="" COMMITTED="" "$GATE" land --file-staged 2>&1); rc=$?; echo "  file-staged exit $rc: $(tr '\n' ' ' <<<"$out" | sed 's/ - an archive is never.*//; s/; the clone moved.*//' | cut -c1-600)"; return $rc; }
split() { out=$("$GATE" plan split "$F" 2>&1); echo "  archive-split exit $?: $(tr '\n' ' ' <<<"$out" | cut -c1-200)"; echo "  changed by it: $(git status --porcelain | tr '\n' ' ')"; [ -z "$(git status --porcelain)" ] || ci "the split"; }
F=451
sideA() { case $1 in parts|flat) part 2 T9; index 1:T2 2:T9;; clonejson) part 2 T9; index 1:T2 2:T9;; stray|strayflat) echo a > $AT/tasks-done/stray.md;; gone) git rm -q $AT/tasks-done/001-T2-T2.md;; notjson) echo '{ not json' > $AT/index.json;; noindex) git rm -q $AT/index.json;; edited) part 1 T2 " on staging";; esac; }
sideB() { case $1 in parts|notjson|noindex) part 2 T8; index 1:T2 2:T8;; flat) printf -- '- [x] T8 done\n' > specs/open/features/451-x/tasks-done.md;; clonejson) part 2 T8; echo '{ not json' > $AT/index.json;; strayflat) echo b > $AT/tasks-done/stray.md; printf -- '- [x] T8 done\n' > specs/open/features/451-x/tasks-done.md;; stray) echo b > $AT/tasks-done/stray.md;; gone|edited) part 1 T2 " in the clone";; esac; }
for c in ${3:-parts flat stray strayflat gone notjson clonejson noindex edited}; do for route in split theirs; do
  world "$c-$route"; sideA $c; staging; sideB $c; ci "the clone's"; echo "== $c, route $route"
  tip=$(git rev-parse refs/heads/staging)
  if file; then git show "refs/heads/staging:$AT/index.json" | jq -c .parts; git ls-tree --name-only -r refs/heads/staging $AT/tasks-done | sed "s|.*/|  on disk: |"; break; fi
  case $route in
  split) split; file; split; file ;; # the named route, twice over
  theirs) # staging merged with its copy of the archive kept whole, the clone's own archive edits left out
     git merge --no-commit --no-ff refs/heads/staging >/dev/null 2>&1; git rm -rqf --cached $AT; rm -rf $AT; git checkout -q refs/heads/staging -- $AT; git add -A; git commit -qm "merged, staging's archive kept"; split; file ;;
  esac
  [ "$tip" = "$(git rev-parse refs/heads/staging)" ] && echo "  END: staging unmoved" || echo "  END: staging moved, parts: $(git show "refs/heads/staging:$AT/index.json" 2>&1 | jq -c .parts 2>&1)"
done; done
