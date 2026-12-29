#!/bin/bash
# trial.sh <dir of cases.py> <effort> [page...]: each page read once by this tree's measure-reader, three at a time; reply and price in <effort>-<n>.json
d="$1"; e="$2"; shift 2
printf '%s\n' "${@:-1 2 3 4 5 6 7 8 9 10}" | tr ' ' '\n' | xargs -P 3 -I{} sh -c '
  timeout 2700 claude -p "Read '"$d"'/page-{}.md whole. It names figures to be measured, and the form of the answer. Measure them and answer in that form alone." \
    --agent measure-reader --effort '"$e"' --output-format json --permission-mode bypassPermissions --disable-slash-commands --strict-mcp-config < /dev/null > '"$d"'/'"$e"'-{}.json 2> '"$d"'/'"$e"'-{}.err'
