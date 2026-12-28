use std::path::PathBuf;

use serde_json::json;

use super::{
    classify, context_line, explain, join, normpath, realpath, relpath, walk, walk_judged,
};

mod git_subcommands;
mod python;
use git_subcommands::git_writes;

// A mirror with a tree under its `.worktrees/`, the tree's `.git` a worktree's file naming the mirror's common directory.
fn mirror(tag: &str) -> (l7r_os::tempdir::TempDir, String, String) {
    let d = l7r_os::tempdir::TempDir::new(&format!("guard-tree-{tag}"));
    let clone = d.join("diagram/.worktrees/mine");
    let gitdir = d.join("diagram/.git/worktrees/mine");
    std::fs::create_dir_all(&gitdir).unwrap();
    std::fs::create_dir_all(&clone).unwrap();
    std::fs::write(
        clone.join(".git"),
        format!("gitdir: {}\n", gitdir.display()),
    )
    .unwrap();
    let main = d.join("diagram").to_string_lossy().into_owned();
    (d, main, clone.to_string_lossy().into_owned())
}

fn input(cmd: &str, dir: &str) -> serde_json::Value {
    json!({"tool_input": {"command": cmd, "description": "d"}, "cwd": dir})
}

#[test]
fn paths_normalize_join_and_relate_as_posixpath_does() {
    assert_eq!(normpath(""), ".");
    assert_eq!(normpath("/a//b/./c/../d"), "/a/b/d");
    assert_eq!(normpath("//a"), "//a");
    assert_eq!(normpath("///a"), "/a");
    assert_eq!(normpath("../x/.."), "..");
    assert_eq!(normpath("a/../.."), "..");
    assert_eq!(normpath("/.."), "/");
    assert_eq!(normpath("."), ".");
    assert_eq!(
        (
            join("/a", "b"),
            join("/a/", "b"),
            join("/a", "/b"),
            join("", "b")
        ),
        ("/a/b".into(), "/a/b".into(), "/b".into(), "b".into())
    );
    assert_eq!(
        (
            relpath("/m/x/y", "/m"),
            relpath("/m", "/m"),
            relpath("/o", "/m/x")
        ),
        ("x/y".to_owned(), ".".to_owned(), "../../o".to_owned())
    );
}

// Asserts SESSION_WRITES_IN_OWN_TREE.landing_judged.
#[test]
fn a_path_is_the_mirror_a_clone_elsewhere_or_unknown() {
    assert_eq!(
        [
            classify(Some("/m/.worktrees"), "/m"),
            classify(Some("/m/.worktrees/c/x"), "/m"),
            classify(Some("/m/x"), "/m"),
            classify(Some("/mx"), "/m"),
            classify(None, "/m")
        ],
        ["clone", "clone", "main", "elsewhere", "unknown"]
    );
    // the project's records in the common directory (`l7r-close-out`, `l7r-reports`) are no part of the mirror's tree, so a
    // review's reply can be written there; git's own files in it are the mirror's
    assert_eq!(
        [
            classify(Some("/m/.git/l7r-close-out/r.md"), "/m"),
            classify(Some("/m/.git/l7r-reports"), "/m"),
            classify(Some("/m/.git/HEAD"), "/m"),
            classify(Some("/m/.git"), "/m"),
            classify(Some("/m/.git/l7r"), "/m"),
            classify(Some("/m/.git/page-sessions/s/continue.md"), "/m"),
            classify(Some("/m/.git/page-sessions-x"), "/m"),
        ],
        [
            "elsewhere",
            "elsewhere",
            "main",
            "main",
            "main",
            "elsewhere",
            "main"
        ]
    );
}

// Asserts SESSION_WRITES_IN_OWN_TREE.landing_judged.
#[test]
fn the_walk_follows_the_commands_own_cds_variables_and_subshells() {
    let (_dir, m, c) = mirror("walk");
    let h = "/home/u";
    let w = walk(
        &format!("cd {m} && git add x && git commit -q"),
        Some("/tmp"),
        &m,
        h,
    );
    assert!(
        w.cd_into_main
            && w.targets.len() == 2
            && w.targets
                .iter()
                .all(|t| t.class == "main" && t.how == "shell")
    );
    assert_eq!(
        walk("cat > /tmp/x", Some(&m), &m, h).targets[0].class,
        "elsewhere"
    );
    assert_eq!(
        walk(&format!("C={c}; git -C $C rm x"), Some(&m), &m, h).targets[0].class,
        "clone"
    );
    assert!(walk(
        &format!("( cd {c} && make quick ); git log"),
        Some("/tmp"),
        &m,
        h
    )
    .targets
    .iter()
    .all(|t| t.class == "clone"));
    assert!(walk(&format!("cd {m} && git log"), None, &m, h)
        .targets
        .is_empty());
    let named = walk(&format!("git -C {m} commit"), None, &m, h);
    assert_eq!(
        (named.targets[0].class, named.targets[0].how),
        ("main", "named")
    );
    let after = walk(
        "S=/tmp/x; ( cd $S && cat > m.py ); git commit",
        Some(&m),
        &m,
        h,
    );
    assert_eq!(
        after.targets.iter().map(|t| t.class).collect::<Vec<_>>(),
        ["elsewhere", "main"]
    );
    assert_eq!(
        walk("echo $(cd /tmp) > f", Some(&m), &m, h).targets[0].class,
        "main"
    );
    assert_eq!(
        walk("cd && touch f", Some(&m), &m, h).targets[0]
            .path
            .as_deref(),
        Some("/home/u/f")
    );
    assert_eq!(
        walk("cd - && touch f", Some(&m), &m, h).targets[0].class,
        "main"
    );
    assert_eq!(
        walk("pushd /tmp && touch f; popd; touch g", Some("/x"), &m, h)
            .targets
            .iter()
            .map(|t| t.class)
            .collect::<Vec<_>>(),
        ["elsewhere", "elsewhere"]
    );
    assert_eq!(
        walk("cd -- && mkdir d", None, &m, h).targets[0]
            .path
            .as_deref(),
        Some("/home/u/d")
    );
}

#[test]
fn the_walk_reads_each_tool_and_its_paths() {
    let (_dir, m, _c) = mirror("tools");
    let h = "/home/u";
    assert_eq!(
        walk("sudo env X=1 timeout 5 touch /tmp/a", None, &m, h).targets[0]
            .path
            .as_deref(),
        Some("/tmp/a")
    );
    assert!(walk("timeout", None, &m, h).targets.is_empty());
    assert_eq!(
        walk("sed -i -e s/a/b/ /tmp/f /tmp/g", None, &m, h)
            .targets
            .len(),
        2
    );
    // the script given by an option, every bare word is a file
    assert_eq!(
        walk("sed -i --expression=x 's/a/b/' /tmp/f", None, &m, h)
            .targets
            .len(),
        2
    );
    assert_eq!(walk("sed -i -f prog /tmp/f", None, &m, h).targets.len(), 1);
    // `perl -i` and `sed --in-place=SUFFIX` rewrite a file in place too
    for (cmd, n) in [
        ("perl -pi -e s/a/b/ /tmp/f", 1),
        ("perl -i.bak -pe s/a/b/ /tmp/f /tmp/g", 2),
        ("perl -Ilib -e 1 /tmp/f", 0),
        ("perl -Mstrict -pe s/a/b/ /tmp/f", 0),
        ("perl --version /tmp/f", 0),
        ("sed --in-place=.bak s/a/b/ /tmp/f", 1),
        // a script with a space inside its quotes is one word, still the script or `-e`'s argument
        ("sed -i 's/a b/c/' /tmp/f", 1),
        ("sed -i -e 's/a b/c/' /tmp/f", 1),
        ("perl -pi -e 's/a b/c/' /tmp/f", 1),
        // rsync's destination, dd's of= and truncate's files, its -s and -r values aside
        ("rsync -a /tmp/src /tmp/f", 1),
        ("dd if=/tmp/src of=/tmp/f bs=1M", 1),
        ("dd if=/tmp/src", 0),
        ("truncate -s 0 /tmp/f /tmp/g", 2),
        ("truncate -r /tmp/ref /tmp/f", 1),
        ("truncate --size=0 /tmp/f", 1),
    ] {
        assert_eq!(walk(cmd, None, &m, h).targets.len(), n, "{cmd}");
    }
    assert_eq!(
        walk("cp a b /tmp/dest -- ''", None, &m, h).targets[0]
            .path
            .as_deref(),
        Some("/tmp/dest")
    );
    assert_eq!(
        walk("echo x >| /tmp/o 2>&1 >/dev/null", None, &m, h)
            .targets
            .len(),
        1
    );
    // `'a b'` is the one word its quotes make, a file touch makes where the shell stands
    assert_eq!(walk("touch \"/tmp/q\" 'a b'", None, &m, h).targets.len(), 2);
    assert_eq!(
        walk("touch ~/f", None, &m, h).targets[0].path.as_deref(),
        Some("/home/u/f")
    );
    // a name no one assigns is empty, as bash reads it, so `$UNSET/f` is `/f` (what stays unknown is in `tests/binds.rs`)
    assert_eq!(
        walk("touch $UNSET/f", Some(&m), &m, h).targets[0].class,
        "elsewhere"
    );
    assert_eq!(walk("touch /a/$UNSET", None, &m, h).targets[0].how, "named");
    assert_eq!(
        walk("X=$Y; touch $X", Some("/tmp"), &m, h).targets[0].class,
        "elsewhere"
    );
    assert_eq!(walk("touch rel", None, &m, h).targets[0].path, None);
    assert_eq!(
        walk("cd \"$NOPE\" && touch f", Some(&m), &m, h).targets[0].class,
        "main"
    );
    assert!(walk("git", None, &m, h).targets.is_empty());
    assert!(walk("git -c a=b -p log", None, &m, h).targets.is_empty());
    assert_eq!(
        walk("git -c a=b commit", Some("/tmp"), &m, h).targets.len(),
        1
    );
    assert_eq!(
        walk("git -C rel commit", Some("/tmp"), &m, h).targets[0].how,
        "shell"
    );
    assert_eq!(walk("python3 -c 'x'", Some("/tmp"), &m, h).targets.len(), 1);
    assert!(walk("cat <<EOF\ntouch /tmp/x\nEOF", None, &m, h)
        .targets
        .is_empty());
    assert!(walk("{ echo; }", None, &m, h).targets.is_empty());
}

// Asserts SESSION_WRITES_IN_OWN_TREE.git_forms_read.
#[test]
fn a_branch_is_written_by_its_flags_or_a_new_name_alone() {
    let (_dir, m, _) = mirror("branch");
    let n = |cmd: &str| walk(cmd, Some("/tmp"), &m, "/h").targets.len();
    assert_eq!(
        [
            n("git branch -D x"),
            n("git branch --set-upstream-to=o/x"),
            n("git branch new"),
            n("git branch"),
            n("git branch --list x"),
            n("git branch --contains abc"),
            n("git branch --show-current x")
        ],
        [1, 1, 1, 0, 0, 0, 0]
    );
}

// The verdict with the session's clone already known, or known to be missing.
fn judge(input: &serde_json::Value, main: &str, clone: Option<&str>, home: &str) -> super::Verdict {
    super::judge(input, main, || clone.map(str::to_owned), home)
}

// Asserts SESSION_WRITES_IN_OWN_TREE.named_refused.
// Asserts SESSION_WRITES_IN_OWN_TREE.unmovable_refused.
#[test]
fn each_verdict_and_its_words() {
    let (_dir, m, c) = mirror("judge");
    let h = "/h";
    let named = judge(
        &input(&format!("git -C {m} commit"), "/tmp"),
        &m,
        Some(&c),
        h,
    );
    assert_eq!(
        (named.verdict, named.reason, named.cause),
        ("refuse", "named-main", "named")
    );
    assert!(
        explain(&named, &m).contains(&format!("Named: {m}"))
            && explain(&named, &m).contains("Do it in your clone instead")
    );
    assert_eq!(judge(&input("ls", &m), &m, None, h).verdict, "allow");
    // the clone is asked for once, and only of a write standing in main: never of a read or of a write that names the mirror
    let asked = std::cell::Cell::new(0);
    let find = || {
        asked.set(asked.get() + 1);
        None
    };
    let _ = super::judge(&input("ls", &m), &m, find, h);
    let _ = super::judge(&input(&format!("git -C {m} commit"), "/tmp"), &m, find, h);
    assert_eq!(asked.get(), 0);
    let _ = super::judge(&input("git commit", &m), &m, find, h);
    assert_eq!(asked.get(), 1);
    let unresolved = judge(&input("git commit", &m), &m, None, h);
    assert!(
        unresolved.verdict == "refuse"
            && explain(&unresolved, &m).contains("cannot be resolved")
            && explain(&unresolved, &m).contains("standing in")
    );
    let missing = judge(&input("git commit", &m), &m, Some("/nowhere"), h);
    assert!(missing.reason == "clone-missing" && explain(&missing, &m).contains("git clone"));
    let shape = judge(&input("f() { git commit; }; f", &m), &m, Some(&c), h);
    assert!(
        shape.reason == "shape" && explain(&shape, &m).contains("could not be rewritten safely")
    );
}

// Asserts SESSION_WRITES_IN_OWN_TREE.unknown_last_known.
#[test]
fn a_git_c_place_the_walk_cannot_resolve_is_judged_by_what_it_knows() {
    // a `-C` whose known start is in the mirror is the mirror, named; one whose start is outside the mirror's tree is no write
    // there
    let (_dir, m, c) = mirror("c-unresolved");
    let unnamed = judge(
        &input(&format!("git -C {m}/$U commit"), &m),
        &m,
        Some(&c),
        "/h",
    );
    assert_eq!((unnamed.verdict, unnamed.reason), ("refuse", "named-main"));
    let scratch = judge(&input("git -C /x/$U commit", &m), &m, Some(&c), "/h");
    assert_eq!(
        (scratch.verdict, scratch.reason),
        ("allow", "no-write-in-main")
    );
}

// Asserts SESSION_WRITES_IN_OWN_TREE.write_moved.
#[test]
fn a_rewrite_moves_the_write_and_is_re_judged() {
    let (_dir, m, c) = mirror("rewrite");
    let h = "/h";
    let cd = judge(
        &input(&format!("cd {m} && git commit"), "/tmp"),
        &m,
        Some(&c),
        h,
    );
    assert_eq!(
        (cd.verdict, cd.cause, cd.command.as_deref()),
        (
            "rewrite",
            "cd",
            Some(format!("cd {c} && git commit").as_str())
        )
    );
    assert!(
        context_line(&cd, &m).contains("cd'd into")
            && cd.context()["context"]["prepended"] == false
    );
    let stand = judge(&input("git commit", &format!("{m}/sub")), &m, Some(&c), h);
    assert_eq!(
        stand.command.as_deref(),
        Some(
            format!(
                "cd {} && git commit",
                PathBuf::from(&c).join("sub").display()
            )
            .as_str()
        )
    );
    assert!(
        context_line(&stand, &m).contains("standing in") && stand.context()["command"].is_string()
    );
    // the notice sends its reader to CLAUDE.md's section on the trees by its name
    for v in [&cd, &stand] {
        let line = context_line(v, &m);
        assert!(line.contains("(CLAUDE.md, 'Worktrees')") && !line.contains("Session clones"));
    }
    let top = judge(&input("git commit", &m), &m, Some(&c), h);
    assert_eq!(
        top.command.as_deref(),
        Some(format!("cd {c} && git commit").as_str())
    );
}

// Asserts SESSION_WRITES_IN_OWN_TREE.unmovable_refused.
#[test]
fn a_rewrite_s_explanation_names_the_shape_the_clone_and_the_target() {
    let (_dir, m, c) = mirror("rewrite-explain");
    let h = "/h";
    let named = judge(
        &input(&format!("git -C {m} commit"), "/tmp"),
        &m,
        Some(&c),
        h,
    );
    let via = judge(
        &input(&format!("D={m}; cd $D && git commit"), "/tmp"),
        &m,
        Some(&c),
        h,
    );
    assert!(via.reason == "shape" && explain(&via, &m).contains("cds into"));
    let none = super::Verdict {
        clone: None,
        ..named.clone()
    };
    assert!(explain(&none, &m).contains("<your tree under .worktrees/>"));
    let nopath = super::Verdict {
        walk: super::Walk {
            targets: vec![super::Target {
                path: None,
                class: "main",
                how: "named",
                segment: "seg".into(),
                whole: "seg".into(),
                program: None,
                head: "seg".into(),
                redirect: false,
                at: None,
                elsewhere: Vec::new(),
                begun: None,
                into: false,
            }],
            ..named.walk.clone()
        },
        ..named
    };
    assert!(explain(&nopath, &m).contains("a target this cannot resolve, in `seg`"));
    let blank = judge(&json!({}), &m, None, h);
    assert!(
        blank.verdict == "allow"
            && blank.cwd.is_none()
            && context_line(
                &super::Verdict {
                    cause: "standing",
                    ..blank
                },
                &m
            )
            .contains("None")
    );
}

// Four easy misreadings of git. `fetch -n` is `--no-tags`, not a dry run, and no fetch writes the tree, `--dry-run` included (it
// writes `.git`). Each subcommand has its own options that take a value, so one list for all would misread them: `-f` is
// `config`'s `--file` and `worktree`'s `--force`, `-n` is `clone`'s `--no-checkout`, `-c` is `clone`'s `--config` and `switch`'s
// `--create`. `config --global` writes the home's config, not where git runs. And `git stash list` is no write.
// Asserts SESSION_WRITES_IN_OWN_TREE.git_forms_read.
#[test]
fn the_reviews_four_misreadings_stay_read() {
    let (_d, m, _c) = mirror("git-review");
    let at = |cmd: &str| git_writes(cmd, &m);
    let named = |p: &str| vec![(Some(p.to_owned()), "named")];
    assert!(at("git fetch -n origin").is_empty() && at("git fetch -q -n").is_empty());
    assert_eq!(at("git worktree add -f /tmp/wt"), named("/tmp/wt"));
    assert_eq!(at("git worktree add -f /tmp/wt other"), named("/tmp/wt"));
    assert_eq!(at("git config -f /tmp/f.cfg a.b c"), named("/tmp/f.cfg"));
    assert_eq!(at("git clone -n /src/y /tmp/c"), named("/tmp/c"));
    assert_eq!(at("git clone -c a=b /src/y /tmp/c"), named("/tmp/c"));
    assert_eq!(at("git init -b main /tmp/i"), named("/tmp/i"));
    assert!(at("git switch -c nb").is_empty());
    assert_eq!(
        at("git config --global user.name x"),
        named("/home/u/.gitconfig")
    );
    assert!(at("git stash list").is_empty() && at("git stash show -p").is_empty());
}

// `chmod`'s mode and `chown`'s owner are not files: `chmod +x $C/scripts/a.sh` writes no `+x` where the shell stands.
#[test]
fn a_mode_or_an_owner_is_not_a_file_written() {
    let (_d, m, _c) = mirror("chmod-mode");
    let at = |cmd: &str| -> Vec<Option<String>> {
        walk(cmd, Some(&m), &m, "/home/u")
            .targets
            .into_iter()
            .map(|t| t.path)
            .collect()
    };
    let named =
        |ps: &[&str]| -> Vec<Option<String>> { ps.iter().map(|p| Some((*p).to_owned())).collect() };
    assert_eq!(at("chmod +x /tmp/a.sh"), named(&["/tmp/a.sh"]));
    assert_eq!(at("chmod 755 /tmp/a /tmp/b"), named(&["/tmp/a", "/tmp/b"]));
    assert_eq!(at("chmod -R u+rw,go-w /tmp/d"), named(&["/tmp/d"]));
    assert_eq!(at("chmod -x /tmp/a.sh"), named(&["/tmp/a.sh"]));
    assert_eq!(at("chmod --reference=/tmp/r /tmp/a"), named(&["/tmp/a"]));
    assert_eq!(at("chown -R u:g /tmp/d"), named(&["/tmp/d"]));
    assert_eq!(at("chown --reference=/tmp/r /tmp/a"), named(&["/tmp/a"]));
    assert_eq!(
        at("rm -f /tmp/a +x"),
        named(&["/tmp/a", &format!("{m}/+x")])
    );
}

// `os.path.realpath` of a path that need not exist.
#[test]
fn a_path_is_resolved_whether_or_not_it_exists() {
    use std::path::Path;
    assert_eq!(
        realpath(Path::new("./no-such-either")),
        Path::new("no-such-either")
    );
    let d = l7r_os::tempdir::TempDir::new("guard-tree-realpath");
    let real = std::fs::canonicalize(&d).unwrap();
    assert_eq!(realpath(&d.join("a/../b/./c")), real.join("b/c"));
    assert_eq!(realpath(&real), real);
}

mod words;

mod spelled;

mod binds;

mod builds;

mod looks;

// A deadline for a search that might never end. The test `name` (its path in this crate) is run again as a child with `var` set,
// which does the work and prints its answer; the result is whether it passed within `secs`, and what it printed. A child that
// never ends is killed at the deadline and fails its test, rather than holding the run.
pub(super) fn answers_in_time(name: &str, var: &str, secs: u64) -> (bool, String) {
    use std::time::{Duration, Instant};
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(var, "1")
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(secs);
    let done = loop {
        let status = child.try_wait().unwrap();
        if status.is_some() || Instant::now() > deadline {
            break status;
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let _ = child.kill();
    let out = child.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    (done.is_some_and(|s| s.success()), said)
}

mod quotes;

mod cdpath;
mod commands;
mod git_clone;
mod git_run;
mod layout;
mod make_dir;
mod scripts;

// A walk that knows only where a place starts reads the project's records in the common directory as elsewhere too.
// Asserts SESSION_WRITES_IN_OWN_TREE.records_outside.
#[test]
fn a_place_known_only_by_its_start_under_the_records_is_elsewhere() {
    assert_eq!(
        super::class_under("/m/.git/l7r-reports/", "/m"),
        Some("elsewhere")
    );
}

// Catches a tree's own log or state refused as the mirror's, and git's own file beside it let through: by its name, by a pattern that
// may match it, and by a start it may have.
// Asserts SESSION_WRITES_IN_OWN_TREE.records_outside.
#[test]
fn a_trees_git_directory_holds_the_projects_records_beside_gits_own_files() {
    let at = |name: &str| format!("/m/.git/worktrees/{name}");
    for name in [
        "b1/out.txt",
        "b1/496-t18-kept/all3.log",
        "b1/compiled-code",
        "b1/l7r-rest",
        "b1/indexes",
        "b1/prewarm*.log",
    ] {
        assert_eq!(classify(Some(&at(name)), "/m"), "elsewhere", "{name}");
    }
    for name in [
        "b1",
        "b1/HEAD",
        "b1/HEAD.lock",
        "b1/index",
        "b1/index.lock",
        "b1/refs/bisect/x",
        "b1/logs/HEAD",
        "b1/config.worktree",
        "b1/*",
        "b1/*.log",
        "b1/i*",
        "b1/{index,x}",
        "b1/[a-z]x",
        "b1/ind?x",
    ] {
        assert_eq!(classify(Some(&at(name)), "/m"), "main", "{name}");
    }
    for (start, class) in [
        ("b1/standalone-s8-", "elsewhere"),
        ("b1/rust/", "elsewhere"),
        ("b1/in", "main"),
        ("b1/", "main"),
        ("b", "main"),
        ("b1/refs/", "main"),
        ("b1/OR", "main"),
    ] {
        assert_eq!(super::class_under(&at(start), "/m"), Some(class), "{start}");
    }
}

// Were a comment's words read as arguments, `cp x Makefile # a note` would land on `note` and the Makefile's write go unseen.
#[test]
fn a_comments_words_are_no_arguments() {
    let paths = |cmd: &str| -> Vec<String> {
        walk(cmd, Some("/m"), "/m", "/h")
            .targets
            .into_iter()
            .filter_map(|t| t.path)
            .collect()
    };
    assert_eq!(paths("cp /x/a b # a note"), ["/m/b"]);
    assert_eq!(paths("cp /x/a b # it's\ncp /x/a c"), ["/m/b", "/m/c"]);
    assert_eq!(paths("cp /x/a 'b # c'"), ["/m/b # c"]);
    assert_eq!(paths("cp /x/a b#c"), ["/m/b#c"]);
}
