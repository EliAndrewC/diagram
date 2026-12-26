// The rows asked again, read beside the batch's fix-up: git alone shows whose delta a row's file stands in. The rest is end to end
// in `run/tests/snapshot/rows_again.rs`.

use l7r_gate_core::ci::fixtures::{commit, git};
use serde_json::json;

use super::*;
use crate::run::bare::lane;

// A row over the fix-up's own delta ejects nothing though a change of the set holds the file too: the next attempt drops the fix-up.
#[test]
fn a_row_over_the_fix_up_s_own_delta_ejects_no_change() {
    let dir = l7r_os::tempdir::TempDir::new("rows-again-own");
    let root = dir.join("clone");
    let _told = l7r_gate_task_tree::told::empty(dir, &root);
    git(&root, &["config", "user.email", "t@t"]);
    git(&root, &["config", "user.name", "t"]);
    commit(
        &root,
        "specs/open/features/461-x/tasks.md",
        "- [ ] T01 one\n",
    );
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
    assert_eq!(eject(&l, &s, &[&h], (1, None)), Ok(Again::Clear));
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

// A tree with no launcher has no rows to ask, and nothing is written.
#[test]
fn a_tree_with_no_launcher_asks_nothing() {
    let b = crate::run::bare::bare("rows-again-none");
    let s = Snap {
        id: "lane-1",
        d: "d1",
        tree: &b.tree,
    };
    assert_eq!(eject(&b.lane(), &s, &[], (1, None)), Ok(Again::Clear));
    assert!(b.lines().is_empty());
}

// The rows asked of a launcher that is a `sh`: a refusal is said as the first pass says it; a build that failed is what it printed, the
// gates not asked; and rows that hold are what was printed, no row of it.
#[test]
fn the_rows_command_s_refusal_is_a_row_and_its_failed_build_is_none() {
    let b = crate::run::bare::bare("rows-again-asked");
    let s = Snap {
        id: "lane-1",
        d: "d1",
        tree: &b.tree,
    };
    let args = LandArgs {
        spec: "461-x".to_owned(),
        mixed: false,
        f_arg: "F=461".to_owned(),
        t_arg: "T=T01".to_owned(),
        note: String::new(),
    };
    let launcher = b.tree.join("launcher");
    let gate = b.tree.join("scripts/gates").join(GATES[0]);
    std::fs::create_dir_all(gate.parent().unwrap()).unwrap();
    let put = |at: &Path, text: &str| {
        std::fs::write(at, format!("#!/bin/sh\n{text}\n")).unwrap();
        let exec = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(at, exec).unwrap();
    };
    put(&gate, "touch gate-asked");
    let marked = b.tree.join("gate-asked");
    let of = |text: &str| {
        put(&launcher, text);
        asked(&s, &launcher, &args)
    };
    assert_eq!(of("echo 'error: no build'; exit 1"), "error: no build\n");
    assert_eq!(
        of("echo 'sync-with-main: half built'; exit 101"),
        "sync-with-main: half built\n"
    );
    assert!(!marked.exists());
    assert_eq!(of("echo clean"), "clean\n");
    assert!(marked.exists());
    let said = of(
        "echo 'sync-with-main: a pointer does not resolve - it said: f/a.md:1: no page'; exit 1",
    );
    assert!(said.starts_with(REFUSED), "{said}");
    assert!(said.contains("f/a.md:1: no page"), "{said}");
}
