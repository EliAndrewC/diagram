use std::path::Path;

use serde_json::json;

use super::Bases;
use crate::lane_log::built::{built_on, rows};
use l7r_base::tempdir::TempDir;

fn git(repo: &Path, args: &[&str]) -> String {
    let who = ["-c", "user.name=t", "-c", "user.email=t@t"];
    let mut cmd = std::process::Command::new("git");
    let o = l7r_base::spawn::output(cmd.arg("-C").arg(repo).args(who).args(args)).unwrap();
    assert!(o.status.success(), "{args:?}");
    String::from_utf8(o.stdout).unwrap().trim().to_owned()
}

// A commit with the parents `on`.
fn commit(repo: &Path, name: &str, on: &[&str]) -> String {
    let tree = git(repo, &["write-tree"]);
    let mut args = vec!["commit-tree", &tree, "-m", name];
    for p in on {
        args.extend(["-p", p]);
    }
    git(repo, &args)
}

const GONE: &str = "abababababababababababababababababababab";

// A base holds what its history holds - what a merge brought it among them, and what is older than every base's shared ancestor - and
// neither a commit made since, nor one of another line, nor one the repository lacks.
#[test]
fn a_hand_in_was_built_on_what_its_base_s_history_holds() {
    let t = TempDir::new("built-bases");
    let r = t.path();
    git(r, &["init", "-q"]);
    let old = commit(r, "old", &[]);
    let a = commit(r, "a", &[&old]);
    let side = commit(r, "side", &[&old]);
    let b = commit(r, "b", &[&a, &side]);
    let c = commit(r, "c", &[&b]);
    let off = commit(r, "off", &[&old]);
    let line = |commit: &str, base: &str| json!({"event": "done", "handed_in": true, "commit": commit, "base_at": base});
    let listed =
        json!({"event": "done", "handed_in": true, "commit": "1111111111", "built_on": [GONE]});
    let plain = json!({"event": "done", "handed_in": true, "commit": "2222222222"});
    let pool = vec![
        line("aaaaaaaaaa", &a),
        line("bbbbbbbbbb", &b),
        line("cccccccccc", &c),
        listed,
        plain,
    ]
    .into();
    let asked = [&*old, &a, &side, GONE, &b, &c, &off];
    let apart = rows(r);
    let of = |changes: &[&str], change: &str| {
        let changes: Vec<String> = changes.iter().map(|c| (*c).to_owned()).collect();
        let bases = Bases::read(r, &pool, &changes, &asked).unwrap();
        built_on(&pool, &apart, &bases, change)
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    let all = [
        "aaaaaaaaaa",
        "bbbbbbbbbb",
        "cccccccccc",
        "1111111111",
        "2222222222",
    ];
    assert_eq!(of(&all, all[0]), [&*old, &a]);
    assert_eq!(of(&all, all[1]), [&*old, &a, &side, &b]);
    assert_eq!(of(&all, all[2]), [&*old, &a, &side, &b, &c]);
    // the only base asked is itself the ancestor all share
    assert_eq!(of(&all[1..2], all[1]), [&*old, &a, &side, &b]);
    // a line that names its list is read by it; one that names neither, and one not asked for, name nothing
    assert_eq!(of(&all, all[3]), [GONE]);
    assert!(of(&all, all[4]).is_empty());
    assert!(of(&all[..1], all[1]).is_empty());
}

// A base that cannot be read is an error, never a hand-in built on nothing; and with no base named, no git is asked.
#[test]
fn a_base_that_cannot_be_read_is_an_error() {
    let t = TempDir::new("built-bases-gone");
    git(t.path(), &["init", "-q"]);
    let line = |base: serde_json::Value| json!({"event": "done", "handed_in": true, "commit": "aaaaaaaaaa", "base_at": base});
    let changes = ["aaaaaaaaaa".to_owned()];
    let read = |repo: &Path, base| {
        let pool = vec![line(base)].into();
        Bases::read(repo, &pool, &changes, &[GONE]).map(|b| b.of(&pool, &changes[0]).len())
    };
    let said = read(t.path(), json!(GONE)).unwrap_err();
    assert!(said.contains("merge-base --octopus failed: "), "{said}");
    let nowhere = Path::new("/not/a/repository");
    assert!(read(nowhere, json!(GONE)).is_err());
    assert_eq!(read(nowhere, json!(null)), Ok(0));
}
