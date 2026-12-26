#!/usr/bin/env bash
# the findings of a rendered stderr: "<lint> <file>:<line>" a diagnostic, unique, sorted
awk '/^(error|warning)(\[[^]]*\])?: /{msg=$0; loc=""} /^ *--> /{loc=$2} /index.html#/{n=split($0,a,"#"); if (loc!="") print a[n], loc; loc=""}' "$1" | sort -u
