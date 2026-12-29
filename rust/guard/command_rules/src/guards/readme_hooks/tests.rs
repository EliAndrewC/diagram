// The decider on the shapes a session writes.

use serde_json::{json, Value};

use super::{decide, hit};
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;

// The tree the cases are judged against, and a clone of it.
const MAIN: &str = "/repo";
const CLONE: &str = "/repo/.clones/c";

fn event(tool: &str, input: &Value) -> Event {
    karo_os::log::quiet();
    Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": tool, "tool_input": input}),
    }
}

// A Bash call standing in `standing` ("" for an event with no `cwd`).
fn at(cmd: &str, standing: &str) -> Option<String> {
    let mut e = event("Bash", &json!({"command": cmd}));
    if !standing.is_empty() {
        e.input["cwd"] = json!(standing);
    }
    hit(&e, MAIN, "/home/u")
}

fn bash(cmd: &str) -> Option<String> {
    at(cmd, CLONE)
}

// Asserts README_WRITTEN_BY_GM.readme_refused.
// Asserts README_WRITTEN_BY_GM.destination_judged.
#[test]
fn a_write_of_a_readme_is_a_hit_and_a_read_or_mention_is_not() {
    let tool = |name: &str, path: &str| hit(&event(name, &json!({"file_path": path})), MAIN, "/");
    assert_eq!(tool("Write", "a/README.md").as_deref(), Some("a/README.md"));
    assert_eq!(tool("Edit", "readme").as_deref(), Some("readme"));
    assert_eq!(tool("Write", "a/READMEX.md"), None);
    assert_eq!(
        tool("Write", "/repo/.clones/c/x/../README.md").as_deref(),
        Some("/repo/.clones/c/x/../README.md")
    );
    // a file tool's README outside the tree is let through, as a command's is
    assert_eq!(tool("Write", "/tmp/scratch/README.md"), None);
    assert_eq!(
        bash("echo x > dev/README.md").as_deref(),
        Some("/repo/.clones/c/dev/README.md")
    );
    assert!(bash("sed -i s/a/b/ README.md").is_some());
    assert!(bash("printf x | tee -a docs/README").is_some());
    assert!(bash("cp a README.txt").is_some());
    assert!(
        bash("python3 -c \"import pathlib; pathlib.Path('x/README.md').write_text('y')\"")
            .is_some()
    );
    assert_eq!(bash("cat README.md"), None);
    assert_eq!(bash("grep -n x README.md"), None);
    assert_eq!(
        hit(
            &Event {
                name: "PreToolUse".to_owned(),
                input: json!({})
            },
            MAIN,
            "/"
        ),
        None
    );
}

// A README that git takes away, renames or puts in place is refused as `rm`'s and `mv`'s is, and a git call that leaves it be is not
// (524 T43).
// Asserts README_WRITTEN_BY_GM.readme_refused.
// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn a_readme_git_removes_renames_or_puts_in_place_is_a_hit() {
    const README: &str = "/repo/.clones/c/docs/README.md";
    for cmd in [
        "git rm docs/README.md",
        "git rm -q --cached -- a.md docs/README.md",
        "git mv a.md docs/README.md",
        "git mv docs/README.md b.md",
        "git checkout HEAD~1 -- docs/README.md",
        "git restore --source=HEAD~1 docs/README.md",
        "git clean -f docs/README.md",
        "for f in a.md docs/README.md; do git rm $f; done",
        "bash -c 'git rm docs/README.md'",
        "D=docs; git rm $D/README.md",
        "git rm ':(top)docs/README.md'",
        "git rm :/docs/README.md",
        "git merge-file -L x docs/README.md base.md other.md",
        "git restore -SW -s HEAD~1 docs/README.md",
        "git checkout --theirs -- docs/README.md",
        "git mv /repo/.clones/c/docs/README.md b.md",
        "cd /tmp && git -C /repo/.clones/c rm docs/README.md",
    ] {
        let got = bash(cmd);
        assert_eq!(got.as_deref(), Some(README), "{cmd}");
    }
    // a destination read from input fails closed, as a plain `mv`'s does
    assert!(bash("read D; git mv a.md $D/README.md").is_some());
    for cmd in [
        "git add docs/README.md",
        "git diff docs/README.md",
        "git restore --staged -s HEAD~1 docs/README.md",
        "git restore -S -s HEAD~1 docs/README.md",
        // the committed text put back is none the session wrote
        "git checkout -- docs/README.md",
        "git restore docs/README.md",
        "git clean -nfd docs/README.md",
        "git merge-file -p docs/README.md base.md other.md",
        "git merge-file mine.md docs/README.md other.md",
        "git clean -fd -e docs/README.md",
        "git clean -fdeREADME.md docs",
        "git rm -r docs ':!docs/README.md' ':^docs/README' ':(exclude)docs/README.md'",
        "read D; git rm $D/README.md",
        "read D; git mv $D/README.md b.md",
        "read D; git -C $D rm README.md",
        "git rm -n docs/README.md",
        "git rm docs/readme-notes.md",
        "git commit -m 'git rm docs/README.md'",
        "git -C /tmp/scratch rm README.md",
        "read D; git rm $D/a.md; cat README.md",
    ] {
        assert_eq!(bash(cmd), None, "{cmd}");
    }
}

// A notebook's path stands in `notebook_path`: read from `file_path` alone, one named as a README passed (524 T43).
// Asserts README_WRITTEN_BY_GM.readme_refused.
#[test]
fn a_notebook_named_as_a_readme_is_a_hit() {
    let book = |path: &str| {
        let input = json!({"notebook_path": path, "new_source": "x"});
        hit(&event("NotebookEdit", &input), MAIN, "/")
    };
    assert_eq!(
        book("/repo/README.ipynb").as_deref(),
        Some("/repo/README.ipynb")
    );
    assert_eq!(book("/tmp/scratch/README.ipynb"), None);
    assert_eq!(book("/repo/notes.ipynb"), None);
}

// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.tree_bounds.
#[test]
fn the_destination_in_the_tree_is_judged_never_a_name_the_command_holds() {
    // the destination is a README by its name, but it stands in scratch
    assert_eq!(
        bash(
            "cd /tmp/t58/wt && cp rust/guard/src/guards/readme_hooks.rs /tmp/t58/readme.keep && printf '\\n#[allow(dead_code)]\\n' \
             >> rust/guard/src/guards/readme_hooks.rs && cp /tmp/t58/readme.keep rust/guard/src/guards/readme_hooks.rs"
        ),
        None
    );
    assert_eq!(bash("cp -p docs/README.md /tmp/x.md"), None);
    assert_eq!(
        bash("cp rust/guard/src/guards/readme_hooks.rs rust/guard/x.rs"),
        None
    );
    // the sed script names a README, the file it edits is a test's
    assert_eq!(
        bash("sed -i 's/(README 1, docs 2)/(README 1)/' rust/x/tests.rs"),
        None
    );
    // a scratch repository's README; git's own writes
    assert_eq!(
        bash("d=/tmp/s && mkdir -p $d && cd $d && git init -q && printf 'x\\n' > README && git add README"),
        None
    );
    assert_eq!(bash("git add README.md"), None);
    assert_eq!(
        bash("cat > docs/notes.md <<'EOF'\ncat > docs/README.md\nEOF"),
        None
    );
    // a program whose triple-quoted text writes a fixture README; a program that only reads one
    assert_eq!(
        bash("python3 - <<'EOF'\nimport pathlib\npathlib.Path('t.py').write_text('''(tmp / \"README.md\").write_text(\"n\")''')\nEOF"),
        None
    );
    assert_eq!(bash("python3 -c \"print(open('README.md').read())\""), None);
    // a heredoc onto a README by a relative path
    assert_eq!(
        at(
            "git rm -q tests/py_driver.py; cat > ../parked/README.md <<'EOF'\n# Parked\nEOF",
            "/repo/.clones/c/rust/phases"
        )
        .as_deref(),
        Some("/repo/.clones/c/rust/parked/README.md")
    );
    assert!(at("cp /tmp/x.md /repo/.clones/c/docs/README.md", "/tmp").is_some());
    assert!(at("cd /repo/.clones/c && cp /tmp/x.md docs/README.md", "/tmp").is_some());
    assert!(at("cp /tmp/x.md README.md", "/repo").is_some());
    // an event with no cwd stands in the tree
    assert!(at("cp a.md dev/README.md", "").is_some());
    // what the walk cannot resolve fails closed: a name read from input, a program standing where nothing is known; a variable
    // never set is empty, as bash reads it, so its README is `/README.md`, not the tree's
    assert_eq!(
        bash("read NEVER_SET_T67; echo x > $NEVER_SET_T67/README.md").as_deref(),
        Some("> $NEVER_SET_T67/README.md")
    );
    assert_eq!(bash("echo x > $NEVER_SET_T67/README.md"), None);
    assert!(bash("read NEVER_SET_T67; cd $NEVER_SET_T67 && cat > README.md").is_some());
    assert!(bash(
        "read NEVER_SET_T67; cd $NEVER_SET_T67 && python3 -c \"open('README.md', 'w').write('x')\""
    )
    .is_some());
    // ...but a README a copy only reads is not its destination
    assert_eq!(bash("cp docs/README.md $NEVER_SET/x.md"), None);
    assert_eq!(bash("d=$(mktemp -d) && cp docs/README.md $d/x.md"), None);
    // removing a README is a write of it
    assert!(bash("rm docs/README.md").is_some());
}

// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn a_git_redirect_a_shell_program_and_a_python_program_are_judged_by_where_they_write() {
    let py = |body: &str| {
        bash(&format!(
            "python3 - <<'EOF'\nimport pathlib, sys, os\n{body}\nEOF"
        ))
    };
    assert_eq!(
        bash("git show HEAD:a.md > docs/README.md").as_deref(),
        Some("/repo/.clones/c/docs/README.md")
    );
    assert_eq!(bash("git -C /tmp/s commit -qm x README"), None);
    assert_eq!(
        bash("bash -c 'echo x > docs/README.md'").as_deref(),
        Some("/repo/.clones/c/docs/README.md")
    );
    assert_eq!(bash("/bin/sh -c 'cat README.md'"), None);
    assert_eq!(bash("bash -c 'unclosed"), None);
    // a literal compared or read is no destination; a literal path, alone or joined onto a literal base, is resolved
    assert_eq!(
        py("if name == 'README.md':\n    open('out.txt', 'w').write('x')"),
        None
    );
    assert_eq!(py("print(os.path.exists('README.md'))"), None);
    assert_eq!(
        py("(pathlib.Path('docs') / 'README.md').write_text('x')").as_deref(),
        Some("/repo/.clones/c/docs/README.md")
    );
    assert_eq!(
        py("(pathlib.Path('/tmp/x') / 'README.md').write_text('x')"),
        None
    );
    // joined onto a base the program computes, it is written where nothing is known, so it fails closed
    assert_eq!(
        py("(pathlib.Path(sys.argv[1]) / 'README.md').write_text('x')").as_deref(),
        Some("README.md').write_text")
    );
    // a literal passed on to a helper is no destination; a mktemp directory is scratch
    assert_eq!(
        py("def put(d, rel):\n    open(os.path.join(d, rel), 'w').write('x')\nput(sys.argv[1], 'questions/README.txt')"),
        None
    );
    assert_eq!(
        bash("d=$(mktemp -d -p /tmp/s) && cd $d; echo seed > README; git add README"),
        None
    );
    assert_eq!(bash("cd $(mktemp -d) && echo x > README.md"), None);
    // a README's write held as a one-line string's text is the program's text, as the triple-quoted one is, whichever quote
    // holds it; a string holding no quoted string of its own is still read (an f-string's base the program computes refused)
    assert_eq!(
        py("pathlib.Path('t.py').write_text('(tmp / \"README.md\").write_text(1)')"),
        None
    );
    assert_eq!(
        py("pathlib.Path('t.py').write_text(\"(tmp / \\\"README.md\\\").write_text(1)\")"),
        None
    );
    assert!(py("d = sys.argv[1]\npathlib.Path(f\"{d}/README.md\").write_text('x')").is_some());
    assert!(py("pathlib.Path(\"it's/README.md\").write_text('x')").is_some());
    // a comment's apostrophe opens no string; a string left open at its line's end is left as it is
    assert_eq!(
        py("open('out.txt', 'w').write('x')  # don't name README.md"),
        None
    );
    assert_eq!(
        py("s = 'unterminated README.md\nopen('out.txt', 'w').write(s)"),
        None
    );
}

// A README's write that a program only quotes - in a comment on a line that writes, or inside another string - is no write of it; the
// README it writes is.
// Asserts README_WRITTEN_BY_GM.destination_judged.
#[test]
fn a_readme_quoted_in_a_programs_comment_or_string_is_no_write() {
    let py = |body: &str| {
        bash(&format!(
            "python3 - <<'EOF'\nimport pathlib, sys, os\n{body}\nEOF"
        ))
    };
    // each body that was refused, with what it was refused as
    let wrong: Vec<(&str, Option<String>)> = [
        "open('out.txt', 'w').write('x')  # not open('README.md','w')",
        "open('out.txt', 'w').write('x')  # README.md",
        "open('out.txt', 'w').write(\"x\") ; # open('docs/README.md', 'w')",
        "open('out.txt', 'w').write(\"a 'README.md' b\")",
    ]
    .into_iter()
    .map(|body| (body, py(body)))
    .filter(|(_, got)| got.is_some())
    .collect();
    assert!(wrong.is_empty(), "{} wrong: {wrong:#?}", wrong.len());
    let written = "open('README.md', 'w').write('x')  # not open('out.txt','w')";
    let got = py(written);
    assert_eq!(got.as_deref(), Some("/repo/.clones/c/README.md"));
}

// The `.git` files and configs, by path under the fixture's root, as git writes them: a mirror whose origin is a neutral URL (the
// rule reads the mirror's own), a clone in it, and outside both a builder's worktree of the clone, a clone of the clone and a
// `file://` clone of that, a repository whose origin is the mirror's by another scheme, a `.git` file naming another's git dir
// relatively - and, not copies, a repository whose origin only shares the mirror's prefix, a clone of a bare repository of its
// own, a scratch repository, a malformed `.git` file, two clones of each other and a directory in no repository.
fn copies(root: &std::path::Path) {
    let p = |rel: &str| format!("{}/{rel}", root.display());
    let origin = |url: &str| {
        format!("[core]\n\tbare = false\n[remote \"origin\"]\n\turl = {url}\n[branch \"main\"]\n\tremote = origin\n")
    };
    let mirror = origin("https://example.invalid/owner/project");
    for (rel, text) in [
        ("main/.git/config", mirror.clone()),
        ("main/.clones/c/.git/config", mirror),
        (
            "main/.clones/c/.git/worktrees/wt/commondir",
            "../..\n".to_owned(),
        ),
        (
            "t58/wt/.git",
            format!("gitdir: {}\n", p("main/.clones/c/.git/worktrees/wt")),
        ),
        ("copy/.git/config", origin(&p("main/.clones/c"))),
        (
            "copy2/.git/config",
            origin(&format!("file://{}", p("copy"))),
        ),
        (
            "gh/.git/config",
            origin("git@example.invalid:owner/project.git"),
        ),
        ("sub/.git", "gitdir: ../gh/.git\n".to_owned()),
        (
            "sibling/.git/config",
            origin("https://example.invalid/owner/project-research"),
        ),
        ("bare.git/config", "[core]\n\tbare = true\n".to_owned()),
        ("bare.git/objects/info/packs", String::new()),
        ("frombare/.git/config", origin(&p("bare.git"))),
        ("scratch/.git/HEAD", "ref: refs/heads/main\n".to_owned()),
        ("odd/.git", "not a gitdir line\n".to_owned()),
        ("loop1/.git/config", origin(&p("loop2"))),
        ("loop2/.git/config", origin(&p("loop1"))),
        ("plain/x", String::new()),
    ] {
        let at = root.join(rel);
        std::fs::create_dir_all(at.parent().unwrap_or(root)).unwrap_or_default();
        std::fs::write(at, text).unwrap_or_default();
    }
}

// A copy of this project anywhere is the tree, known by what its directory is (`copies`, the fixture), never by its path.
// Asserts README_WRITTEN_BY_GM.tree_bounds.
#[test]
fn a_copy_of_the_project_anywhere_is_the_tree_known_by_what_it_is() {
    let root = std::env::temp_dir().join(format!("karo-readme-t67-{}", std::process::id()));
    copies(&root);
    let p = |rel: &str| format!("{}/{rel}", root.display());
    let main = p("main");
    let at = |cmd: &str, standing: &str| {
        let mut e = event("Bash", &json!({"command": cmd}));
        e.input["cwd"] = json!(standing);
        hit(&e, &main, "/home/u")
    };
    let file = |path: &str| hit(&event("Write", &json!({"file_path": path})), &main, "/");
    let clone = p("main/.clones/c");
    // a builder's worktree of the clone: after a cd, by its path, standing in it, by a file tool, by a Python program, and in a
    // directory the command has yet to make
    let wt = p("t58/wt");
    assert_eq!(
        at(
            &format!("cd {wt} && printf 'x\\n' > docs/README.md"),
            &clone
        ),
        Some(format!("{wt}/docs/README.md"))
    );
    assert!(at(&format!("cp /tmp/x.md {wt}/README.md"), "/tmp").is_some());
    assert!(at("echo x > README", &wt).is_some());
    assert!(file(&format!("{wt}/research/README.md")).is_some());
    assert!(at("python3 -c \"open('README.md', 'w').write('x')\"", &wt).is_some());
    assert!(at(
        &format!("mkdir -p {wt}/n/d && echo x > {wt}/n/d/README.md"),
        "/tmp"
    )
    .is_some());
    // the other copies, and the repositories that are not
    let copy = |rel: &str| {
        let got = at(&format!("echo x > {}/README.md", p(rel)), "/tmp");
        (rel.to_owned(), got.is_some())
    };
    let named = |rels: &[&str], is: bool| {
        rels.iter()
            .map(|r| ((*r).to_owned(), is))
            .collect::<Vec<_>>()
    };
    let yes = ["copy", "copy2", "gh", "sub"];
    let no = [
        "sibling", "frombare", "scratch", "odd", "loop1", "plain", "nowhere",
    ];
    assert_eq!(yes.map(copy).to_vec(), named(&yes, true));
    assert_eq!(no.map(copy).to_vec(), named(&no, false));
    assert_eq!(file(&p("scratch/README.md")), None);
    // a `git init` repository made in scratch by the command itself is no copy
    let pad = p("scratchpad/livetest");
    assert_eq!(
        at(
            &format!("d={pad} && rm -rf $d && mkdir -p $d/specs/open/features/399-live-test && cd $d && git init -q && printf 'x\\n' > README && git add README"),
            &clone
        ),
        None
    );
    std::fs::remove_dir_all(&root).unwrap_or_default();
}

// A work tree the command itself makes is not on disk when the guard reads: judged by what it is a work tree of.
// Asserts README_WRITTEN_BY_GM.tree_bounds.
#[test]
fn a_work_tree_the_command_makes_is_judged_by_what_it_copies() {
    let root = std::env::temp_dir().join(format!("karo-readme-t67-made-{}", std::process::id()));
    copies(&root);
    let p = |rel: &str| format!("{}/{rel}", root.display());
    let (main, clone) = (p("main"), p("main/.clones/c"));
    let at = |cmd: &str, standing: &str| {
        let mut e = event("Bash", &json!({"command": cmd}));
        e.input["cwd"] = json!(standing);
        hit(&e, &main, "/home/u").is_some()
    };
    // a worktree of the tree, where git runs or by its `-C`; a clone of the mirror's origin by another scheme, of a clone by its
    // path past a valued option, of a copy by `file://`, under `-C`; a source the walk cannot resolve, failing closed
    assert!(at(
        "git worktree add --detach /tmp/t99/wt && cd /tmp/t99/wt && echo x > README.md",
        &clone
    ));
    assert!(at(
        &format!("git -C {clone} worktree add /tmp/t99/w2 && echo x > /tmp/t99/w2/README.md"),
        "/tmp"
    ));
    assert!(at("git clone -q git@example.invalid:owner/project.git /tmp/q/y && echo x > /tmp/q/y/README.md", "/tmp"));
    assert!(at(
        &format!("git clone -b main --depth=1 '{clone}' /tmp/q/c && echo x > /tmp/q/c/README.md"),
        "/tmp"
    ));
    assert!(at(
        &format!(
            "git clone file://{} /tmp/q/f && echo x > /tmp/q/f/README.md",
            p("copy")
        ),
        "/tmp"
    ));
    assert!(at(
        &format!(
            "git -C {} clone -q c /tmp/q/r && echo x > /tmp/q/r/README.md",
            p("main/.clones")
        ),
        "/tmp"
    ));
    assert!(at(
        "read NEVER_SET_T67; git clone $NEVER_SET_T67 /tmp/q/u && echo x > /tmp/q/u/README.md",
        "/tmp"
    ));
    // not this project's: a worktree of a scratch repository, a clone of another URL, a scratch clone of a bare repository of its own
    // in a `mktemp` directory, a clone with no source, and a command that makes no work tree
    assert!(!at(
        &format!(
            "git -C {} worktree add /tmp/q/s && echo x > /tmp/q/s/README.md",
            p("scratch")
        ),
        "/tmp"
    ));
    assert!(!at(
        "git clone -q https://example.invalid/other /tmp/q/o && echo x > /tmp/q/o/README.md",
        "/tmp"
    ));
    assert!(!at(
        "d=$(mktemp -d -p /tmp/q) && cd $d && git init -q --bare remote.git && git clone -q remote.git seed; cd seed; echo seed > README",
        &clone
    ));
    assert!(!at("git clone && echo x > /tmp/q/README.md", "/tmp"));
    assert!(!at(
        "git log --oneline && echo x > /tmp/q/README.md",
        "/tmp"
    ));
    // git's own subcommand only: a word after it, a commit message or a grep naming either is no such call
    let mentions = [
        "git commit -qm \"the clone step\"",
        "git grep -n clone docs",
        "git commit -m \"git clone the tree\"",
        "git log --grep 'worktree add'",
    ]
    .map(|m| at(&format!("{m} && cp a.rs /tmp/q/readme.keep"), &clone));
    assert_eq!(mentions, [false; 4]);
    assert!(at(
        &format!("cd /tmp && git -c user.name=t clone -q {clone} /tmp/q/n && echo x > /tmp/q/n/README.md"),
        "/tmp"
    ));
    std::fs::remove_dir_all(&root).unwrap_or_default();
}

// A work tree the command makes holds the READMEs written under its place and no other. The place is the walk's where the call runs -
// `worktree add`'s path past its valued options, relative to its `-C`; a clone's directory, else the one git names from its source; a
// variable's as the walk expands it - and one the walk cannot resolve fails closed, every README the command writes counted.
// Asserts README_WRITTEN_BY_GM.tree_bounds.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn a_work_tree_the_command_makes_holds_the_readmes_under_its_place() {
    let long = format!(
        "read NEVER_SET_T67; git worktree add $NEVER_SET_T67/{} && echo x > /tmp/q/README.md",
        "d".repeat(120)
    );
    let cases: [(&str, &str, Option<&str>); 28] = [
        ("git --attr-source HEAD worktree add /tmp/t58/wt && echo x > /tmp/t58/wt/README.md", CLONE, Some("/tmp/t58/wt/README.md")),
        // a copy beside the worktree the command adds passes; a README in that worktree, by its path and after a cd
        ("git worktree add /tmp/t58/wt && cp rust/guard/src/guards/readme_hooks.rs /tmp/t58/readme.keep", CLONE, None),
        ("git worktree add /tmp/t58/wt && echo x > /tmp/t58/wt/README.md", CLONE, Some("/tmp/t58/wt/README.md")),
        ("git worktree add /tmp/t58/wt && cd /tmp/t58/wt && echo x > README.md", CLONE, Some("/tmp/t58/wt/README.md")),
        // a sibling sharing the place's prefix is outside it; a branch's name and a reason are no place; a relative place is its `-C`'s
        ("git worktree add /tmp/t58/wt && echo x > /tmp/t58/wt-notes/README.md", CLONE, None),
        ("git worktree add -b topic --reason=r /tmp/t58/wt && echo x > /tmp/t58/wt/README.md", CLONE, Some("/tmp/t58/wt/README.md")),
        ("git -C /repo/.clones/c worktree add ../../../tmp/q/w && echo x > /tmp/q/w/README.md", "/tmp/a/b/c/d", Some("/tmp/q/w/README.md")),
        // a clone of this repository: a README in its directory refused, one elsewhere outside it passing; with no directory, the one
        // git names from the source, a redirect no directory
        ("git clone -q /repo/.clones/c /tmp/x && echo x > /tmp/x/README.md", "/tmp", Some("/tmp/x/README.md")),
        ("git clone -q /repo/.clones/c /tmp/x && echo x > /tmp/y/README.md", "/tmp", None),
        ("git clone /repo/.clones/c/ && echo x > c/README.md", "/tmp/q", Some("/tmp/q/c/README.md")),
        ("git clone /repo/.clones/c/ && echo x > /tmp/q/README.md", "/tmp/q", None),
        ("git clone /repo/.clones/c >/dev/null && echo x > c/README.md", "/tmp/q", Some("/tmp/q/c/README.md")),
        // a worktree of the clone the command made before it, not yet on disk
        ("git clone -q /repo/.clones/c /tmp/x && git -C /tmp/x worktree add /tmp/y && echo x > /tmp/y/README.md", "/tmp", Some("/tmp/y/README.md")),
        // a scratch clone of a bare repository of its own, beside a worktree of the tree: its README is the scratch's
        ("git worktree add /tmp/t58/wt && d=$(mktemp -d -p /tmp/q) && cd $d && git init -q --bare remote.git && git clone -q remote.git seed; cd seed; echo seed > README", CLONE, None),
        // failing closed: a place the walk cannot resolve, a worktree with no place, and one past the walk's segment
        ("read NEVER_SET_T67; git worktree add $NEVER_SET_T67/wt && echo x > /tmp/q/README.md", CLONE, Some("/tmp/q/README.md")),
        ("git worktree add && echo x > /tmp/q/README.md", CLONE, Some("/tmp/q/README.md")),
        (&long, CLONE, Some("/tmp/q/README.md")),
        // a clone that is no copy holds nothing, beside one that is
        ("git clone -q /tmp/other /tmp/o && git clone -q /repo/.clones/c /tmp/x && echo x > /tmp/o/README.md", "/tmp", None),
        // a work tree a shell's `-c` program makes, its probe no longer in quoted text: its README refused, a scratch file passing
        ("bash -c \"git worktree add /tmp/w && echo x > /tmp/w/README.md\"", CLONE, Some("/tmp/w/README.md")),
        ("bash -c \"git worktree add /tmp/w && cp a.rs /tmp/readme.keep\"", CLONE, None),
        // ... and the write after the program, the outer command's
        ("bash -c \"git worktree add /tmp/w\" && echo x > /tmp/w/README.md", CLONE, Some("/tmp/w/README.md")),
        // a place or a source by a variable or home, as the walk expands it where the command stands, never under `.`
        ("d=/tmp/t58 && git worktree add $d/wt && echo x > $d/wt/README.md", CLONE, Some("/tmp/t58/wt/README.md")),
        ("WT=/tmp/t58/wt; git worktree add \"$WT\" && cd \"$WT\" && echo x > README.md", CLONE, Some("/tmp/t58/wt/README.md")),
        ("git worktree add ~/wt && echo x > ~/wt/README.md", CLONE, Some("/home/u/wt/README.md")),
        ("d=/tmp/t58 && git worktree add $d/wt && cp a.rs $d/readme.keep", CLONE, None),
        ("S=/repo/.clones/c && git clone $S /tmp/x && echo x > /tmp/x/README.md", "/tmp", Some("/tmp/x/README.md")),
        // a clone with no directory whose source is a variable: the name git gives it is not read before the walk, so failing closed
        ("S=/repo/.clones/c && git clone $S && echo x > c/README.md", "/tmp/q", Some("/tmp/q/c/README.md")),
        ("S=/repo/.clones/c && git clone \"$S\" && echo x > c/README.md", "/tmp/q", Some("/tmp/q/c/README.md")),
    ];
    let got = cases.map(|(cmd, standing, _)| (cmd, at(cmd, standing)));
    let want = cases.map(|(cmd, _, is)| (cmd, is.map(str::to_owned)));
    assert_eq!(got, want);
    // the mirror's origin by URL, with no directory: the one git names from it
    let root = std::env::temp_dir().join(format!("karo-readme-t67-place-{}", std::process::id()));
    copies(&root);
    let main = format!("{}/main", root.display());
    let url = |write: &str| {
        let cmd = format!("git clone -q git@example.invalid:owner/project.git && echo x > {write}");
        let mut e = event("Bash", &json!({"command": cmd}));
        e.input["cwd"] = json!("/tmp/q");
        hit(&e, &main, "/home/u")
    };
    assert_eq!(
        [url("project/README.md"), url("/tmp/q/README.md")],
        [Some("/tmp/q/project/README.md".to_owned()), None]
    );
    std::fs::remove_dir_all(&root).unwrap_or_default();
}

// Asserts README_WRITTEN_BY_GM.readme_refused.
// Asserts README_WRITTEN_BY_GM.gm_delegated_escape.
#[test]
fn the_refusal_and_the_escape() {
    // the session's tree through its `CLONE_MAIN` seam
    let session =
        |e: &Event| Session::with_env(&e.input, |k| (k == "CLONE_MAIN").then(|| MAIN.to_owned()));
    let run = |cmd: &str| {
        let e = event("Bash", &json!({"command": cmd}));
        decide(&e, &session(&e))
    };
    let refused =
        |got: &[Answer], words: &str| matches!(got, [Answer::Refuse(t)] if t.contains(words));
    assert!(refused(
        &run("echo x > README.md"),
        "BLOCKED: writing a README (/repo/README.md)"
    ));
    assert!(run("echo x > README.md  # README_OK: the GM asked for this link table").is_empty());
    assert!(refused(
        &run("echo x > README.md  # README_OK"),
        "with no reason"
    ));
    assert!(run("cp README.md /tmp/x.md").is_empty());
    assert!(run("ls").is_empty());
    let file = event("Write", &json!({"file_path": "README.md"}));
    assert!(refused(&decide(&file, &session(&file)), "(README.md)"));
    let none = Event {
        name: "PreToolUse".to_owned(),
        input: json!({"tool_name": "Write"}),
    };
    assert!(decide(&none, &Session::from_input(&none.input)).is_empty());
}

// A Python program's triple-quoted text that nothing closes, forty escapes after its opening: a backtracking pattern in place of the
// scan would try 2^40 readings and never answer. The lone quote after them does not close the text. Judged in a child under a deadline.
// Asserts README_WRITTEN_BY_GM.destination_judged.
#[test]
fn a_triple_quote_nothing_closes_is_judged_in_time() {
    const CHILD: &str = "KARO_README_TRIPLE_IN_TIME";
    let cmd = format!(
        "python3 - <<'EOF'\nopen('README.md', 'w').write('x')\ns = '''it {} '\nEOF",
        "\\n".repeat(40)
    );
    if std::env::var_os(CHILD).is_some() {
        println!("T113 answered {:?}", bash(&cmd));
        return;
    }
    let (passed, said) = karo_os::testkit::passes_in_time(
        "guards::readme_hooks::tests::a_triple_quote_nothing_closes_is_judged_in_time",
        CHILD,
        30,
    );
    assert!(passed, "the guard did not answer in 30 s: {said}");
    let hit = said.contains("T113 answered Some(\"/repo/.clones/c/README.md\")");
    assert!(hit, "{said}");
}

// The program's text without its triple-quoted strings is what a pattern would leave with `replace_all`, on every text of up to 3
// pieces of a double quote, three, a single quote, three, a backslash, a letter, a newline and a character of two bytes and a spread of
// longer ones; the spans themselves are held to the pattern in `karo_text::shape`'s tests.
#[test]
fn the_text_without_its_triples_is_the_patterns() {
    let pattern =
        karo_text::regex::build(r#"(?s)"""(?:\\.|(?!""").)*"""|'''(?:\\.|(?!''').)*'''"#).unwrap();
    let pieces = ["\"", "\"\"\"", "'", "'''", "\\", "a", "\n", "é"];
    for text in karo_os::testkit::texts_by(&pieces, 3) {
        let without = super::without_triples(&text);
        assert_eq!(without, pattern.replace_all(&text, "\"\""), "{text:?}");
    }
}

// The mirror holds the common git directory and every tree is a `.worktrees/<role>` whose `.git` is a file. A README in the
// coordinator's tree or a builder's is then the tree's; a worktree of the mirror made anywhere is a copy (its pointer followed by the
// resolver to the mirror's common directory), and so is a clone of the mirror's origin; a scratch repository beside it is not.
// Asserts README_WRITTEN_BY_GM.tree_bounds.
#[test]
fn in_the_develop_branch_layout_a_tree_and_a_worktree_of_the_mirror_are_the_tree() {
    let root = std::env::temp_dir().join(format!("karo-readme-t022-{}", std::process::id()));
    let p = |rel: &str| format!("{}/{rel}", root.display());
    let pointer = |tree: &str, id: &str| {
        let gd = root.join("main/.git/worktrees").join(id);
        std::fs::create_dir_all(&gd).unwrap();
        std::fs::create_dir_all(root.join(tree)).unwrap();
        std::fs::write(gd.join("commondir"), "../..\n").unwrap();
        std::fs::write(
            root.join(tree).join(".git"),
            format!("gitdir: {}\n", gd.display()),
        )
        .unwrap();
    };
    std::fs::create_dir_all(root.join("main/.git")).unwrap();
    std::fs::write(
        root.join("main/.git/config"),
        "[remote \"origin\"]\n\turl = https://example.invalid/owner/project\n",
    )
    .unwrap();
    pointer("main/.worktrees/coordinator", "coordinator");
    pointer("main/.worktrees/b1", "b1");
    pointer("t022/wt", "wt");
    std::fs::create_dir_all(root.join("gh/.git")).unwrap();
    std::fs::write(
        root.join("gh/.git/config"),
        "[remote \"origin\"]\n\turl = git@example.invalid:owner/project.git\n",
    )
    .unwrap();
    std::fs::create_dir_all(root.join("scratch/.git")).unwrap();
    let main = p("main");
    let entry = karo_text::builder_pool::Tree {
        tree: root.join("main/.worktrees/coordinator"),
        feature: String::new(),
        tasks: vec![karo_text::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    karo_text::builder_pool::write(&root.join("main/.git"), &[entry]).unwrap();
    let at = |cmd: &str, standing: &str| {
        let mut e = event("Bash", &json!({"command": cmd}));
        e.input["cwd"] = json!(standing);
        hit(&e, &main, "/home/u")
    };
    let coord = p("main/.worktrees/coordinator");
    assert!(at("echo x > README.md", &coord).is_some());
    assert!(at("echo x > docs/README.md", &p("main/.worktrees/b1")).is_some());
    for rel in ["t022/wt", "gh"] {
        let got = at(&format!("echo x > {}/README.md", p(rel)), "/tmp");
        assert!(got.is_some(), "{rel}");
    }
    assert_eq!(
        at(&format!("echo x > {}/README.md", p("scratch")), "/tmp"),
        None
    );
    // a worktree the coordinator's tree makes, and a clone of its origin by another scheme: made trees of this project
    assert!(at(
        "git worktree add /tmp/t022q/w && echo x > /tmp/t022q/w/README.md",
        &coord
    )
    .is_some());
    assert!(at(
        "git clone -q git@example.invalid:owner/project.git /tmp/t022q/c && echo x > /tmp/t022q/c/README.md",
        "/tmp"
    )
    .is_some());
    std::fs::remove_dir_all(&root).unwrap_or_default();
}

// A Python program `body` run in `standing`, after the command's own `before`.
fn program(before: &str, body: &str, standing: &str) -> Option<String> {
    at(
        &format!("{before}python3 - <<'EOF'\nimport pathlib, sys, os\n{body}\nEOF"),
        standing,
    )
}

// Would catch a work tree of this project missed because the call names its repository by a git directory and not by `-C` (524 T88).
// Asserts README_WRITTEN_BY_GM.tree_bounds.
#[test]
fn a_work_tree_added_through_a_git_directory_is_judged_by_that_repository() {
    let wt = Some("/tmp/q/wt/README.md");
    let write = "worktree add wt && echo x > wt/README.md";
    let cases: [(String, &str, Option<&str>); 12] = [
        (format!("git --git-dir=/repo/.git {write}"), "/tmp/q", wt),
        (format!("git --git-dir /repo/.git {write}"), "/tmp/q", wt),
        (format!("git --git-dir='/repo/.git' {write}"), "/tmp/q", wt),
        (format!("GIT_DIR=/repo/.git git {write}"), "/tmp/q", wt),
        (format!("export GIT_DIR=/repo/.git; git {write}"), "/tmp/q", wt),
        // relative to the call's `-C`s, each taken from the one before it
        ("git -C /repo --git-dir=.git worktree add /tmp/q/wt && echo x > /tmp/q/wt/README.md".to_owned(), "/tmp", wt),
        ("git -C /repo -C .clones/c worktree add /tmp/q/wt && echo x > /tmp/q/wt/README.md".to_owned(), "/tmp", wt),
        // one the walk cannot resolve fails closed
        (format!("read NEVER_SET_T88; git --git-dir=$NEVER_SET_T88 {write}"), "/tmp/q", wt),
        // a scratch repository's, though the command stands in the tree, and a README outside the place
        ("git --git-dir=/tmp/s/.git worktree add /tmp/q/wt && echo x > /tmp/q/wt/README.md".to_owned(), CLONE, None),
        (format!("GIT_DIR=/tmp/s/.git git {write}"), "/tmp/q", None),
        ("git --git-dir=/repo/.git worktree add wt && echo x > README.md".to_owned(), "/tmp/q", None),
        // a git directory of the work tree the command made before it
        ("git clone -q /repo /tmp/x && git --git-dir=/tmp/x/.git worktree add /tmp/q/wt && echo x > /tmp/q/wt/README.md".to_owned(), "/tmp", wt),
    ];
    let got = cases
        .each_ref()
        .map(|(cmd, standing, _)| (cmd, at(cmd, standing)));
    let want = cases
        .each_ref()
        .map(|(cmd, _, is)| (cmd, is.map(str::to_owned)));
    assert_eq!(got, want);
    // a git directory that is no work tree's `.git` is known by its own origin
    let root = std::env::temp_dir().join(format!("karo-readme-t88-{}", std::process::id()));
    copies(&root);
    let apart = root.join("apart");
    std::fs::create_dir_all(&apart).unwrap_or_default();
    std::fs::copy(root.join("gh/.git/config"), apart.join("config")).unwrap_or_default();
    let by = |git: &str| {
        let git = root.join(git);
        let mut e = event(
            "Bash",
            &json!({"command": format!("git --git-dir={} {write}", git.display())}),
        );
        e.input["cwd"] = json!("/tmp/q");
        hit(&e, &root.join("main").to_string_lossy(), "/home/u").is_some()
    };
    assert_eq!([by("apart"), by("bare.git")], [true, false]);
    std::fs::remove_dir_all(&root).unwrap_or_default();
}

// Would catch the value of a `clone` option read as its source, and the source as its place (524 T88).
// Asserts README_WRITTEN_BY_GM.tree_bounds.
#[test]
fn a_clone_options_separate_value_is_not_its_source() {
    let missed: Vec<&str> = [
        "--filter blob:none",
        "--shallow-since 2026-01-01",
        "--shallow-exclude v1",
        "--reference-if-able /tmp/r",
        "--server-option x",
        "--revision refs/heads/main",
        "--filter=blob:none --shallow-since=2026-01-01",
        "-b main --depth 1",
    ]
    .into_iter()
    .filter(|options| {
        let cmd =
            format!("git clone {options} /repo/.clones/c /tmp/x && echo x > /tmp/x/README.md");
        at(&cmd, "/tmp").as_deref() != Some("/tmp/x/README.md")
    })
    .collect();
    assert_eq!(missed, Vec::<&str>::new());
}

// Would catch a program at a plain scratch path refused because its own directory is unknown (524 T88).
// Asserts README_WRITTEN_BY_GM.tree_bounds.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn a_program_in_an_unknown_directory_is_judged_by_the_place_it_spells() {
    let lost = |body: &str| program("read D; cd $D && ", body, CLONE);
    assert_eq!(
        lost("pathlib.Path('/tmp/x/README.md').write_text('x')"),
        None
    );
    assert_eq!(
        lost("(pathlib.Path('/tmp/x') / 'README.md').write_text('x')"),
        None
    );
    assert_eq!(
        lost("open('/repo/docs/README.md', 'w').write('x')").as_deref(),
        Some("/repo/docs/README.md")
    );
    // a relative path lands where nothing is known, however far up it goes
    assert_eq!(
        lost("open('docs/README.md', 'w').write('x')").as_deref(),
        Some("docs/README.md")
    );
    assert_eq!(
        lost("open('../../README.md', 'w').write('x')").as_deref(),
        Some("README.md")
    );
}

// Would catch one README at a scratch path letting through a second on a directory the program computes (524 T88).
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn each_readme_a_program_writes_is_asked_for_itself() {
    let py = |body: &str| program("", body, CLONE).is_some();
    let scratch = "pathlib.Path('/tmp/x/README.md').write_text('x')";
    let wrong: Vec<(&str, bool)> = [
        (
            "(pathlib.Path(sys.argv[1]) / 'README.md').write_text('x')",
            true,
        ),
        (
            "(pathlib.Path(sys.argv[1]) / 'README.md').write_bytes(b'x')",
            true,
        ),
        (
            "(pathlib.Path(sys.argv[1]) / 'README.md').open('w').write('x')",
            true,
        ),
        (
            "open(os.path.join(sys.argv[1], 'README.md'), 'w').write('x')",
            true,
        ),
        (
            "open(sys.argv[1] + '/README.md', mode='ab').write(b'x')",
            true,
        ),
        // each place known, or only read
        (
            "(pathlib.Path('/tmp/y') / 'README.md').write_text('x')",
            false,
        ),
        ("open('/tmp/y/README', 'w').write('x')", false),
        ("open(os.path.join(sys.argv[1], 'README.md')).read()", false),
        (
            "open(os.path.join(sys.argv[1], 'README.md'), 'rb').read()",
            false,
        ),
    ]
    .into_iter()
    .filter(|(second, is)| {
        [
            format!("{scratch}\n{second}"),
            format!("{second}\n{scratch}"),
            format!("{scratch}; {second}"),
            (*second).to_owned(),
        ]
        .iter()
        .any(|body| py(body) != *is)
    })
    .collect();
    assert_eq!(wrong, []);
}

// Would catch a path erased as text because its f-string's placeholder holds a quoted key (524 T88).
// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn an_f_strings_placeholder_is_code_and_not_its_text() {
    let wrong: Vec<(&str, bool)> = [
        (
            r#"pathlib.Path(f"{cfg['dir']}/README.md").write_text(s)"#,
            true,
        ),
        (
            r#"pathlib.Path(rf'{cfg["dir"]}/README.md').write_text(s)"#,
            true,
        ),
        (
            r#"pathlib.Path(F"{cfg["dir"]}/docs/README.md").write_text(s)"#,
            true,
        ),
        (
            r#"open(f"{cfg['a']['b']}/{x['c']}/README.md", 'w').write(s)"#,
            true,
        ),
        (
            r#"pathlib.Path(f"{ {'a': 1}['a'] }/README.md").write_text(s)"#,
            true,
        ),
        // its own text that quotes a write is text, a placeholder beside it or not, and so are `{{` and a plain string's braces
        (
            r#"open('t.py', 'w').write(f"(tmp / 'README.md').write_text({n['k']})")"#,
            false,
        ),
        (
            r#"open('t.py', 'w').write(f"{{(tmp / 'README.md').write_text(1)}}")"#,
            false,
        ),
        (
            r#"open('t.py', 'w').write("{(tmp / 'README.md').write_text(1)}")"#,
            false,
        ),
        (
            r#"open('t.py', 'w').write(self"{(tmp / 'README.md').write_text(1)}")"#,
            false,
        ),
        // a placeholder nothing closes, and one whose string nothing closes, leave their line as it is
        (r#"open('out.txt', 'w').write(f"{x README)"#, false),
        (r#"open('out.txt', 'w').write(f"{x['README)"#, false),
    ]
    .into_iter()
    .filter(|(body, is)| program("", body, CLONE).is_some() != *is)
    .collect();
    assert_eq!(wrong, []);
}

// A command a Python program runs is judged as the shell's own, where the program stands: it would catch `os.system` or an argv writing,
// taking or bringing a README that `open` is refused (S2807).
// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn a_command_a_python_program_runs_is_judged_as_the_shell_s_own() {
    let refused = [
        r#"python3 -c "import os; os.system('sed -i s/a/b/ README.md')""#,
        r#"python3 -c "import subprocess; subprocess.run(['sed','-i','s/a/b/','README.md'])""#,
        r#"python3 -c "import os; os.system('rm README.md')""#,
        r#"python3 -c "import os; os.system('git rm README.md')""#,
        r#"python3 -c "import os; os.system('cd docs && echo x > README.md')""#,
        r#"python3 -c "import subprocess; subprocess.run(['cp','a','README.md'], cwd='docs')""#,
        "python3 <<'EOF'\nimport os\nos.system('printf x | tee README.md')\nEOF",
        r#"bash -c "python3 -c \"import os; os.system('touch README.md')\"""#,
        r#"cd "$D" && python3 -c "import os; os.system('sed -i s/a/b/ README.md')""#,
    ];
    let passed: Vec<_> = refused.iter().filter(|c| bash(c).is_none()).collect();
    assert_eq!(passed, Vec::<&&str>::new());
    let allowed = [
        r#"python3 -c "import os; os.system('cat README.md')""#,
        r#"python3 -c "import os; os.system('sed -i s/a/b/ /tmp/s2807/README.md')""#,
        r#"cd /tmp/s2807 && python3 -c "import os; os.system('sed -i s/a/b/ README.md')""#,
        r#"cd "$D" && python3 -c "import os; os.system('sed -i s/a/b/ /tmp/s2807/README.md')""#,
    ];
    let hit: Vec<_> = allowed.iter().filter_map(|c| bash(c)).collect();
    assert_eq!(hit, Vec::<String>::new());
}

// A command a Perl, Ruby or Node program runs is judged as the shell's own, where the program stands: it would catch `system`, a
// backquote or an argv writing a README that the same line in a shell is refused (S2812).
// Asserts README_WRITTEN_BY_GM.destination_judged.
// Asserts README_WRITTEN_BY_GM.unresolved_refused.
#[test]
fn a_command_a_perl_ruby_or_node_program_runs_is_judged_as_the_shell_s_own() {
    let refused = [
        r#"node -e "require('child_process').execSync('sed -i s/a/b/ README.md')""#,
        r#"perl -e 'system("sed -i s/a/b/ README.md")'"#,
        r#"ruby -e 'system("sed -i s/a/b/ README.md")'"#,
        r#"perl -MFile::Copy -we 'system "rm", "README.md" or die'"#,
        r#"ruby -e 'system("sed -i '\''s/a/b/'\'' README.md")'"#,
        r#"ruby -e '`git rm README.md`'"#,
        r#"node -e "require('child_process').spawnSync('cp', ['a', 'README.md'], {cwd: 'docs'})""#,
        r#"cd docs && perl -e 'system("touch README.md")'"#,
        r#"cd "$D" && perl -e 'system("touch README.md")'"#,
        r#"bash -c "perl -e 'system(\"touch README.md\")'""#,
        r#"python3 -c "import subprocess; subprocess.run(['perl', '-e', 'system(\"touch README.md\")'])""#,
        "node <<'EOF'\nconst c = 'sed -i s/a/b/ README.md';\nrequire('child_process').execSync(c);\nEOF",
        "cat <<'EOF' | ruby\nsystem 'touch README.md'\nEOF",
        // written by the program itself
        r#"node -e "require('fs').writeFileSync('README.md', 'x')""#,
        r#"perl -e 'open(F, ">", "README.md"); print F 1'"#,
        r#"perl -e 'unlink "README.md"'"#,
        r#"ruby -e 'File.write("README.md", "x")'"#,
        r#"ruby -e 'open("README.md", "w") { |f| f.puts 1 }'"#,
        r#"ruby -e 'File.new("README.md", "w:utf-8").puts 1'"#,
        r#"perl -e 'open(F, ">README.md")'"#,
        r#"perl -e 'open(F, "| tee README.md")'"#,
        r#"perl -e 'open(F, "rm README.md |")'"#,
    ];
    let passed: Vec<_> = refused.iter().filter(|c| bash(c).is_none()).collect();
    assert_eq!(passed, Vec::<&&str>::new());
    let allowed = [
        r#"perl -e 'system("cat README.md")'"#,
        r#"perl -e 'print "system(q(touch README.md))"'"#,
        r#"perl -e 'open(F, "<", "README.md"); print <F>'"#,
        r#"node -e "console.log(require('fs').readFileSync('README.md'))""#,
        r#"ruby -e 'File.write("/tmp/a", File.read("README.md"))'"#,
        r#"ruby -e 'system("touch /tmp/s2812/README.md")'"#,
        r#"cd /tmp/s2812 && node -e "require('child_process').execSync('touch README.md')""#,
        r#"node -e "require('child_process').execSync('touch README.md', {cwd: '/tmp/s2812'})""#,
        r#"git commit -m "perl -e 'system(q(touch README.md))' passed""#,
        "perl -ne 'print' README.md <<'EOF'\nsystem 'touch README.md'\nEOF",
    ];
    let hit: Vec<_> = allowed.iter().filter_map(|c| bash(c)).collect();
    assert_eq!(hit, Vec::<String>::new());
}
