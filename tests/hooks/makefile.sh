# makefile.sh - sourced by the guard suites (S1813): the project's Makefile with the pieces it includes, `scripts/make/<subject>.mk`. A
# suite that read or copied the root file alone would find none of the targets that stand in a piece.

# makefile_text ROOT: the Makefile of the tree at ROOT, each include line replaced by its piece; a piece that is missing is said and fails
makefile_text() {
  awk -v pieces="$1/scripts/make/" 'BEGIN { inc = "include $(MAKE_PARTS)" }
    index($0, inc) != 1 { print; next }
    { f = pieces substr($0, length(inc) + 1); while ((r = (getline line < f)) > 0) print line; close(f)
      if (r < 0) { print "makefile_text: no " f > "/dev/stderr"; exit 1 } }' "$1/Makefile"
}

# makefile_copy ROOT DIR: ROOT's Makefile and its pieces, copied into the tree at DIR
makefile_copy() { cp "$1/Makefile" "$2/" && mkdir -p "$2/scripts" && cp -r "$1/scripts/make" "$2/scripts/"; }

# project_copy ROOT DIR: what ROOT's project says of itself, `.settings/project/`, copied into the tree at DIR, each program it lists started by
# ROOT's own launcher. A made-up tree without it answers no question of the project's, and a gate takes that for an answer (F532.T92)
project_copy() {
  local gates; gates="$(cd "$1/scripts/gates" && pwd)" || return 1
  mkdir -p "$2/.settings/project" && cp "$1"/.settings/project/*.toml "$2/.settings/project/" && sed -i "s|\"scripts/gates/|\"$gates/|" "$2"/.settings/project/*.toml
}
