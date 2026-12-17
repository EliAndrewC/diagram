// A RED THE BASE BRINGS (feature 477 T30): `origin/main` turned red by the direct route, the snapshot holding none of it, so every
// prefix the bisection brings onto main is red and its search ends on the chain's first change. Lane-253 (2026-12-07 00:05:26Z)
// ended so on d543530b01, "which it cannot eject (... a flaky red?)", landing nothing after 24.4 minutes, while the red was 477 T22's
// (dd2ebaec16, on main by check-1504). Here the bisection asks the base alone before blaming its first change: red there, it ejects
// nothing and files one integrate repair `why` `main` against the base, its end line saying the red is the base's.

use super::*;

// `path` committed on `origin/main` alone, as the direct route lands a change: `develop` and `staging` never hold it.
pub(super) fn on_main_alone(w: &World, path: &str) -> String {
    let side = w.dir.path().join("direct");
    git(
        &w.clone,
        &[
            "worktree",
            "add",
            "-q",
            "--detach",
            &side.to_string_lossy(),
            "origin/main",
        ],
    );
    put(&side, path, "direct\n");
    git(&side, &["add", "-A"]);
    git(
        &side,
        &["commit", "-qm", "477 T22: the direct route's change"],
    );
    git(&side, &["push", "-q", "origin", "HEAD:main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    git(&side, &["rev-parse", "HEAD"])
}

#[test]
fn a_red_the_base_brings_is_told_as_the_base_s_and_no_change_of_the_batch_is_ejected() {
    let w = bad_world("lane-snapshot-base-red");
    w.on_develop("T01", "a.txt", "a\n");
    w.on_develop("T02", "b.txt", "b\n");
    let main = on_main_alone(&w, "z.txt");
    std::fs::write(w.common.join("bad"), "z.txt\n").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let said = w.owed().join("\n");
    assert!(of(&w, "eject").is_empty(), "{said}");
    assert!(!said.contains("cannot eject"), "{said}");
    assert!(
        said.contains(&format!("origin/main {} alone is red", &main[..10])),
        "{said}"
    );
    let entries = repairs::read(&w.common);
    assert!(
        entries
            .iter()
            .any(|x| x["why"] == "main" && x["batch"] == format!("main-{main}").as_str()),
        "{entries:?}"
    );
    // the base's own run: gated alone at main, never pushed
    assert!(
        of(&w, "run")
            .iter()
            .any(|x| x["prefix"] == main.as_str() && x["k"] == 0),
        "{:?}",
        of(&w, "run")
    );
    assert_eq!(of(&w, "landed")[0]["landed"], json!([]), "{said}");
}

#[test]
fn a_red_base_s_repair_open_forms_no_batch_on_the_same_main() {
    let w = bad_world("lane-snapshot-base-red-quiet");
    w.on_develop("T01", "a.txt", "a\n");
    on_main_alone(&w, "z.txt");
    std::fs::write(w.common.join("bad"), "z.txt\n").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let batches = of(&w, "batch").len();
    // the repair keyed by main's tip open: no batch forms again until it is answered or main moves
    assert_eq!(step(&l), Ok(false));
    assert_eq!(of(&w, "batch").len(), batches);
}

#[test]
fn a_first_change_red_on_a_green_base_is_still_ejected_after_the_base_s_run() {
    let w = bad_world("lane-snapshot-base-green");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "b.txt", "b\n");
    std::fs::write(w.common.join("bad"), "a.txt\n").unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    let said = w.owed().join("\n");
    assert_eq!(of(&w, "eject")[0]["change"], json!(one), "{said}");
    assert!(
        of(&w, "run").iter().any(|x| x["k"] == 0 && x["code"] == 0),
        "{:?}",
        of(&w, "run")
    );
    assert_eq!(of(&w, "landed")[0]["landed"], json!([two]), "{said}");
}

// RED FIRST (477 T318): the correctness tier's taking of `origin/main` stopped in conflict and its repair is open, keyed
// `main-<main>` as a base red's is (`land`'s `take_main`), but `develop`'s snapshot merges clean with that main - so the batch forms
// at once (468 T136), the base-red rule keyed to a red's repair alone. On 2026-12-09 r430 (14:35:33Z-14:48:55Z) held the step so.
#[test]
fn a_taking_of_main_open_holds_no_batch_whose_develop_merges_clean_with_it() {
    let w = world("lane-snapshot-base-taking-clean");
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let main = on_main_alone(&w, "z.txt");
    // the tier's taking filed its conflict: the entry and its take-main line, as take_main's `filed` writes them
    let e = l7r_shared::lane_log::write::Entry {
        feature: String::new(),
        tasks: Vec::new(),
        kind: "integrate".to_owned(),
        ejected: Vec::new(),
        batch: format!("main-{main}"),
        why: "main".to_owned(),
        units: vec!["c.txt (both sides)".to_owned()],
        attempt: "git merge of origin/main into staging, aborted".to_owned(),
    };
    let now = "2026-12-09T14:35:33Z";
    let r = l7r_shared::lane_log::write::file(&w.common, now, &e).unwrap();
    let took = json!({"main": main, "conflict": ["c.txt"], "repair": r});
    l7r_shared::lane_log::write::append(&w.common, now, "take-main", &took).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true), "{:?}", w.lane());
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}
