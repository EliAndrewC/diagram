// `make builders-set` by the Makefile's own recipe: what stands in no value here is said at the test.

use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, held_repo};
use serde_json::json;

use crate::lane::cli;
use crate::log;

// What the recipe asked of the gate binary, call by call: `MSG` as it was handed over, then the words. A line each in the note.
fn calls(note: &Path) -> Vec<(String, Vec<String>)> {
    let text = std::fs::read_to_string(note).unwrap_or_default();
    let of = |call: &str| {
        let mut lines = call.lines().map(str::to_owned);
        (lines.next().unwrap(), lines.collect::<Vec<_>>())
    };
    let all = text.split_terminator("\0\n").map(of);
    // the Makefile's own log of its goals aside
    all.filter(|(_, words)| words[0] != "log").collect()
}

// `make builders-set N= REASON=` to its end. The Makefile's own recipe runs over a gate that notes its calls: real, since the recipe is
// `make`'s and the shell's, and it asks `git` its top. Then the lane's command line runs those very words in the coordinator's tree of a
// repository held in memory: they set the knob `builders`, commit that tree's `.settings/switches.toml` alone and write the lane's `knob`
// line, and every tree of the repository reads the count. With N missing the recipe is refused naming the command, and asks for nothing.
#[test]
fn make_builders_set_s_recipe_hands_the_words_that_commit_the_count_and_write_the_lane_s_knob_line()
{
    let scratch = l7r_os::tempdir::TempDir::new("lane-builders-set-make");
    let top = scratch.path();
    git(top, &["init", "-q"]);
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    l7r_text::makefile::copy(&tree, top);
    let (gate, note) = (top.join("scripts/gates/l7r-gate.sh"), top.join("asked"));
    std::fs::create_dir_all(gate.parent().unwrap()).unwrap();
    let noting = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$MSG\" \"$@\" >> '{0}'; printf '\\0\\n' >> '{0}'\n",
        note.display()
    );
    l7r_gate_core::write_executable(&gate, &noting);
    let make = |args: &[&str]| {
        let mut make = std::process::Command::new("make");
        make.arg("builders-set").args(args).current_dir(top);
        for name in ["MAKEFLAGS", "MFLAGS", "MAKELEVEL", "MSG", "FIRST"] {
            make.env_remove(name);
        }
        make.output().unwrap()
    };
    // N missing: refused naming the command, nothing asked of the gate
    let bare = make(&["REASON=five"]);
    assert_eq!(bare.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&bare.stderr).starts_with(
        "make builders-set: N=<count> is required - make builders-set N=<count> REASON=\"<why>\""
    ));
    assert_eq!(calls(&note), []);
    // N=5: the knob set, the trial of it opened, the record committed
    let set = make(&["N=5", "REASON=five at once"]);
    let err = String::from_utf8_lossy(&set.stderr);
    assert_eq!(set.status.code(), Some(0), "{err}");
    let asked = calls(&note);
    let first: Vec<&str> = asked.iter().map(|(_, words)| words[1].as_str()).collect();
    assert_eq!(first, ["tiers", "trials", "setting-filed"]);

    let dir = held_repo("lane-builders-set");
    let root = dir.path();
    git(root, &["config", "user.name", "Tester"]);
    let coordinator = l7r_gate_core::ci::layout_world::coordinator_tree(root);
    let run = |(msg, words): &(String, Vec<String>)| {
        let env = |name: &str| (name == "MSG").then(|| msg.clone());
        let said = cli(&words[1..], &coordinator, Path::new("/no/such"), &env);
        assert_eq!(said.code, 0, "{words:?}: {}", said.stderr);
        said.stdout
    };
    run(&asked[0]);
    let said = run(&asked[2]);
    assert_eq!(said, "\ncommitted: tiers builders=5 - five at once\n");
    assert_eq!(
        git(&coordinator, &["log", "-1", "--format=%s", "--name-only"]),
        "chore: tiers builders=5 - five at once\n\n.settings/switches.toml"
    );
    assert_eq!(git(&coordinator, &["status", "--porcelain"]), "");
    assert!(!root.join(".settings/switches.toml").exists());
    let line = log::read(&root.join(".git")).to_vec().pop().unwrap();
    let told = ["event", "knob", "from", "to", "why", "who"].map(|k| line[k].clone());
    let want = ["knob", "builders", "4", "5", "five at once", "Tester"].map(|v| json!(v));
    assert_eq!(told, want);
    // every tree of the repository reads it
    let tree = root.join(".worktrees/tree");
    let at = tree.to_string_lossy();
    git(root, &["worktree", "add", "-q", "--detach", &at]);
    for at in [tree.as_path(), root, coordinator.as_path()] {
        let (got, at) = (l7r_lane::tiers::builders_at(at), at.display());
        assert_eq!(got, Some(5), "{at}");
    }
}
