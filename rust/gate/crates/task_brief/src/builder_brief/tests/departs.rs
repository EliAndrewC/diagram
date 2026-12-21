// THE DEPARTURE REFUSAL (461 T82, US6, FR-011): a brief below the scheduling policy's pick is refused naming the pick; a bundle is
// asked member by member (461 T114); and the refusal names the queue line that quiets a pick that waits (461 T201).

use l7r_base::builder_pool;
use l7r_gate_core::ci::fixtures::put;

use super::{common_of, env, pool_of, run, words, world};
use crate::builder_tree::Env;

// 461 T82 (US6, FR-011: "A brief or a Stop that departs from it is refused with the policy's own pick"): with the record giving
// feature 9002 every builder, a brief of 9001's T01 is refused BEFORE any tree is taken, naming the pick (9002's unlisted T05) and
// the command it owes; `SCHED_OK` with a ground of two words or more passes it, said on stderr and logged on the brief's line; a
// re-brief of the tasks a tree already holds spends no free builder and is no departure; and the commands `make builder-next` names
// are never a brief this refusal turns away - first the pick's queue line, then its brief, which is taken.
#[test]
fn a_brief_that_departs_from_the_policy_is_refused_with_the_policy_s_pick() {
    let (dir, root) = world("brief-departs");
    put(
        &root,
        "specs/9002-y/tasks.md",
        "- [ ] T05 the work given every builder\n- [ ] T06 more of it\n",
    );
    put(
        &root,
        "docs/settings/builder-policy.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
    let mut e = env(&dir);
    let brief = |e: &Env, t: &str, f: &str| run(&words(&[t, f, "fix"]), &root, e, "");
    let no = brief(&e, "T01", "9001");
    assert_eq!(no.code, 2);
    let said = "builder-brief: refused - 9001 T01 departs from the scheduling policy (docs/settings/builder-policy.txt, FR-011): its pick is 9002 T05 (feature 9002 (all: every builder it can use)), and 9001 T01 ranks below it (feature 9001 (share)). Brief it instead:\n  make builder-brief T=T05 F=9002 KIND=fix\nOr, where the pick cannot be worked yet for a reason the tool cannot see: SCHED_OK=\"<why, two words or more>\"; where it waits on a task or on the GM, quiet it for every later brief instead:\n  make queue-add T=T05 F=9002 KIND=fix WAITS=\"<T<n> GM alone>\"\n";
    assert_eq!(no.stderr, said);
    // 499 T17: a departure clears as its pick is taken, so the runner tries it again
    assert!(!l7r_lane::builder_brief::stands(&no.stderr));
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    // a ground of one word is none
    e.sched = "later".to_owned();
    assert_eq!(brief(&e, "T01", "9001").code, 2);
    e.sched = "9002 T05 waits on the GM's answer".to_owned();
    let past = brief(&e, "T01", "9001");
    assert_eq!(past.code, 0, "{}", past.stderr);
    assert!(past.stderr.contains("builder-brief: 9001 T01 departs from the scheduling policy's pick, 9002 T05, on SCHED_OK: 9002 T05 waits on the GM's answer\n"), "{}", past.stderr);
    let log = std::fs::read_to_string(common_of(&root).join("builder-pool.log")).unwrap();
    assert!(log.contains("\"sched_ok\":\"9002 T05 waits on the GM's answer\""));
    // the tree T01 holds, briefed again with no ground: no free builder spent, no departure
    e.sched.clear();
    let again = brief(&e, "T01", "9001");
    assert_eq!(again.code, 0, "{}", again.stderr);
    crate::builder_tree::run(&words(&["release", "T01", "9001"]), &root, &e);
    // what make builder-next names is never refused: 9001's READY entry is not named while 9002's unlisted work outranks it -
    // 9002 T05 is the pick, by its brief (461 T178), and that brief departs from nothing
    put(&root, "specs/9001-x/queue.txt", "T01 fix files=-\n");
    let next = crate::builder_queue::run("builder-next", &[], &root, "", 3).stdout;
    let briefs: Vec<&str> = next
        .lines()
        .map(str::trim)
        .filter(|l| l.starts_with("make builder-brief"))
        .collect();
    let want = Some("make builder-brief T=T05 F=9002 KIND=fix");
    assert_eq!(briefs.first().copied(), want, "{next}");
    assert!(briefs.iter().all(|b| b.contains("F=9002")), "{next}");
    let also = next.contains("also ranked above every queue entry");
    assert!(also, "{next}");
    let t06 = next.contains("make builder-brief T=T06 F=9002 KIND=fix   (9002 T06: ");
    assert!(t06, "{next}");
    let added =
        crate::builder_queue::run("queue-add", &words(&["T05", "9002", "fix"]), &root, "", 3);
    assert_eq!(added.code, 0, "{}", added.stderr);
    let next = crate::builder_queue::run("builder-next", &[], &root, "", 3).stdout;
    let command = next
        .lines()
        .map(str::trim)
        .find(|l| l.starts_with("make builder-brief"))
        .unwrap();
    assert_eq!(command, "make builder-brief T=T05 F=9002 KIND=fix ENTRY=1");
    // the pick listed: a departure from it names its brief
    let listed = brief(&e, "T01", "9001").stderr;
    let instead = "ranks below it (feature 9001 (share)). Brief it instead:\n  make builder-brief T=T05 F=9002 KIND=fix ENTRY=1\n";
    assert!(listed.contains(instead), "{listed}");
    // a malformed record ranks as the default and every reader says each bad line
    put(
        &root,
        "docs/settings/builder-policy.txt",
        "9002 bogus note=a test\n",
    );
    let next = crate::builder_queue::run("builder-next", &[], &root, "", 3).stdout;
    let bad = "  docs/settings/builder-policy.txt line 1: `bogus` is no form";
    assert!(next.contains(bad), "{next}");
    put(
        &root,
        "docs/settings/builder-policy.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
    let taken = run(
        &words(&["T05", "9002", "fix", "", "", "", "", "", "1"]),
        &root,
        &e,
        "",
    );
    assert_eq!(taken.code, 0, "{}", taken.stderr);
    drop(dir);
}

// 461 T201: a pick that WAITS (461 T157, the GM's to approve, passed on `SCHED_OK` 22 times on 2026-11-29 with one ground) is quieted
// for every later brief by one queue line; the refusal names that line beside `SCHED_OK` - for an unlisted pick its `make queue-add`
// with `WAITS=`, for a listed one the `waits=` its line in the queue takes. Added with `WAITS=GM`, the pick moves on.
#[test]
fn a_departure_names_the_queue_line_that_quiets_a_pick_that_waits() {
    let (dir, root) = world("brief-departs-waits");
    put(
        &root,
        "specs/9002-y/tasks.md",
        "- [ ] T05 the work given every builder\n- [ ] T06 more of it\n",
    );
    put(
        &root,
        "docs/settings/builder-policy.txt",
        "9002 all note=the GM, 2026-11-28, a test's words\n",
    );
    let e = env(&dir);
    let brief = |t: &str, f: &str| run(&words(&[t, f, "fix"]), &root, &e, "");
    let no = brief("T01", "9001").stderr;
    let unlisted = "Or, where the pick cannot be worked yet for a reason the tool cannot see: SCHED_OK=\"<why, two words or more>\"; where it waits on a task or on the GM, quiet it for every later brief instead:\n  make queue-add T=T05 F=9002 KIND=fix WAITS=\"<T<n> GM alone>\"\n";
    assert!(no.ends_with(unlisted), "{no}");
    // listed, the pick's line takes the waits
    put(&root, "specs/9002-y/queue.txt", "T05 fix files=-\n");
    let no = brief("T01", "9001").stderr;
    let listed = "where it waits on a task or on the GM, quiet it for every later brief instead: add ` waits=<T<n>,GM,alone>` to line 1 of specs/9002-y/queue.txt, before any ` note=` (a note is the rest of its line)\n";
    assert!(no.ends_with(listed), "{no}");
    // a line with a note (lane-39's review f68): a `waits=` after the note is the note's and quiets nothing, before it it quiets
    put(
        &root,
        "specs/9002-y/queue.txt",
        "T05 fix files=- note=the GM's to approve waits=GM\n",
    );
    // 468 T90: a waits=GM holds only while an open GM question names its task
    let asked = "{\"kind\": \"question\", \"status\": \"owed\", \"question\": \"T05?\"}\n";
    put(&root, "specs/9002-y/gm-review.jsonl", asked);
    let no = brief("T01", "9001").stderr;
    assert!(no.contains("its pick is 9002 T05"), "{no}");
    assert!(no.ends_with(listed), "{no}");
    put(
        &root,
        "specs/9002-y/queue.txt",
        "T05 fix files=- waits=GM note=the GM's to approve\n",
    );
    let no = brief("T01", "9001").stderr;
    assert!(no.contains("its pick is 9002 T06"), "{no}");
    // the line written, the pick waits on the GM and is the pick no more: the next is named
    put(
        &root,
        "specs/9002-y/queue.txt",
        "T05 fix files=- waits=GM\n",
    );
    let no = brief("T01", "9001").stderr;
    assert!(no.contains("its pick is 9002 T06"), "{no}");
    drop(dir);
}

// 461 T114: a BUNDLE is asked member by member (T104's D3) - a class member beside one of no class hid the other's departure, the
// bundle asked as one piece of work taking the class of any member. With 9001 T02 the bugfix pick, a brief of T01 (no class) with
// T03 (a bugfix) is refused naming T01 as the member below the pick; T03 alone, and a bundle holding the pick, are no departure.
#[test]
fn a_bundle_s_brief_is_asked_member_by_member() {
    let (dir, root) = world("brief-bundle-departs");
    put(
        &root,
        "specs/9001-x/tasks.md",
        "- [ ] T01 the plain work\n- [ ] T02 [bugfix] the pick\n- [ ] T03 [bugfix] another\n",
    );
    put(&root, "specs/9001-x/queue.txt", "T01 fix files=-\n");
    let e = env(&dir);
    let brief = |t: &str| run(&words(&[t, "9001", "fix"]), &root, &e, "");
    let no = brief("T01,T03");
    assert_eq!(no.code, 2, "{}", no.stderr);
    let said = "builder-brief: refused - 9001 T01,T03 departs from the scheduling policy (docs/settings/builder-policy.txt, FR-011): its pick is 9001 T02 (class bugfix first, then feature 9001 (share)), and 9001 T01 ranks below it (feature 9001 (share)). Brief it instead:\n  make builder-brief T=T02 F=9001 KIND=fix\nOr, where the pick cannot be worked yet for a reason the tool cannot see: SCHED_OK=\"<why, two words or more>\"; where it waits on a task or on the GM, quiet it for every later brief instead:\n  make queue-add T=T02 F=9001 KIND=fix WAITS=\"<T<n> GM alone>\"\n";
    assert_eq!(no.stderr, said);
    assert!(pool_of(&root).iter().all(builder_pool::Tree::free));
    let one = brief("T03");
    assert_eq!(one.code, 0, "{}", one.stderr);
    crate::builder_tree::run(&words(&["release", "T03", "9001"]), &root, &e);
    let holding = brief("T01,T02");
    assert_eq!(holding.code, 0, "{}", holding.stderr);
    drop(dir);
}
