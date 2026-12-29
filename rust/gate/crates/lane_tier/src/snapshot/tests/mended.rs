// A red mended on `staging` while it is bisected: a hand-in that names the red - by its subject, or by answering a repair filed for
// the snapshot - ends the search wherever in it the hand-in comes, nothing ejected, since the rest of the search would look for a
// fault already fixed. A filing, or a hand-in that names nothing, does not end it.

use super::*;

// `file` committed on `staging`'s tip under `subject`, its `done` line holding `of` too (none: a filing, no `done` line).
fn put(w: &World, file: &str, subject: &str, of: Option<&Value>) -> String {
    let side = w.root.with_file_name("hand");
    git(&side, &["checkout", "-q", "--detach", STAGING]);
    commit(&side, file, "x\n");
    git(&side, &["commit", "-q", "--amend", "-m", subject]);
    let sha = git(&side, &["rev-parse", "HEAD"]);
    git(&w.root, &["update-ref", STAGING, &sha]);
    if let Some(of) = of {
        let mut line = serde_json::json!({"utc": karo_gate_core::record::repo::utc_now(), "event": "done", "detail": "77 T74",
            "commit": sha});
        for (k, v) in of.as_object().unwrap() {
            line[k] = v.clone();
        }
        let log = w.common.join(karo_text::names::POOL_LOG);
        let text = std::fs::read_to_string(&log).unwrap_or_default();
        std::fs::write(&log, format!("{text}{line}\n")).unwrap();
    }
    sha
}

// Four changes on `staging`, the third red until `fix.txt` stands: the snapshot's two checks, then the prefix of two (green) and of
// three (red), six checks in all.
fn chain(tag: &str) -> (World, Vec<String>) {
    let w = World::new(tag);
    let files = ["a.txt", "b.txt", "bad.txt", "d.txt"];
    let shas = files.iter().map(|f| w.hand_in(f)).collect();
    (w, shas)
}

// One step of the tier, `meanwhile` run during its check number `at`; how many checks ran.
fn step_while(w: &World, at: usize, meanwhile: &dyn Fn()) -> usize {
    let n = std::cell::Cell::new(0);
    let make = |tree: &Path, target: &str, attempt: &Path| {
        n.set(n.get() + 1);
        if n.get() == at {
            meanwhile();
        }
        std::fs::write(attempt, "quiet\n").unwrap();
        let has = |f: &str| tree.join(f).exists();
        i32::from(target == "rust-test" && has("bad.txt") && !has("fix.txt"))
    };
    let checks = checks();
    let t = |c: &str| brought(&w.common, c);
    let tier = Tier {
        common: &w.common,
        now: &|| 100.0,
        wait_s: 0.0,
        checks: &checks,
        tree: &t,
        make: &make,
        push: &no_push,
        mirror: &no_mirror,
        refresh: &refreshed,
        env: &no_env,
        second: None,
    };
    assert!(step(&tier, &mut None).unwrap());
    n.get()
}

// Nothing ejected or filed, the one line that says the search ended naming `fix` and owing nothing; then the next snapshot, which holds
// the fix, green and `develop` at `staging`.
fn mended(w: &World, fix: &str) {
    assert!(of(w, "eject").is_empty() && of(w, "revert").is_empty());
    let owed = of(w, "owed");
    let last = owed.last().unwrap();
    assert_eq!(
        (&last["fixed"], &last["info"], &last["id"]),
        (&fix.into(), &true.into(), &"check-1".into())
    );
    let said = last["line"].as_str().unwrap();
    assert!(
        said.contains("its bisection ended, nothing ejected"),
        "{said}"
    );
    assert!(said.contains(&fix[..10]), "{said}");
    let dirty = git(
        &w.check_tree(),
        &["status", "--porcelain", "--untracked-files=no"],
    );
    assert_eq!(dirty, "");
    step_while(w, 0, &|| {});
    assert_eq!(w.tip(DEVELOP), w.tip(STAGING));
    assert!(holds(w, DEVELOP, "bad.txt") && holds(w, DEVELOP, "fix.txt"));
}

// Wherever the hand-in comes, no check is begun after the one it came during.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_hand_in_naming_the_snapshot_ends_its_bisection_at_the_next_check() {
    for at in 1..=6 {
        let (w, shas) = chain(&format!("check-mended-{at}"));
        let hand = serde_json::json!({"handed_in": true});
        let fix = std::cell::RefCell::new(String::new());
        let ran = step_while(&w, at, &|| {
            *fix.borrow_mut() = put(&w, "fix.txt", "77 T74: check-1's red mended", Some(&hand));
        });
        // the snapshot's own two checks always both run
        assert_eq!(ran, at.max(2), "at {at}");
        // a prefix run green before the fix came has moved develop, and keeps it
        let moved = develop_tips(&w);
        let want: &[String] = if at >= 4 { &shas[1..2] } else { &[] };
        assert_eq!(moved, want, "at {at}");
        // in before the search began: no line asks for a fix
        let asked = of(&w, "owed").iter().any(|l| l["unnamed"] == true);
        assert_eq!(asked, at > 2, "at {at}");
        mended(&w, &fix.borrow());
    }
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_repair_filed_for_the_snapshot_ends_its_bisection_and_is_named() {
    let (w, _) = chain("check-mended-repair");
    let entry = r#"{"utc": "2026-12-20T09:30:00Z", "repair": "r7", "feature": "", "tasks": [], "kind": "integrate", "ejected": [], "batch": "check-1", "why": "main", "units": ["rust-test"], "attempt": "/a"}"#;
    let file = crate::repairs::path(&w.common);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, format!("{entry}\n")).unwrap();
    let fix = std::cell::RefCell::new(String::new());
    step_while(&w, 3, &|| {
        let of = serde_json::json!({"repair_of": "r7"});
        *fix.borrow_mut() = put(&w, "fix.txt", "main r7: the red mended", Some(&of));
    });
    let last = of(&w, "owed").pop().unwrap();
    assert_eq!(last["repair"], "r7");
    let said = last["line"].as_str().unwrap();
    assert!(said.contains("repair r7's, handed in on staging"), "{said}");
    mended(&w, &fix.borrow());
}

// The bisection goes on to its six checks and ejects the red change.
fn ejected_all_the_same(w: &World, bad: &str, meanwhile: &dyn Fn()) {
    assert!(step_while(w, 3, meanwhile) > 6);
    let ejects = of(w, "eject");
    let ours = ejects.iter().find(|l| l["batch"] == "check-1").unwrap();
    assert_eq!(ours["change"], bad);
    assert!(of(w, "owed").iter().all(|l| l["fixed"].is_null()));
}

// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_filing_or_a_hand_in_that_names_nothing_ends_no_bisection() {
    let (w, shas) = chain("check-mended-filing");
    ejected_all_the_same(&w, &shas[2], &|| {
        put(&w, "note.txt", "T80 filed: check-1's red read", None);
    });
    let (w, shas) = chain("check-mended-unnamed");
    ejected_all_the_same(&w, &shas[2], &|| {
        let hand = serde_json::json!({"handed_in": true});
        put(&w, "other.txt", "77 T75: check-12 read", Some(&hand));
    });
}

// A fix ejected since it was handed in mends nothing.
// Asserts RED_CHARGED_TO_ITS_CAUSE.mended_red_ends_search.
#[test]
fn a_hand_in_ejected_since_ends_no_bisection() {
    let (w, shas) = chain("check-mended-ejected");
    ejected_all_the_same(&w, &shas[2], &|| {
        let hand = serde_json::json!({"handed_in": true});
        let sha = put(&w, "other.txt", "77 T74: check-1's red mended", Some(&hand));
        let line = serde_json::json!({"change": sha, "batch": "lane-1", "repair": "r3"});
        crate::log::append(&w.common, "2026-12-20T09:40:00Z", "eject", &line).unwrap();
    });
}
