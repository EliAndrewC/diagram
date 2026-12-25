#!/bin/sh
# Whether each build cache was kept from before this container (read only).
printf 'cache\tmounted\tfolder\tfiles\tolder than the container\n'
for pair in .cargo-cache:l7r-cargo-target .tools-cache:l7r-tools; do
  folder=/diagram/${pair%%:*} cache=$HOME/.cache/${pair#*:}
  mounted=no; mountpoint -q "$cache" && mounted=yes
  stands=missing; [ -d "$folder" ] && stands=there
  files=$(find "$cache" -maxdepth 4 -type f 2>/dev/null | wc -l)
  older=$(find "$cache" -maxdepth 4 -type f ! -newer /run/.containerenv 2>/dev/null | wc -l)
  printf '%s\t%s\t%s\t%s\t%s\n' "${pair#*:}" "$mounted" "$stands" "$files" "$older"
done
