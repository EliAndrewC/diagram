#!/bin/bash
# 484 T29: the per-file audit - one keep / delete verdict for every docs/ path, or every unit of a folder of many similar files.
# Run from the repository root at the commit the audit reads (d040d8064b, before T29's deletes): bash <this> > per-file.tsv
# A path is LIVE where code, the Makefile, an agent or a reviewed doc names it, or an OPEN task's line in specs/*/tasks.md cites
# it, or a tool reads or writes it. A citation from a closed task (archive/, plan-done.md, tasks-done.md, plan-review.json,
# arbiter.jsonl, found.jsonl, report/), from docs/records/ (the review ledger, other measurements) or from 484's own moved.md is
# history and keeps nothing.
set -u
open=$(mktemp)
trap 'rm -f "$open"' EXIT
# file:line of every line belonging to an open task (its "- [ ]" line and the lines under it).
for t in specs/*/tasks.md; do
  awk -v f="$t" '/^- \[ \]/{o=1} /^- \[[xX]\]/{o=0} /^#/{o=0} {if(o) print f":"NR}' "$t"
done > "$open"

# live KEY EXCLUDE: the live files citing KEY (fixed string), space-separated, open task lines marked (open).
live() {
  git grep -n -F -- "$1" -- . ":!$2" | while IFS= read -r line; do
    f=${line%%:*}; rest=${line#*:}; ln=${rest%%:*}
    case "$f" in
      specs/*/archive/*|specs/*/plan-done.md|specs/*/tasks-done.md|specs/*/plan-review.json|specs/*/arbiter.jsonl) continue;;
      specs/*/noted.jsonl|specs/*/found.jsonl|specs/*/report/*|specs/*/moved.md|docs/records/*) continue;;
      docs/generated/make-targets.html) continue;;
      specs/*/tasks.md) grep -qx -F "$f:$ln" "$open" && echo "$f(open)";;
      *) echo "$f";;
    esac
  done | sort -u | head -4 | tr '\n' ' ' | sed 's/ $//'
}

printf 'path\tfiles\tverdict\tevidence\n'

# 1. session-records: each file, by its basename (the open tasks cite some by basename alone).
for f in $(git ls-files docs/records/session-records); do
  l=$(live "$(basename "$f")" docs/records/session-records)
  # Two name matches that are not this file: INDEX.md is every feature's archive/INDEX.md, and gap-audit.md is a land test
  # fixture quoting the session's old tmp path as plan text.
  case "$f" in */briefs/INDEX.md|*/gap-audit.md) l="";; esac
  if [ -n "$l" ]; then
    printf '%s\t1\tkeep\tnamed by %s\n' "$f" "$l"
  else
    printf '%s\t1\tdelete\tsession c6fd72d1 2026-11-25; cited only by closed tasks, old measurements or the review ledger\n' "$f"
  fi
done

# 2. docs/generated: each file.
for f in $(git ls-files docs/generated); do
  case "$f" in
    docs/generated/placement-stages-frozen/*.png) printf '%s\t1\tkeep\tloaded by hamlet-placement.html\n' "$f"; continue;;
    docs/generated/placement-stages-frozen/*) k=placement-stages-frozen;;
    *) k=$(basename "$f");;
  esac
  printf '%s\t1\tkeep\tnamed by %s\n' "$f" "$(live "$k" "$f")"
done

# 3. docs/process/audits: each entry, read by l7r-gate check audit-register and make audits.
for f in $(git ls-files docs/process/audits); do
  k=$(sed -n 's/^kind: //p' "$f" | head -1)
  printf '%s\t1\tkeep\t%s entry, read by l7r-gate check audit-register and make audits\n' "$f" "$k"
done

# 4. docs/records/measurements: each unit (a <date>/<name>/ directory or a loose file).
git ls-files docs/records/measurements | awk -F/ '{u=$1"/"$2"/"$3"/"$4"/"$5; if (NF>5) u=u"/"; n[u]++} END{for (u in n) print u"\t"n[u]}' |
  sort | while IFS=$'\t' read -r u n; do
    key=${u#docs/records/}
    l=$(live "$key" docs/records/measurements)
    if [ -n "$l" ]; then
      printf '%s\t%s\tkeep\tnamed by %s\n' "$u" "$n" "$l"
    else
      printf '%s\t%s\tdelete\tnamed by no live file\n' "$u" "$n"
    fi
  done

# 5. docs/records/work-budget: one unit, read by the cohort's work-budget view (newest run per stage).
printf 'docs/records/work-budget/\t%s\tkeep\tread by rust/gate/crates/cohort/src/speckit_todo/work_budget_view.rs\n' \
  "$(git ls-files docs/records/work-budget | wc -l)"

# 6. docs/process/<IDENT>/: each ident's folder, read by l7r-gate check process-idents (a retired ident keeps its record).
for d in $(git ls-files docs/process | grep -E '^docs/process/[A-Z_]+/' | cut -d/ -f3 | sort -u); do
  n=$(git ls-files "docs/process/$d" | wc -l)
  r=$(jq -r 'if .retired then "retired ident" else "ident" end' "docs/process/$d/ident.json")
  printf 'docs/process/%s/\t%s\tkeep\t%s, read by l7r-gate check process-idents\n' "$d" "$n" "$r"
done

# 7. the rest: each file.
for f in $(git ls-files docs | grep -v -E '^docs/(records/(session-records|measurements|work-budget)|generated|process/audits|process/[A-Z_]+)/'); do
  l=$(live "$(basename "$f")" "$f")
  # 449's FR-010 asks each phase's close recorded (by folder, not by name), and 449's GM review is still open.
  case "$f" in docs/records/phase-[12]-close.md) l="specs/449-rust-codebase/spec.md FR-010 (449 GM review open)";; esac
  # A sibling page's relative link (bypass-log.md's to run-log.md) is a live citation: the md-links test refuses it dangling.
  [ -n "$l" ] || l=$(git grep -l -F -- "]($(basename "$f"))" -- "$(dirname "$f")" ":!$f" | head -4 | tr '\n' ' ' | sed 's/ $//')
  if [ -n "$l" ]; then
    printf '%s\t1\tkeep\tnamed by %s\n' "$f" "$l"
  else
    printf '%s\t1\tdelete\tnamed by no live file\n' "$f"
  fi
done
