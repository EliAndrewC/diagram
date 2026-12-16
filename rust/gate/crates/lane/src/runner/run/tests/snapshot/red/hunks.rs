// THE FIX-UP RIDES A HOLD-OUT (a cut until 468 T176) OR A PREFIX HUNK BY HUNK (468 T119): lane-125's shape. Its fix-up r177 (48c4a2da2d) arrived fixing lint
// in six crates and coverage, and a first-pass hold then cut the batch; the cut's candidate could not take the fix-up whole (it also
// edited files only the held changes made), so the run dropped it, every later set ran without it, the same lint reds came back and
// the bisection blamed them on 468 T93 (1160ebd1a2) - 1 of 28 landed after 13 runs and 41.6 minutes, and r177 was left at
// refs/l7r/fixup-ended/lane-125 for a hand carry. Now each hunk of the fix-up that applies rides the hold-out and every prefix, a
// prefix red only in what the fix-up fixed is no change's red, and the batch's end carries the fix-up onto `staging` itself.

use super::*;

// The fix-up of batch lane-1 committed on its ref: `files` written in a tree at the ref.
fn fix_up(w: &World, files: &[(&str, &str)]) -> String {
    let name = "refs/l7r/batch/lane-1";
    let tree = w.dir.path().join("fix-lane-1");
    let at = tree.to_string_lossy().into_owned();
    git(&w.clone, &["worktree", "add", "-q", "--detach", &at, name]);
    for (p, text) in files {
        put(&tree, p, text);
    }
    git(&tree, &["add", "-A"]);
    git(&tree, &["commit", "-qm", "the fix-up"]);
    let fix = git(&tree, &["rev-parse", "HEAD"]);
    git(&w.clone, &["update-ref", name, &fix]);
    fix
}

// Ten numbered lines, line `at` replaced by `with` where given.
fn lines(edits: &[(usize, &str)]) -> String {
    (1..=10)
        .map(|i| {
            edits
                .iter()
                .find(|(at, _)| *at == i)
                .map_or_else(|| format!("{i}\n"), |(_, t)| format!("{t}\n"))
        })
        .collect()
}

#[test]
fn lane_125_a_hold_out_carries_each_hunk_of_the_fix_up_that_applies_and_the_end_carries_it_onto_staging(
) {
    let w = bad_world("lane-snapshot-cut-hunks");
    std::fs::write(w.common.join("gap"), "m.txt - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "m.txt", &lines(&[]));
    let two = w.on_develop("T02", "b.txt", "b\n");
    let t03 = w.on_develop("T03", "m.txt", &lines(&[(9, "9 T03")]));
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    // the fix-up mends line 1 (the change the hold-out keeps) and line 9 as T03 wrote it (the held change's), and the one-pass red
    let whole = lines(&[(1, "1 mended"), (9, "9 T03 mended")]);
    let fix = fix_up(&w, &[("m.txt", &whole), ("fixed.txt", "fixed\n")]);
    w.held("T03");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "held-out")[0]["held"], json!([t03]));
    // never dropped: the hold-out took every hunk that applies
    let codes: Vec<Value> = of(&w, "fixed").iter().map(|x| x["code"].clone()).collect();
    assert_eq!(codes, [json!(0)], "{:?}", w.owed());
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["ejected"], json!([]), "{:?}", w.owed());
    assert_eq!(landed[0]["landed"], json!([one, two]));
    assert!(of(&w, "eject").is_empty());
    // line 1's mend and the one-pass fix rode to main; line 9's, of the held change, did not
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
    assert_eq!(
        w.origin_holds("m.txt"),
        lines(&[(1, "1 mended")]).trim_end()
    );
    // the batch's end carried the fix-up onto staging itself: no hand carry owed
    let said = w.owed().join("\n");
    assert!(said.contains("carried onto staging"), "{said}");
    assert!(!said.contains("by hand"), "{said}");
    assert_eq!(
        git(&w.clone, &["show", "refs/heads/staging:m.txt"]) + "\n",
        whole
    );
    assert_eq!(
        tip(&w, "refs/heads/staging:fixed.txt"),
        git(&w.clone, &["rev-parse", &format!("{fix}:fixed.txt")])
    );
}

// The landing and the gate red in `a.txt`'s coverage while the tree's `fixed.txt` does not read `fixed` - a file the batch's LAST
// change makes, so a prefix short of it cannot take the fix-up's edit of it - and red while the tree holds a path `bad` names.
const MEND: &str = "\t@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f \"$$c/bad\" ]; then for p in $$(cat \"$$c/bad\"); do if [ -f \"$$p\" ]; then echo \"bad: $$p\"; exit 1; fi; done; fi; if [ -f a.txt ] && ! grep -qx fixed fixed.txt 2>/dev/null; then echo 'a.txt - lines no test reaches: 3'; exit 1; fi\n";

#[test]
fn lane_125_a_prefix_red_only_in_what_the_fix_up_fixed_is_no_change_s_red() {
    let w = mend_world("lane-snapshot-bisect-fixed");
    let one = w.on_develop("T01", "a.txt", "a\n");
    let two = w.on_develop("T02", "c.txt", "c\n");
    let three = w.on_develop("T03", "fixed.txt", "f\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1, "{:?}", w.events());
    fix_up(&w, &[("fixed.txt", "fixed\n")]);
    // the fix-up's attempt red in a red placed on no change: the bisection's
    std::fs::write(w.common.join("bad"), "c.txt\n").unwrap();
    assert_eq!(step(&l), Ok(true));
    // the prefix [T01] could not take the fix-up's edit of T03's file and was red in a.txt's coverage alone - what the fix-up
    // fixed - so T01 is not blamed: the bisection finds T02
    let landed = of(&w, "landed");
    assert_eq!(landed[0]["ejected"], json!([two]), "{:?}", w.events());
    assert_eq!(landed[0]["landed"], json!([one, three]));
    assert_eq!(w.origin_holds("fixed.txt"), "fixed");
}

// [`MEND`]'s world: the stand-in landing and gate, staged.
fn mend_world(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", &format!("land:\n{MEND}"));
    put(&w.clone, "Makefile", &format!("{makefile}done:\n{MEND}"));
    git(&w.clone, &["commit", "-qam", "the mend's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w
}

#[test]
fn lane_125_a_set_red_only_in_what_the_fix_up_fixed_ejects_nothing() {
    let w = mend_world("lane-snapshot-cut-fixed");
    w.on_develop("T01", "a.txt", "a\n");
    w.on_develop("T02", "b.txt", "b\n");
    let three = w.on_develop("T03", "fixed.txt", "f\n");
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1, "{:?}", w.events());
    fix_up(&w, &[("fixed.txt", "fixed\n")]);
    // the hold holds T03 out, and with it the file the fix-up's one hunk edits: the rest is red again in a.txt's coverage alone
    w.held("T03");
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "held-out")[0]["held"], json!([three]));
    assert!(of(&w, "eject").is_empty(), "{:?}", w.owed());
    let said = w.owed().join("\n");
    assert!(
        said.contains("red only in what its fix-up fixed (a.txt cover-run)"),
        "{said}"
    );
    assert_eq!(of(&w, "landed")[0]["ejected"], json!([]));
    // 468 T122: the batch landed nothing but ejected nothing, so no change the fix-up may mend left `staging`: its end carries the
    // fix-up onto `staging` itself, no hand carry owed
    assert!(said.contains("carried onto staging"), "{said}");
    assert!(!said.contains("by hand"), "{said}");
    assert_eq!(
        git(&w.clone, &["show", "refs/heads/staging:fixed.txt"]),
        "fixed"
    );
}

// A fix-up the hold-out cannot take even hunk by hunk is dropped: its one hunk edits a crate's `.rs` file only the change a red is
// placed on made, so the held-out candidate keeps it absent and the crate is checked by `make rust-compiles` - red in this world,
// which has no such target - and the run writes its code-1 `fixed` line and voids its review (lane-127's review f187), the batch
// landing without it.
#[test]
fn a_fix_up_the_hold_out_cannot_take_even_hunk_by_hunk_is_dropped() {
    let w = bad_world("lane-snapshot-cut-dropped");
    std::fs::write(w.common.join("gap"), "c/m.rs - lines no test reaches: 3\n").unwrap();
    let one = w.on_develop("T01", "c/Cargo.toml", "[package]\nname = \"c\"\n");
    let two = w.on_develop("T02", "c/m.rs", &lines(&[]));
    let t03 = w.on_develop("T03", "c/n.rs", &lines(&[(9, "9 T03")]));
    let l = lane_of(&w);
    assert_eq!(step(&l), Ok(true));
    assert_eq!(of(&w, "fixup").len(), 1);
    let fix = fix_up(&w, &[("c/n.rs", &lines(&[(9, "9 T03 mended")]))]);
    // the gap the fix-up was owed for gone by its attempt, which is red in T03's file alone
    std::fs::remove_file(w.common.join("gap")).unwrap();
    std::fs::write(w.common.join("bad"), "c/n.rs\n").unwrap();
    assert_eq!(step(&l), Ok(true));
    assert_eq!(
        of(&w, "held-out")[0]["held"],
        json!([t03]),
        "{:?}",
        w.owed()
    );
    let fixed = of(&w, "fixed");
    assert!(
        fixed
            .iter()
            .any(|x| x["commit"] == json!(fix) && x["code"] == json!(1)),
        "{fixed:?}"
    );
    assert_eq!(
        of(&w, "landed")[0]["landed"],
        json!([one, two]),
        "{:?}",
        w.owed()
    );
}
