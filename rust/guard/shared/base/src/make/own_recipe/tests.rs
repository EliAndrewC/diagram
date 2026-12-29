// Which make calls bring a makefile or a recipe of their own.

use super::gives_own_recipe;

// Catches a spelling or a place of the option that make takes and the reading misses.
#[test]
fn an_own_makefile_or_recipe_is_seen_in_every_spelling_and_place() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.makefile_own.
    for cmd in [
        "make --eval='x: ; ls' x",
        "make --eval 'x: ; ls' x",
        "make -s --ev='x: ; ls' x",
        "make -E 'x: ; ls' x",
        "make -sE'x: ; ls' x",
        "make '--eval=x: ; ls' x",
        "make \"-Ex: ; ls\" x",
        "make x --eval='x: ; ls'",
        "cd a && env -u MAKEFLAGS make -C b --eval='x: ; ls' x",
        "make -s \\\n  --eval='x: ; ls' x",
        "bash -c \"make --eval=x:\\;ls x\"",
        "out=$(make --eval='x: ; ls' x)",
        "make quick; make --eval='x: ; ls' x",
        "make -f /tmp/x y",
        "make quick -f /tmp/x",
        "make -C dir -f /tmp/x",
        "make -f/tmp/x y",
        "make -sf /tmp/x y",
        "make \"-f\" /tmp/x y",
        "make --fil=/tmp/x y",
        "make --makefile /tmp/x y",
        "/usr/bin/make -f /tmp/x y",
        "make A=$(ls) -f /tmp/x y",
        "make A=`ls` -f /tmp/x y",
        "make x T='it'\\''s' -f /tmp/x",
        "make x T=\\' -f /tmp/x U=\\'",
    ] {
        assert!(gives_own_recipe(cmd), "{cmd}");
    }
}

// Catches correct work refused: another program's option beside the call, a mention, and make's options that only look alike.
#[test]
fn another_command_s_option_or_a_mention_is_none() {
    // Asserts EVERYTHING_RUNS_THROUGH_MAKE.makefile_own.
    for cmd in [
        "make quick",
        "ls -f",
        "make -C files -Cfiles -j4 -Oline -k x",
        "make --max-load=2 --environment-overrides --no-print-directory x",
        "make apply-edits FROM=$(readlink -f a/b)",
        "make x T=$(grep -oE '^T[0-9]+' $(ls -f)) Q=1",
        "make x T=`readlink -f a`",
        "echo `make x` -f",
        "make x < <(grep -f a b)",
        "make x | grep -f words",
        "make x; rm -f a",
        "make x -- -f",
        "make task-add TITLE=\"make --eval='x: ; ls' x passes\"",
        "make task-add WHY='the guard'\\''s' TITLE='the GM'\\''s words, by git clean -fd: found' 2>&1 | tail -12",
        "grep -rn 'make -f x' docs",
        "echo make --eval=x",
        "scripts/gates/karo-gate.sh rust test -f; make x",
    ] {
        assert!(!gives_own_recipe(cmd), "{cmd}");
    }
}
