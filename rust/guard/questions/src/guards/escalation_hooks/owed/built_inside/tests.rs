// The 496 T31 shape (494 T79): a host ticked on `develop` with the task its section names as built here still open there.

use std::path::Path;

use super::super::cli;
use l7r_base::tool::ask;

fn git(at: &str, args: &[&str]) {
    let all: Vec<&str> = ["-C", at, "-c", "user.name=t", "-c", "user.email=t@t"]
        .into_iter()
        .chain(args.iter().copied())
        .collect();
    assert!(ask(Path::new("/"), "git", &all, "").ok(), "{args:?}");
}

// `files` committed and each of `refs` moved there.
fn commit(at: &str, files: &[(&str, &str)], refs: &[&str]) {
    for (rel, text) in files {
        let path = Path::new(at).join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    git(at, &["add", "-A"]);
    git(at, &["commit", "-q", "-m", "the state"]);
    for r in refs {
        git(at, &["update-ref", r, "HEAD"]);
    }
}

fn owed(at: &str) -> String {
    cli(&["owed".to_owned(), at.to_owned()]).unwrap().stdout
}

const STAGING: &str = "refs/heads/staging";
const DEVELOP: &str = "refs/heads/develop";
const OPEN: &str = "specs/496-x/tasks.md";
const DONE: &str = "specs/496-x/tasks-done.md";
const T31: &str = "# Plan\n\n### T31 (the host)\n\nBuilt here: T25 - the same suites\nBuilt here: T26 - ticked since\n\n### T32 (a later task)\n\nIt says Built here: T27 - mid-line.\n";

// Asserts TASK_TICK_BRANCH.done_on_develop.
#[test]
fn a_task_left_open_under_its_ticked_host_is_owed_its_tick() {
    l7r_base::log::quiet();
    let d = l7r_base::tempdir::TempDir::new("guard-owed-inside");
    let at = d.canonicalize().unwrap().to_string_lossy().into_owned();
    git(&at, &["init", "-q", "-b", "main"]);
    // no develop: nothing read; then a develop whose plans name no task built here
    commit(&at, &[("a.txt", "a\n")], &[]);
    assert_eq!(owed(&at), "nothing is owed\n");
    git(&at, &["update-ref", DEVELOP, "HEAD"]);
    assert_eq!(owed(&at), "nothing is owed\n");
    // the host open still: its hand-in will tick both
    let plan = "specs/496-x/plan.md";
    let open = "- [ ] T25 the suites\n- [ ] T27 another\n- [ ] T31 the host\n";
    let done = "- [x] T26 ticked since\n- [x] T32 later\n";
    commit(&at, &[(OPEN, open), (DONE, done), (plan, T31)], &[DEVELOP]);
    assert_eq!(owed(&at), "nothing is owed\n");
    // a feature whose every box is ticked owes none, whatever its sections say
    let closed = [
        ("specs/497-y/tasks-done.md", "- [x] T25 a\n- [x] T31 b\n"),
        ("specs/497-y/plan.md", T31),
    ];
    commit(&at, &closed, &[DEVELOP]);
    assert_eq!(owed(&at), "nothing is owed\n");
    // the host ticked and its section archived, T25 open: owed, its command said
    std::fs::remove_file(Path::new(&at).join(plan)).unwrap();
    let left = "- [ ] T25 the suites\n- [ ] T27 another\n";
    let done = "- [x] T26 ticked since\n- [x] T31 the host\n- [x] T32 later\n";
    let archived = "specs/496-x/plan-done.md";
    let files = [(OPEN, left), (DONE, done), (archived, T31)];
    commit(&at, &files, &[DEVELOP, STAGING]);
    let line = "496 T25 was built inside T31, ticked on develop, and its box is open - tick it: make tick F=496 T=T25 NOTE=\"built inside T31\"\n";
    assert_eq!(owed(&at), line);
    // the same where develop holds the feature in the new layout (498 T05)
    std::fs::create_dir_all(d.join("specs/open/features")).unwrap();
    git(&at, &["mv", "specs/496-x", "specs/open/features/496-x"]);
    commit(&at, &[], &[DEVELOP, STAGING]);
    assert_eq!(owed(&at), line);
    git(&at, &["mv", "specs/open/features/496-x", "specs/496-x"]);
    commit(&at, &[], &[DEVELOP, STAGING]);
    // the list's own items stand first
    l7r_base::env::set("L7R_OWED_NOW", "86400");
    let owe = ["owe", &at, "ask the GM", "later"].map(str::to_owned);
    assert_eq!(cli(&owe).unwrap().code, 0);
    let item = "#1 ask the GM (when: later; owed 1970-01-02T00:00:00Z)\n";
    assert_eq!(owed(&at), format!("{item}{line}"));
    // its tick filed onto staging, develop not there yet: nothing more to do
    let done = format!("{done}- [x] T25 the suites built inside T31\n");
    commit(
        &at,
        &[(OPEN, "- [ ] T27 another\n"), (DONE, &done)],
        &[STAGING],
    );
    assert_eq!(owed(&at), item);
}
