// The whole-history rule's readings: the searches it refuses, each with the command filled in, and what it must pass.

use karo_os::tempdir::TempDir;

use super::whole_history;

// A tree with the target and `rust/a.rs` in it, and beside it another repository without.
fn world() -> TempDir {
    let d = TempDir::new("history-search");
    for dir in ["tree/.git", "tree/rust", "tree/scripts/make", "other/.git"] {
        std::fs::create_dir_all(d.join(dir)).unwrap();
    }
    let makefile = "a:\n\nword-origin: ##\n";
    // the target stands in a file the Makefile includes (S1813)
    std::fs::write(d.join("tree/Makefile"), "include $(MAKE_PARTS)x.mk\n").unwrap();
    std::fs::write(d.join("tree/scripts/make/x.mk"), makefile).unwrap();
    std::fs::write(d.join("tree/rust/a.rs"), "").unwrap();
    d
}

// What the rule says of `cmd` run in the tree, `<T>` standing for the tree's path.
fn said(d: &TempDir, cmd: &str) -> String {
    let tree = d.canonicalize().unwrap().join("tree");
    let at = tree.to_string_lossy();
    whole_history(&cmd.replace("<T>", &at), &tree)
        .unwrap_or_default()
        .replace(&*at, "<T>")
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_history.
#[test]
fn a_search_of_the_whole_history_is_refused_with_its_own_word() {
    let d = world();
    for (cmd, make) in [
        (
            "git log --format='%h %ad %s' --date=short -S'RESET_BOUND' -- .",
            "make word-origin WORD=\"RESET_BOUND\"`",
        ),
        (
            "git log --oneline -Srecipe-comment-substitution",
            "make word-origin WORD=\"recipe-comment-substitution\"`",
        ),
        (
            "git log -S 'two words' HEAD | tail -1",
            "make word-origin WORD=\"two words\"`",
        ),
        ("git log -G'a.*b' --all", "make word-origin WORD=\"a.*b\"`"),
        (
            "git log -S'say \"it'\\''s\"'",
            "make word-origin WORD='say \"it'\\''s\"'`",
        ),
        (
            "for w in a b; do git log -S\"$w\"; done",
            "make word-origin WORD=\"$w\"`",
        ),
        (
            "git --config-env a=B log -Sx",
            "make word-origin WORD=\"x\"`",
        ),
        ("git --attr-source HEAD log -Sx", "WORD=\"x\"`"),
        ("git log -S", "make word-origin WORD=\"\"`"),
        ("git log -Sx -- ':!specs'", "WORD=\"x\"`"),
        ("git log -Sx -- <T>", "WORD=\"x\"`"),
        ("git log -Sx -- rust :/", "WORD=\"x\"`"),
        ("git log -Sx -- '*'", "WORD=\"x\"`"),
        ("git log -Sx .", "WORD=\"x\"`"),
        ("cd rust && git log -Sx -- ..", "WORD=\"x\"`"),
        (
            "(cd /; ls); timeout 60 git --no-pager -c a=b log -Sx",
            "make word-origin WORD=\"x\"`",
        ),
        // the shell elsewhere: the tree named
        (
            "cd rust && git log -Sx",
            "make -C <T> word-origin WORD=\"x\"`",
        ),
        (
            "cd / && git -C <T> log -Sx",
            "make -C <T> word-origin WORD=\"x\"`",
        ),
        (
            "echo \"$(git -C <T>/rust log -Sx)\"",
            "make word-origin WORD=\"x\"`",
        ),
    ] {
        let refused = said(&d, cmd);
        assert!(
            refused.starts_with("BLOCKED: ") && refused.contains(make),
            "{cmd}: {refused}"
        );
    }
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_history.
#[test]
fn a_search_of_a_path_another_repository_and_a_mention_pass() {
    let d = world();
    for cmd in [
        "git log -Sx -- rust",
        "git log -Sx -- rust/a.rs ':!specs'",
        "git log -Sx rust/a.rs",
        "git log -Sx -- gone.rs",
        "git log -Sx -- ':(top)rust'",
        "cd rust && git log -Sx -- .",
        "cd rust && git log -Sx -- '*'",
        "git log --oneline -5",
        "git log --grep=T42",
        "git log --stat -- .",
        "git diff -Sx; git log -1",
        "git -C ../other log -Sx",
        "git -C ../none log -Sx",
        "git -C / log -Sx",
        "git -C",
        "git --version; echo log -S",
        "echo 'git log -Sx'",
        "git commit -F - <<'EOF'\ngit log -Sx\nEOF",
        "grep -n 'git log -S' a.md",
        "ls",
    ] {
        assert_eq!(said(&d, cmd), "", "{cmd}");
    }
}
