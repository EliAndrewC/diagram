// A crate a `--own` run picks only for a file its tests read (`standing.rs`): run on the program that stands, and built only where none
// does or its tests go red there.

use std::sync::{Arc, Mutex};

use super::changed::{based, ran};
use super::*;

// `b`, which reads `scripts/`, tested whole once, then the script and `a`, which `b` is built on, both moved.
fn moved(tag: &str) -> (TempDir, Held<World>, usize) {
    let (root, world) = based(tag);
    let whole = world.map(|w| World { own: None, ..w });
    assert_eq!(answer(&whole, "test", &[], false).code, 0);
    let world = whole.map(|w| World {
        own: Some("base".to_owned()),
        ..w
    });
    std::fs::write(root.join("scripts/x.sh"), "two\n").unwrap();
    std::fs::write(root.join("rust/a/src/lib.rs"), "pub fn moved() {}\n").unwrap();
    let from = calls(&world).len();
    (root, world, from)
}

// The crates built since `from` calls, joined or alone.
fn builds(world: &World, from: usize) -> Vec<&'static str> {
    let calls = calls(world)[from..].join("\n");
    let built: Vec<&str> = calls
        .lines()
        .filter(|c| c.starts_with("test --no-run"))
        .collect();
    let named = |words: [&str; 2]| built.iter().any(|c| words.iter().any(|w| c.contains(w)));
    [("a", ["rust/a/", "-p pkg-a"]), ("b", ["rust/b/", "-p b"])]
        .into_iter()
        .filter(|(_, words)| named(*words))
        .map(|(k, _)| k)
        .collect()
}

// Catches a crate compiled for nothing but a moved file its tests read, and that file's tests not run.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn a_crate_picked_for_a_file_it_reads_is_tested_on_the_program_that_stands() {
    let (_root, world, from) = moved("stands");
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 0, "{}", done.stderr);
    assert_eq!(builds(&world, from), ["a"]);
    // `a` is built, to the program that passed before
    assert_eq!(ran(&world, from), ["b"]);
    let said = "rust-checks: test on rust/b: only files its tests read moved - all its tests passed on the test program that stands, nothing compiled: ";
    assert!(done.stdout.contains(said), "{}", done.stdout);
    // no green of it is kept, since the program is behind in `a`: a whole run builds it
    let from = calls(&world).len();
    let whole = world.map(|w| World { own: None, ..w });
    assert_eq!(answer(&whole, "test", &[], false).code, 0);
    assert_eq!(builds(&whole, from), ["b"]);
}

// Catches a change sent back for a program that was only old, its red told to the runner, or a true red lost.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn a_red_on_the_program_that_stands_is_built_and_run_again_and_only_that_counts() {
    for broken in [false, true] {
        let (root, mut world, _) = moved("red");
        let said = Arc::new(Mutex::new(Vec::new()));
        let to = Arc::clone(&said);
        world.make = "check-tier".to_owned();
        world.at_once = Box::new(move |l: &str| to.lock().unwrap().push(l.to_owned()));
        // red until the program is built again, and after it too where the change is `broken`
        let red =
            "test t ... FAILED\n\nfailures:\n    t\n\ntest result: FAILED. 0 passed; 1 failed\n";
        let lib = world.target.join("b-lib");
        let tag = std::fs::read(&lib).unwrap();
        let was = std::fs::metadata(&lib).unwrap().modified().unwrap();
        fakes::binary(&lib, "red", move |c| {
            // its first run was the whole one that made the record, so its second is the one on the old program
            if broken || c.nth("exe b-lib") == 2 {
                return fakes::says(101, red);
            }
            fakes::says(0, "test result: ok. 1 passed\n")
        });
        // the fake put in its place is the same program to the record
        std::fs::write(&lib, tag).unwrap();
        let file = std::fs::File::options().write(true).open(&lib).unwrap();
        file.set_modified(was).unwrap();
        let from = calls(&world).len();
        let done = answer(&world, "test", &[], false);
        assert_eq!(done.code, i32::from(broken), "{}", done.stderr);
        assert_eq!(builds(&world, from), ["a", "b"]);
        assert!(!done.stdout.contains("the test program that stands"));
        let steps: Vec<(String, i64)> = super::phases::phases(&root)
            .iter()
            .filter(|p| p["crates"][0] == "rust/b" && p["code"] != 0)
            .map(|p| {
                (
                    p["step"].as_str().unwrap().to_owned(),
                    p["code"].as_i64().unwrap(),
                )
            })
            .collect();
        let mut want = vec![("test-standing".to_owned(), 101)];
        want.extend(broken.then(|| ("test".to_owned(), 101)));
        assert_eq!(steps, want);
        // only the built program's red is run again, and told
        assert_eq!(said.lock().unwrap().len(), usize::from(broken));
    }
}

// Catches a program taken for the crate's own though its files, a file it compiles in or the program itself moved since, or in a run
// that asks for a fresh answer.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn a_program_that_is_not_the_crate_s_own_as_it_stands_is_built() {
    type Move = fn(&Path, &mut World);
    let moves: [(&str, Move); 5] = [
        ("own", |root, _| {
            // a program of its own, which no `mod` line has to name
            std::fs::create_dir_all(root.join("rust/b/src/bin")).unwrap();
            std::fs::write(root.join("rust/b/src/bin/new.rs"), "fn main() {}\n").unwrap();
        }),
        ("gone", |_, w| {
            std::fs::remove_file(w.target.join("b-it")).unwrap();
        }),
        ("rebuilt", |_, w| {
            std::fs::write(w.target.join("b-lib"), "# another program\n").unwrap();
        }),
        ("unrecorded", |root, _| {
            std::fs::remove_file(root.join(".git/rust-checks/program-b")).unwrap();
        }),
        ("fresh", |_, w| w.no_reuse = true),
    ];
    for (tag, change) in moves {
        let (root, mut world, from) = moved(tag);
        change(&root, &mut world);
        let done = answer(&world, "test", &[], false);
        assert_eq!(done.code, 0, "{tag}: {}", done.stderr);
        assert!(
            !done.stdout.contains("the test program that stands"),
            "{tag}"
        );
        assert!(builds(&world, from).contains(&"b"), "{tag}");
    }
}

// Catches a program standing over a moved file of the crate's own or one it compiles in, and the readers' names left out of the run.
// Asserts CHECKS_RERUN_ONLY_WHAT_CHANGED.tree_readers_apart.
#[test]
fn the_named_readers_alone_run_and_an_own_file_or_one_compiled_in_ends_the_stand() {
    let (root, world) = based("readers");
    let toml = root.join("rust/b/Cargo.toml");
    let text = std::fs::read_to_string(&toml).unwrap();
    let named = "reads = [\"scripts/\"]\nreaders = [\"tree::\"]\n";
    std::fs::write(&toml, text.replace("reads = [\"scripts/\"]\n", named)).unwrap();
    std::fs::write(root.join("data.txt"), "one\n").unwrap();
    let lib = "const D: &str = include_str!(\"../../../data.txt\");\n";
    std::fs::write(root.join("rust/b/src/lib.rs"), lib).unwrap();
    super::fakes::git(&root, &["add", "-A"]);
    super::fakes::git(&root, &["commit", "-qm", "named"]);
    super::fakes::git(&root, &["branch", "-f", "base"]);
    let whole = world.map(|w| World { own: None, ..w });
    assert_eq!(answer(&whole, "test", &[], false).code, 0);
    let world = whole.map(|w| World {
        own: Some("base".to_owned()),
        ..w
    });
    let from = calls(&world).len();
    std::fs::write(root.join("scripts/x.sh"), "two\n").unwrap();
    let done = answer(&world, "test", &[], false);
    assert!(
        done.stdout
            .contains("its readers passed on the test program that stands"),
        "{}{}",
        done.stdout,
        done.stderr
    );
    assert_eq!(builds(&world, from), [""; 0]);
    let since = calls(&world)[from..].to_vec();
    let mut run = since.iter().filter(|c| c.starts_with("exe "));
    assert!(run.all(|c| c.ends_with(" tree::")), "{since:?}");
    // a file it compiles in, or one of its own, moved on the base too: `--own` picks it for its read alone, so only the program's key
    // can tell
    let moves = [
        ("data.txt", "two\n".to_owned()),
        ("rust/b/src/lib.rs", format!("{lib}pub fn more() {{}}\n")),
    ];
    for (nth, (file, text)) in moves.into_iter().enumerate() {
        std::fs::write(root.join(file), text).unwrap();
        super::fakes::git(&root, &["add", file]);
        super::fakes::git(&root, &["commit", "-qm", "moved"]);
        super::fakes::git(&root, &["branch", "-f", "base"]);
        std::fs::write(root.join("scripts/x.sh"), format!("more {nth}\n")).unwrap();
        let from = calls(&world).len();
        assert_eq!(answer(&world, "test", &[], false).code, 0);
        assert_eq!(builds(&world, from), ["b"], "{file}");
        // built once, it stands again
        std::fs::write(root.join("scripts/x.sh"), format!("again {nth}\n")).unwrap();
        let from = calls(&world).len();
        assert_eq!(answer(&world, "test", &[], false).code, 0);
        assert_eq!(builds(&world, from), [""; 0], "{file}");
    }
}
