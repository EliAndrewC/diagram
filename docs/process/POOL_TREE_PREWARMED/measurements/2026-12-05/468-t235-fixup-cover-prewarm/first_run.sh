#!/usr/bin/env bash
# 468 T235: from fixups.sh's output (stdin), one line a fix-up (repeated briefs of one repair counted once, by its first):
# its FIRST make crate-checks coverage build - the cover-build Phase lines from the first one on that follow each other
# within 2 s (one run's families) - summed: lines, crates, compiled, seconds; and its pre-warm's own builds in the window.
awk -F'\t' '
  function secs(t) { split(t, a, ":"); return a[1]*3600 + a[2]*60 + a[3] }
  function flush() { if (rep != "") printf "%s\t%s\t%s\tfirst_run_lines=%d\tcrates=%d\tcompiled=%d\tsecs=%d\tcode=%s\tprewarm_builds=%d\n", rep, tree, start, nl, cr, comp, s, code, pw }
  /^r[0-9]+\t/ { if (seen[$1]++) { skip = 1; next } skip = 0; flush(); rep = $1; tree = $2; start = substr($3, 1, 20); nl = 0; cr = 0; comp = 0; s = 0; code = "-"; done = 0; last = -1; pw = 0; next }
  skip { next }
  $1 == "  prewarm" { pw++; next }
  $1 == "  cover-build" && !done {
    split($3, c, "="); split($4, k, "="); split($5, x, "="); split($6, d, "=")
    t = secs($2)
    if (last >= 0 && t - last > 2) { done = 1; next }
    nl++; cr += c[2]; comp += (k[2] == "null" ? 0 : k[2]); s += x[2]; code = (code == "-" || code == 0) ? d[2] : code; last = t + x[2]
  }
  END { flush() }'
