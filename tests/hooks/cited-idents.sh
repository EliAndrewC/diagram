# cited-idents.sh - sourced by the suites whose fixtures copy the real scripts/ (481 T07, repair r341): `cited_idents <dest>` copies
# each docs/process/<IDENT>/ a `PROCESS:` comment under the real scripts/ cites into <dest>/docs/process/.
# GUARD_EDIT_OK: feature 481 T07 - the one definition of the fixtures' cited idents.
#
# WHY: the push's process-idents row (479 T05) refuses a citation naming an ident with no directory; once 481 T07 cited
# AGENT_STALL_REPORTED and GUARD_FIRINGS_LOGGED from scripts/hooks/, a fixture holding the scripts without those directories
# refused every push (check-1686: 44 failures in test-sync-with-main.sh, more in test-clone-sync-hooks.sh). GUESS and NONE,
# and any name with no directory in the real tree, are left for the check to judge as it would. Read as the check reads a `#`
# comment (`claims::process::cite`): the idents after `PROCESS:`, comma-separated, each bare or in backticks.
# A rule's `<IDENT>.<rule>` is cut to its ident, and a Markdown file's `<!-- PROCESS: ... -->` is read too (485 T57, repair r545:
# its rule citations of PLAN_REVIEWED_BEFORE_TICK in scripts/, `.push_held` and a builder file's `<!--` among them, copied
# nothing, and check-2776 failed 44 cases of test-sync-with-main.sh).
cited_idents() {
  local dest=$1 top line id ids
  top=$(cd "$HERE/../.." && pwd)
  while IFS= read -r line; do
    line=${line#*PROCESS:}
    read -ra ids <<< "${line%%-->*}"
    for id in "${ids[@]//[,\`]/}"; do
      id=${id%%.*}
      [[ $id =~ ^[A-Z][A-Z0-9_]*$ && -d $top/docs/process/$id ]] || continue
      mkdir -p "$dest/docs/process" && cp -r "$top/docs/process/$id" "$dest/docs/process/"
    done
  done < <(grep -rhE '(^|[[:space:]])#+[[:space:]]*PROCESS:' "$top/scripts"; grep -rhE '<!--[[:space:]]*PROCESS:' --include='*.md' "$top/scripts")
  # A new-layout ident's refs.json is written from the fixture's own files (485 T57, repair r545): the real one names citations under
  # rust/ and elsewhere the fixture lacks, which the push's refs_generated row refuses as stale.
  for id in "$dest"/docs/process/*/refs.json; do
    [[ -f $id ]] || continue
    id=${id%/refs.json}
    "$top/scripts/gates/l7r-gate.sh" check process-idents --refs "${id##*/}" "$(cd "$dest" && pwd)" >/dev/null
  done
}
