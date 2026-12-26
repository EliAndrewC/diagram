#!/usr/bin/env bash
# put-back.sh - WHETHER A TOOL'S SOURCES MOVED SINCE ITS BUILD (S1880), sourced by the launchers (`scripts/gates/l7r-gate.sh`,
# `scripts/hooks/l7r-guard.sh`) and by `tool-source.sh` for its kept answers.
#
# WHY NOT `find -newer` ALONE: that reads the time a command can set. A source put back by `cp -p`, `tar` or `mv` stands at a time from
# before the build, so the launcher ran the program of the text it replaced, and cargo, which reads the same time, would have built
# nothing either. The system's own time of a file's last change (ctime) no command sets. So a file changed since the build and standing
# at a time older than that change is given a new one, and then every reader of times sees it: this launcher, the others and cargo.
#
# A DIRECTORY PUT BACK BY `mv` changes neither time of the files in it, but its own last change, which then differs from the time its
# entries last moved: every file under such a directory is given a new time. NOT SEEN: one that has had an entry added or removed
# since, and one above the paths a tool is built from (`rust/` whole).
#
# A FILE THE GATE GAVE ITS OLD TIME ON PURPOSE IS LEFT: `<git directory>/given-times` names it, with both its times, so a later change
# of any kind no longer fits its line (`rust/guard/shared/text/src/given_times.rs` writes it: change both).
# PROCESS: BUILDER_TREES_FROM_POOL.put_back_file_compiled

# sources_moved <tree> <stamp> <path>...: true where a path is newer than <stamp>, each file put back at an old time made new first; false
# where none is; 2 where find failed and named none. One walk. The files looked at are not looked at again until they change:
# `<stamp>.looked` is the time of the last look, and only a look that met a changed file writes it.
sources_moved() {
  local tree=$1 stamp=$2 since=$2 us rc line newer= files=() old=()
  shift 2
  [ -e "$stamp" ] || return 0
  [ ! "$stamp.looked" -nt "$stamp" ] || since=$stamp.looked
  # a hundredth of a second early, as a build's start is stamped: a file changed from here on is looked at again
  us=$((${EPOCHREALTIME/[.,]/} - 10000))
  line=$(find "$@" \( -newer "$stamp" -printf '.\n' -o -true \) \( -type f -o -type d \) -cnewer "$since" -print 2>/dev/null); rc=$?
  [ -n "$line" ] || { [ "$rc" -eq 0 ] && return 1; return 2; }
  while IFS= read -r line; do [ "$line" = . ] && newer=1 || files+=("$line"); done <<< "$line"
  if [ "${#files[@]}" -gt 0 ]; then
    mapfile -t old < <(_put_back "$tree" "${files[@]}")
    [ "${#old[@]}" -eq 0 ] || { touch -c -- "${old[@]}" && newer=1; }
    { : > "$stamp.looked" && touch -d "@$((us / 1000000)).$(printf %06d $((us % 1000000)))" "$stamp.looked"; } 2>/dev/null
  fi
  [ -n "$newer" ]
}

# _put_back <tree> <path>...: the files that stand at a time a second or more older than their last change and are not in the tree's
# `given-times`, and each file under a directory moved here. The second is `same_code.rs`'s WRITING: an editor writes a file beside
# the old one and renames it
_put_back() {
  local tree=$1 dir=$1/.git line
  shift
  [ ! -f "$dir" ] || { read -r line < "$dir"; dir=${line#gitdir: }; case $dir in /*) ;; *) dir=$tree/$dir ;; esac; }
  while IFS= read -r line; do
    case $line in */) find "$line" -type f 2>/dev/null ;; *) printf '%s\n' "$line" ;; esac
  done < <(stat -c '%.9Y %.9Z %A %n' -- "$@" 2>/dev/null | GIVEN=$dir/given-times TREE=$tree/ awk '
    BEGIN { while ((getline line < ENVIRON["GIVEN"]) > 0) given[line] = 1; tree = ENVIRON["TREE"] }
    {
      path = substr($0, length($1) + length($2) + length($3) + 4); rel = path
      if (index(path, tree) == 1) rel = substr(path, length(tree) + 1)
      if (($1 " " $2 " " rel) in given) next
      if ($3 ~ /^d/) { if ($1 != $2) print path "/" }
      else if ($2 - $1 >= 1) print path
    }')
}
