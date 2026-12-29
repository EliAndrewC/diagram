// The day the fault was seen, replayed: S1566, a light task, waited on S1522's command, ticked on `staging` alone.

use super::*;
use crate::testkit::git;
use karo_os::tempdir::TempDir;

fn put(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

// A clone whose `develop` stands before the commits `made` (a subject and the file each changes), which `staging` holds; feature 461's
// tasks are `lines`. The tools' folder is the scratch one, with no build in it.
fn world(lines: &str, made: &[(&str, &str)]) -> (TempDir, PathBuf) {
    let dir = TempDir::new("tool-wait");
    let clone = dir.join("c");
    std::fs::create_dir_all(&clone).unwrap();
    karo_text::env::set("KARO_TOOLS_DIR", dir.join("tools"));
    git(&clone, &["init", "-q"]);
    karo_os::testkit::tasks::put(&clone.join("specs/open/features/461-lane"), lines);
    super::super::light::record(&clone.join(".git"), 2);
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "the record"]);
    git(&clone, &["update-ref", DEVELOP, "HEAD"]);
    for (subject, file) in made {
        put(&clone.join(file), subject);
        git(&clone, &["add", "-A"]);
        git(&clone, &["commit", "-q", "-m", subject]);
    }
    git(&clone, &["update-ref", STAGING, "HEAD"]);
    (dir, clone)
}

fn asked(clone: &Path, tasks: &[&str], said: &str) -> Option<(String, String)> {
    let tasks: Vec<String> = tasks.iter().map(|t| (*t).to_owned()).collect();
    ToolWaits::new(clone, &clone.join(".git")).first(&Staged::read(clone), "461", &tasks, said)
}

const MOVE: (&str, &str) = ("S1522: one task moved", "rust/gate/crates/x/src/lib.rs");

// Asserts WORK_COMPARED_WITH_DEVELOP.light_waits_for_build.
// Catches a light task offered between its wait's hand-in and the build that can run the command: through the promotion too, since the
// build came 8 minutes after it that day.
#[test]
fn a_light_task_waits_until_the_build_holds_the_hand_in_it_waited_for() {
    let (dir, clone) = world(
        "- [ ] T01 [waits-on: S1522] [kind: docs/tooling] the moves\n",
        &[MOVE],
    );
    let tip = git(&clone, &["rev-parse", STAGING]);
    let before = git(&clone, &["rev-parse", DEVELOP]);
    let why = format!("it waits on S1522, whose hand-in {} changed the tools and is not in their shared build yet, the only one a light tree runs; it waits for the promotion of staging and the build of it, and where `make running-build` names an older build, for that to be moved (S1630)", &tip[..10]);
    let held = Some(("T01".to_owned(), why));
    assert_eq!(asked(&clone, &["T01"], ""), held);
    // promoted, its build still the one before
    put(&dir.join("tools/good/commit"), &format!("{before}\n"));
    git(&clone, &["update-ref", DEVELOP, STAGING]);
    assert_eq!(asked(&clone, &["T01"], ""), held);
    // built
    put(&dir.join("tools/good/commit"), &format!("{tip}\n"));
    assert_eq!(asked(&clone, &["T01"], ""), None);
    // a build's commit this repository does not know, or none written: develop is asked, which holds it
    for unread in ["0123456789abcdef0123456789abcdef01234567", ""] {
        put(&dir.join("tools/good/commit"), unread);
        assert_eq!(asked(&clone, &["T01"], ""), None, "{unread}");
    }
}

// Asserts WORK_COMPARED_WITH_DEVELOP.light_waits_for_build.
// Catches a wait read from one place alone, or a task held that waits on nothing it lacks.
#[test]
fn a_wait_is_read_wherever_it_is_said_and_nothing_else_is_one() {
    let lines = "- [x] T09 the command\n\
        - [ ] T01 [kind: docs/tooling] (waits: T09 lands) its own feature's\n\
        - [ ] T02 [waits-on: F477.T146] [kind: docs/tooling] another feature's\n\
        - [ ] T03 [kind: docs/tooling] its brief says it\n\
        - [ ] T04 [kind: docs/tooling] beside S1522, named and no wait\n\
        - [ ] T05 [waits-on: S1522] [kind: local/tooling] a Rust builder's\n\
        - [ ] T06 [blocking] [waits-on: S1522] [kind: docs/tooling] mends staging\n\
        - [ ] T07 [waits-on: S1523] [kind: docs/tooling] on a page alone\n";
    let (_dir, clone) = world(
        lines,
        &[
            MOVE,
            ("461 T09: a flag", "scripts/x.sh"),
            ("477 T146: a target", "Makefile"),
            ("S1523: a page", "docs/x.md"),
        ],
    );
    let on = |t: &str, said: &str| {
        asked(&clone, &[t], said).map(|(_, w)| w.split(',').next().unwrap().to_owned())
    };
    let waits = |n: &str| Some(format!("it waits on {n}"));
    assert_eq!(on("T01", ""), waits("461 T09"));
    assert_eq!(on("T02", ""), waits("477 T146"));
    assert_eq!(on("T03", "T09"), waits("461 T09"));
    assert_eq!(on("T04", "S1522"), waits("S1522"));
    for free in ["T03", "T04", "T05", "T06", "T07"] {
        assert_eq!(on(free, ""), None, "{free}");
    }
    // a bundle names the one of its tasks that waits
    let (t, _) = asked(&clone, &["T04", "T01"], "").unwrap();
    assert_eq!(t, "T01");
}

// Asserts WORK_COMPARED_WITH_DEVELOP.light_waits_for_build.
// Catches a light task offered at `staging`'s tip for a make target that only `staging` holds: its tree has the rule and no tool behind it.
#[test]
fn a_light_task_naming_a_target_only_staging_holds_waits_wherever_its_tree_starts() {
    let (_dir, clone) = world(
        "- [ ] T01 [kind: docs/tooling] run make lane-eject, 477 T146's\n",
        &[],
    );
    put(&clone.join("Makefile"), "lane-eject:\n");
    git(&clone, &["add", "-A"]);
    git(&clone, &["commit", "-q", "-m", "477 T146: make lane-eject"]);
    git(&clone, &["update-ref", STAGING, "HEAD"]);
    std::fs::remove_file(clone.join("Makefile")).unwrap();
    let tasks = ["T01".to_owned()];
    assert!(super::super::staging_start::staging_start(&clone, "461", &tasks).is_some());
    let (_, why) = asked(&clone, &["T01"], "").unwrap();
    assert!(why.starts_with("its line names `make lane-eject`"), "{why}");
}

// Asserts WORK_COMPARED_WITH_DEVELOP.light_waits_for_build.
// Catches the build looked for in the wrong place: under the home where no folder is named.
#[test]
fn the_build_s_file_stands_under_the_tools_folder_else_the_home_s() {
    karo_text::env::set("HOME", "/h");
    assert_eq!(build_file(), Path::new("/h/.cache/l7r-tools/good/commit"));
    karo_text::env::set("KARO_TOOLS_DIR", "/t");
    assert_eq!(build_file(), Path::new("/t/good/commit"));
}
