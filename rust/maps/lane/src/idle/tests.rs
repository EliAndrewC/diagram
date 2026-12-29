use super::said;
use crate::places::{Look, Work};

// The four times the GM found research places empty by eye: the line names the first work and the command that starts it.
// Asserts COORDINATOR_KEPT_AWAKE.research_idle.
#[test]
fn a_research_place_empty_with_work_waiting_is_said_with_the_command_that_fills_it() {
    let mut look = Look {
        live: 4,
        count: 9,
        work: vec![
            Work::Unfiled("/w/pages4".into()),
            Work::Task("507 T09".to_owned()),
        ],
        waiter: None,
    };
    let clone = std::path::Path::new("/w/coordinator");
    let of_tree = said(&look, clone);
    assert_eq!(
        of_tree["line"],
        "4 of 9 research places (make tiers, research-trees) are filled, and work has waited for the rest for {minutes} minutes: \
         /w/pages4 holds finished work staging lacks, and nobody is in it (and 1 more) - start it: make page-session \
         BRIEF=/w/coordinator/docs/instructions/research-any.md TREE=pages4 TASKS='none: the finished work in pages4 that staging lacks' BLOCKS='none'"
    );
    let more = serde_json::json!({"live": 4, "count": 9, "waiting": 2});
    assert_eq!(
        (&of_tree["name"], &of_tree["evidence"]),
        (&"research".into(), &more)
    );
    look.work.remove(0);
    look.waiter = Some("507 T10".to_owned());
    let line = said(&look, clone)["line"].to_string();
    let end = "507 T09, an open research task, can start - start it: make page-session BRIEF=/w/coordinator/docs/instructions/research-any.md TASKS='507 T09' BLOCKS='507 T10'\"";
    assert!(line.ends_with(end), "{line}");
}
