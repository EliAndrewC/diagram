// The rm rule's readings: the targets Claude Code asked permission for when tried, and what ran.

use super::asked_target;

// Would catch a form that prompted when tried on 2026-12-29 let through to its 120 s wait.
// Asserts SHELL_COMMAND_CHECKED_FIRST.rm_prompt.
#[test]
fn a_target_that_raises_the_prompt_is_refused_with_what_to_write() {
    for (cmd, named) in [
        ("O=$(echo /t/d); rm -f $O/*\necho x", "`$O/*`"),
        ("cd /t; S=/t/d; rm -f \"$S\"/*.txt", "`${name:?}`"),
        ("S=/t/d; rm $S/{a,b}-*.png", "`${name:?}`"),
        ("T=/t/d; for f in a b; do rm -f $T/$f; done", "`$T/$f`"),
        ("S=/t/d; rm -r ${S}/$(ls $S | head -1)", "`${name:?}`"),
        ("cd /t; rm -f \"$S/$f\"", "`\"$S/$f\"`"),
        ("cd /t; rm -f a $S/?.txt $S/[ab].txt", "`$S/?.txt`"),
        ("cd /t && rm -rf *", "full path"),
        ("rm -f ./*", "`./*`"),
        ("cd /t; rm -f d/e/*", "`d/e/*`"),
        ("cd /t; rmdir d/none/* 2>/dev/null", "full path"),
    ] {
        let said = asked_target(cmd).unwrap_or_default();
        let held = said.starts_with("BLOCKED") && said.contains(named);
        assert!(held, "{cmd}: {said}");
    }
}

// Would catch a refusal of what runs: the ways out the message names, and a target that stays under a named folder.
// Asserts SHELL_COMMAND_CHECKED_FIRST.rm_prompt.
#[test]
fn a_target_that_runs_unasked_passes() {
    for cmd in [
        "cd /t; S=/t/d; rm -f ${S:?}/*.txt \"${S:?}\"/*",
        "T=/t/d; for f in a b; do rm -f \"${T:?}/$f\"; done",
        "x=$(cat /t/none); rm -rf \"${x:?}\"",
        "cd /t; rm -f /t/d/* *.txt d/*.txt a/b* d/",
        "cd /t; rm -f $S/a.txt $S/x* $S/x/* $S-*.txt \"$S\"",
        "rm -f d/*",
        "rm -r \"$(cat /t/none)/x\"; rm -f \"$(ls -t a/*.json | head -1)\"",
        // text, not a command
        "cd /t; echo 'rm -rf *'; cat > f <<'E'\nrm -rf $J/*\nE",
        "cd /t; ls $S/* *",
    ] {
        assert_eq!(asked_target(cmd), None, "{cmd}");
    }
}
