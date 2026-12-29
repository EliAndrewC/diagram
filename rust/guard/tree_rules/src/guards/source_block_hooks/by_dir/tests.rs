// A file holding a block reached through its directory, over a real repository.

use std::path::Path;

use super::held_by_dir;
use karo_os::tempdir::TempDir;
use karo_os::testkit::git::run;

const BLOCK: &str = "<!-- SOURCE: GM NOTES -->\nThe color of the sky.\n<!-- END SOURCE -->\n";

fn write(dir: &Path, name: &str, text: &str) {
    let path = dir.join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// `gm/f/request.md` holds a block and is tracked, `new/request.md` not yet, `out/request.md` is ignored; `in/` holds the files copied from.
fn repo() -> TempDir {
    let dir = TempDir::new("source-by-dir");
    let d = dir.path();
    for (name, text) in [
        (".gitignore", "out\n"),
        ("gm/f/request.md", BLOCK),
        ("gm/f/notes.md", "ours\n"),
        ("plain/a.md", "ours\n"),
        ("new/request.md", BLOCK),
        ("out/request.md", BLOCK),
        ("in/request.md", "ours\n"),
        ("in/other.md", "ours\n"),
    ] {
        write(d, name, text);
    }
    let at = d.to_str().unwrap();
    run(at, &["init", "-q"]);
    run(at, &["add", ".gitignore", "gm", "plain", "in"]);
    run(at, &["commit", "-qm", "one"]);
    dir
}

// Catches a command that takes or replaces the GM's words through a directory, which passed (S2089), and one refused that reaches none.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
#[test]
fn a_block_reached_through_its_directory_is_named() {
    let dir = repo();
    let d = dir.path();
    std::os::unix::fs::symlink(d.join("gm"), d.join("link")).unwrap();
    let at = d.to_str().unwrap();
    let ask = |cmd: &str| {
        held_by_dir(cmd, at, "").map(|f| f.trim_start_matches(at).trim_matches('/').to_owned())
    };
    let gm = "gm/f/request.md";
    let wrong: Vec<_> = [
        ("rm -r gm", gm),
        ("rm -rf plain gm/f/", gm),
        ("D=gm; rm -rf $D", gm),
        ("rm -rf g*", gm),
        ("cd gm && rm -r f", gm),
        ("rm -r new", "new/request.md"),
        ("mv gm old", gm),
        ("mv gm/f /tmp/x", gm),
        ("mv -t plain gm", gm),
        ("git rm -r gm", gm),
        ("git rm -rq .", gm),
        ("git -C gm rm -r f", gm),
        ("git rm gm/f/request.md", gm),
        ("git mv gm old", gm),
        ("git mv gm/f/request.md old.md", gm),
        ("git mv new old", "new/request.md"),
        ("cp in/request.md gm/f", gm),
        ("cp in/request.md gm/f/", gm),
        ("cp in/other.md in/request.md gm/f", gm),
        ("cp -t gm/f in/request.md", gm),
        ("cp in/*.md gm/f/", gm),
        ("mv /tmp/request.md gm/f", gm),
        ("rsync -a in/request.md gm/f/", gm),
    ]
    .into_iter()
    .map(|(cmd, found)| (cmd, found, ask(cmd)))
    .filter(|(_, found, got)| got.as_deref() != Some(*found))
    .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
    for cmd in [
        "rm -r plain",
        "rm gm",
        "rm -r link",
        "rm -r out",
        "rm -r gone",
        "rm -rf ../none-such",
        "mv plain old",
        "mv in/other.md gm/f/",
        "cp in/other.md gm/f/",
        "cp in/o*.md gm/f/",
        "cp -r gm /tmp/x",
        "cd $(cat x) && cp in/request.md gm/f/",
        "git rm -r plain",
        "git rm -r gm ':(exclude)gm/f/request.md'",
        "git rm -r --cached gm",
        "git rm -rn gm",
        "git mv --dry-run gm old",
        "git mv plain gm",
        "git rm",
        "git status",
        "ls gm",
    ] {
        assert_eq!(ask(cmd), None, "{cmd}");
    }
}

// Catches a session kept from taking back a directory of its own making: `rm -r specs/open` on 2026-12-22, which held only the task file the
// session had just filed there.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
#[test]
fn a_directory_of_the_sessions_own_files_goes() {
    let dir = repo();
    let at = dir.path().to_str().unwrap();
    write(dir.path(), "specs/closed/f/request.md", BLOCK);
    write(dir.path(), "specs/open/standalone-tasks/S1.md", "ours\n");
    assert_eq!(held_by_dir("rm -r specs/open", at, ""), None);
    assert!(held_by_dir("rm -r specs", at, "").is_some());
}

// Catches a session kept from clearing its own work tree, and the checkout the others stand on removed.
// Asserts GM_SOURCE_BLOCKS_UNEDITABLE.shell_write_refused.
#[test]
fn a_whole_checkout_goes_but_the_one_the_others_stand_on() {
    let dir = repo();
    let at = dir.path().to_str().unwrap();
    let all = format!("rm -rf {at}");
    assert_eq!(held_by_dir(&all, "/", ""), None);
    let side = TempDir::new("source-by-dir-side");
    let tree = side.path().join("wt");
    run(at, &["worktree", "add", "-q", tree.to_str().unwrap()]);
    assert_eq!(
        held_by_dir(&format!("rm -rf {}", tree.display()), "/", ""),
        None
    );
    assert!(held_by_dir(&all, "/", "").is_some());
    // outside every work tree nothing is the project's
    write(side.path(), "loose/request.md", BLOCK);
    let loose = format!("rm -rf {}/loose", side.path().display());
    assert_eq!(held_by_dir(&loose, "/", ""), None);
}
