// A BISECTION'S GATE THE DISK FLOOR REFUSED IS NO RED PREFIX (feature 477 T755; `run/disk_floor.rs`): a prefix gated alone
// (`make done`) - here the base a red first prefix sends the search to (477 T30) - refused by the build cache's disk floor stops
// the runner with the batch open, never read as a red base or prefix. WHY: 477 T664 r604 read the floor at the landing alone, and
// batch lane-569 (2026-12-17) halved its 24 changes on four floor refusals; the gate alone and its prefixes kept reading it red.

use super::base::on_main_alone;
use super::*;

// The pool of `w` with four held trees on disk (the default count) and a fifth, `b9`, free and clean at `staging`'s tip with a build
// cache: the cache's root, and `b9`.
fn spare(w: &World) -> (PathBuf, PathBuf) {
    let cache = w.dir.path().join("build-cache");
    std::fs::create_dir_all(cache.join("b9/debug")).unwrap();
    git(&w.clone, &["update-ref", "refs/heads/staging", "HEAD"]);
    let b9 = w.checkout.join(l7r_base::layout::WORKTREES).join("b9");
    let at = b9.to_string_lossy().into_owned();
    git(
        &w.clone,
        &["worktree", "add", "-q", "--detach", &at, "HEAD"],
    );
    let mut trees = builder_pool::read_all(&w.common);
    for n in 1..=5 {
        let (tree, tasks) = if n == 5 {
            (b9.clone(), Vec::new())
        } else {
            let held = w.dir.path().join(format!("held-{n}"));
            std::fs::create_dir_all(&held).unwrap();
            (held, vec![format!("T9{n}")])
        };
        trees.push(Tree {
            tree,
            feature: if n == 5 { "" } else { "461" }.to_owned(),
            tasks,
            since: "2026-12-19T01:00:00Z".to_owned(),
        });
    }
    builder_pool::write(&w.common, &trees).unwrap();
    (cache, b9)
}

// [`bad_world`] whose gate (`make done`) reads the `floor-at` counter ([`floor_lines`]) before [`BAD`].
fn floor_world(tag: &str) -> World {
    let w = world(tag);
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replace("land:\n", &format!("land:\n{BAD}{GAP}"));
    let done = floor_lines("floor-at");
    put(
        &w.clone,
        "Makefile",
        &format!("{makefile}done:\n{done}{BAD}"),
    );
    git(
        &w.clone,
        &[
            "commit",
            "-qam",
            "the bad paths' and the disk floor's stand-in",
        ],
    );
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.staged();
    w
}

#[test]
fn a_base_s_gate_the_disk_floor_refused_stops_the_runner_and_files_no_repair() {
    let w = floor_world("lane-snapshot-floor-base");
    w.on_develop("T01", "a.txt", "a\n");
    w.on_develop("T02", "b.txt", "b\n");
    on_main_alone(&w, "z.txt");
    std::fs::write(w.common.join("bad"), "z.txt\n").unwrap();
    // every prefix's landing red on the base's own path, then the base's gate alone refused by the floor
    std::fs::write(w.common.join("floor-at"), "0").unwrap();
    let l = lane_of(&w);
    let err = step(&l).unwrap_err();
    assert!(err.contains("disk floor"), "{err}");
    assert!(repairs::read(&w.common).is_empty(), "{:?}", w.events());
    assert!(of(&w, "eject").is_empty());
    assert!(of(&w, "landed").is_empty());
    assert_eq!(open(&w).id, "lane-1");
}

// 494 T61: the base's gate the floor refused drops the free clean tree past the builder count and gates the base again.
#[test]
fn a_base_s_gate_the_disk_floor_refused_drops_the_free_tree_past_the_count_and_gates_again() {
    let w = floor_world("lane-snapshot-floor-shed");
    w.on_develop("T01", "a.txt", "a\n");
    w.on_develop("T02", "b.txt", "b\n");
    on_main_alone(&w, "z.txt");
    let staging = git(&w.clone, &["rev-parse", "refs/heads/staging"]);
    let (cache, b9) = spare(&w);
    git(&w.clone, &["update-ref", "refs/heads/staging", &staging]);
    git(&b9, &["checkout", "-q", "--detach", &staging]);
    std::fs::write(w.common.join("bad"), "z.txt\n").unwrap();
    std::fs::write(w.common.join("floor-at"), "0").unwrap();
    let named = cache.to_string_lossy().into_owned();
    let env = |k: &str| {
        if k == "L7R_BUILDER_CACHE" {
            return Some(named.clone());
        }
        quiet_env(k)
    };
    let l = Lane {
        env: &env,
        ..lane_of(&w)
    };
    let stepped = step(&l);
    assert!(!b9.exists(), "{stepped:?}");
    assert_eq!(
        of(&w, "again")
            .iter()
            .filter(|x| x["why"] == "floor")
            .count(),
        1
    );
    // the base gated again, red on its own path: a verdict, no stop at the floor
    assert!(
        !format!("{stepped:?}").contains("disk floor"),
        "{stepped:?}"
    );
}
