// A bug of the status line stands right after the showstoppers: in the ranking, before the names of `make prioritize` and on a run list.

use super::super::run::{order, prioritized};
use super::{names, work};
use crate::builder_queue::policy::{rank, Class, Form, Policy, Ranked, Source, Work};

fn some() -> Vec<Work> {
    let plain = |key: &str, task: &str| work(key, task, Source::Unlisted(0), false, false);
    vec![
        plain("462", "T9"),
        work("477", "T5", Source::Unlisted(0), true, false),
        plain("491", "T1"),
        Work {
            status_line: true,
            ..plain("470", "T3")
        },
        Work {
            blocking: true,
            status_line: true,
            ..plain("464", "T2")
        },
        Work {
            detection: true,
            ..plain("477", "T6")
        },
        work("461", "T2", Source::Repair("r1".to_owned()), false, false),
    ]
}

// Would catch: such a bug ranked before a showstopper or behind any other work, a feature `first` and what was put first among them, one
// that blocks too ranked down, and one put first by name losing its place.
// Asserts BUILDER_SCHEDULING_POLICY.status_line_bug_next, BUILDER_SCHEDULING_POLICY.rank_order.
#[test]
fn a_status_line_bug_ranks_right_after_the_showstoppers() {
    let mut policy = Policy::default();
    policy.features.insert("491".to_owned(), Form::First);
    let ranked = || rank(&policy, some(), &[], "");
    let r = ranked();
    let all = names(&r);
    let ahead = ["461 T2", "477 T6", "464 T2", "470 T3", "491 T1", "477 T5"];
    assert_eq!(all[..6], ahead, "{all:?}");
    assert_eq!(r[3].class, Some(Class::StatusLine));
    assert!(r[3].why.starts_with("class status line first"));
    let put = |first: &[&str]| {
        let mut r: Vec<Ranked> = ranked();
        let first: Vec<String> = first.iter().map(|n| (*n).to_owned()).collect();
        prioritized(&mut r, &first);
        names(&r)
    };
    let all = put(&["462 T9"]);
    assert_eq!(all[..5], ["461 T2", "464 T2", "470 T3", "462 T9", "477 T6"]);
    let all = put(&["462 T9", "470 T3"]);
    assert_eq!(all[..4], ["461 T2", "464 T2", "470 T3", "462 T9"]);
}

// Would catch: such a bug left behind the names at a run list's head, or a list with none worked out of its order.
// Asserts BUILDER_SCHEDULING_POLICY.status_line_bug_next.
#[test]
fn on_a_run_list_it_stands_before_the_names_put_first() {
    let mut run = karo_lane::pool_hold::run::Run {
        tasks: ["462 T9", "477 T5", "470 T3", "464 T2"]
            .map(str::to_owned)
            .to_vec(),
        ..Default::default()
    };
    let ordered = |run: &karo_lane::pool_hold::run::Run| {
        let mut r = rank(&Policy::default(), some(), &[], "");
        order(&mut r, run);
        names(&r)[1..5].to_vec()
    };
    assert_eq!(ordered(&run), ["462 T9", "477 T5", "470 T3", "464 T2"]);
    run.priority = vec!["462 T9".to_owned()];
    assert_eq!(ordered(&run), ["464 T2", "470 T3", "462 T9", "477 T5"]);
}
