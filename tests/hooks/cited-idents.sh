# cited-idents.sh - sourced by the suites whose fixtures copy the real scripts/ (481 T07, repair r341): `cited_idents <dest>` copies
# each docs/process/<IDENT>/ a `PROCESS:` comment under the real scripts/ cites into <dest>/docs/process/.
# GUARD_EDIT_OK: feature 481 T07 - the one definition of the fixtures' cited idents.
#
# WHY: the push's process-idents row (479 T05) refuses a citation naming an ident with no directory; once 481 T07 cited
# AGENT_STALL_REPORTED and GUARD_FIRINGS_LOGGED from scripts/hooks/, a fixture holding the scripts without those directories
# refused every push (check-1686: 44 failures in test-sync-with-main.sh, more in test-clone-sync-hooks.sh). GUESS and NONE,
# and any name with no directory in the real tree, are left for the check to judge as it would. Read as the check reads a `#`
# comment (`claims::process::cite`): the idents after `PROCESS:`, comma-separated, each bare or in backticks.
cited_idents() {
  local dest=$1 top line id ids
  top=$(cd "$HERE/../.." && pwd)
  while IFS= read -r line; do
    read -ra ids <<< "${line#*PROCESS:}"
    for id in "${ids[@]//[,\`]/}"; do
      [[ $id =~ ^[A-Z][A-Z0-9_]*$ && -d $top/docs/process/$id ]] || continue
      mkdir -p "$dest/docs/process" && cp -r "$top/docs/process/$id" "$dest/docs/process/"
    done
  done < <(grep -rhE '(^|[[:space:]])#+[[:space:]]*PROCESS:' "$top/scripts")
}
