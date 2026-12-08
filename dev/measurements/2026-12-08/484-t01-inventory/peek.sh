#!/usr/bin/env bash
# 484 T01 (spec US1 scenario 2, under its caps): a capped peek. .md: the non-blank lines of the first 40 lines, at most 1,200
# bytes, plus at most 30 heading lines cut to 90 characters. Other files: the first 2 lines cut to 200 characters.
# Usage: peek.sh <file> [small]  (small: a sample's peek, 500 bytes and 10 headings)
f=$1; b=1200; h=30; [ "${2:-}" = small ] && { b=500; h=10; }
case "$f" in
 *.md) head -n 40 "$f" | grep -v '^\s*$' | head -c $b | cut -c1-400; echo; echo "  [H]"; grep -E '^#{1,4} ' "$f" | head -n $h | cut -c1-90 | tr '\n' '|' ; echo;;
 *) head -n 2 "$f" | cut -c1-200;;
esac
