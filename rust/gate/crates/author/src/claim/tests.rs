// The claim: every source of a taken number, each refusal, the renumber form and what the Python raised.

use std::path::{Path, PathBuf};

use l7r_gate_core::ci::fixtures::{commit, git, put, scratch};
use l7r_records::checks::resolved;
use serde_json::json;

use super::{cli, kind, py_int, Reply};

fn ask(args: &[&str], cwd: &Path) -> Reply {
    cli(
        &args.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>(),
        cwd,
    )
}

// A main checkout with main's `specs/` (195 twice), a fetched `origin/main`, a sibling tree's unpushed claim and the ledger, in
// the develop branch layout (476 T26): the coordinator's tree `a` under its `.worktrees/` (its `.git` a FILE), named in the registry.
fn mirror(tag: &str) -> (l7r_base::tempdir::TempDir, PathBuf, PathBuf) {
    let dir = scratch(tag);
    let m = resolved(&dir);
    git(&m, &["init", "-q", "-b", "main"]);
    git(&m, &["config", "user.email", "t@t"]);
    git(&m, &["config", "user.name", "t"]);
    commit(&m, "specs/104-fetched/spec.md", "x\n");
    git(&m, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
    git(&m, &["rm", "-qr", "specs/104-fetched"]);
    git(&m, &["commit", "-qm", "gone"]);
    put(&m, "specs/100-one/spec.md", "x\n");
    put(&m, "specs/100-two/spec.md", "x\n");
    put(&m, "specs/notes.md", "x\n");
    put(&m, "specs/101-a-file", "x\n");
    put(&m, ".worktrees/b/specs/102-sibling/spec.md", "x\n");
    put(&m, ".worktrees/stray-file", "x\n");
    // 476 T77: the old shape's session clone is no source any more - its 109 never counts
    put(&m, ".clones/old/specs/109-old-shape/spec.md", "x\n");
    let ledger = "{\"number\": 103, \"slug\": \"ledgered\"}\n{torn\n\n\"no key here\"\n[\"other\"]\n{\"slug\": \"none\"}\n";
    put(&m, ".specify/feature-numbers.jsonl", ledger);
    git(&m, &["worktree", "add", "-q", "--detach", ".worktrees/a"]);
    let a = m.join(".worktrees/a");
    let entry = l7r_base::builder_pool::Tree {
        tree: a.clone(),
        feature: String::new(),
        tasks: vec![l7r_base::builder_pool::COORDINATOR.to_owned()],
        since: String::new(),
    };
    l7r_base::builder_pool::write(&m.join(".git"), &[entry]).unwrap();
    (dir, m, a)
}

#[test]
fn a_claim_takes_one_past_every_source_and_records_itself() {
    let (_dir, m, a) = mirror("claim-next");
    let peek = ask(&["--dry-run", "--", "new-thing"], &a);
    assert_eq!(peek.stdout, "105-new-thing\n");
    assert!(peek
        .stderr
        .contains("main holds 100 twice: 100-one, 100-two"));
    assert!(peek.stderr.contains(
        "DRY RUN - next is 105-new-thing  (main=100  origin/main=104  trees=102  ledger=103)"
    ));
    assert!(!a.join("specs/105-new-thing").exists());
    let done = ask(&["new-thing"], &a);
    assert_eq!((done.code, done.stdout.as_str()), (0, "105-new-thing\n"));
    assert!(a.join("specs/105-new-thing").is_dir());
    assert!(done.stderr.contains("export SPECIFY_FEATURE=105-new-thing\nexport SPECIFY_FEATURE_DIRECTORY=specs/105-new-thing\n"));
    assert!(done.stderr.contains("**Approved**: the GM, 20"));
    assert!(done
        .stderr
        .contains("**Approved**: overflow of <predecessor's number>"));
    assert_eq!(
        std::fs::read_to_string(a.join(".tooling/feature.json")).unwrap(),
        "{\n  \"feature_directory\": \"specs/105-new-thing\"\n}\n"
    );
    // the old path reaches it (496 T18)
    assert!(a.join(".specify/feature.json").is_symlink());
    let ledger = std::fs::read_to_string(m.join(".specify/feature-numbers.jsonl")).unwrap();
    let last: serde_json::Value = serde_json::from_str(ledger.lines().last().unwrap()).unwrap();
    assert_eq!(
        (
            last["number"].clone(),
            last["slug"].clone(),
            last["clone"].clone()
        ),
        (json!(105), json!("new-thing"), json!("a"))
    );
    // the clone's own claim is a source of the next
    assert_eq!(ask(&["--dry-run", "--", "later"], &a).stdout, "106-later\n");
    // a slug in use anywhere is refused, the ledger's among them
    for used in ["new-thing", "sibling", "ledgered", "fetched", "one"] {
        let refused = ask(&[used], &a);
        assert_eq!(refused.code, 2, "{used}");
        assert!(refused.stderr.contains("is already in use"), "{used}");
    }
}

#[test]
fn the_renumber_form_moves_a_directory_tracked_or_not() {
    let (_dir, m, a) = mirror("claim-renumber");
    put(&a, "specs/050-tracked/spec.md", "x\n");
    git(&a, &["add", "-A"]);
    put(&a, "specs/051-loose/spec.md", "x\n");
    let moved = ask(&["--renumber", "specs/050-tracked/"], &a);
    assert_eq!((moved.code, moved.stdout.as_str()), (0, "105-tracked\n"));
    assert!(moved
        .stderr
        .contains("renumbered specs/050-tracked/ -> specs/105-tracked/"));
    assert!(a.join("specs/105-tracked/spec.md").is_file() && !a.join(".specify").exists());
    assert!(git(&a, &["status", "--short"]).contains("specs/105-tracked/spec.md"));
    assert_eq!(
        ask(&["--renumber=specs/051-loose"], &a).stdout,
        "106-loose\n"
    );
    let ledger = std::fs::read_to_string(m.join(".specify/feature-numbers.jsonl")).unwrap();
    assert!(ledger.contains("\"renumbered_from\": 51"));
    let gone = ask(&["--renumber", "specs/052-gone"], &a);
    assert_eq!(gone.code, 2);
    assert!(gone
        .stderr
        .contains("specs/052-gone is not an existing specs/NNN-<slug>/ directory in"));
    assert_eq!(ask(&["--renumber", "specs/nonumber"], &a).code, 2);
    // a move onto a file of the next number's name fails as the rename raised
    put(&a, "specs/060-blocked/spec.md", "x\n");
    put(&a, "specs/107-blocked", "x\n");
    assert_eq!(ask(&["--renumber", "specs/060-blocked"], &a).code, 1);
}

#[test]
fn each_refusal_writes_nothing() {
    let (_dir, m, a) = mirror("claim-refusals");
    let refused = |args: &[&str], cwd: &Path, says: &str| {
        let r = ask(args, cwd);
        assert_eq!(r.code, 2, "{args:?}: {r:?}");
        assert!(r.stderr.contains(says), "{args:?}: {}", r.stderr);
    };
    refused(&["Bad_Slug"], &a, "slug 'Bad_Slug' is not lower-case kebab");
    refused(&["a--b"], &a, "is not lower-case kebab");
    refused(&[], &a, "give exactly one of a slug");
    refused(
        &["x", "--renumber", "specs/100-one"],
        &a,
        "give exactly one of a slug",
    );
    refused(&["x", "--root", m.to_str().unwrap()], &a, "is the MIRROR");
    // 476 T02: the refusal names the develop branch layout's trees; 476 T77: no session clone under .clones/ any more
    let worktrees = format!("run this from your tree under {}/.worktrees/", m.display());
    refused(&["x", "--root", m.to_str().unwrap()], &a, &worktrees);
    assert!(!ask(&["x", "--root", m.to_str().unwrap()], &a)
        .stderr
        .contains(".clones"));
    refused(&["x", "y"], &a, "unrecognized arguments: y");
    refused(&["--", "x", "y"], &a, "unrecognized arguments: y");
    refused(
        &["--lock-timeout", "soon", "x"],
        &a,
        "invalid float value: 'soon'",
    );
    refused(&["--bogus", "x"], &a, "unrecognized arguments: --bogus");
    // Python's `$` before a final newline: the slug passes the house-style test
    assert_eq!(ask(&["--dry-run", "nl\n"], &a).code, 0);
    // the lock held by another open file: refused after the timeout, naming it
    let lock =
        l7r_gate_core::record::repo::flock_within(&m.join(".specify/feature-numbers.lock"), 1.0)
            .unwrap();
    refused(&["--lock-timeout", "0.05", "x"], &a, "within 0.05s:");
    drop(lock);
    assert!(!a.join("specs").exists() && !a.join(".specify").exists());
}

#[test]
fn a_root_outside_the_trees_counts_itself_and_the_roots_resolve() {
    let (_dir, m, a) = mirror("claim-roots");
    let held = scratch("claim-outside");
    let outside = resolved(&held);
    put(&outside, "specs/300-mine/spec.md", "x\n");
    let peek = ask(
        &[
            "--dry-run",
            "--root",
            outside.to_str().unwrap(),
            "--main",
            m.to_str().unwrap(),
            "x",
        ],
        &a,
    );
    assert_eq!(peek.stdout, "301-x\n");
    // `--root` relative to the working directory, `--main` defaulting to the root itself where it holds no repository
    let rel = ask(&["--dry-run", "--root", ".", "x"], &outside);
    assert_eq!(rel.code, 2);
    assert!(rel.stderr.contains("is the MIRROR"));
    // no repository and no root: `git rev-parse` failed, which the Python raised on
    let bare = ask(&["x"], &outside);
    assert_eq!(bare.code, 1);
    assert!(bare.stderr.contains("Traceback") && bare.stderr.contains("CalledProcessError"));
    assert_eq!(ask(&["x"], Path::new("/nonexistent/x")).code, 1);
}

#[test]
fn what_the_python_raised_raises() {
    let (_dir, m, a) = mirror("claim-raises");
    let ledger = m.join(".specify/feature-numbers.jsonl");
    let raises = |text: &[u8], says: &str| {
        std::fs::write(&ledger, text).unwrap();
        let r = ask(&["--dry-run", "x"], &a);
        assert_eq!(r.code, 1, "{says}");
        assert!(r.stderr.contains(says), "{says}: {}", r.stderr);
    };
    raises(b"3\n", "argument of type 'int' is not iterable");
    raises(b"[\"number\"]\n", "list indices must be integers");
    raises(b"\"a number\"\n", "str indices must be integers");
    raises(b"{\"number\": \"x\"}\n", "invalid literal for int()");
    raises(b"{\"number\": null}\n", "int() argument must be");
    raises(&[0xff, b'\n'], "UnicodeDecodeError");
    std::fs::write(&ledger, "{\"number\": \" 1_10 \", \"slug\": 7}\n{\"number\": 120.9}\n{\"number\": true, \"slug\": null}\n").unwrap();
    assert_eq!(ask(&["--dry-run", "x"], &a).stdout, "121-x\n");
    // the ledger a directory: its append raised
    std::fs::remove_file(&ledger).unwrap();
    std::fs::create_dir(&ledger).unwrap();
    assert_eq!(ask(&["x"], &a).code, 1);
    std::fs::remove_dir(&ledger).unwrap();
    // the next directory's name taken by a file
    put(&a, "specs/106-taken", "x\n");
    assert_eq!(ask(&["taken"], &a).code, 1);
    // `.specify` a file, then `feature.json` a directory
    put(&a, ".specify", "x\n");
    assert_eq!(ask(&["spec-file"], &a).code, 1);
    std::fs::remove_file(a.join(".specify")).unwrap();
    std::fs::create_dir_all(a.join(".specify/feature.json")).unwrap();
    assert_eq!(ask(&["pointer-dir"], &a).code, 1);
    // the lock's directory cannot be made
    std::fs::remove_dir_all(m.join(".specify")).unwrap();
    put(&m, ".specify", "x\n");
    assert_eq!(ask(&["no-lock"], &a).code, 1);
}

#[test]
fn values_read_as_python_reads_them() {
    assert_eq!(py_int(&json!(true)), Ok(1));
    assert_eq!(py_int(&json!(-4)), Ok(-4));
    assert_eq!(py_int(&json!(7.9)), Ok(7));
    assert_eq!(py_int(&json!(" 12 ")), Ok(12));
    assert!(py_int(&json!([1])).is_err());
    let kinds: Vec<&str> = [
        json!(null),
        json!(false),
        json!(1.5),
        json!(1),
        json!("s"),
        json!([]),
        json!({}),
    ]
    .iter()
    .map(kind)
    .collect();
    assert_eq!(
        kinds,
        ["NoneType", "bool", "float", "int", "str", "list", "dict"]
    );
}

// RED FIRST (463 T041): the develop branch layout - the coordinator's tree (its `.git` a FILE, named in the registry) claims under
// the main checkout's lock and ledger, and a builder's tree under `<m>/.worktrees/`, made by `git worktree add`, is a source of
// the next number and claims under the same main checkout.
#[test]
fn in_the_develop_branch_layout_a_tree_claims_under_the_main_checkout() {
    let (_dir, m, coord) = mirror("claim-layout");
    git(&m, &["worktree", "add", "-q", "--detach", ".worktrees/b1"]);
    put(&m, ".worktrees/b1/specs/106-unpushed/spec.md", "x\n");
    let peek = ask(&["--dry-run", "--", "new-thing"], &coord);
    assert_eq!(peek.stdout, "107-new-thing\n", "{}", peek.stderr);
    assert!(peek
        .stderr
        .contains("(main=100  origin/main=104  trees=106  ledger=103)"));
    let done = ask(&["new-thing"], &coord);
    assert_eq!((done.code, done.stdout.as_str()), (0, "107-new-thing\n"));
    assert!(coord.join("specs/107-new-thing").is_dir());
    let ledger = std::fs::read_to_string(m.join(".specify/feature-numbers.jsonl")).unwrap();
    assert!(ledger.contains("\"slug\": \"new-thing\""), "{ledger}");
    // a builder's tree claims under the same main checkout, the coordinator's claim among its sources
    assert_eq!(
        ask(&["--dry-run", "--", "later"], &m.join(".worktrees/b1")).stdout,
        "108-later\n"
    );
    assert_eq!(ask(&["unpushed"], &coord).code, 2);
}

// SC-006 of feature 496: code from before the tooling home's move takes numbers by the old path while this build takes them and the
// state moves under both. No number is given twice, and one ledger holds every row.
#[test]
fn a_taker_by_the_old_path_and_one_by_the_new_never_take_one_number() {
    use std::io::Write as _;
    for first_made in [false, true] {
        let (_dir, m, a) = mirror("claim-two-homes");
        if first_made {
            std::fs::remove_file(m.join(".specify/feature-numbers.jsonl")).unwrap();
        }
        let old = |_: usize| {
            let home = m.join(".specify");
            let held = l7r_base::tool::flock_within(&home.join("feature-numbers.lock"), 30.0)
                .unwrap()
                .unwrap();
            let at = home.join("feature-numbers.jsonl");
            let text = std::fs::read_to_string(&at).unwrap_or_default();
            let top = text
                .lines()
                .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
                .filter_map(|r| r.get("number")?.as_i64())
                .max();
            // the fixture's other sources end at 104
            let n = top.unwrap_or(0).max(104) + 1;
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&at)
                .unwrap();
            writeln!(f, "{{\"number\": {n}, \"slug\": \"old-{n}\"}}").unwrap();
            drop(held);
            n
        };
        let new = |i: usize| {
            let got = ask(&["--lock-timeout", "30", "--", &format!("new-{i}")], &a);
            assert_eq!(got.code, 0, "{}", got.stderr);
            got.stdout[..3].parse::<i64>().unwrap()
        };
        // a first ledger made by this build, then found by the old path's taker
        let first: Vec<i64> = first_made.then(|| new(6)).into_iter().collect();
        let mut taken = std::thread::scope(|s| {
            let one = s.spawn(|| (0..6).map(old).collect::<Vec<_>>());
            let two = s.spawn(|| (0..6).map(new).collect::<Vec<_>>());
            // each name moved as soon as it stands, while both take
            for name in ["feature-numbers.lock", "feature-numbers.jsonl"] {
                while !m.join(".specify").join(name).exists() {
                    std::thread::yield_now();
                }
                l7r_base::tooling_home::relocate(&m, name).unwrap();
            }
            [first, one.join().unwrap(), two.join().unwrap()].concat()
        });
        taken.sort_unstable();
        let end = if first_made { 118 } else { 117 };
        assert_eq!(taken, (105..end).collect::<Vec<_>>(), "{first_made}");
        let ledger = std::fs::read_to_string(m.join(".tooling/feature-numbers.jsonl")).unwrap();
        let rows = ledger.lines().filter(|l| l.contains("\"number\": 1"));
        // the fixture's own row, 103, or the first one made
        assert_eq!(rows.count(), 13);
        assert!(m.join(".specify/feature-numbers.jsonl").is_symlink());
    }
}
