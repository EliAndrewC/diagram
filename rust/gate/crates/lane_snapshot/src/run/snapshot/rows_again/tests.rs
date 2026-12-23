// The rows asked again, read beside the batch's fix-up (501 T15): git alone shows whose delta a row's file stands in. The rest is end to
// end in `run/tests/snapshot/rows_again.rs`.

use l7r_gate_core::ci::fixtures::{commit, git};
use serde_json::json;

use super::*;
use crate::run::bare::lane;

// A row over the fix-up's own delta ejects nothing though a change of the set holds the file too: the next attempt drops the fix-up.
#[test]
fn a_row_over_the_fix_up_s_own_delta_ejects_no_change() {
    let dir = l7r_base::tempdir::TempDir::new("rows-again-own");
    let root = dir.join("clone");
    std::fs::create_dir_all(&root).unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    commit(&root, "specs/461-x/tasks.md", "- [ ] T01 one\n");
    let row = "#!/bin/sh\necho 'sync-with-main: a pointer does not resolve (above) - it said: f/a.md:1: no such page'\nexit 1\n";
    commit(&root, LAUNCHER, row);
    let exec = std::os::unix::fs::PermissionsExt::from_mode(0o755);
    std::fs::set_permissions(root.join(LAUNCHER), exec).unwrap();
    let written = |text: &str| {
        commit(&root, "f/a.md", text);
        git(&root, &["rev-parse", "HEAD"])
    };
    let mut h = crate::run::bare::hand_ins("a").remove(0);
    h.commit = written("1\n");
    let fixed = written("2\n");
    let common = root.join(".git");
    let l = lane(&common);
    let batch = json!({"batch": "lane-1", "n": 1, "base": h.commit});
    l.append(fixup::KIND, &batch).unwrap();
    let arrived = json!({"batch": "lane-1", "commit": fixed, "code": 0});
    l.append("fixed", &arrived).unwrap();
    let s = Snap {
        id: "lane-1",
        d: &fixed,
        tree: &root,
    };
    assert_eq!(eject(&l, &s, &[&h], 1), Ok(Again::Clear));
    let again = crate::run::bare::of(&common, ROWS_AGAIN);
    assert_eq!(again[0]["red"].as_array().unwrap().len(), 1, "{again:?}");
    assert!(crate::run::bare::of(&common, "eject").is_empty());
}

// The tasks the gates are told are the first feature's, plain, as the landing tells them.
#[test]
fn the_gates_are_told_the_first_feature_s_tasks_by_their_plain_ids() {
    let told = |f: &str, t: &str| {
        ticks(&LandArgs {
            spec: String::new(),
            mixed: f.contains(' '),
            f_arg: f.to_owned(),
            t_arg: t.to_owned(),
            note: String::new(),
        })
    };
    assert_eq!(told("F=501", "T=T1 T2"), "T1 T2");
    assert_eq!(told("F=501 499", "T=501:T1 499:T3 501:T2"), "T1 T2");
}
