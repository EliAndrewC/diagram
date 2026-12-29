#!/usr/bin/env bash
# install-sccache.sh - the compiler cache a task's first build shares with the other trees (S1527), pinned by `sccache.pin` beside this
# script: its release archive downloaded once from the project's GitHub releases into ~/.cache/karo-sccache/<version>/, its SHA-256 checked.
# setup-dev-env.sh runs it; it runs alone too, and is idempotent.
set -euo pipefail
HERE=$(cd "${BASH_SOURCE[0]%/*}" && pwd)
# shellcheck source=sccache.pin
. "$HERE/sccache.pin"
NAME="sccache-v$SCCACHE_VERSION-x86_64-unknown-linux-musl"
DEST="$HOME/.cache/karo-sccache/$SCCACHE_VERSION"

if [ ! -x "$DEST/sccache" ]; then
    tmp=$(mktemp -d)
    trap 'rm -rf "$tmp"' EXIT
    curl -sSfL -o "$tmp/sccache.tgz" "https://github.com/mozilla/sccache/releases/download/v$SCCACHE_VERSION/$NAME.tar.gz"
    got=$(sha256sum "$tmp/sccache.tgz" | cut -d' ' -f1)
    if [ "$got" != "$SCCACHE_SHA256" ]; then
        echo "install-sccache: the download's SHA-256 is $got, not the pinned $SCCACHE_SHA256 - check sccache.pin" >&2
        exit 1
    fi
    tar -xzf "$tmp/sccache.tgz" -C "$tmp" --no-same-owner --no-same-permissions "$NAME/sccache"
    mkdir -p "$DEST"
    # put in place whole: a build looks for this file, and must not find half of it
    mv "$tmp/$NAME/sccache" "$DEST/sccache.new"
    mv "$DEST/sccache.new" "$DEST/sccache"
fi
"$DEST/sccache" --version >/dev/null
