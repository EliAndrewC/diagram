// The whole-disk rule's readings: the searches it refuses, and what it must pass.

use std::path::Path;

use super::whole_disk;

fn said(cmd: &str) -> String {
    whole_disk(cmd, Path::new("/diagram")).unwrap_or_default()
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
#[test]
fn a_search_over_the_whole_container_is_refused() {
    for cmd in [
        "find / -name \"l7r_gate_reviews-*\"",
        "find / -name \"l7r_tree_walk-*\" -type f -perm -u+x -mmin -30",
        "find / -not -path '/proc/*' -name x 2>/dev/null",
        "find -L / /diagram -name x",
        "find 2> /dev/null / -name x",
        "find // \\( -name a -o -name b \\)",
        "find /* -name x",
        "find / -maxdepth 3 -name x",
        "find / -maxdepth",
        "bfs / -name x",
        "/usr/bin/find / -name x",
        "du -sh /",
        "du -d 1 / | sort -h",
        "du -x --max-depth 1 /",
        "grep -rn pat /",
        "grep -R --include='*.rs' -e pat /",
        "grep --recursive -m 3 pat /etc /",
        "egrep -rA3 pat /",
        "rg pat /",
        "rg --max-depth=3 pat /",
        "rg --files /",
        "rg -- -pat /",
        // where it stands in a command
        "cd /tmp && find / -name x",
        "ls | xargs -n 1 echo; find / -name x | head -1",
        "p=$(find / -name x | head -1); echo $p",
        "echo \"at $(find / -name x)\"",
        "timeout 60 find / -name x",
        "nice -n 19 sudo -u root env A=b find / -name x",
        "for i in 1 2; do find / -name $i; done",
        "if find / -name x; then echo y; fi",
        // the shell standing in the root
        "cd / && find . -name x",
        "cd / && find -name x",
        "cd / && grep -r pat",
        "cd / && (cd /tmp; ls) && du -sh *",
    ] {
        assert!(said(cmd).contains("walks the whole container"), "{cmd}");
    }
    assert!(whole_disk("find . -name x", Path::new("/")).is_some());
    let named = said("timeout 9 bfs / -name x");
    assert!(named.contains("this `bfs` walks"), "{named}");
    assert!(named.contains("~/.cache/l7r-cargo-target/<tree>/debug/deps/<crate>-*"));
}

// Catches a refusal that leaves out a place the refused searches looked for, or prints a doubled brace or a broken line for one.
// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
#[test]
fn the_refusal_names_each_place_the_walks_looked_for() {
    let named = said("find / -name lane.jsonl");
    for place in [
        "`~/.cache/l7r-cargo-target/<tree>/{tool,debug}/`",
        "`~/.cache/l7r-tools/good/`",
        "`find /diagram/.git/[bl]* -maxdepth 3 -name '<name>'`; the hooks', `~/.claude/guard-log/`",
        "`ls /tmp/claude-*/*/*/tasks/<id>.output`",
        "`make archive-find KEY=<key>`",
        "`/diagram/.tooling/{source-archive,page-cache}/<its first 2>/<hash>`",
    ] {
        assert!(named.contains(place), "{place}: {named}");
    }
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
#[test]
fn a_search_of_a_folder_a_shallow_one_and_a_mention_pass() {
    for cmd in [
        "find /diagram/rust -name x",
        "find /tmp -maxdepth 1",
        "find / -maxdepth 2 -name x",
        "find / -maxdepth 1",
        "find . -name x",
        "find -name x",
        "find /diagram -path / -prune",
        "find \"$d/\" -name x",
        "du -sh /diagram",
        "du -sh",
        "ls /",
        "rg pat",
        "rg -d 1 pat /",
        "rg --max-depth 2 pat /",
        "rg pat /diagram",
        "grep pat /",
        "grep -r / docs",
        "grep -r pat",
        "grep -r pat - docs",
        "cat x | grep pat",
        // the shell back out of the root
        "cd / && cd /tmp && find . -name x",
        "(cd / && ls) && find . -name x",
        "cd; find . -name x",
        // a mention
        "echo 'find / -name x'",
        "git commit -m \"no more find / walks\"",
        "git commit -F - <<'EOF'\nfind / -name x\nEOF",
        "grep -n 'find / -name' docs/a.md",
        "ls  # find / -name x",
        "echo find",
        "A=find",
    ] {
        assert_eq!(said(cmd), "", "{cmd}");
    }
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.whole_disk.
#[test]
fn a_pkill_of_a_find_by_its_command_line_is_refused() {
    for cmd in [
        "pkill -f \"find / -name l7r\"",
        "pkill -9 -f '^find /'",
        "pkill --signal KILL --full '[f]ind / -name'",
        "pkill -u agent -f find",
    ] {
        assert!(said(cmd).contains("runs `find` as `bfs`"), "{cmd}");
    }
    for cmd in [
        "pkill -f '^bfs / -name x'",
        "pkill -f findutils",
        "pkill find",
        "pkill -f",
        "echo \"pkill -f 'find /'\"",
    ] {
        assert_eq!(said(cmd), "", "{cmd}");
    }
}
