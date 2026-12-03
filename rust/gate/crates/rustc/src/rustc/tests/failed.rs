//! A red test run's output is kept (feature 469 T15, `failed.rs`): its failing tests, its panics and its whole output in a file under
//! the common git directory's event logs, named on the crate's FAILED output and on its `test` Phase line.

use super::phases::phases;
use super::side::built;
use super::*;

/// What libtest prints for a run with one failing test.
const RED: &str = "\nrunning 2 tests\ntest tests::fine ... ok\ntest tests::broken ... FAILED\n\nfailures:\n\n---- tests::broken stdout ----\nthread 'tests::broken' panicked at src/lib.rs:5:9:\nassertion `left == right` failed\n  left: 1\n right: 2\n\nfailures:\n    tests::broken\n\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\n";

fn failed_dir(root: &Path) -> PathBuf {
    root.join(".git/l7r-events/rust-failed")
}

/// The one record in `dir`, its path and text.
fn the_record(dir: &Path) -> (PathBuf, String) {
    let got: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    assert_eq!(got.len(), 1, "{got:?}");
    let text = std::fs::read_to_string(&got[0]).unwrap();
    (got[0].clone(), text)
}

fn says_what_failed(text: &str) {
    assert!(text.contains("failing tests: tests::broken\n"), "{text}");
    assert!(
        text.contains("panics:\nthread 'tests::broken' panicked at src/lib.rs:5:9:\nassertion `left == right` failed\n"),
        "{text}"
    );
    assert!(
        text.contains("test result: FAILED. 1 passed; 1 failed"),
        "{text}"
    );
    assert!(text.contains("on stderr\n"), "{text}");
}

/// The `test` Phase line of `krate`, its kept record's field.
fn phase_names(root: &Path, krate: &str) -> Vec<String> {
    phases(root)
        .into_iter()
        .filter(|l| l["step"] == "test" && l["crates"][0] == krate)
        .map(|l| l["failed"].as_str().unwrap_or("").to_owned())
        .collect()
}

#[test]
fn a_red_side_by_side_run_keeps_its_failing_tests_and_panics_and_names_the_file() {
    let (root, world) = built("failed");
    crate::write_executable(
        &world.target.join("a-lib"),
        &format!(
            "#!/bin/sh\nprintf '%s' \"{}\"\necho on stderr >&2\nexit 101\n",
            RED.replace('`', "\\`")
        ),
    );
    let done = answer(&world, "test", &[], false);
    assert_eq!(done.code, 1, "{}", done.stdout);
    let (path, text) = the_record(&failed_dir(&root));
    says_what_failed(&text);
    assert!(
        text.starts_with("red test run of rust/a (make static, code 101"),
        "{text}"
    );
    let named = format!(
        "rust-checks: the red run's output is kept: {}\n",
        path.display()
    );
    assert!(done.stderr.contains(&named), "{}", done.stderr);
    assert_eq!(phase_names(&root, "rust/a"), [path.display().to_string()]);
    // a green crate keeps nothing and names nothing
    assert_eq!(phase_names(&root, "rust/b"), [String::new()]);
    // a filtered run's record opens with its filter
    std::fs::remove_dir_all(failed_dir(&root)).unwrap();
    let only = world.map(|w| World {
        only: vec!["tests::broken".to_owned()],
        ..w
    });
    assert_eq!(answer(&only, "test", &[], false).code, 1);
    let (_, text) = the_record(&failed_dir(&root));
    assert!(
        text.starts_with("filter: tests::broken\nred test run of rust/a"),
        "{text}"
    );
}

#[test]
fn a_red_cargo_test_run_keeps_its_output_and_the_directory_stays_bounded() {
    let (root, _, _) = kept_crates();
    let body = format!(
        "case \"$*\" in *--no-run*) exit 0;; esac\n[ \"$1\" = test ] && {{ printf '%s' \"{}\"; echo on stderr >&2; exit 101; }}\nexit 0",
        RED.replace('`', "\\`")
    );
    let world = world_with(&root, &body).map(|w| World {
        no_reuse: true,
        ..w
    });
    let dir = failed_dir(&root);
    std::fs::create_dir_all(&dir).unwrap();
    for n in 0..60 {
        std::fs::write(dir.join(format!("{n:03}-old.txt")), "").unwrap();
    }
    let done = answer(&world, "test", &["rust/a".to_owned()], false);
    assert_eq!(done.code, 1, "{}", done.stdout);
    let kept: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .collect();
    assert_eq!(kept.len(), 50, "{kept:?}");
    let ours: Vec<&PathBuf> = kept
        .iter()
        .filter(|p| !p.display().to_string().ends_with("-old.txt"))
        .collect();
    assert_eq!(ours.len(), 1, "{kept:?}");
    let text = std::fs::read_to_string(ours[0]).unwrap();
    says_what_failed(&text);
    assert!(
        done.stderr.contains(&ours[0].display().to_string()),
        "{}",
        done.stderr
    );
    assert_eq!(
        phase_names(&root, "rust/a"),
        [ours[0].display().to_string()]
    );
}

#[test]
fn a_record_past_its_cap_keeps_its_head_and_the_output_s_end() {
    let long = format!("{}{}", "x\n".repeat(200_000), RED);
    let text = super::super::failed::record("rust/a", "static", 101, &long, "on stderr\n");
    assert!(text.len() < 300 * 1024, "{}", text.len());
    says_what_failed(&text);
    assert!(text.contains("... the output's first "), "{}", &text[..400]);
}
