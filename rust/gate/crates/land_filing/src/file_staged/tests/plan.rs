// A plan.md the clone files past the md-size bar is rolled over into its parts on the commit `staging` takes, never in the
// clone.

use karo_gate_core::ci::fixtures::{git, put};
use karo_records::features::archive::MD_BOUND;

use super::super::super::branches::STAGING;
use super::super::file;
use super::{own, the_draft_stands, with_a_foreign_draft, with_task, World, HOME, SPEC_MD};

const PLAN_MD: &str = "specs/open/features/451-x/plan.md";

// The sections of `ids`, tasks with no file of their own, each about 2,500 bytes, after a plan's head.
fn plan_of(ids: std::ops::RangeInclusive<usize>) -> String {
    std::iter::once("# Plan\n\n".to_owned())
        .chain(ids.map(|n| {
            format!(
                "### T{n:02} (a section)\n\n{}\n",
                "A section's line, its task no file of its own.\n".repeat(48)
            )
        }))
        .collect()
}
// A plan.md the clone files past the md-size bar is rolled over into its `plan/` parts on the commit `staging` takes - the clone's own
// commit keeping plan.md whole - and one within the bar is filed as it stands, nothing said.
#[test]
fn a_filing_rolls_a_plan_past_the_md_size_bar_over_on_staging_s_commit() {
    let w = with_a_foreign_draft("file-staged-plan-roll");
    put(&w.root, PLAN_MD, &plan_of(32..=36));
    git(&w.root, &["add", "--", HOME]);
    git(&w.root, &["reset", "-q", "--", SPEC_MD]);
    git(&w.root, &["commit", "-qm", "the plan"]);
    // a filing within the bar: filed as it stands
    let named = [PLAN_MD.to_owned()];
    put(&w.root, PLAN_MD, &plan_of(32..=37));
    let said = file(&w.root, "451 T37's section", &named, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(!said.stdout.contains("477 T588"), "{}", said.stdout);
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    // one past it: plan.md whole in the clone's commit, rolled over in the commit on it that staging takes
    let whole = plan_of(32..=40);
    assert!(whole.len() > MD_BOUND, "{}", whole.len());
    put(&w.root, PLAN_MD, &whole);
    let said = file(&w.root, "451 T38-T40's sections", &named, None);
    assert_eq!(said.code, 0, "{}", said.stderr);
    assert!(said.stdout.contains(&format!("after its merge (477 T588): {PLAN_MD} was past the 20000-byte md-size bar, so it rolled over (make plan-split, 477 T328): its oldest open sections moved whole into specs/open/features/451-x/plan/01-")), "{}", said.stdout);
    // the clone moved onto staging's tip, its own commit below it
    assert_eq!(w.rev(STAGING), w.rev("HEAD"));
    let size = |rev: &str| {
        git(&w.root, &["cat-file", "-s", &format!("{rev}:{PLAN_MD}")])
            .parse::<usize>()
            .unwrap()
    };
    assert!(size(STAGING) <= MD_BOUND && size(&format!("{STAGING}^")) == whole.len());
    assert!(w.root.join("specs/open/features/451-x/plan").is_dir());
    the_draft_stands(&w);
}

// By `make file-staged MSG=`: a plan.md a commit of the clone carried past the bar, under a hand edit the filing leaves,
// is filed: the commit `staging` takes rolls it over, and the edit stands uncommitted.
#[test]
fn a_plain_filing_under_an_edit_to_a_carried_plan_past_the_bar_files_it_rolled_on_staging() {
    let w = with_a_foreign_draft("file-staged-plan-carried-edit");
    let whole = plan_of(32..=40);
    assert!(whole.len() > MD_BOUND, "{}", whole.len());
    put(&w.root, PLAN_MD, &whole);
    git(&w.root, &["add", "--", HOME]);
    git(&w.root, &["reset", "-q", "--", SPEC_MD]);
    git(&w.root, &["commit", "-qm", "the plan past the bar"]);
    let edit = whole.replace("### T32 (a section)", "### T32 (a section, edited by hand)");
    put(&w.root, PLAN_MD, &edit);
    with_task(&w.root, "T11");
    let said = file(&w.root, "451 T11 filed", &own("T11"), None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(
        said.stdout
            .contains("so it rolled over (make plan-split, 477 T328)"),
        "{}",
        said.stdout
    );
    let size = git(
        &w.root,
        &["cat-file", "-s", &format!("{STAGING}:{PLAN_MD}")],
    );
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    assert_eq!(std::fs::read_to_string(w.root.join(PLAN_MD)).unwrap(), edit);
}

const BACKFILL_MD: &str = "specs/open/features/413-amounts/backfill.md";

// A backfill.md of feature 413: its head and `n` passed-over lines, each about 600 bytes.
fn backfill_of(n: usize) -> String {
    std::iter::once("# The passed-over amounts\n\n## Each on its own line\n\n".to_owned())
        .chain((1..=n).map(|k| {
            format!(
                "- {k:04}-a-question | {k} ryo | {}\n",
                "a reason it is passed over ".repeat(22)
            )
        }))
        .collect()
}

// The project of `w` lists the backfill as its rolling file, and a stand-in of the program that rolls it: all rows but the last 20 are
// moved to a part named by how many stand. `alone` is the answer of its other program.
fn rolls(w: &World, alone: &str) {
    let over = r#"read -r f; d=${f%.md}; n=$(wc -l < "$f"); mkdir -p "$d"; p=$d/$n.md; head -n -20 "$f" > "$p"; tail -n 20 "$f" > "$f.new"; mv "$f.new" "$f"; echo "$p""#;
    put(&w.root, karo_project::FILE, super::ROLLING);
    put(&w.root, ".git/over.sh", over);
    put(&w.root, ".git/alone.sh", alone);
    let list = "roll-over = \"sh .git/over.sh\"\nroll-over-alone = \"sh .git/alone.sh\"\n";
    put(&w.root, ".settings/project/landing.toml", list);
    git(&w.root, &["add", "--", ".settings"]);
    git(
        &w.root,
        &["commit", "-qm", "the project's lists", "--allow-empty"],
    );
    git(&w.root, &["update-ref", STAGING, "HEAD"]);
}

// A rolling file of the project's past the md-size bar: the filing has the project's program roll it over - the file it commits, and one a
// commit of the clone carried, in a commit of its own - and files the parts it names.
#[test]
fn a_filing_has_the_project_roll_its_file_past_the_bar_over_into_its_parts() {
    let w = with_a_foreign_draft("file-staged-backfill-roll");
    rolls(&w, "");
    put(&w.root, BACKFILL_MD, &backfill_of(3));
    let spec = "specs/open/features/413-amounts/spec.md";
    put(
        &w.root,
        spec,
        &format!("{}- the spec\n", super::FAITHFUL_SPEC),
    );
    git(&w.root, &["add", "--", BACKFILL_MD, spec]);
    git(&w.root, &["commit", "-qm", "the backfill"]);
    let whole = backfill_of(40);
    assert!(whole.len() > MD_BOUND, "{}", whole.len());
    put(&w.root, BACKFILL_MD, &whole);
    let said = file(
        &w.root,
        "413 lines passed over",
        &[BACKFILL_MD.to_owned()],
        None,
    );
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(said.stdout.contains(&format!("file-staged: {BACKFILL_MD} was past the 20000-byte md-size bar, so it rolled over (487 T08) and was filed with its parts: specs/open/features/413-amounts/backfill/44.md")), "{}", said.stdout);
    let size = git(&w.root, &["cat-file", "-s", &format!("HEAD:{BACKFILL_MD}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    let part = |n: usize| {
        let part = BACKFILL_MD.replace(".md", &format!("/{n}.md"));
        git(&w.root, &["show", &format!("{STAGING}:{part}")]).len()
    };
    assert!(part(44) > MD_BOUND / 2);
    // a commit of the clone carrying it past the bar again: rolled over in a commit of its own before the filing
    let now = std::fs::read_to_string(w.root.join(BACKFILL_MD)).unwrap();
    let more: String = backfill_of(60)
        .lines()
        .skip(44)
        .map(|l| [l, "\n"].concat())
        .collect();
    put(&w.root, BACKFILL_MD, &format!("{now}{more}"));
    git(&w.root, &["add", "--", BACKFILL_MD]);
    git(&w.root, &["commit", "-qm", "more lines"]);
    with_task(&w.root, "T02");
    let said = file(&w.root, "451 T02 filed", &own("T02"), None);
    assert_eq!(said.code, 0, "{}{}", said.stdout, said.stderr);
    assert!(said.stdout.contains(&format!("file-staged: {BACKFILL_MD} was past the 20000-byte md-size bar, so it rolled over (487 T08) in a commit of its own")), "{}", said.stdout);
    let size = git(&w.root, &["cat-file", "-s", &format!("HEAD:{BACKFILL_MD}")]);
    assert!(size.parse::<usize>().unwrap() <= MD_BOUND, "{size}");
    assert!(part(40) > MD_BOUND / 2);
    the_draft_stands(&w);
}

// By `make file-staged MSG=`: a backfill.md a commit of the clone carried past the bar, edited since and so not committed by the filing
// (`MSG=` alone does not take it), cannot be rolled over under the edit: refused, nothing filed, `staging` unmoved, the edit kept.
#[test]
fn a_carried_backfill_past_the_bar_with_an_uncommitted_edit_refuses_the_msg_filing() {
    let w = with_a_foreign_draft("file-staged-backfill-edited");
    rolls(&w, "");
    let spec = "specs/open/features/413-amounts/spec.md";
    put(
        &w.root,
        spec,
        &format!("{}- the spec\n", super::FAITHFUL_SPEC),
    );
    let whole = backfill_of(40);
    put(&w.root, BACKFILL_MD, &whole);
    git(&w.root, &["add", "--", BACKFILL_MD, spec]);
    git(&w.root, &["commit", "-qm", "the backfill past the bar"]);
    let edit = whole + backfill_of(41).lines().last().unwrap() + "\n";
    put(&w.root, BACKFILL_MD, &edit);
    with_task(&w.root, "T02");
    let tip = git(&w.root, &["rev-parse", STAGING]);
    let said = file(&w.root, "451 T02 filed", &own("T02"), None);
    assert_eq!(said.code, 2, "{}{}", said.stdout, said.stderr);
    let why = format!("file-staged: refused - {STAGING} unmoved: {BACKFILL_MD} stands past the 20000-byte md-size bar in a commit the clone's HEAD carries and holds an uncommitted edit");
    assert!(said.stderr.starts_with(&why), "{}", said.stderr);
    assert_eq!(git(&w.root, &["rev-parse", STAGING]), tip);
    assert_eq!(
        std::fs::read_to_string(w.root.join(BACKFILL_MD)).unwrap(),
        edit
    );
}

// Would catch a filing that takes a roll-over the session staged for work somebody began, or work beside it for a roll-over; and one that
// takes a program's silence for its word.
// Asserts MISSING_SETTINGS_RECORD_SAID.program_unstarted_said.
#[test]
fn a_staged_roll_over_of_the_project_s_file_is_its_program_s_to_tell() {
    use super::super::rolled::{only, rolled};
    let w = with_a_foreign_draft("file-staged-backfill-alone");
    assert!(!only(&w.root, BACKFILL_MD), "a file of nobody's");
    let part = BACKFILL_MD.replace(".md", "/44.md");
    rolls(&w, "cat");
    assert!(only(&w.root, BACKFILL_MD) && only(&w.root, &part));
    assert!(!only(&w.root, &BACKFILL_MD.replace("413-", "414-")));
    for no in ["true", "exit 1"] {
        rolls(&w, no);
        assert!(!only(&w.root, &part), "{no}");
    }
    put(&w.root, ".settings/project/landing.toml", "");
    put(&w.root, BACKFILL_MD, &backfill_of(40));
    let said = rolled(&w.root, &[BACKFILL_MD.to_owned()]).unwrap_err();
    assert!(
        said.contains("no `roll-over` in its landing.toml"),
        "{said}"
    );
}
