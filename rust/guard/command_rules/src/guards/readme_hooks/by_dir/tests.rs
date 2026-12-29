// The README reached through a directory, on a repository held in memory.

use serde_json::json;

use super::super::hit;
use karo_hooks::protocol::Event;

// A repository of the tree with a tracked README in `docs`, an untracked one in `new`, an ignored one in `out`,
// and a `plain` directory with none.
fn held(root: &std::path::Path) -> String {
    let top = root.join("wt");
    for (rel, text) in [
        (".gitignore", "out\n"),
        ("docs/sub/README.md", "the GM's"),
        ("docs/a.md", "a"),
        ("plain/a.md", "a"),
        ("new/README.md", "the GM's, not yet added"),
        ("out/README.md", "a package's"),
    ] {
        let at = top.join(rel);
        std::fs::create_dir_all(at.parent().unwrap_or(root)).unwrap_or_default();
        std::fs::write(at, text).unwrap_or_default();
    }
    let at = top.to_string_lossy().into_owned();
    for args in [
        &["init", "-q"][..],
        &["add", ".gitignore", "docs", "plain"],
        &["commit", "-qm", "one"],
    ] {
        karo_os::testkit::git::run(&at, args);
    }
    at
}

// A README a call reaches only through a directory or a glob it names is refused as one it names is: `rm -r docs` and `cp README.md docs/`
// passed (S1466).
// Asserts README_WRITTEN_BY_GM.readme_refused.
// Asserts README_WRITTEN_BY_GM.destination_judged.
#[test]
fn a_readme_reached_through_a_directory_is_a_hit() {
    let d = karo_os::testkit::dir("readme-by-dir");
    let main = d.path().to_string_lossy().into_owned();
    let top = held(d.path());
    std::os::unix::fs::symlink(format!("{top}/docs"), format!("{top}/link")).unwrap_or_default();
    let ask = |cmd: &str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": top}),
        };
        hit(&e, &main, "/home/u")
    };
    let missed: Vec<_> = [
        ("rm -r docs", "docs/sub/README.md"),
        ("sudo rm --recursive -f docs/", "docs/sub/README.md"),
        ("rm -rf plain docs", "docs/sub/README.md"),
        ("D=docs; rm -rf $D", "docs/sub/README.md"),
        ("bash -c 'rm -rf docs'", "docs/sub/README.md"),
        ("rm -rf new", "new/README.md"),
        ("rm -rf do*", "docs/sub/README.md"),
        ("rm docs/sub/*.md", "docs/sub/README.md"),
        ("mv docs old", "docs/sub/README.md"),
        ("mv docs /tmp/old", "docs/sub/README.md"),
        ("mv -t plain docs", "docs/sub/README.md"),
        ("git rm -r docs", "docs/sub/README.md"),
        ("git rm -r .", "docs/sub/README.md"),
        ("git -C docs rm -r sub", "docs/sub/README.md"),
        ("git mv docs old", "docs/sub/README.md"),
        ("git checkout HEAD~1 -- docs", "docs/sub/README.md"),
        ("git restore -s HEAD~1 docs", "docs/sub/README.md"),
        ("git clean -fd new", "new/README.md"),
        ("git clean -fd", "new/README.md"),
        ("git clean -fde a.md", "new/README.md"),
        ("cp /tmp/README.md docs/", "docs/README.md"),
        ("cp /tmp/README.md docs", "docs/README.md"),
        ("cp /tmp/a.md /tmp/README.md far", "far/README.md"),
        ("mkdir far && cp /tmp/README.md far", "far/README.md"),
        ("cp -t docs /tmp/README.md", "docs/README.md"),
        ("cp -vtdocs /tmp/README.md", "docs/README.md"),
        ("D=docs; cp -t $D /tmp/README.md", "docs/README.md"),
        (
            "cp --target-directory docs /tmp/README.md",
            "docs/README.md",
        ),
        ("mv /tmp/README.md docs/", "docs/README.md"),
        (
            "mv --target-directory=docs /tmp/README.md",
            "docs/README.md",
        ),
        ("rsync -at /tmp/README.md docs/", "docs/README.md"),
        ("install -m 644 /tmp/README.md docs/", "docs/README.md"),
    ]
    .into_iter()
    .filter(|(cmd, found)| ask(cmd) != Some(format!("{top}/{found}")))
    .collect();
    assert!(missed.is_empty(), "passed: {missed:#?}");
    // the main checkout holds the only copy
    let e = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": "rm -rf wt"}, "cwd": main}),
    };
    assert!(hit(&e, &top, "/home/u").is_some());
    let into = format!("cp -t {top}/docs /tmp/README.md");
    assert_eq!(ask(&into), Some(format!("{top}/docs/README.md")));
    for cmd in [
        "rm -rf plain",
        "rm docs/a.md docs/*.txt",
        "rm docs",
        "rm docs/*",
        // a link goes alone, an ignored file is a build's, and a whole checkout leaves the project its text
        "rm -rf link",
        "rm -rf out",
        "rm -rf ../wt",
        "rm -rf gone",
        "rm -rf /tmp/karo-none",
        "mv plain old",
        "mv old docs",
        "git rm -r plain",
        "git rm -r docs ':(exclude)docs/sub/README.md'",
        "git rm -rn docs",
        "git rm --cached",
        "git mv plain docs",
        "git checkout -- docs",
        "git checkout docs-branch",
        "git clean -nd new",
        "git clean -fd docs",
        "git clean -fdX",
        "git clean -fde README.md",
        "git clean -fd -enew",
        "git clean -fd --exclude=new/",
        "git clean -fd --exclude 'READ*'",
        "git merge-file docs/a.md b.md c.md",
        "cp docs/sub/README.md /tmp/",
        "cp -t /tmp docs/sub/README.md",
        "install -ostaff /tmp/README.md notes.md",
        "cp /tmp/README.md notes.md",
        "install -m 644 /tmp/README.md notes.md",
        "rsync -e ssh h:README.md notes.md",
        "cp /tmp/a.md docs/",
        "read D; cp -t docs $D/a.md",
        "cd $(cat x) && cp -t docs /tmp/README.md",
        "chmod -R a+r docs",
        "echo x > docs/a.md",
    ] {
        assert_eq!(ask(cmd), None, "{cmd}");
    }
}
