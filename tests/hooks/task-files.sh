#!/usr/bin/env bash
# PROCESS: TASK_IS_ITS_OWN_FILE.line_not_read
# A suite's open tasks as the files they are. No tool reads an open task's line in a `tasks.md`, so a case that wrote one would test a
# feature with no open task, and pass where it expects silence. A suite writes its short list and then calls, with this file sourced:
#
#   task_files <feature dir>        the list's open tasks become the only task files the feature has
#   task_files <feature dir> add    they are added beside the ones it has
#
# `- [ ] T3 [perf] (waits: T2 lands) a title` in `451-x/tasks.md` becomes `451-x/tasks/F451.T3.md`: a tag the line opens with is a field, a
# bare one `yes`; the wait is its `waits-on`; `research:` and `verify:` under the box are fields, any other line there its text. The
# ticked lines and the GM's review line stay in the list. The Rust tests' own is `rust/guard/shared/os/src/testkit/tasks.rs`.
task_files() {
  local dir="${1%/}" name number
  name="${dir##*/}"; number=$((10#${name%%-*}))
  [ "${2:-}" = add ] || rm -rf "$dir/tasks"
  mkdir -p "$dir/tasks"
  awk -v home="F$number" -v dir="$dir/tasks" -v list="$dir/tasks.md.new" '
    function finish() { if (file) { printf "%s---\n\n%s", head, text > file; close(file); file = "" } }
    BEGIN { printf "" > list }
    /^- \[ \] T[0-9]/ {
      finish()
      id = $4; title = $0; sub(/^- \[ \] T[^ ]* ?/, "", title)
      fields = ""; text = ""; typed = 0
      while (match(title, /^\[[^]]*\] /)) {
        tag = substr(title, 2, RLENGTH - 3); title = substr(title, RLENGTH + 1)
        if (!index(tag, ": ")) tag = tag ": yes"
        if (tag ~ /^type: /) typed = 1
        fields = fields tag "\n"
      }
      if (match(title, /^\(waits: T[0-9]+(, T[0-9]+)* lands?\) /)) {
        on = substr(title, 9, RLENGTH - 10); title = substr(title, RLENGTH + 1)
        sub(/ lands?$/, "", on); gsub(/T/, home ".T", on)
        fields = fields "waits-on: " on "\n"
      }
      if (!typed) fields = "type: Check\n" fields
      head = "---\nid: " home "." id "\ntitle: " title "\n" fields
      file = dir "/" home "." id ".md"
      next
    }
    file && /^ +(research|verify): / { sub(/^ +/, ""); head = head $0 "\n"; next }
    file && /^ / { text = text $0 "\n"; next }
    { finish(); print > list }
    END { finish() }
  ' "$dir/tasks.md" && mv "$dir/tasks.md.new" "$dir/tasks.md"
}

# `task_done <feature dir> T3`: the open task T3 ticked, its file moved to `tasks/closed/` with what a tick writes in it.
task_done() {
  local dir="${1%/}" name file
  name="${dir##*/}"; file="F$((10#${name%%-*})).$2.md"
  mkdir -p "$dir/tasks/closed"
  sed '0,/^type: /s//verify: DONE.\n&/' "$dir/tasks/$file" > "$dir/tasks/closed/$file" && rm "$dir/tasks/$file"
}

# `task_files_only <feature dir>`: the short list as an open feature keeps its tasks now, each a file and no list left, which spec-lint
# refuses there (S1536): the open tasks by `task_files`, each `- [x] T3 title` line a file in `tasks/closed/`, any other line dropped.
task_files_only() {
  local dir="${1%/}" name home id title
  name="${dir##*/}"; home="F$((10#${name%%-*}))"
  task_files "$dir"
  rm -rf "$dir/tasks/closed"
  while read -r _ _ id title; do
    mkdir -p "$dir/tasks/closed"
    printf -- '---\nid: %s.%s\ntitle: %s\nverify: DONE.\ntype: Check\n---\n\n' "$home" "$id" "$title" > "$dir/tasks/closed/$home.$id.md"
  done < <(grep '^- \[x\] T[0-9]' "$dir/tasks.md")
  rm "$dir/tasks.md"
}
