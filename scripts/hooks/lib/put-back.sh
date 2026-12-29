#!/usr/bin/env bash
# put-back.sh - WHETHER A TOOL'S SOURCES MOVED SINCE ITS BUILD (S1880), sourced by the launchers (`scripts/gates/karo-gate.sh`,
# `scripts/hooks/karo-guard.sh`) and by `tool-source.sh` for its kept answers.
#
# WHY NOT `find -newer` ALONE: that reads the time a command can set. A source put back by `cp -p`, `tar` or `mv` stands at a time from
# before the build, so the launcher ran the program of the text it replaced, and cargo, which reads the same time, would have built
# nothing either. The system's own time of a file's last change (ctime) no command sets. So a file changed since the build and standing
# at a time older than that change is given a new one, and then every reader of times sees it: this launcher, the others and cargo.
#
# A DIRECTORY PUT BACK BY `mv` changes neither time of the files in it, and its own two times stand alike once an entry is added to it
# or removed (S1889). Its inode tells: `<stamp>.looked` holds that of every directory the last look met, and of those above the paths, up
# to the tree. One that is not the directory the look met there, and was made before that look, was moved in: every file under it that
# the tool is built from is given a new time. NOT SEEN: one moved before the first look that keeps a list; there, a directory in the paths
# is told by its two times.
#
# A FILE THE GATE GAVE ITS OLD TIME ON PURPOSE IS LEFT: `<git directory>/given-times` names it, with both its times, so a later change
# of any kind no longer fits its line (`rust/guard/shared/text/src/given_times.rs` writes it: change both).
# PROCESS: BUILDER_TREES_FROM_POOL.put_back_file_compiled

# sources_moved <tree> <stamp> <path>...: true where a path is newer than <stamp>, each file put back at an old time made new first; false
# where none is; 2 where find failed and named none. One walk. The files looked at are not looked at again until they change:
# `<stamp>.looked` is the time of the last look, written by one that met a change, the first after a build, and one that finds no build.
# Its first line is `|<inode> <path>|...`, the directories above the paths; each line after it `<inode> <path>`
sources_moved() {
  local tree=$1 stamp=$2 since=$2 us rc line p known= above='|' newer= files=() old=() met=() up=() at=() paths=("${@:3}")
  # a hundredth of a second early, as a build's start is stamped: a file changed from here on is looked at again
  us=$((${EPOCHREALTIME/[.,]/} - 10000)); us=$((us / 1000000)).$(printf %06d $((us % 1000000)))
  _above
  [ -e "$stamp" ] || {
    while IFS= read -r line; do above+=$line'|'; done < <(find "${up[@]}" -maxdepth 0 -printf '%i %p\n' 2>/dev/null)
    _looked; return 0
  }
  [ ! "$stamp.looked" -nt "$stamp" ] || since=$stamp.looked
  [ ! -s "$stamp.looked" ] || read -r known < "$stamp.looked"
  line=$(find "${up[@]}" "${paths[@]}" \( "${at[@]}" -false \) -printf '|%i %p\n' -prune -o \
    \( -newer "$stamp" -printf '.\n' -o -true \) \( -type f -o -type d \) -cnewer "$since" -print 2>/dev/null); rc=$?
  # one mark says it, and a tree newer than its build prints one a path: 6,081 of them read here cost 95 to 136 ms a call (S1933)
  case $'\n'$line$'\n' in *$'\n.\n'*) newer=1 line=$(grep -vxF . <<< "$line") ;; esac
  while IFS= read -r line; do
    case $line in '') ;; '|'*) above+=${line#?}'|' ;; *) files+=("$line") ;; esac
  done <<< "$line"
  [ -n "$newer" ] || [ "${#files[@]}" -gt 0 ] || [ "$rc" -eq 0 ] || return 2
  # one above the paths is moved in only where the last look met another there
  [ "$above" = "$known" ] || for p in "${up[@]}"; do [[ $known != *" $p|"* ]] || files+=("$p"); done
  if [ "${#files[@]}" -gt 0 ]; then
    # `=<inode> <path>` is a directory it judged, which `_looked` keeps
    while IFS= read -r p; do case $p in =*) met+=("${p#=}") ;; *) old+=("$p") ;; esac; done < <(_put_back "${files[@]}")
    [ "${#old[@]}" -eq 0 ] || { touch -c -- "${old[@]}" && newer=1; }
  fi
  [ "${#files[@]}" -eq 0 ] && [ "$since" != "$stamp" ] || _looked
  [ -n "$newer" ]
}

# The three below read and set `sources_moved`'s own names.
# _above: `up`, each directory of the tree above its paths and in none of them, the tree itself with them; `at`, find's words for them
_above() {
  local p q chain; local -A is=() seen=()
  for p in "${paths[@]}"; do is[$p]=1; done
  for p in "${paths[@]}"; do
    q=$p chain=()
    while [[ $q == "$tree"/* ]]; do
      q=${q%/*}
      [ -z "${is[$q]:-}" ] || { chain=(); break; }
      [ -z "${seen[$q]:-}" ] || break
      chain+=("$q")
    done
    for q in "${chain[@]}"; do seen[$q]=1; up+=("$q"); at+=(-path "$q" -o); done
  done
}

# _looked: the look's time and its directories, written whole or not at all. One changed since the look began (`!`) may be another than the
# look judged, so it is listed by the inode judged (`met`), or else by the last list's: the next look, which meets it as changed, compares
# with that. One in neither is left out, and is told there as moved in. Left out always, one the look had judged was taken for one moved in
# where an entry was added a hundredth of a second before it (S1986)
_looked() {
  local new=$stamp.$$.looked dirs
  dirs=$(find "${paths[@]}" -type d \( -newerct "@$us" -printf '!' -o -true \) -printf '%i %p\n' 2>/dev/null) || return
  case $'\n'$dirs in *$'\n!'*)
    dirs=$({ tail -n +2 "$stamp.looked"; printf '%s\n' "${met[@]}" -- "$dirs"; } 2>/dev/null | awk '
      $0 == "--" { now = 1; next }
      { path = substr($0, index($0, " ") + 1) }
      !now { was[path] = $0; next }
      !/^!/ { print; next }
      path in was { print was[path] }') ;;
  esac
  { printf '%s\n' "$above" "$dirs" > "$new" && touch -d "@$us" "$new" && mv -f "$new" "$stamp.looked"; } 2>/dev/null
}

# _put_back <path>...: the files that stand at a time a second or more older than their last change and are not in the tree's
# `given-times`, and each file of the tool's under a directory moved in; and `=<inode> <path>` for each directory judged.
# A file is held against that list by `find`'s times, which are to the nanosecond as the list's are: uutils' `stat` rounds `%.9Y` and `%.9Z`
# to 100 ns, so no listed file fitted its line, and every one was made new and compiled again (S1749).
# A birth is read from `%w`: uutils' `%.9W` is whole seconds, so a directory made in the second of the last look read as made before it
# (S1986); and `find`'s `%B@` is now and then -1 here (bfs 4.1.1).
# The second is `same_code.rs`'s WRITING: an editor writes a file beside the old one and renames it
_put_back() {
  local dir=$tree/.git line p under
  [ ! -f "$dir" ] || { read -r line < "$dir"; dir=${line#gitdir: }; case $dir in /*) ;; *) dir=$tree/$dir ;; esac; }
  while IFS= read -r line; do
    case $line in /*/) ;; *) printf '%s\n' "$line"; continue ;; esac
    under=(); for p in "${paths[@]}"; do [[ $p/ != "$line"* ]] || under+=("$p"); done
    [ "${#under[@]}" -gt 0 ] || under=("$line")
    find "${under[@]}" -type f 2>/dev/null
  done < <({ find "$@" -maxdepth 0 -printf '+%T@ %C@ %p\n'; stat -c '%.9Y %.9Z %W %i %A %w|%n' -- "$since" "$@"; } 2>/dev/null | GIVEN=$dir/given-times LIST=$stamp.looked TREE=$tree/ awk '
    # ten decimals, the tenth a 0
    function nanos(t) { return substr(t, 1, index(t, ".") + 9) }
    function keep(entry) { if (entry != "") known[substr(entry, index(entry, " ") + 1)] = entry + 0 }
    BEGIN {
      while ((getline line < ENVIRON["GIVEN"]) > 0) given[line] = 1
      if ((getline line < ENVIRON["LIST"]) > 0) { listed = 1; n = split(line, first, "|"); for (i = 1; i <= n; i++) keep(first[i]) }
      while ((getline line < ENVIRON["LIST"]) > 0) keep(line)
      tree = ENVIRON["TREE"]
    }
    /^[+]/ { exact[substr($0, length($1 " " $2) + 2)] = nanos(substr($1, 2)) " " nanos($2); next }
    !told++ { since = $1 + 0; next }
    {
      bar = index($0, "|"); path = substr($0, bar + 1); rel = path; said = substr($0, 1, bar)
      born = $3 + (match(said, /:[0-9][0-9][.][0-9]+/) ? substr(said, RSTART + 3, RLENGTH - 3) : 0)
      if (index(path, tree) == 1) rel = substr(path, length(tree) + 1)
      if ((exact[path] " " rel) in given) next
      if ($5 !~ /^d/) { if ($2 - $1 >= 1) print path; next }
      print "=" $4 " " path
      if (listed ? known[path] != $4 && born < since : $1 != $2) print path "/"
    }')
}
