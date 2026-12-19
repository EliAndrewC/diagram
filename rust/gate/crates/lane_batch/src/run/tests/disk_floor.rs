// A GATE THE DISK FLOOR REFUSED IS NO RED, end to end (feature 477 T664 repair r604; `run/disk_floor.rs`): a landing whose
// `make land` is refused by the build cache's disk floor (`scratch_sweep_hooks/disk.rs`'s `REFUSED: <n> GB free on the build
// cache's disk, below the <m> GB floor`) stops the runner with the batch open - nothing halved, nothing ejected. WHY: batch lane-569
// (2026-12-17 15:07Z to 15:20Z) read four such refusals as reds placed on no change (`red []`), halved its 24 changes on them down
// to 477 T664's 93e0d72ace and ejected it (r604), a change no gate had judged.

use super::*;

// The disk floor's refusal as a stand-in step: with a counter file `<name>` in the common directory, each run takes one off it, and
// the run that finds it at 0 is refused as `make land` refuses one below the floor.
pub(super) fn floor_lines(name: &str) -> String {
    format!(
        "\t{}\n",
        r#"@c=$$(git rev-parse --path-format=absolute --git-common-dir); if [ -f "$$c/@NAME@" ]; then n=$$(cat "$$c/@NAME@"); echo $$((n-1)) > "$$c/@NAME@"; if [ "$$n" -eq 0 ]; then echo "REFUSED: 2.7 GB free on the build cache's disk, below the 15.0 GB floor (L7R_DISK_FLOOR_GB, a GUESS knob; 451 T158)." >&2; exit 1; fi; fi"#
            .replace("@NAME@", name)
    )
}

#[test]
fn a_landing_the_disk_floor_refused_stops_the_runner_with_the_batch_open_and_halves_nothing() {
    let w = world("lane-disk-floor-stop");
    let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
    let makefile = makefile.replacen("else\n", &format!("else\n{}", floor_lines("floor-at")), 1);
    put(&w.clone, "Makefile", &makefile);
    git(&w.clone, &["commit", "-qam", "the disk floor's stand-in"]);
    git(&w.clone, &["push", "-q", "origin", "main"]);
    git(&w.clone, &["fetch", "-q", "origin"]);
    w.hand_in("461", "T01", "a.txt", "a\n");
    w.hand_in("461", "T02", "b.txt", "b\n");
    std::fs::write(w.common.join("floor-at"), "0").unwrap();
    let l = lane_of(&w);
    let err = step(&l).unwrap_err();
    assert!(err.contains("disk floor at attempt 1"), "{err}");
    let events = w.lane();
    let of = |e: &str| events.iter().filter(|x| x["event"] == e).count();
    assert_eq!((of("run"), of("eject"), of("landed")), (1, 0, 0));
    assert!(open(&w).id == "lane-1");
}

// The pool of `w` with four held trees on disk (the default count) and a fifth, `b9`, free and clean at `staging`'s tip with a build
// cache: the cache's root, and `b9`.
pub(super) fn spare(w: &World) -> (PathBuf, PathBuf) {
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

// 494 T61: a landing the floor refused while a free clean tree past the builder count holds its build cache drops that tree and
// asks the floor again, its batch landed; refused again with none left to drop, the runner stops as before. WHY: batch lane-604
// (2026-12-19 05:5xZ) stopped at 14.0 GB free with 55 GB in the caches of b7, b8 and b9.
#[test]
fn a_landing_the_disk_floor_refused_drops_the_free_trees_past_the_count_and_asks_again() {
    for twice in [false, true] {
        let w = world(if twice {
            "lane-floor-twice"
        } else {
            "lane-floor-shed"
        });
        let makefile = std::fs::read_to_string(w.clone.join("Makefile")).unwrap();
        let mut floor = floor_lines("floor-at");
        if twice {
            floor.push_str(&floor_lines("floor-next"));
        }
        let makefile = makefile.replacen("else\n", &format!("else\n{floor}"), 1);
        put(&w.clone, "Makefile", &makefile);
        git(&w.clone, &["commit", "-qam", "the disk floor's stand-in"]);
        git(&w.clone, &["push", "-q", "origin", "main"]);
        git(&w.clone, &["fetch", "-q", "origin"]);
        let (cache, b9) = spare(&w);
        w.hand_in("461", "T01", "a.txt", "a\n");
        // refused at the first attempt; `floor-next`, reached from the second on, refuses that one too
        std::fs::write(w.common.join("floor-at"), "0").unwrap();
        std::fs::write(w.common.join("floor-next"), "0").unwrap();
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
        assert!(!b9.exists() && !cache.join("b9").exists());
        let events = w.lane();
        let of = |e: &str| events.iter().filter(|x| x["event"] == e).count();
        let again: Vec<&Value> = events.iter().filter(|x| x["event"] == "again").collect();
        assert_eq!(again.len(), 1, "{events:?}");
        assert_eq!(again[0]["why"], "floor");
        assert_eq!(again[0]["dropped"], json!([b9.to_string_lossy()]));
        if twice {
            let err = stepped.unwrap_err();
            assert!(err.contains("disk floor at attempt 2"), "{err}");
            assert_eq!((of("run"), of("eject"), of("landed")), (2, 0, 0));
        } else {
            assert_eq!(stepped, Ok(true));
            assert_eq!((of("run"), of("eject"), of("landed")), (2, 0, 1));
        }
    }
}
