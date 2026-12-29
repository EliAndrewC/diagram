// The README a call brings or takes with a directory, on a repository held in memory; `rsync` and `find` are the real ones.

use serde_json::json;

use super::super::hit;
use karo_hooks::protocol::Event;

// A repository of the tree at `<root>/wt`, a README of the GM's in `docs/sub`, one the project ignores in `out`, and beside it `x`, what a
// call brings: a README below it, one in a checkout of its own, and a link to a directory.
fn laid(root: &std::path::Path) -> String {
    for (rel, text) in [
        ("wt/.gitignore", "out\n"),
        ("wt/docs/sub/README.md", "the GM's"),
        ("wt/docs/a.md", "a"),
        ("wt/plain/a.md", "a"),
        ("wt/out/README.md", "a package's"),
        ("x/deep/README.md", "brought"),
        ("x/deep/b.md", "b"),
        ("x/own/.git/HEAD", "another project's"),
        ("x/own/README.md", "another project's"),
        ("y/b.md", "b"),
        ("y/.hid/README", "hidden"),
        ("z/own/.git/HEAD", "another project's"),
        ("z/own/README.md", "another project's"),
        ("same/README.md", "the GM's"),
    ] {
        let at = root.join(rel);
        std::fs::create_dir_all(at.parent().unwrap_or(root)).unwrap_or_default();
        std::fs::write(at, text).unwrap_or_default();
    }
    std::os::unix::fs::symlink(root.join("x"), root.join("z/link")).unwrap_or_default();
    let at = root.join("wt").to_string_lossy().into_owned();
    for args in [
        &["init", "-q"][..],
        &["add", ".gitignore", "docs", "plain"],
        &["commit", "-qm", "one"],
    ] {
        karo_os::testkit::git::run(&at, args);
    }
    at
}

// What each of `cmds`, run in the tree of `laid`, is refused for: the README's path below the tree. `S` in a command is the directory
// beside it.
fn asked<'a>(cmds: &[&'a str]) -> Vec<(&'a str, Option<String>)> {
    let d = karo_os::testkit::dir("readme-by-tree");
    let root = d.path().to_string_lossy().into_owned();
    let top = laid(d.path());
    let ask = |cmd: &&'a str| {
        let e = Event {
            name: "PreToolUse".to_owned(),
            input: json!({"tool_name": "Bash", "tool_input": {"command": cmd.replace("S/", &format!("{root}/"))}, "cwd": top}),
        };
        let found = hit(&e, &root, "/home/u");
        (*cmd, found.map(|f| f.replace(&format!("{top}/"), "")))
    };
    cmds.iter().map(ask).collect()
}

fn refused(cases: &[(&str, &str)]) {
    let cmds: Vec<&str> = cases.iter().map(|c| c.0).collect();
    let mut got = asked(&cmds);
    got.retain(|(cmd, found)| !cases.contains(&(cmd, found.as_deref().unwrap_or_default())));
    assert!(got.is_empty(), "not refused for its README: {got:#?}");
}

fn passed(cmds: &[&str]) {
    let mut got = asked(cmds);
    got.retain(|(_, found)| found.is_some());
    assert!(got.is_empty(), "refused: {got:#?}");
}

// A README inside a directory that is copied or moved into the tree passed: `cp -r /tmp/x docs/` names none (S2075).
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn a_readme_a_copied_directory_brings_is_a_hit() {
    refused(&[
        ("cp -r S/x docs/", "docs/x/deep/README.md"),
        ("cp -a S/x docs", "docs/x/deep/README.md"),
        ("cp --recursive S/x docs/new", "docs/new/deep/README.md"),
        ("cp -r S/x/. docs/", "docs/deep/README.md"),
        ("cp -r S/x/* docs/", "docs/deep/README.md"),
        ("cp -r S/x/own/. docs/", "docs/README.md"),
        ("cp -rt docs S/y S/x", "docs/y/.hid/README"),
        ("cp S/x/deep/*.md docs/", "docs/README.md"),
        (
            "if true; then sudo cp -r S/x docs/; fi",
            "docs/x/deep/README.md",
        ),
        ("bash -c 'cp -r S/x docs/'", "docs/x/deep/README.md"),
        ("F=S/x; cd docs && cp -r $F .", "docs/x/deep/README.md"),
        ("mv S/x docs/", "docs/x/deep/README.md"),
        (
            "cp -r S/x docs/ && cp -r S/y docs/",
            "docs/x/deep/README.md",
        ),
    ]);
    passed(&[
        "cp S/x docs/",
        "cp -r S/y/*.md docs/",
        "cp -r S/z docs/",
        "cp -r S/z/link docs/",
        "cp -r S/x/own docs/",
        "cp -r S/gone docs/",
        "cp -r S/x out/",
        "cp -r S/x S/y",
        "cp -r docs S/y",
        "cp -r S/same/. docs/sub/",
        "read D; cp -r S/x $D/",
        "cp",
        "sudo",
        "echo cp -r S/x docs/",
    ]);
}

// What `rsync` brings and what its `--delete` removes passed too; it is asked by its own dry run, so what it leaves out passes (S2075).
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn a_readme_an_rsync_writes_or_deletes_is_a_hit() {
    refused(&[
        ("rsync -a S/x/deep/ docs/", "docs/README.md"),
        ("rsync -aq --quiet -q S/x docs", "docs/x/deep/README.md"),
        ("rsync -a --delete S/y/ docs/", "docs/sub/README.md"),
        (
            "rsync -a --out-format=%f --exclude '*.txt' S/x/* docs/",
            "docs/deep/README.md",
        ),
        ("rsync S/x/deep/README.md S/y/b.md docs/", "docs/README.md"),
        (
            "rsync -a --remove-source-files docs/ S/y/",
            "docs/sub/README.md",
        ),
    ]);
    passed(&[
        "rsync -a S/y/b.md docs/",
        "rsync -an --delete S/y/ docs/",
        "rsync -a --dry-run S/x/ docs/",
        "rsync -a --exclude README.md --exclude .hid S/x/ docs/",
        "rsync -a --delete S/y/ out/",
        "rsync -a S/x/ S/y/",
        "rsync -a h:x/ docs/",
        "rsync -a S/x/ h:docs/",
        "rsync -a docs/ S/y/",
        "rsync -a --remove-source-files plain/ S/y/",
        "rsync -a --remove-source-files S/x/ S/y/",
        "read D; rsync -a S/x/ $D/",
        "rsync S/x/deep/*DME.md notes.md",
        "rsync",
        "rsync -a --exclude",
    ]);
}

// What a `find` deletes passed, by its own action or by the program it hands its files to; what its tests leave out passes (S2075).
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn a_readme_a_find_deletes_is_a_hit() {
    let gone = "docs/sub/README.md";
    refused(&[
        ("find docs -name '*.md' -delete", gone),
        ("find -name '*.md' -delete", gone),
        ("find . -path './docs/*' -type f -print -delete", gone),
        ("find -L doc* -mindepth 1 -delete", gone),
        ("find docs/sub/README.md -delete", gone),
        ("find docs -type f -exec rm -f {} +", gone),
        (
            "find docs -type f -exec grep -q GM {} \\; -exec rm {} \\;",
            gone,
        ),
        ("find docs \\( -name x -o -name '*.md' \\) -delete", gone),
        ("find docs -name sub -exec rm -rf {} \\;", gone),
        ("find docs -name sub -exec mv {} S/y \\;", gone),
        ("find docs -name a.md -o -name '*.md' | xargs rm", gone),
        ("find docs -type f -print0 | xargs -0 rm -f", gone),
        ("find docs -type f -printf '%p\\n' | xargs rm", gone),
        ("find docs -name sub | xargs rm -r", gone),
        ("cd docs && find . -name '*.md' -delete", gone),
    ]);
    passed(&[
        "find docs -name '*.md'",
        "find docs -name '*.md' -exec cat {} +",
        "find docs -name a.md -delete",
        "find docs -name a.md -fprint S/y/said -fprintf S/y/said2 %p -delete",
        "find docs -name sub | xargs rm",
        "find docs -name '*.md' | xargs cat",
        "find plain out -delete",
        "find S/x -delete",
        "find S/wt -delete",
        "find docs -name '*.md'; echo a | xargs rm",
        "ls | xargs rm",
    ]);
}

// The search asked in a `find`'s place runs nothing and writes nothing the command would have.
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn a_find_asked_changes_nothing() {
    let d = karo_os::testkit::dir("readme-by-tree-asked");
    let top = laid(d.path());
    let made = d.path().join("made");
    let made = made.to_string_lossy();
    let root = d.path().to_string_lossy();
    let cmd = format!("find docs -exec touch {made} \\; -fprint {made} -fls {made} -delete");
    let event = |cmd: &str| Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Bash", "tool_input": {"command": cmd}, "cwd": top}),
    };
    assert!(hit(&event(&cmd), &root, "/home/u").is_some());
    assert!(!std::path::Path::new(&*made).exists());
    assert!(std::path::Path::new(&format!("{top}/docs/sub/README.md")).exists());
    // a whole checkout may go, but not the main one
    let whole = event(&format!("find {top} -delete"));
    assert_eq!(hit(&whole, &root, "/home/u"), None);
    assert!(hit(&whole, &top, "/home/u").is_some());
}
