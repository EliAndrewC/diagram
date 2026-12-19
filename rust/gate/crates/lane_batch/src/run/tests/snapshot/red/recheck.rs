// A RED STAGING'S TIP NO LONGER HAS (feature 465 T20): lane-55's shape. Its snapshot 554ad8403c held 465 T16 (493c6f32fd), red in
// three crates' lint; `staging`'s tip by then held T18's re-hand 3739c26c53, which carried the fix-up r94 that mended that lint. The
// lane filed integrate repair r96 for T16 anyway, and its builder found nothing to do (`cherry-pick -n` of r94 an empty delta, lint
// clean, `make builder-done` refused "nothing to commit"). Now, before a red owes a repair or an eject, its check alone runs again
// over its crates on `staging`'s tip: green there, the repair is dropped in one line, nothing ejected, and the batch's changes wait
// for `develop`'s next snapshot; red there, the red goes on as before.

use super::*;

// The gate's red `test` of the crate `lib/two`, as `make done` writes it in the lane's tree.
const TEST: &str = concat!(
    r#"{"ev":"Phase","src":"rust","step":"test","t0":"@T@","t1":"@T@","code":101,"clone":"@TREE@","crates":["lib/two"]}"#,
    "\n"
);

// The re-check's stand-in (`make rust-recheck`): its words kept in the common directory's `rechecked` file, green where the tree
// holds `lib/two/fixed.rs` - the fix a later hand-in carries.
const RECHECK: &str = concat!(
    "rust-recheck:\n\t",
    r#"@echo "STEP=$(STEP) CRATE=$(CRATE)" >> "$$(git rev-parse --path-format=absolute --git-common-dir)/rechecked"; test -f lib/two/fixed.rs"#,
    "\n"
);

// A staged world whose Makefile has the re-check's stand-in, on `origin/main` before `staging` and `develop` are made there; T01
// and T02 (`lib/two`) on `develop`, T02 red in `phase`'s step; and, where `fixed`, a later hand-in T03 on `staging` alone that
// mends it with the crate `lib/three` beside it (`develop` left at T02, as the correctness tier had not yet moved it). The world, T01's commit, T02's, `staging`'s tip.
fn lane55(tag: &str, phase: &str, fixed: bool) -> (World, String, String, String) {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(&w.clone, "Makefile", &format!("{makefile}{RECHECK}"));
    git(&w.clone, &["commit", "-qam", "the re-check's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "lib/two/x.rs", "x\n");
    std::fs::write(w.common.join("phase-T02"), phase).unwrap();
    if fixed {
        // the fix, and the crate `lib/three` a family's red names beside `lib/two` (465 T22)
        w.on_develop_all(
            "T03",
            &[("lib/two/fixed.rs", "fixed\n"), ("lib/three/y.rs", "y\n")],
        );
    } else {
        w.on_develop("T03", "c.txt", "fixed\n");
    }
    git(&w.clone, &["update-ref", "refs/heads/develop", &two]);
    let staging = git(&w.clone, &["rev-parse", "refs/heads/staging"]);
    (w, one, two, staging)
}

fn of(w: &World, event: &str) -> Vec<Value> {
    w.lane()
        .into_iter()
        .filter(|x| x["event"] == event)
        .collect()
}

#[test]
fn lane_55_a_placed_red_green_on_staging_s_tip_drops_its_repair_and_ejects_nothing() {
    let (w, _, two, staging) = lane55("lane-recheck-placed", TEST, true);
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(of(&w, "eject").is_empty(), "{:?}", of(&w, "eject"));
    assert!(repairs::read(&w.common).is_empty());
    let rechecks = of(&w, "recheck");
    assert_eq!(rechecks.len(), 1, "{rechecks:?}");
    assert_eq!(rechecks[0]["staging"], json!(staging));
    assert_eq!(rechecks[0]["code"], 0);
    assert_eq!(rechecks[0]["units"], json!(["lib/two test"]));
    let asked = std::fs::read_to_string(w.common.join("rechecked")).unwrap();
    assert_eq!(asked, "STEP=test CRATE=lib/two\n", "one run, its crates");
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["landed"], json!([]));
    assert_eq!(landed[0]["ejected"], json!([]));
    let said = w.owed().join("\n");
    assert!(
        said.contains("repair dropped") && said.contains(&staging[..10]),
        "{said}"
    );
    // its staging untouched: no revert there
    assert_eq!(git(&w.clone, &["rev-parse", "refs/heads/staging"]), staging);
    // develop unmoved: no batch formed again on the same snapshot
    assert_eq!(step(&l), Ok(false));
    assert_eq!(of(&w, "batch").len(), 1);
    // develop moved to staging's tip (the correctness tier): the changes land with the fix
    std::fs::remove_file(w.common.join("phase-T02")).unwrap();
    git(&w.clone, &["update-ref", "refs/heads/develop", &staging]);
    assert_eq!(step(&l), Ok(true));
    let landed = of(&w, "landed");
    assert_eq!(landed.len(), 2);
    assert!(
        landed[1]["landed"]
            .as_array()
            .unwrap()
            .contains(&json!(two)),
        "{landed:?}"
    );
}

#[test]
fn no_re_check_where_staging_s_tip_is_the_snapshot() {
    let w = world("lane-recheck-same-tip");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(&w.clone, "Makefile", &format!("{makefile}{RECHECK}"));
    git(&w.clone, &["commit", "-qam", "the re-check's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "lib/two/x.rs", "x\n");
    std::fs::write(w.common.join("phase-T02"), TEST).unwrap();
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert!(of(&w, "recheck").is_empty());
    assert!(!w.common.join("rechecked").exists());
    assert_eq!(of(&w, "eject")[0]["change"], json!(two));
}

// [`RECHECK`] that, once it has read its tree, moves `staging` to the first commit the common directory's `next` lists, taken off it.
const MOVING: &str = concat!(
    "rust-recheck:\n\t",
    r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); test -f lib/two/fixed.rs; code=$$?; if [ -s "$$c/next" ]; then git update-ref refs/heads/staging $$(head -1 "$$c/next"); sed -i 1d "$$c/next"; fi; echo "read $$code"; exit $$code"#,
    "\n"
);

// LANE-587'S SHAPE (489 T77): its red's one re-check read `staging`'s tip at 2026-12-18T15:30:13Z, red; r621's fix reached
// `staging` 8 s later, and after an hour's bisection r623 was filed for a red that tip no longer had. T01 (writing `one`) and T02
// on `develop`, T02 red in `lib/two`; `staging` at T03, and each re-check, once read, moves it to the next hand-in, each writing one
// of `later`. The world, T01's commit, T02's, and the later ones'.
fn lane587(tag: &str, one: &str, later: &[&str]) -> (World, String, String, Vec<String>) {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    put(&w.clone, "Makefile", &format!("{makefile}{MOVING}"));
    git(&w.clone, &["commit", "-qam", "the re-check's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    let one = w.on_develop("T01", one, "a\n");
    let two = w.on_develop("T02", "lib/two/x.rs", "x\n");
    let three = w.on_develop("T03", "c.txt", "c\n");
    let next: Vec<String> = later
        .iter()
        .zip(4..)
        .map(|(path, n)| w.on_develop(&format!("T0{n}"), path, "later\n"))
        .collect();
    git(&w.clone, &["update-ref", "refs/heads/develop", &two]);
    git(&w.clone, &["update-ref", "refs/heads/staging", &three]);
    std::fs::write(w.common.join("phase-T02"), TEST).unwrap();
    std::fs::write(w.common.join("next"), next.join("\n") + "\n").unwrap();
    (w, one, two, next)
}

// The last of `n` re-checks green on `fix`, the tip `staging` moved to, each one before it red: nothing ejected or filed, the batch's
// end line saying so, each re-check's output kept in a file of its own.
fn mended_meanwhile(w: &World, n: usize, fix: &str) {
    assert!(of(w, "eject").is_empty(), "{:?}", of(w, "eject"));
    assert!(repairs::read(&w.common).is_empty());
    let rechecks = of(w, "recheck");
    assert_eq!(rechecks.len(), n, "{rechecks:?}");
    let read: Vec<String> = rechecks
        .iter()
        .map(|x| std::fs::read_to_string(x["attempt"].as_str().unwrap()).unwrap())
        .collect();
    assert!(read[n - 1].contains("read 0"), "{read:?}");
    assert!(
        read[..n - 1].iter().all(|x| x.contains("read 1")),
        "{read:?}"
    );
    assert_eq!(rechecks[n - 1]["code"], 0);
    assert_eq!(rechecks[n - 1]["staging"], json!(fix));
    let said = w.owed().join("\n");
    assert!(said.contains("repair dropped"), "{said}");
    assert_eq!(git(&w.clone, &["rev-parse", "refs/heads/staging"]), fix);
}

#[test]
fn a_placed_red_mended_on_staging_since_its_re_check_is_not_ejected() {
    let (w, _, _, next) = lane587("lane-recheck-at-eject", "a.txt", &["lib/two/fixed.rs"]);
    assert_eq!(step(&lane_of(&w)), Ok(true));
    mended_meanwhile(&w, 2, &next[0]);
    assert_eq!(of(&w, "landed")[0]["landed"], json!([]));
}

// Both changes in `lib/two`: the record names two candidates, so the red is bisected, T01's prefix green and pushed; the fix reaches
// `staging` after the re-check the bisection starts from.
#[test]
fn a_red_mended_on_staging_during_its_bisection_is_not_ejected_and_the_green_prefix_lands() {
    let (w, one, _, next) = lane587(
        "lane-recheck-after-bisect",
        "lib/two/w.rs",
        &["d.txt", "lib/two/fixed.rs"],
    );
    assert_eq!(step(&lane_of(&w)), Ok(true));
    mended_meanwhile(&w, 3, &next[1]);
    assert_eq!(of(&w, "landed")[0]["landed"], json!([one]));
}

#[test]
fn a_red_staging_s_moved_tip_still_has_is_ejected() {
    let (w, _, two, _) = lane587("lane-recheck-still-red", "a.txt", &["d.txt"]);
    assert_eq!(step(&lane_of(&w)), Ok(true));
    assert_eq!(of(&w, "eject")[0]["change"], json!(two));
    let codes: Vec<bool> = of(&w, "recheck").iter().map(|x| x["code"] == 0).collect();
    assert_eq!(codes, [false, false]);
}
