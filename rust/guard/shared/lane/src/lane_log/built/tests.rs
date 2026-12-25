use serde_json::{json, Value};

use super::{bases::Bases, rows, Rows};
use l7r_base::names::{POOL_BUILT, POOL_LOG};
use l7r_base::tempdir::TempDir;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";

// The list of `c`, no line naming a base's commit.
fn built_on<'a>(pool: &'a Rows, apart: &'a Rows, c: &str) -> Vec<&'a str> {
    super::built_on(pool, apart, &Bases::default(), c)
}

fn done(commit: &str, on: &[&str]) -> Value {
    json!({"event": "done", "detail": "77 T1", "commit": commit, "handed_in": true, "built_on": on})
}

// A hand-in's list reads the same from its `done` line, from the lists' own file, and from a log of both forms mixed, by a process that
// reads the logs whole and by one that keeps them parsed.
#[test]
fn a_hand_in_s_list_reads_the_same_in_either_form_and_in_both_mixed() {
    for kept in [false, true] {
        if kept {
            crate::lane_log::tail::enable();
        }
        for apart in [vec![], vec![B, C], vec![B], vec![C]] {
            let t = TempDir::new("built-forms");
            let (mut log, mut lists) = (String::new(), String::new());
            for mut line in [done(A, &[]), done(B, &[A]), done(C, &[B, A])] {
                if apart.iter().any(|c| line["commit"] == **c) {
                    lists += &format!("{line}\n");
                    line.as_object_mut().unwrap().shift_remove("built_on");
                }
                log += &format!("{line}\n");
            }
            std::fs::write(t.path().join(POOL_LOG), log).unwrap();
            if !lists.is_empty() {
                std::fs::write(t.path().join(POOL_BUILT), lists).unwrap();
            }
            let pool = crate::lane_log::tail::rows(&t.path().join(POOL_LOG));
            let own = rows(t.path());
            let of = |c| built_on(&pool, &own, c);
            assert_eq!(of(B), [A], "{apart:?}");
            assert_eq!(of(C), [B, A], "{apart:?}");
            assert!(of(A).is_empty());
        }
    }
}
