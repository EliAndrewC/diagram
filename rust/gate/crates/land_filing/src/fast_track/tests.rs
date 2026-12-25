// The fast track's grounds - what is spec-only, each wait said, nothing said where nothing is new - and the correctness tier's move of
// `develop` over a filing put there while it ran: merged and held by `staging`, a move by code still the caller's error.

use std::fmt::Write as _;
use std::path::Path;

use l7r_gate_core::ci::fixtures::{git, put};

use super::super::branches::{DEVELOP, STAGING};
use super::super::take_main::TAKE_TRIES;
use super::{carried, filed, must, promote, spec_only, under_staging, Track, Unmoved};
use l7r_gate_land_base::testkit::{held, TASKS};

const TASKS_MD: &str = "specs/451-x/tasks.md";

// One merge's task ids: the base's, ours, theirs and the ids the merge must hold.
type Shape = (
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
);

// A repository at `start-base` `develop`, `staging` and `develop` at its HEAD, the tree detached.
pub(super) fn tiers(tag: &str) -> (l7r_base::tempdir::TempDir, std::path::PathBuf) {
    let (dir, root) = held::repo(tag);
    put(
        &root,
        "docs/settings/switches.json",
        "{\"hand-in-base\": {\"state\": \"staged\"}, \"start-base\": {\"state\": \"develop\"}}\n",
    );
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "the switch"]);
    git(&root, &["checkout", "-q", "--detach"]);
    git(&root, &["update-ref", STAGING, "HEAD"]);
    git(&root, &["update-ref", DEVELOP, "HEAD"]);
    // the develop branch layout: the repository is the coordinator's tree the registry names
    super::super::tests::layout::coordinator(&root);
    (dir, root)
}

// `files` committed on `at`, the commit's id; the tree left there.
pub(super) fn on(root: &Path, at: &str, files: &[(&str, &str)]) -> String {
    git(root, &["checkout", "-q", "--detach", at]);
    for (rel, text) in files {
        put(root, rel, text);
    }
    git(root, &["add", "-A"]);
    git(root, &["commit", "-qm", "a commit"]);
    git(root, &["rev-parse", "HEAD"])
}

fn line(id: &str) -> String {
    TASKS.replace(
        "- [ ] T9 nine\n",
        &format!("- [ ] T9 nine\n- [ ] {id} filed\n"),
    )
}

fn holds(root: &Path, a: &str, b: &str) -> bool {
    l7r_gate_core::spawn::output(std::process::Command::new("git").arg("-C").arg(root).args([
        "merge-base",
        "--is-ancestor",
        a,
        b,
    ]))
    .unwrap()
    .status
    .success()
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.record_laid_at_once.
#[test]
fn spec_only_is_the_record_of_the_work_and_nothing_beside_it() {
    for p in [
        "specs/451-x/tasks.md",
        "specs/451-x/plan.md",
        "docs/process/audits/x.md",
        "docs/records/review-ledger/2026-11.md",
    ] {
        assert!(spec_only(p), "{p}");
    }
    for p in [
        "rust/lib.rs",
        "scripts/x.sh",
        "Makefile",
        "l7r/diagram/x.py",
        "docs/settings/switches.json",
    ] {
        assert!(!spec_only(p), "{p}");
    }
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.record_laid_at_once, FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break.
#[test]
fn each_ground_of_a_wait_is_said_and_nothing_new_is_silent() {
    let (_d, root) = tiers("fast-track-grounds");
    let tip = git(&root, &["rev-parse", STAGING]);
    // nothing new for develop: silent, as is a missing develop and another start base
    assert_eq!(filed(&root, &tip, &tip).unwrap(), Track::Silent);
    assert_eq!(Track::Silent.said(), "");
    // a staging that does not hold develop
    let aside = on(&root, &tip, &[("specs/451-x/other.md", "x\n")]);
    git(&root, &["update-ref", DEVELOP, &aside]);
    let to = on(&root, &tip, &[(TASKS_MD, &line("T10"))]);
    let said = filed(&root, &tip, &to).unwrap().said();
    assert!(said.contains("does not hold develop"), "{said}");
    git(&root, &["update-ref", DEVELOP, &tip]);
    // a change that does not lay onto develop: a hand-in on staging edited the line the filing writes beside, in a spec file no
    // rule merges (in a tasks.md the union would settle it)
    let note = "specs/451-x/note.md";
    let d = on(&root, &tip, &[(TASKS_MD, &line("T11")), (note, "a\n")]);
    git(&root, &["update-ref", DEVELOP, &d]);
    let edited = line("T11").replace("T9 nine", "T9 nine, edited");
    let s = on(
        &root,
        &d,
        &[
            ("rust/x.rs", "fn x() {}\n"),
            (TASKS_MD, &edited),
            (note, "a, edited\n"),
        ],
    );
    let to = on(&root, &s, &[(note, "a, edited\nfiled\n")]);
    let said = filed(&root, &s, &to).unwrap().said();
    let laid = "its change does not lay onto develop";
    assert!(said.contains(laid), "{said}");
    let stop = "specs/451-x/note.md (no rule merges it)";
    assert!(said.contains(stop), "{said}");
    // a second task line develop would take
    git(&root, &["update-ref", DEVELOP, &s]);
    let twice = edited.replace("edited\n", "edited\n- [ ] T9 again\n");
    let to = on(&root, &s, &[(TASKS_MD, &twice)]);
    let said = filed(&root, &s, &to).unwrap().said();
    assert!(said.contains("a second task line on develop: "), "{said}");
    // at start-base origin, and with no develop: silent
    git(&root, &["update-ref", "-d", DEVELOP]);
    assert_eq!(filed(&root, &s, &to).unwrap(), Track::Silent);
    git(&root, &["update-ref", DEVELOP, &d]);
    put(
        &root,
        "docs/settings/switches.json",
        "{\"hand-in-base\": {\"state\": \"staged\"}}\n",
    );
    assert_eq!(filed(&root, &s, &to).unwrap(), Track::Silent);
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn the_tier_s_move_takes_a_spec_only_filing_develop_took_meanwhile_and_a_move_by_code_is_the_caller_s(
) {
    let (_d, root) = tiers("fast-track-promote");
    let d = git(&root, &["rev-parse", DEVELOP]);
    // the tier froze S, a hand-in on staging, over develop d
    let s = on(&root, &d, &[("rust/x.rs", "fn x() {}\n")]);
    git(&root, &["update-ref", STAGING, &s]);
    // nothing moved develop: develop goes to S
    assert_eq!(promote(&root, &s, &d, &d).unwrap(), Ok(s.clone()));
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), s);
    // a filing put a line onto develop while the next snapshot ran
    let s2 = on(&root, &s, &[("rust/y.rs", "fn y() {}\n")]);
    git(&root, &["update-ref", STAGING, &s2]);
    let f = on(&root, &s, &[(TASKS_MD, &line("T10"))]);
    git(&root, &["update-ref", DEVELOP, &f]);
    let to = promote(&root, &s2, &s, &f).unwrap().unwrap();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), to);
    assert!(holds(&root, &s2, &to) && holds(&root, &f, &to));
    assert!(holds(&root, &to, STAGING), "staging holds develop");
    assert!(git(&root, &["show", &format!("{to}:{TASKS_MD}")]).contains("T10 filed"));
    // develop moved by code: the caller's error, naming where it stands
    let c = on(&root, &to, &[("rust/z.rs", "fn z() {}\n")]);
    git(&root, &["update-ref", DEVELOP, &c]);
    let s3 = on(&root, &to, &[("rust/w.rs", "fn w() {}\n")]);
    assert_eq!(
        promote(&root, &s3, &to, &c).unwrap(),
        Err(Unmoved::Moved(c))
    );
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
#[test]
fn a_green_prefix_lacking_a_filing_develop_took_before_the_snapshot_is_merged_with_it() {
    // develop d0 took filing f before the snapshot, so base == now == f, and the prefix H1 (over d0) lacks it
    let (_d, root) = tiers("fast-track-promote-before");
    let d0 = git(&root, &["rev-parse", DEVELOP]);
    let h1 = on(&root, &d0, &[("rust/x.rs", "fn x() {}\n")]);
    git(&root, &["update-ref", STAGING, &h1]);
    let f = on(&root, &d0, &[(TASKS_MD, &line("T10"))]);
    git(&root, &["update-ref", DEVELOP, &f]);
    let to = promote(&root, &h1, &f, &f).unwrap().unwrap();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), to);
    assert!(holds(&root, &h1, &to) && holds(&root, &f, &to));
    assert!(holds(&root, &to, STAGING), "staging holds develop");
    // the next prefix over H1, develop at that merge: a criss-cross whose merge adds the filing alone, so taken too
    let h2 = on(&root, &h1, &[("rust/y.rs", "fn y() {}\n")]);
    let to2 = promote(&root, &h2, &h1, &to).unwrap().unwrap();
    assert!(holds(&root, &h2, &to2) && holds(&root, &to, &to2));
    // develop unmoved and held by the prefix: develop goes to it as it stands
    let h3 = on(&root, &to2, &[("rust/z.rs", "fn z() {}\n")]);
    assert_eq!(promote(&root, &h3, &to2, &to2).unwrap(), Ok(h3.clone()));
    // develop put aside, off the base: the caller's error
    let aside = on(&root, &d0, &[("specs/451-x/aside.md", "a\n")]);
    git(&root, &["update-ref", DEVELOP, &aside]);
    let h4 = on(&root, &h3, &[("rust/w.rs", "fn w() {}\n")]);
    assert_eq!(
        promote(&root, &h4, &h3, &aside).unwrap(),
        Err(Unmoved::Moved(aside))
    );
    // develop unmoved at code the prefix lacks: what the merge would add is not spec-only, the caller's error
    let code = on(&root, &d0, &[("rust/v.rs", "fn v() {}\n")]);
    git(&root, &["update-ref", DEVELOP, &code]);
    let h5 = on(&root, &d0, &[("rust/u.rs", "fn u() {}\n")]);
    assert_eq!(
        promote(&root, &h5, &code, &code).unwrap(),
        Err(Unmoved::Moved(code))
    );
}

#[test]
fn a_git_call_that_fails_is_said_and_a_commit_staging_holds_is_taken_as_it_stands() {
    let (_d, root) = tiers("fast-track-helpers");
    let failed = must(&root, &["rev-parse", "--verify", "no-such"]).unwrap_err();
    let said = failed.starts_with("git rev-parse --verify no-such failed: ");
    assert!(said, "{failed}");
    let tip = git(&root, &["rev-parse", STAGING]);
    assert_eq!(under_staging(&root, &tip, &[]).unwrap(), Ok(tip.clone()));
    assert_eq!(git(&root, &["rev-parse", STAGING]), tip);
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break.
#[test]
fn a_filing_staging_will_not_take_or_whose_swaps_are_lost_waits_and_develop_stays() {
    let (_d, root) = tiers("fast-track-staging");
    let tip = git(&root, &["rev-parse", STAGING]);
    let to = on(&root, &tip, &[("specs/451-x/a.md", "filed\n")]);
    // staging moved by a hand-in that wrote the same line otherwise: develop's commit does not merge under it
    let x = on(&root, &tip, &[("specs/451-x/a.md", "handed in\n")]);
    git(&root, &["update-ref", STAGING, &x]);
    let said = filed(&root, &tip, &to).unwrap().said();
    assert!(said.contains(" does not merge with "), "{said}");
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), tip);
    // every swap of staging lost to another writer: given up after its tries
    git(&root, &["update-ref", STAGING, &tip]);
    let y = on(&root, &tip, &[("rust/y.rs", "fn y() {}\n")]);
    held::rival(STAGING, [&tip, &y], usize::MAX);
    let said = filed(&root, &tip, &to).unwrap().said();
    held::answered();
    let lost = format!(
        "the swap of {STAGING} was lost {} times running",
        TAKE_TRIES + 1
    );
    assert!(said.contains(&lost), "{said}");
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), tip);
    // develop moved by another writer as its swap is made: the filing waits, naming where develop stands
    git(&root, &["update-ref", STAGING, &tip]);
    let z = on(&root, &tip, &[("specs/451-x/z.md", "z\n")]);
    held::rival(DEVELOP, [&tip, &z], 1);
    let said = filed(&root, &tip, &to).unwrap().said();
    held::answered();
    let moved = format!("develop was moved meanwhile (to {})", &z[..10]);
    assert!(said.contains(&moved), "{said}");
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), z);
}

// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn the_tier_s_move_over_a_filing_it_cannot_merge_or_whose_swaps_are_lost_is_the_caller_s_error() {
    let (_d, root) = tiers("fast-track-promote-edges");
    let d = git(&root, &["rev-parse", DEVELOP]);
    // each conflict said with its path and where develop stands
    let conflicts = |green: &str, now: &str, path: &str| {
        let got = promote(&root, green, &d, now).unwrap();
        let named = matches!(&got, Err(Unmoved::Conflict { stands, why }) if stands == now && why.contains(path));
        assert!(named, "{got:?}");
    };
    // the snapshot and the filing wrote the same line: no merge
    let green = on(&root, &d, &[("specs/451-x/a.md", "green\n")]);
    let now = on(&root, &d, &[("specs/451-x/a.md", "filed\n")]);
    git(&root, &["update-ref", DEVELOP, &now]);
    conflicts(&green, &now, "specs/451-x/a.md");
    // the merge made, but staging will not take it
    let green = on(&root, &d, &[("rust/g.rs", "fn g() {}\n")]);
    let now = on(&root, &d, &[("specs/451-x/b.md", "filed\n")]);
    let staged = on(&root, &d, &[("specs/451-x/b.md", "handed in\n")]);
    git(&root, &["update-ref", DEVELOP, &now]);
    git(&root, &["update-ref", STAGING, &staged]);
    conflicts(&green, &now, "specs/451-x/b.md");
    // every swap of develop lost to another spec-only filing: given up after its tries, naming where develop stands
    git(&root, &["update-ref", STAGING, &d]);
    let filed_p = on(&root, &d, &[("specs/451-x/p.md", "p\n")]);
    let filed_q = on(&root, &d, &[("specs/451-x/q.md", "q\n")]);
    git(&root, &["update-ref", DEVELOP, &filed_p]);
    held::rival(DEVELOP, [&filed_p, &filed_q], usize::MAX);
    let promoted = promote(&root, &green, &d, &filed_p).unwrap();
    held::answered();
    let stands = git(&root, &["rev-parse", DEVELOP]);
    assert_eq!(promoted, Err(Unmoved::Moved(stands)));
}

// The direct route's tick made on develop's tip goes onto develop under staging. One carrying more than the record, one staging will
// not take and a swap of develop lost are each said, develop left where it stood.
#[test]
fn a_tick_made_on_develop_goes_onto_it_under_staging_and_each_refusal_is_said() {
    let (_d, root) = tiers("fast-track-carried");
    let d = git(&root, &["rev-parse", DEVELOP]);
    // staging a hand-in ahead of develop: it takes the tick by a merge
    let s = on(&root, &d, &[("rust/s.rs", "fn s() {}\n")]);
    git(&root, &["update-ref", STAGING, &s]);
    let code = on(&root, &d, &[("rust/t.rs", "fn t() {}\n")]);
    let said = carried(&root, &d, &code).unwrap_err();
    let code_said = said.ends_with(" carries rust/t.rs, not spec-only");
    assert!(code_said, "{said}");
    let tick = on(&root, &d, &[(TASKS_MD, &line("T10"))]);
    // staging wrote the same line of a file no rule merges otherwise: no merge, develop unmoved
    let clash = on(&root, &d, &[("specs/451-x/a.md", "ticked\n")]);
    let x = on(&root, &s, &[("specs/451-x/a.md", "handed in\n")]);
    git(&root, &["update-ref", STAGING, &x]);
    let said = carried(&root, &d, &clash).unwrap_err();
    let named = said.ends_with(" cleanly: specs/451-x/a.md (no rule merges it)");
    assert!(named && said.contains(" does not merge with "), "{said}");
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), d);
    // develop moved by another writer as its swap is made
    git(&root, &["update-ref", STAGING, &s]);
    let z = on(&root, &d, &[("specs/451-x/z.md", "z\n")]);
    held::rival(DEVELOP, [&d, &z], 1);
    let said = carried(&root, &d, &tick).unwrap_err();
    held::answered();
    assert_eq!(
        said,
        format!("develop was moved meanwhile (to {})", &z[..10])
    );
    // the tick goes: develop on it, staging holding it beside its hand-in
    git(&root, &["update-ref", DEVELOP, &d]);
    carried(&root, &d, &tick).unwrap();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), tick);
    let staging = git(&root, &["rev-parse", STAGING]);
    assert!(holds(&root, &tick, &staging) && holds(&root, &s, &staging));
}

// A filing is laid onto a `develop` whose tasks.md differs from `staging`'s at the block before it, since a hand-in on `staging`
// replaced develop's last task. Would catch the filing going back into `staging` twice: a merge that takes develop's tip as its base
// keeps both `staging`'s append, before the shared closing line, and the laid commit's, after it.
// Asserts FILING_STRAIGHT_TO_DEVELOP.own_change_alone.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_filing_laid_onto_develop_goes_back_into_staging_once() {
    let (_d, root) = tiers("fast-track-once");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let block = |id: &str| format!("- [ ] {id} filed\n      research: rendering\n");
    let head = "# Tasks\n\n## Dependencies\n\n";
    let d = on(
        &root,
        &start,
        &[(TASKS_MD, &format!("{head}{}{}", block("T7"), block("T8")))],
    );
    git(&root, &["update-ref", DEVELOP, &d]);
    // a hand-in on staging: code, and T8's line gone with T9 filed in its place
    let tip = on(
        &root,
        &d,
        &[
            ("rust/x.rs", "fn x() {}\n"),
            (TASKS_MD, &format!("{head}{}{}", block("T7"), block("T9"))),
        ],
    );
    let to = on(
        &root,
        &tip,
        &[(
            TASKS_MD,
            &format!("{head}{}{}{}", block("T7"), block("T9"), block("T10")),
        )],
    );
    git(&root, &["update-ref", STAGING, &to]);
    assert!(matches!(
        filed(&root, &tip, &to).unwrap(),
        Track::Moved { .. }
    ));
    let develop = git(&root, &["show", &format!("{DEVELOP}:{TASKS_MD}")]);
    assert_eq!(develop.matches("T10 filed").count(), 1, "{develop}");
    let staging = git(&root, &["show", &format!("{STAGING}:{TASKS_MD}")]);
    assert_eq!(staging.matches("T10 filed").count(), 1, "{staging}");
    assert!(holds(&root, DEVELOP, STAGING), "staging holds develop");
}

// The tick made on `develop`'s tip archived its tasks' boxes and plan sections, while `staging` filed a task after the last of them: a
// text conflict in tasks.md and plan.md each, at which a plain git merge would leave the promoted tasks unticked. The carry's own rules
// merge the two files under `staging`: tasks.md by the union, plan.md by section, the tick standing as the clone whose archive markers
// it writes.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_tick_staging_filed_beside_goes_under_staging_by_the_spec_files_rules() {
    let (_d, root) = tiers("fast-track-tick-beside");
    let plan_md = "specs/451-x/plan.md";
    let box_of = |id: &str| format!("- [ ] {id} filed\n      research: rendering\n");
    let section = |id: &str| format!("### {id} (why)\n\n- **Approach**: {id}'s words.\n\n");
    let marker =
        "<!-- plan-archive: T8 to T8 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->\n";
    let start = git(&root, &["rev-parse", DEVELOP]);
    let d = on(
        &root,
        &start,
        &[
            (
                TASKS_MD,
                &format!("# Tasks\n\n{}{}", box_of("T7"), box_of("T8")),
            ),
            (
                plan_md,
                &format!("# Plan\n\n{}{}", section("T7"), section("T8")),
            ),
        ],
    );
    git(&root, &["update-ref", DEVELOP, &d]);
    // staging: T9 filed after T8, its box and its stub
    let s = on(
        &root,
        &d,
        &[
            (
                TASKS_MD,
                &format!(
                    "# Tasks\n\n{}{}{}",
                    box_of("T7"),
                    box_of("T8"),
                    box_of("T9")
                ),
            ),
            (
                plan_md,
                &format!(
                    "# Plan\n\n{}{}{}",
                    section("T7"),
                    section("T8"),
                    section("T9")
                ),
            ),
        ],
    );
    git(&root, &["update-ref", STAGING, &s]);
    // the tick on develop's tip: T8's box and section archived
    let tick = on(
        &root,
        &d,
        &[
            (TASKS_MD, &format!("# Tasks\n\n{}", box_of("T7"))),
            (plan_md, &format!("# Plan\n\n{}{marker}", section("T7"))),
        ],
    );
    carried(&root, &d, &tick).unwrap();
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), tick);
    let staging = git(&root, &["rev-parse", STAGING]);
    assert!(holds(&root, &tick, &staging) && holds(&root, &s, &staging));
    let tasks = git(&root, &["show", &format!("{STAGING}:{TASKS_MD}")]);
    assert_eq!(
        tasks,
        format!("# Tasks\n\n{}{}", box_of("T7"), box_of("T9")).trim_end()
    );
    let plan = git(&root, &["show", &format!("{STAGING}:{plan_md}")]);
    let archived = !plan.contains("### T8") && plan.contains(marker.trim_end());
    let kept = plan.contains("### T9 (why)") && plan.contains("### T7 (why)");
    assert!(archived && kept, "{plan}");
}

// What the spec files' rules leave is said with its path - a tasks.md one side deleted, two edits of one box (the union's own stop) -
// and a merge git cannot run names the git call that failed.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_spec_file_conflict_no_rule_settles_is_said_with_its_path() {
    let (_d, root) = tiers("fast-track-spec-files");
    let d = git(&root, &["rev-parse", DEVELOP]);
    let base = on(&root, &d, &[(TASKS_MD, &line("T10"))]);
    // two edits of T10's box
    let ours = on(
        &root,
        &base,
        &[(
            TASKS_MD,
            &line("T10").replace("T10 filed", "T10 filed, mine"),
        )],
    );
    let theirs = on(
        &root,
        &base,
        &[(
            TASKS_MD,
            &line("T10").replace("T10 filed", "T10 filed, theirs"),
        )],
    );
    let why = super::spec_files::merged(&root, None, &ours, &theirs)
        .unwrap()
        .unwrap_err();
    assert!(why.starts_with("specs/451-x/tasks.md ("), "{why}");
    // the tasks.md deleted on one side
    git(&root, &["checkout", "-q", "--detach", &base]);
    git(&root, &["rm", "-q", TASKS_MD]);
    git(&root, &["commit", "-qm", "gone"]);
    let gone = git(&root, &["rev-parse", "HEAD"]);
    let why = super::spec_files::merged(&root, None, &gone, &theirs)
        .unwrap()
        .unwrap_err();
    assert_eq!(why, "specs/451-x/tasks.md (a side lacks it)");
    // no such commit: the scratch index cannot read what git wrote
    let why = super::spec_files::merged(&root, None, "no-such", &theirs)
        .unwrap()
        .unwrap_err();
    assert!(why.starts_with("git read-tree "), "{why}");
}

// Two-line task blocks under a fixed head, the closing line after them, as a feature's tasks.md has them.
fn blocks(ids: &[&str]) -> String {
    let each = ids.iter().fold(String::new(), |mut out, id| {
        let _ = write!(out, "- [ ] {id} filed\n      research: rendering\n");
        out
    });
    format!("# Tasks\n\n## Dependencies\n\n{each}")
}

// The correctness tier's merge of a snapshot with a filing laid onto develop goes under `staging` once. `staging` holds both the
// snapshot and develop's tip, so the tip's own tree stands, and a later hand-in's replacement of a block beside the filing's is kept.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn the_tier_s_merge_with_a_filing_goes_under_staging_without_laying_its_block_twice() {
    let (_d, root) = tiers("fast-track-promote-once");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let dev = on(&root, &start, &[(TASKS_MD, &blocks(&["T7", "T8"]))]);
    git(&root, &["update-ref", DEVELOP, &dev]);
    // the snapshot frozen at a hand-in that replaced T8 by T9, then T10 filed on staging and laid onto develop
    let snap = on(
        &root,
        &dev,
        &[
            ("rust/x.rs", "fn x() {}\n"),
            (TASKS_MD, &blocks(&["T7", "T9"])),
        ],
    );
    let to = on(&root, &snap, &[(TASKS_MD, &blocks(&["T7", "T9", "T10"]))]);
    git(&root, &["update-ref", STAGING, &to]);
    // the filing moved develop, not waited
    let track = filed(&root, &snap, &to).unwrap();
    assert!(matches!(track, Track::Moved { .. }), "{track:?}");
    let f = git(&root, &["rev-parse", DEVELOP]);
    // a later hand-in on staging replaced T9 by T11 beside the filed block
    let tip = git(&root, &["rev-parse", STAGING]);
    let later = blocks(&["T7", "T11", "T10"]);
    let s2 = on(
        &root,
        &tip,
        &[("rust/y.rs", "fn y() {}\n"), (TASKS_MD, &later)],
    );
    git(&root, &["update-ref", STAGING, &s2]);
    let moved = promote(&root, &snap, &dev, &f).unwrap().unwrap();
    let develop = git(&root, &["show", &format!("{moved}:{TASKS_MD}")]);
    assert_eq!(develop, blocks(&["T7", "T9", "T10"]).trim_end());
    let staging = git(&root, &["show", &format!("{STAGING}:{TASKS_MD}")]);
    assert_eq!(staging, later.trim_end());
    assert!(holds(&root, &moved, STAGING), "staging holds develop");
}

// A filing that takes a duplicate task block out of `staging` waits where develop holds the block once: git's merge on the filing's own
// base reads the removal as of develop's one copy, which would take the task from both.
// Asserts FILING_STRAIGHT_TO_DEVELOP.waits_where_it_would_break.
#[test]
fn a_filing_that_would_take_a_task_line_staging_still_holds_off_develop_waits() {
    let (_d, root) = tiers("fast-track-lost");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let d = on(&root, &start, &[(TASKS_MD, &blocks(&["T7", "T8", "T10"]))]);
    git(&root, &["update-ref", DEVELOP, &d]);
    // staging: a hand-in replaced T8 by T9, and T10's block stands twice
    let twice = blocks(&["T7", "T9", "T10", "T10"]);
    let tip = on(
        &root,
        &d,
        &[("rust/x.rs", "fn x() {}\n"), (TASKS_MD, &twice)],
    );
    let to = on(&root, &tip, &[(TASKS_MD, &blocks(&["T7", "T9", "T10"]))]);
    git(&root, &["update-ref", STAGING, &to]);
    let said = filed(&root, &tip, &to).unwrap().said();
    let lost = "it would take off develop the task line of 451 T10, which staging still holds";
    assert!(said.contains(lost), "{said}");
    assert_eq!(git(&root, &["rev-parse", DEVELOP]), d);
    let develop = git(&root, &["show", &format!("{DEVELOP}:{TASKS_MD}")]);
    assert_eq!(develop.matches("T10 filed").count(), 1, "{develop}");
}

// A block both sides hold and the base lacks, one side having archived the box before it, is put under `staging` as commits. git's
// merge-tree can lay the block twice with no conflict in the tasks.md, and then `tasks_union` never runs. Would catch the doubled
// block going under `staging` as it stood.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_block_both_sides_hold_goes_under_staging_once_when_git_merges_it_cleanly() {
    let (_d, root) = tiers("fast-track-clean-once");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let shapes: [Shape; 6] = [
        (
            &["T7", "T8"],
            &["T7", "T8", "T10"],
            &["T7", "T10"],
            &["T7", "T10"],
        ),
        (
            &["T7", "T8"],
            &["T7", "T10"],
            &["T7", "T8", "T10"],
            &["T7", "T10"],
        ),
        (
            &["T7", "T8"],
            &["T7", "T8", "T10", "T11"],
            &["T7", "T10"],
            &["T7", "T10", "T11"],
        ),
        (
            &["T7", "T8"],
            &["T7", "T8", "T10"],
            &["T10", "T7"],
            &["T10", "T7"],
        ),
        (
            &["T6", "T7", "T8"],
            &["T6", "T7", "T8", "T9", "T10"],
            &["T6", "T8", "T10"],
            &["T6", "T8", "T9", "T10"],
        ),
        (
            &["T6", "T7", "T8"],
            &["T6", "T7", "T8", "T10"],
            &["T8", "T10"],
            &["T8", "T10"],
        ),
    ];
    let (mut clean, mut got_all, mut want_all) = (0, Vec::new(), Vec::new());
    for (base, ours, theirs, want) in shapes {
        let b = on(&root, &start, &[(TASKS_MD, &blocks(base))]);
        let o = on(&root, &b, &[(TASKS_MD, &blocks(ours))]);
        let t = on(&root, &b, &[(TASKS_MD, &blocks(theirs))]);
        let rc = super::super::unfinished::git(&root, &["merge-tree", "--write-tree", &o, &t]);
        clean += usize::from(rc.unwrap().0 == 0);
        let of = super::spec_files::merged(&root, None, &o, &t)
            .unwrap()
            .unwrap();
        let got = git(&root, &["show", &format!("{of}:{TASKS_MD}")]);
        got_all.push(format!("{ours:?} with {theirs:?}: {got}"));
        let want = blocks(want);
        want_all.push(format!("{ours:?} with {theirs:?}: {}", want.trim_end()));
    }
    assert!(clean > 0, "no shape merged cleanly");
    assert_eq!(got_all, want_all);
    // the two copies different (one side restated its copy): a choice between the sides, said with the path
    let b = on(&root, &start, &[(TASKS_MD, &blocks(&["T7", "T8"]))]);
    let o = on(&root, &b, &[(TASKS_MD, &blocks(&["T7", "T8", "T10"]))]);
    let restated = blocks(&["T7", "T10"]).replace("T10 filed", "T10 filed, restated");
    let t = on(&root, &b, &[(TASKS_MD, &restated)]);
    let why = super::spec_files::merged(&root, None, &o, &t)
        .unwrap()
        .unwrap_err();
    let stop = "specs/451-x/tasks.md (the merge laid task";
    assert!(why.starts_with(stop), "{why}");
}

// The same shapes through `fast_track`'s own merges: a filing's lay onto develop (its base given) and the tier's merge of a snapshot
// with develop's tip (git's base). Each lays the block both sides hold once, and the union settles the two shapes git conflicts on.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_block_both_sides_hold_is_laid_once_by_the_filing_s_and_the_tier_s_merge() {
    let (_d, root) = tiers("fast-track-merged-once");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let shapes: [Shape; 6] = [
        (
            &["T7", "T8"],
            &["T7", "T8", "T10"],
            &["T7", "T10"],
            &["T7", "T10"],
        ),
        (
            &["T7", "T8"],
            &["T7", "T10"],
            &["T7", "T8", "T10"],
            &["T7", "T10"],
        ),
        (
            &["T7", "T8"],
            &["T7", "T8", "T10", "T11"],
            &["T7", "T10"],
            &["T7", "T10", "T11"],
        ),
        (
            &["T7", "T8"],
            &["T7", "T8", "T10"],
            &["T10", "T7"],
            &["T10", "T7"],
        ),
        (
            &["T6", "T7", "T8"],
            &["T6", "T7", "T8", "T9", "T10"],
            &["T6", "T8", "T10"],
            &["T6", "T8", "T9", "T10"],
        ),
        (
            &["T6", "T7", "T8"],
            &["T6", "T7", "T8", "T10"],
            &["T8", "T10"],
            &["T8", "T10"],
        ),
    ];
    let (mut got_all, mut want_all) = (Vec::new(), Vec::new());
    for (base, ours, theirs, want) in shapes {
        let b = on(&root, &start, &[(TASKS_MD, &blocks(base))]);
        let o = on(&root, &b, &[(TASKS_MD, &blocks(ours))]);
        let t = on(&root, &b, &[(TASKS_MD, &blocks(theirs))]);
        for (form, given) in [("filed", Some(b.as_str())), ("promote", None)] {
            let of = super::spec_files::merged(&root, given, &o, &t)
                .unwrap()
                .unwrap();
            let got = git(&root, &["show", &format!("{of}:{TASKS_MD}")]);
            got_all.push(format!("{form} {ours:?} with {theirs:?}: {got}"));
            let want = blocks(want);
            want_all.push(format!(
                "{form} {ours:?} with {theirs:?}: {}",
                want.trim_end()
            ));
        }
    }
    assert_eq!(got_all, want_all);
}

// `ids`' plan sections, one a task.
fn sections(ids: &[&str]) -> String {
    ids.iter().fold(String::new(), |mut out, i| {
        let _ = write!(out, "### {i} section\n\ntext of {i}\n\n");
        out
    })
}

// A filing whose lay onto develop conflicts in git beside a hand-in's change to the same spec file: the hand-in's line before the
// filing's, its edit of the line beside it, its archived box, its plan section before the filing's. The spec files' rules, `tip` as
// the base, lay the filing's change alone.
// Asserts FILING_STRAIGHT_TO_DEVELOP.own_change_alone.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn a_filing_whose_lay_conflicts_beside_a_hand_in_is_laid_by_the_spec_files_rules() {
    let (_d, root) = tiers("fast-track-filed-ruled");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let plan_md = "specs/451-x/plan.md";
    let edited = |ids: &[&str]| blocks(ids).replace("T8 filed", "T8 filed, edited");
    // (path, develop's text, the hand-in's on staging, the filing's)
    let cases = [
        (
            TASKS_MD,
            blocks(&["T7", "T8"]),
            blocks(&["T7", "T8", "T9"]),
            blocks(&["T7", "T8", "T9", "T10"]),
        ),
        (
            TASKS_MD,
            blocks(&["T7", "T8"]),
            edited(&["T7", "T8"]),
            edited(&["T7", "T8", "T10"]),
        ),
        (
            TASKS_MD,
            blocks(&["T7", "T8"]),
            blocks(&["T7"]),
            blocks(&["T7", "T10"]),
        ),
        (
            plan_md,
            sections(&["T7"]),
            sections(&["T7", "T9"]),
            sections(&["T7", "T9", "T10"]),
        ),
    ];
    let wants = [
        blocks(&["T7", "T8", "T10"]),
        blocks(&["T7", "T8", "T10"]),
        blocks(&["T7", "T8", "T10"]),
        sections(&["T7", "T10"]),
    ];
    let (mut got_all, mut want_all, mut conflicts) = (Vec::new(), Vec::new(), Vec::new());
    for ((path, develop, handed, filing), want) in cases.iter().zip(wants) {
        let d = on(&root, &start, &[(path, develop)]);
        git(&root, &["update-ref", DEVELOP, &d]);
        let tip = on(
            &root,
            &d,
            &[("rust/x.rs", "fn x() { 1 }\n"), (path, handed)],
        );
        let to = on(&root, &tip, &[(path, filing)]);
        git(&root, &["update-ref", STAGING, &to]);
        let base = format!("--merge-base={tip}");
        let laid = ["merge-tree", "--write-tree", &base, &d, &to];
        if super::super::unfinished::git(&root, &laid).unwrap().0 == 1 {
            conflicts.push(*path);
        }
        let track = filed(&root, &tip, &to).unwrap();
        let got = git(&root, &["show", &format!("{DEVELOP}:{path}")]);
        // the track said beside what develop got, where it did not move
        let moved = matches!(track, Track::Moved { .. });
        let said = if moved { String::new() } else { track.said() };
        got_all.push((*path, said, got));
        want_all.push((*path, String::new(), want.trim_end().to_owned()));
        assert_eq!(
            git(&root, &["show", &format!("{STAGING}:{path}")]),
            filing.trim_end()
        );
    }
    assert_eq!(got_all, want_all);
    // all but the edited line conflict in git, so the rules laid those 3
    assert_eq!(conflicts, [TASKS_MD, TASKS_MD, plan_md]);
}

// Two shapes of a block both sides hold, on which git conflicts, through the correctness tier's move of `develop` over a filing it took
// meanwhile: merged by `tasks_union`, not returned as the caller's error.
// Asserts FILING_STRAIGHT_TO_DEVELOP.green_promoted_over_filings.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.branch_merges_ruled_alike.
#[test]
fn the_tier_s_move_over_a_filing_that_conflicts_in_a_tasks_md_merges_it_by_the_union() {
    let (_d, root) = tiers("fast-track-promote-ruled");
    let start = git(&root, &["rev-parse", DEVELOP]);
    let shapes: [Shape; 2] = [
        (
            &["T7", "T8"],
            &["T7", "T8", "T10"],
            &["T10", "T7"],
            &["T10", "T7"],
        ),
        (
            &["T6", "T7", "T8"],
            &["T6", "T7", "T8", "T9", "T10"],
            &["T6", "T8", "T10"],
            &["T6", "T8", "T9", "T10"],
        ),
    ];
    let (mut got_all, mut want_all) = (Vec::new(), Vec::new());
    for (base, ours, theirs, want) in shapes {
        let b = on(&root, &start, &[(TASKS_MD, &blocks(base))]);
        let green = on(
            &root,
            &b,
            &[("rust/g.rs", "fn g() {}\n"), (TASKS_MD, &blocks(ours))],
        );
        let now = on(&root, &b, &[(TASKS_MD, &blocks(theirs))]);
        git(&root, &["update-ref", DEVELOP, &now]);
        git(&root, &["update-ref", STAGING, &green]);
        let merge = ["merge-tree", "--write-tree", &green, &now];
        let rc = super::super::unfinished::git(&root, &merge).unwrap().0;
        assert_eq!(rc, 1, "git conflicts");
        // not the caller's error: only a filing moved develop
        let promoted = promote(&root, &green, &b, &now).unwrap();
        assert!(promoted.is_ok(), "{promoted:?}");
        let to = promoted.unwrap_or_default();
        assert_eq!(git(&root, &["rev-parse", DEVELOP]), to);
        assert!(holds(&root, &to, STAGING));
        let got = git(&root, &["show", &format!("{to}:{TASKS_MD}")]);
        got_all.push(format!("{ours:?} with {theirs:?}: {got}"));
        let want = blocks(want);
        want_all.push(format!("{ours:?} with {theirs:?}: {}", want.trim_end()));
    }
    assert_eq!(got_all, want_all);
}

// A filing that only adds.
mod additions;

// The archive index and note under `staging`.
mod archive;
mod archived_box;
mod archived_section;
// A criss-cross's plan read against its real bases.
mod crossed;
mod record;
mod refs;
// A box develop rolled into a part.
mod rolled;
