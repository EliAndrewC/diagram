// The capped programs of a light builder: which trees get them, and that each is held to its bound.

use std::path::Path;
use std::process::Command;

use super::{path, DIR};

// Catches a light builder whose scripts can fill the container.
// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_light_tree_s_builder_finds_the_capped_programs_first_and_a_rust_tree_s_its_own() {
    let t = l7r_base::tempdir::TempDir::new("capped");
    let common = t.path().join(".git");
    let light = Path::new("/w/.worktrees/light2");
    assert_eq!(path(&common, Path::new("/w/.worktrees/b2"), None), Ok(None));
    let dir = l7r_base::names::lane_dir(&common).join(DIR);
    let got = path(&common, light, Some("/a:/b".into())).unwrap().unwrap();
    assert_eq!(got, format!("{}:/a:/b", dir.display()).as_str());
    let got = path(&common, light, None).unwrap().unwrap();
    assert!(got
        .to_string_lossy()
        .ends_with(":/usr/local/bin:/usr/bin:/bin"));
    std::fs::write(t.path().join("text"), "a\nb c\n").unwrap();
    let grep = |words: &str, file: &Path| {
        let out = Command::new(dir.join("grep")).arg(words).arg(file).output();
        String::from_utf8(out.unwrap().stdout).unwrap()
    };
    // an argument with a space reaches the program whole
    assert_eq!(grep("b c", &t.path().join("text")), "b c\n");
    // the bound reaches the program it runs
    let limits = grep("Max address space", Path::new("/proc/self/limits"));
    assert!(limits.contains("1073741824"), "{limits}");
    for script in ["python", "python3"] {
        let text = std::fs::read_to_string(dir.join(script)).unwrap();
        let runs = "ulimit -v 2621440\nexec /usr/bin/python3 ";
        assert!(text.contains(runs), "{text}");
    }
}

// Asserts POOL_TREES_KEPT_BUSY.runner_dispatches.
#[test]
fn a_program_that_cannot_be_written_or_a_path_that_cannot_be_joined_refuses_the_start() {
    let t = l7r_base::tempdir::TempDir::new("capped");
    let light = Path::new("/w/.worktrees/light2");
    let file = t.path().join("file");
    std::fs::write(&file, "x").unwrap();
    let why = path(&file, light, None).unwrap_err();
    assert!(why.starts_with("its capped programs could"), "{why}");
    // a directory with the path's own separator in its name
    assert!(path(&t.path().join("a:b"), light, None).is_err());
}
