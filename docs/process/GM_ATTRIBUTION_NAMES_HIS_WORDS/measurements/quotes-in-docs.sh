#!/usr/bin/env bash
# Quotations of 60 characters or more with the GM named in the 200 characters before them, in the documents under docs/ that should
# point to his words: a line a file, its count first, then the total; HITS=1 prints each quotation instead. Quote marks are paired
# within a paragraph. A heading quoted after a file's name is a pointer and is not counted. Run from the root.
# Left out: the rulings file, the notes for the process reviewer, the decisions' folders (their own format holds those), data files.
set -euo pipefail
git ls-files 'docs/*.md' | grep -vE '^docs/(gm-rulings|process/[A-Z][A-Z_]+/|process/reviewer-notes)' |
  while IFS= read -r f; do
    HITS="${HITS:-}" perl -00 -CSD -ne '
      while (/"([^"]*)"/gs) {
        my ($q, $at) = ($1, $-[0]);
        my $b = substr($_, $at > 200 ? $at - 200 : 0, $at > 200 ? 200 : $at);
        next if length($q) < 60 || $b !~ /\bGM\b|\b[Hh]is words\b/ || $b =~ /\.md`?,?\s*$/;
        $c++; $q =~ s/\s+/ /g; print "$ARGV: $q\n" if $ENV{HITS};
      }
      END { print "$c\t$ARGV\n" if $c && !$ENV{HITS} }' "$f"
  done | if [ -n "${HITS:-}" ]; then cat; else sort -rn | awk -F'\t' '{ print; t += $1; k++ } END { printf "%d\ttotal, in %d files\n", t, k }'; fi
