// A script's README, told after the command, over a repository held in memory.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde_json::json;

use super::super::decide;
use karo_hooks::protocol::{Answer, Event};
use karo_os::session::Session;
use karo_os::testkit::git;

fn world(tag: &str) -> karo_os::tempdir::Held<PathBuf> {
    karo_os::log::quiet();
    let d = karo_os::tempdir::TempDir::new(&format!("readme-after-{tag}"));
    let at = d.canonicalize().unwrap();
    std::fs::create_dir_all(at.join("docs")).unwrap();
    std::fs::write(at.join("README.md"), "his\n").unwrap();
    let s = at.to_string_lossy().into_owned();
    git::run(&s, &["init", "-q"]);
    git::run(&s, &["add", "-A"]);
    git::run(&s, &["commit", "-q", "-m", "base"]);
    d.hold(at)
}

// The whole call: judged before, its script writing `file`, judged after.
fn call(d: &Path, cmd: &str, file: &str) -> Vec<Answer> {
    let id = format!("toolu_{}", d.file_name().unwrap().to_string_lossy());
    let ask = |name: &str| {
        let e = Event {
            name: name.to_owned(),
            input: json!({"tool_name": "Bash", "tool_use_id": id, "cwd": d, "tool_input": {"command": cmd}}),
        };
        decide(&e, &Session::from_input(&e.input))
    };
    for a in ask("PreToolUse") {
        let Answer::OnPass(w) = a else {
            panic!("{a:?}")
        };
        (w.apply)(&w.with);
    }
    let at = d.join(file);
    std::fs::write(&at, "new\n").unwrap();
    let f = std::fs::File::options().write(true).open(&at).unwrap();
    f.set_modified(SystemTime::now() + Duration::from_secs(10))
        .unwrap();
    ask("PostToolUse")
}

// A program whose README's name is built from variables, which no reading of the words gives.
const BUILT: &str = "python3 - <<'E'\nn = 'READ' + 'ME'\nopen(n + '.md', 'w').write('x')\nE";

// Catches a README whose name a script builds, written with no word said.
#[test]
fn a_readme_a_script_wrote_is_told_after_it() {
    // Asserts README_WRITTEN_BY_GM.script_judged_after.
    let d = world("told");
    karo_text::env::set("CLONE_MAIN", &d);
    for file in ["README.md", "docs/readme.rst"] {
        let got = call(&d, BUILT, file);
        let path = d.join(file).to_string_lossy().into_owned();
        let named = matches!(got.as_slice(), [Answer::Refuse(t)] if t.contains(&path));
        assert!(named, "{file}: {got:?}");
    }
}

// Catches a script told of a file that is no README, a command that starts none, an edit the GM handed over, or a README of a
// repository that is not the project's.
#[test]
fn what_is_no_session_s_readme_is_not_told() {
    // Asserts README_WRITTEN_BY_GM.script_judged_after.
    // Asserts README_WRITTEN_BY_GM.gm_delegated_escape.
    // Asserts README_WRITTEN_BY_GM.tree_bounds.
    let (d, other) = (world("free"), world("other"));
    karo_text::env::set("CLONE_MAIN", &d);
    assert!(call(&d, BUILT, "docs/readme-hooks.sh").is_empty());
    assert!(call(&d, "git status", "README.md").is_empty());
    let his = format!("{BUILT}\n# README_OK: the GM said to fix the link table");
    assert!(call(&d, &his, "README.md").is_empty());
    assert!(call(&other, BUILT, "README.md").is_empty());
}
