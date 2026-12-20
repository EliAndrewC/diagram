// The checks' own rewrites said to the kept output (489 T86): a stub `last-run.sh` whose `--state` is the files' own text.

use std::time::Duration;

use super::super::own_writes::{own, own_in, STATE};
use super::super::run::Ran;
use super::super::slot::{take, Slots};
use super::slot::{quiet, telling};
use super::{dispatch, fmtfile::fake_rustfmt, scratch, two_crates, world_with};
use l7r_gate_core::ci::fixtures::git;

const STUB: &str = "[ \"$1\" = --state ] && cat rust/a/src/lib.rs rust/b/src/lib.rs | cksum\n";

#[test]
fn a_rewrite_of_the_checks_own_is_followed_and_an_edit_between_two_is_not() {
    let (root, ..) = two_crates();
    let (lib, file) = (root.join("rust/a/src/lib.rs"), root.join("state"));
    let write = |text: &str| std::fs::write(&lib, text).unwrap();
    let mut world = world_with(&root, "exit 0");
    // outside a stand-in's run nothing is asked or written
    assert_eq!(own(&world, || 7), 7);
    assert!(!file.exists());
    world.root = l7r_base::env::Rooted::with(&*root, &[(STATE, file.to_str().unwrap())]);
    let said = || std::fs::read_to_string(&file).unwrap_or_default();
    // no script to ask: the code cannot be read
    std::fs::write(&file, "x").unwrap();
    own(&world, || ());
    assert_eq!(said(), "unread");
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    std::fs::write(root.join("scripts/gates/last-run.sh"), STUB).unwrap();
    let now = || super::super::own_writes::state(&world);
    std::fs::write(&file, now()).unwrap();
    own(&world, || write("fn one() {}\n"));
    own(&world, || write("fn two() {}\n"));
    assert_eq!(said(), now());
    // a builder's edit, then the checks' next rewrite: the file answers to nothing, and stays so
    write("fn edited() {}\n");
    own(&world, || write("fn three() {}\n"));
    own(&world, || ());
    assert_eq!(said(), "");
}

// 497 T15: code no git call could read is not code that moved, and the file says which of the two it was.
#[test]
fn a_rewrite_whose_code_cannot_be_read_is_said_to_be_unread() {
    let (root, ..) = two_crates();
    std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
    let stub = format!("[ ! -e broken ] || exit 1\n{STUB}");
    std::fs::write(root.join("scripts/gates/last-run.sh"), stub).unwrap();
    let (file, broken) = (root.join("state"), root.join("broken"));
    let mut world = world_with(&root, "exit 0");
    world.root = l7r_base::env::Rooted::with(&*root, &[(STATE, file.to_str().unwrap())]);
    let breaks = || std::fs::write(&broken, "").unwrap();
    let pass = |code| {
        breaks();
        Ran {
            code,
            stdout: String::new(),
            stderr: String::new(),
        }
    };
    let began = super::super::own_writes::state(&world);
    // the read that fails: before the rewrite, after it, and after a pass over one crate, green and red
    let cases: [&dyn Fn(); 4] = [
        &|| {
            breaks();
            own(&world, || std::fs::remove_file(&broken).unwrap());
        },
        &|| own(&world, breaks),
        &|| assert_eq!(own_in(&world, &["rust/a".to_owned()], || pass(0)).code, 0),
        &|| {
            assert_eq!(
                own_in(&world, &["rust/a".to_owned()], || pass(101)).code,
                101
            );
        },
    ];
    for (n, case) in cases.iter().enumerate() {
        std::fs::write(&file, &began).unwrap();
        case();
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "unread", "{n}");
        let _ = std::fs::remove_file(&broken);
        // a later rewrite whose code is read vouches for none of it
        own(&world, || ());
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "unread", "{n}");
    }
}

#[test]
fn the_builder_s_format_and_the_lint_s_fix_are_followed() {
    for (args, fmt) in [
        (["format", "--changed", "--crate", "rust/a"], "exit 0"),
        (
            ["lint", "--fix", "--crate", "rust/a"],
            "case \"$1\" in fmt) echo 'fn f() {}' > rust/a/src/lib.rs;; esac\nexit 0",
        ),
    ] {
        let (root, ..) = two_crates();
        git(&root, &["init", "-q"]);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", "base"]);
        let lib = root.join("rust/a/src/lib.rs");
        std::fs::write(&lib, "fn  f( ) {}\n").unwrap();
        std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
        std::fs::write(root.join("scripts/gates/last-run.sh"), STUB).unwrap();
        let fmt = fmt.replace("rust/a/src/lib.rs", lib.to_str().unwrap());
        let mut world = world_with(&root, &fmt);
        fake_rustfmt(&world);
        let file = root.join("state");
        world.root = l7r_base::env::Rooted::with(&*root, &[(STATE, file.to_str().unwrap())]);
        let began = super::super::own_writes::state(&world);
        std::fs::write(&file, &began).unwrap();
        let args: Vec<String> = args.iter().map(|s| (*s).to_owned()).collect();
        let done = dispatch(&world, &args);
        assert_eq!(done.code, 0, "{}", done.stderr);
        let said = std::fs::read_to_string(&file).unwrap();
        assert_ne!(said, began);
        assert_eq!(said, super::super::own_writes::state(&world));
    }
}

// 494 T72, on the real `last-run.sh --state`: r638's builder edited one crate while another's fix pass stood in the queue, and the pass
// said the edited code was what it had left, so the old red was kept for the new code.
#[test]
fn a_fix_pass_vouches_for_its_own_crate_s_rewrite_and_for_no_edit_made_in_its_wait_or_beside_it() {
    let script = include_str!("../../../../../../../scripts/gates/last-run.sh");
    // the file written while the fake clippy fixes `rust/a`, whether the lane is held first, the pass's exit, and whether the code is
    // said; a red pass is the old code's answer, so a file written beside it is an edit, and one that wrote nothing is said as it stood
    let cases = [
        ("rust/a/src/lib.rs", false, 0, true),
        ("rust/b/src/lib.rs", false, 0, false),
        ("rust/a/src/lib.rs", true, 0, false),
        ("rust/a/src/new.rs", false, 101, false),
        ("/dev/null", false, 101, true),
    ];
    let vouched = cases.map(|(written, queued, exit, _)| {
        let (root, ..) = two_crates();
        std::fs::create_dir_all(root.join("scripts/gates")).unwrap();
        std::fs::write(root.join("scripts/gates/last-run.sh"), script).unwrap();
        git(&root, &["init", "-q"]);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "-m", "base"]);
        let body = format!(
            "case \"$*\" in *--fix*/rust/a/*) echo '// fixed' > '{}'; exit {exit};; esac\nexit 0",
            root.join(written).display()
        );
        let mut world = world_with(&root, &body);
        // outside the tree, as the stand-in's own file is
        let file = world.path_dir.join("state");
        world.root = l7r_base::env::Rooted::with(&*root, &[(STATE, file.to_str().unwrap())]);
        let began = super::super::own_writes::state(&world);
        assert!(!began.is_empty());
        std::fs::write(&file, &began).unwrap();
        let args = ["lint", "--fix", "--crate", "rust/a"].map(str::to_owned);
        let dir = scratch("own-writes-lane");
        let (lane, waiting) = telling(&dir, 1);
        let holder = Slots::at(dir.to_path_buf(), 1);
        if queued {
            let held = take(&holder, "held\n", &mut quiet).hold;
            assert!(held.is_some());
            world.small = lane;
            std::thread::scope(|s| {
                let run = s.spawn(|| dispatch(&world, &args));
                waiting.recv_timeout(Duration::from_secs(30)).unwrap();
                std::fs::write(root.join("rust/b/src/lib.rs"), "// edited\n").unwrap();
                drop(held);
                assert_eq!(run.join().unwrap().code, 0, "{written}");
            });
        } else {
            assert_eq!(dispatch(&world, &args).code, i32::from(exit > 0));
        }
        let now = super::super::own_writes::state(&world);
        assert_eq!(now == began, written == "/dev/null");
        let said = std::fs::read_to_string(&file).unwrap();
        assert!(said.is_empty() || said == now);
        (written, queued, exit, !said.is_empty())
    });
    assert_eq!(vouched, cases);
}
