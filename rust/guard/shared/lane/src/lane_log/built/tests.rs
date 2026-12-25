use serde_json::{json, Value};

use super::{bases::Bases, rows, set_apart, Rows};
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

// A hand-in's line goes to the log without its list, which is found again by its commit; an older line's own list is read from the line.
#[test]
fn a_hand_in_s_list_stands_apart_and_an_older_line_s_in_it() {
    let t = TempDir::new("built-apart");
    let line = set_apart(t.path(), done(B, &[A]));
    assert_eq!(
        line,
        json!({"event": "done", "detail": "77 T1", "commit": B, "handed_in": true})
    );
    std::fs::write(
        t.path().join(POOL_LOG),
        format!("{}\n{line}\n", done(C, &[B, A])),
    )
    .unwrap();
    for _ in 0..2 {
        let pool = crate::lane_log::tail::rows(&t.path().join(POOL_LOG));
        let apart = rows(t.path());
        assert_eq!(built_on(&pool, &apart, B), [A]);
        assert_eq!(built_on(&pool, &apart, C), [B, A]);
        assert!(built_on(&pool, &apart, A).is_empty());
        // the runner's kept reading, the second time round, says the same
        crate::lane_log::tail::enable();
    }
}

// A line with no list, and one of another event, are the log's as they are, and no file is made for them.
#[test]
fn a_line_with_no_list_is_left_as_it_is() {
    let t = TempDir::new("built-none");
    let plain = json!({"event": "done", "commit": B});
    let other = json!({"event": "held-out", "built_on": [A]});
    for line in [plain, other] {
        assert_eq!(set_apart(t.path(), line.clone()), line);
    }
    assert!(!t.path().join(POOL_BUILT).exists());
}

// Where the list cannot be written apart, the line keeps it: a hand-in's list is never lost.
#[test]
fn a_list_that_cannot_be_written_apart_stays_in_the_line() {
    let t = TempDir::new("built-refused");
    std::fs::create_dir(t.path().join(POOL_BUILT)).unwrap();
    assert_eq!(set_apart(t.path(), done(B, &[A])), done(B, &[A]));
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
