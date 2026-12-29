#!/bin/sh
# PROCESS: CONTAINER_MISSING_PROGRAM_SUDO.names_kept
# keep-commands.sh before|after: a package one session installs leaves the command names every tree uses pointing where they did (S1531).
# On 2026-12-25 one builder's `apt-get install gawk` made `awk` gawk for the whole container, and every batch that tested
# rust/guard/builders was red until it was found (r720). dpkg itself runs this before and after each of its runs (setup-dev-env.sh writes
# the two lines in /etc/dpkg/dpkg.cfg.d/), so an install by apt, by dpkg, by a script or in the background is covered alike, and what it
# says stands in the install's own output.
# LEFT ALONE: a name new with the package; a name whose old program is no longer registered (removed or upgraded away); an
# `update-alternatives` a session runs itself, which is no dpkg run. So a name is moved on purpose by that command, after the install.
# It never fails: dpkg would call the install failed.
KEPT="${KEEP_COMMANDS_STATE:-/run/karo-command-names}"
case "${1:-}" in
before) update-alternatives --get-selections >"$KEPT" 2>/dev/null ;;
after)
    [ -s "$KEPT" ] || exit 0
    while read -r name _ was; do
        now=$(update-alternatives --query "$name" 2>/dev/null | sed -n 's/^Value: //p')
        [ "$now" != "$was" ] || continue
        update-alternatives --list "$name" 2>/dev/null | grep -qxF -- "$was" || continue
        if update-alternatives --set "$name" "$was" >/dev/null 2>&1; then
            echo "keep-commands: this install made \`$name\` $now for every tree; put back to $was. Call the new one by its own path."
        else
            echo "keep-commands: this install made \`$name\` $now for every tree. Put it back: sudo update-alternatives --set $name $was"
        fi
    done <"$KEPT"
    rm -f "$KEPT"
    ;;
esac
exit 0
