// The knobs' reading from the coordinator's tree's record: the default, a value the knob does not take refused with the list of
// values, a record or a list that does not read, and the five settings the crates below the lane ask for.

use std::path::Path;

use serde_json::{json, Value};

use super::list::{Place, BUILT_IN, LIST, SHEETS};
use super::{
    builder_reuse, builder_reuse_at, clone_of, common_of, embed_places_at, review_tier,
    review_tier_at, value, Knob, Knobs, Reuse, ReviewTier, Takes, BUILDER_REUSE, EMBED_PLACES,
    REVIEW_TIER,
};
use karo_os::tempdir::TempDir;
use karo_os::testkit::knobs::{listed, recorded, repo, write};
use karo_text::settings_file::SWITCHES;

// The knob `name` of a tree with no list of its own: the built-in row.
fn built_in(name: &str) -> Knob {
    super::knob(Path::new("/nowhere"), name).unwrap()
}

// Is the setting `name` one of a project's own, whose list holds its row and the tools' repository none?
fn its(name: &str) -> bool {
    let all = karo_project::testkit::elsewhere("knobs");
    all.iter().any(|n| n == name)
}

// The tracked list of this crate's own tree.
fn tracked() -> Value {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../..")
        .join(LIST);
    serde_json::from_str(&std::fs::read_to_string(file).unwrap()).unwrap()
}

#[test]
fn the_review_tier_reads_develop_to_main_by_default_each_value_set_and_builder_where_the_record_does_not_read(
) {
    let (t, common) = recorded("tiers-review", &json!({}));
    assert_eq!(review_tier(&common), Ok(ReviewTier::DevelopToMain));
    assert_eq!(review_tier_at(t.path()), ReviewTier::DevelopToMain);
    for (word, tier) in [
        ("builder", ReviewTier::Builder),
        ("staged-to-develop", ReviewTier::StagedToDevelop),
        ("develop-to-main", ReviewTier::DevelopToMain),
    ] {
        write(t.path(), &json!({REVIEW_TIER: {"state": word}}).to_string());
        assert_eq!(review_tier(&common), Ok(tier));
        assert_eq!(review_tier_at(&t.path().join("specs")), tier);
        assert_eq!(tier.word(), word);
        assert_eq!(tier.at_builder(), word == "builder");
    }
    write(
        t.path(),
        &json!({REVIEW_TIER: {"state": "lane"}}).to_string(),
    );
    assert!(review_tier(&common)
        .unwrap_err()
        .contains("review-tier takes builder, staged-to-develop, develop-to-main"));
    assert_eq!(review_tier_at(t.path()), ReviewTier::Builder);
    // no git directory above: the default, as a missing record
    assert_eq!(review_tier_at(Path::new("/")), ReviewTier::DevelopToMain);
}

#[test]
fn a_worktree_s_common_directory_is_found_from_its_git_file_and_commondir() {
    let t = repo("tiers-common");
    let git = t.common.clone();
    let b1 = git.join("worktrees/b1");
    let tree = t.checkout.join(".worktrees/b1");
    std::fs::create_dir_all(tree.join("src")).unwrap();
    // a builder's tree, and the checkout itself: the one common directory, whose record is the coordinator's tree's
    let common = common_of(&tree.join("src")).unwrap();
    assert_eq!(common, git);
    assert_eq!(clone_of(&common), t.path());
    assert_eq!(common_of(&t.checkout), Some(git.clone()));
    // a git file naming a directory with no commondir: that directory; a git file of no form: none
    std::fs::remove_file(b1.join("commondir")).unwrap();
    assert_eq!(common_of(&tree), b1.canonicalize().ok());
    std::fs::write(tree.join(".git"), "junk").unwrap();
    assert_eq!(common_of(&tree), None);
    write(
        t.path(),
        &json!({REVIEW_TIER: {"state": "builder"}}).to_string(),
    );
    std::fs::write(b1.join("commondir"), "../..\n").unwrap();
    std::fs::write(tree.join(".git"), format!("gitdir: {}\n", b1.display())).unwrap();
    assert_eq!(review_tier_at(&tree), ReviewTier::Builder);
}

// A builder kept warm across tasks or a fresh one a task is one recorded setting: each word read, its word given back for the
// brief's log line, and a value it does not take refused with the two. A tree of no clone, or a record that does not read, is
// fresh.
#[test]
fn builder_reuse_reads_fresh_or_warm_and_anything_else_is_refused() {
    for (word, reuse) in [("fresh", Reuse::Fresh), ("warm", Reuse::Warm)] {
        let (t, common) = recorded("tiers-reuse", &json!({"builder-reuse": {"state": word}}));
        assert_eq!(builder_reuse(&common), Ok(reuse));
        assert_eq!(reuse.word(), word);
        assert_eq!(builder_reuse_at(t.path()), reuse);
    }
    // a tree of no repository: fresh
    let none = TempDir::new("tiers-reuse-none");
    assert_eq!(builder_reuse_at(none.path()), Reuse::Fresh);
    let (t, common) = recorded(
        "tiers-reuse-bad",
        &json!({"builder-reuse": {"state": "hot"}}),
    );
    let err = value(t.path(), BUILDER_REUSE).unwrap_err();
    assert!(err.starts_with("builder-reuse takes fresh, warm, not \"hot\""));
    assert!(builder_reuse(&common).is_err());
    assert_eq!(builder_reuse_at(t.path()), Reuse::Fresh);
}

// The registry names the coordinator's tree, and the switch record is read from it: not from the common directory's parent, which
// in the develop branch layout is the main checkout, nor from a builder's tree.
// Asserts SETTING_CHANGED_WITHOUT_TASK.read_from_the_record.
#[test]
fn the_new_layout_reads_the_switch_record_from_the_coordinator_s_tree() {
    let t = repo("tiers-layout");
    write(
        t.path(),
        &json!({REVIEW_TIER: {"state": "builder"}}).to_string(),
    );
    for other in [t.checkout.to_path_buf(), t.checkout.join(".worktrees/b1")] {
        write(
            &other,
            &json!({REVIEW_TIER: {"state": "develop-to-main"}}).to_string(),
        );
    }
    assert_eq!(clone_of(&t.common), t.path());
    assert_eq!(review_tier(&t.common).unwrap(), ReviewTier::Builder);
}

// A record still holding the retired knob `handover-at` leaves every other knob readable.
#[test]
fn the_retired_handover_threshold_is_no_knob() {
    assert!(super::knob(Path::new("/nowhere"), "handover-at").is_err());
    let (t, _common) = recorded(
        "tiers-handover-retired",
        &json!({"handover-at": {"state": "150000"}}),
    );
    assert_eq!(value(t.path(), "lane-dispatch").unwrap(), "session");
}

// A record missing from a tree of this project is refused, not read as the default: where the record has moved past the build
// reading it, the lane would otherwise run on the defaults and not on the settings that stand.
// Asserts MISSING_SETTINGS_RECORD_SAID.never_read_as_unset.
#[test]
fn a_record_missing_from_a_tree_of_this_project_is_refused_not_read_as_its_default() {
    let r = repo("tiers-missing");
    // a fixture's world, no workspace manifest: the default
    assert_eq!(
        value(r.path(), REVIEW_TIER),
        Ok("develop-to-main".to_owned())
    );
    std::fs::create_dir_all(r.path().join("rust")).unwrap();
    std::fs::write(r.path().join("rust/Cargo.toml"), "").unwrap();
    let err = review_tier(&r.common).unwrap_err();
    let head = format!("{} is missing", r.path().join(SWITCHES).display());
    assert!(err.starts_with(&head), "{err}");
}

// The coordinating session's foreground cap is the record's seconds, 5 where it is unset or unread, and 0 is no cap.
// Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
#[test]
fn the_foreground_cap_is_the_record_s_seconds_and_0_is_none() {
    for (record, cap) in [
        (json!({}), Some(5)),
        (
            json!({"coordinator-foreground-s": {"state": "40"}}),
            Some(40),
        ),
        (json!({"coordinator-foreground-s": {"state": "0"}}), None),
        (
            json!({"coordinator-foreground-s": {"state": "soon"}}),
            Some(5),
        ),
    ] {
        let (_repo, common) = recorded("tiers-foreground", &record);
        assert_eq!(super::foreground_s(&common), cap, "{record}");
    }
}

// What it would catch: a built-in row left behind by a changed default or a new value in the tracked list, so that a tree with no
// list, or one standing behind the build, reads another default; and a row of the list no build can read.
// Asserts SETTING_CHANGED_WITHOUT_TASK.row_not_a_constant.
#[test]
fn the_tracked_list_reads_whole_and_the_built_in_rows_are_its_own() {
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    let knobs = Knobs::of(&tree).unwrap();
    let file = tracked();
    for name in knobs.names() {
        let k = knobs.knob(name).unwrap();
        assert_eq!(k.takes(&k.default), Ok(()));
        let projects = its(&name) && file.get(&name).is_none();
        let held = !k.sets.is_empty() || projects;
        assert!(held, "{name} says nothing of what it sets");
    }
    // the review tier staged-to-develop says the task that made it one
    assert!(file[REVIEW_TIER]["sets"]
        .as_str()
        .unwrap()
        .contains("483 T55"));
    let built: Value = serde_json::from_str(BUILT_IN).unwrap();
    for (name, row) in built.as_object().unwrap() {
        if its(&name) && file.get(name).is_none() {
            continue;
        }
        for part in ["takes", "default"] {
            assert_eq!(row[part], file[name][part], "{name}'s {part}");
        }
    }
}

// What it would catch: a setting's read that parses again a text it has just parsed, and a kept text that answers for another.
#[test]
fn a_list_and_a_record_are_parsed_once_for_each_text_they_hold() {
    use super::record;
    use std::sync::Arc;
    let t = repo("tiers-kept");
    let rows = || Knobs::of(t.path()).unwrap().0;
    let entries = || record(t.path()).unwrap();
    assert!(Arc::ptr_eq(&rows(), &rows()), "no list");
    let list = |default: &str| json!({"later-knob": {"takes": "whole", "default": default}});
    listed(&t, &list("1").to_string());
    write(
        t.path(),
        &json!({REVIEW_TIER: {"state": "staged-to-develop"}}).to_string(),
    );
    assert!(Arc::ptr_eq(&rows(), &rows()), "the list");
    assert!(Arc::ptr_eq(&entries(), &entries()), "the record");
    assert_eq!(value(t.path(), "later-knob"), Ok("1".to_owned()));
    assert_eq!(
        value(t.path(), REVIEW_TIER),
        Ok("staged-to-develop".to_owned())
    );
    // changed, broken and mended between two reads
    listed(&t, &list("2").to_string());
    write(
        t.path(),
        &json!({REVIEW_TIER: {"state": "builder"}}).to_string(),
    );
    assert_eq!(value(t.path(), "later-knob"), Ok("2".to_owned()));
    assert_eq!(value(t.path(), REVIEW_TIER), Ok("builder".to_owned()));
    write(t.path(), "{");
    assert!(value(t.path(), REVIEW_TIER).is_err());
    write(t.path(), "{}");
    assert_eq!(
        value(t.path(), REVIEW_TIER),
        Ok("develop-to-main".to_owned())
    );
    listed(&t, "{");
    assert!(value(t.path(), "later-knob").is_err());
    listed(&t, &list("3").to_string());
    assert_eq!(value(t.path(), "later-knob"), Ok("3".to_owned()));
}

#[test]
fn a_list_that_does_not_parse_is_refused_and_a_row_that_does_not_read_is_refused_alone() {
    let t = repo("tiers-list-malformed");
    listed(&t, "<<<<<<< ours");
    let err = value(t.path(), REVIEW_TIER).unwrap_err();
    assert!(err.ends_with(
        ".settings/knobs.json is MALFORMED (no JSON object), so no knob reads: mend it"
    ));
    for row in [
        json!({"takes": "later-kind", "default": "0"}),
        json!({"takes": 3, "default": "0"}),
        json!({"takes": [], "default": "0"}),
        json!({"takes": ["a", 1], "default": "a"}),
        json!({"takes": "whole", "default": 0}),
    ] {
        listed(&t, &json!({"later-knob": row}).to_string());
        assert_eq!(
            value(t.path(), "later-knob").unwrap_err(),
            "the later-knob row of .settings/knobs.json is MALFORMED: it needs takes (a list of words, or seconds, targets, count, whole, number, trees or folder) and default (a string)"
        );
        assert_eq!(
            value(t.path(), REVIEW_TIER),
            Ok("develop-to-main".to_owned())
        );
    }
    assert_eq!(
        built_in("builder-reuse").takes,
        Takes::Words(vec!["fresh".to_owned(), "warm".to_owned()])
    );
}

#[test]
fn a_record_or_an_entry_that_does_not_parse_is_refused_never_read_as_a_default() {
    let t = repo("tiers-malformed");
    for body in ["{", "[]"] {
        write(t.path(), body);
        let err = value(t.path(), REVIEW_TIER).unwrap_err();
        assert!(err.contains("is MALFORMED (no table of settings)"), "{err}");
    }
    for entry in [json!("builder"), json!({"state": 3})] {
        write(t.path(), &json!({"review-tier": entry}).to_string());
        let err = value(t.path(), REVIEW_TIER).unwrap_err();
        assert!(
            err.contains("the review-tier entry of")
                && err.contains("MALFORMED (no state): review-tier takes builder, staged-to-develop, develop-to-main")
        );
    }
}

#[test]
fn a_value_a_knob_does_not_take_is_refused_with_the_values_it_takes() {
    let record = json!({
        "review-tier": {"state": "soon"},
        "check-tier-checks": {"state": "rust-test  hooks-test"},
        "check-tier-wait-s": {"state": "-1"},
        "land-tier-wait-s": {"state": "a while"},
    });
    let (t, common) = recorded("tiers-refused", &record);
    let want = [
        (REVIEW_TIER, "review-tier takes builder, staged-to-develop, develop-to-main, not \"soon\""),
        ("check-tier-checks", "check-tier-checks takes make targets, a space between (rust-test hooks-test), not \"rust-test  hooks-test\""),
        ("check-tier-wait-s", "check-tier-wait-s takes a whole number of seconds, not \"-1\""),
        ("land-tier-wait-s", "land-tier-wait-s takes a whole number of seconds, not \"a while\""),
    ];
    for (name, said) in want {
        let err = value(t.path(), name).unwrap_err();
        assert!(err.starts_with(said), "{err}");
        assert!(err.ends_with(&format!("make tiers SET={name}=<value> REASON=\"<why>\"")));
    }
    assert!(review_tier(&common).is_err());
    // targets: none, and a word that is no target's name
    for bad in ["", "rust-test;rm"] {
        assert!(built_in("check-tier-checks").takes(bad).is_err());
    }
    // a name that is no knob lists the knobs
    let err = value(t.path(), "tier").unwrap_err();
    let knobs = Knobs::of(t.path()).unwrap();
    let names = knobs.names().collect::<Vec<_>>().join(", ");
    assert_eq!(err, format!("no knob \"tier\": the knobs are {names}"));
}

// The archive searches at once are the record's count, one where it says none or does not read; each review tier is its word's.
// Asserts MEMORY_BOUGHT_WITH_TIME.search_model_one.
#[test]
fn the_embedder_s_places_and_the_review_tier_are_the_record_s() {
    for (state, places) in [("2", 2), ("0", 1), ("many", 1)] {
        let (t, _common) = recorded("knobs-embed", &json!({EMBED_PLACES: {"state": state}}));
        assert_eq!(embed_places_at(t.path()), places, "{state}");
    }
    assert_eq!(embed_places_at(Path::new("/no/such/tree")), 1);
    for (word, base) in [
        ("staged-to-develop", ReviewTier::StagedToDevelop),
        ("develop-to-main", ReviewTier::DevelopToMain),
        ("builder", ReviewTier::Builder),
    ] {
        let (_t, common) = recorded("knobs-base", &json!({REVIEW_TIER: {"state": word}}));
        assert_eq!(review_tier(&common), Ok(base));
    }
}

// What it would catch: a list's own knob read as the built-in one, or a built-in one lost where the list lacks it.
// Asserts SETTING_CHANGED_WITHOUT_TASK.row_not_a_constant.
#[test]
fn a_knob_of_the_tree_s_list_alone_is_read_and_a_built_in_one_the_list_lacks() {
    let t = repo("knobs-listed");
    let list = json!({"later-knob": {"takes": ["low", "high"], "default": "low", "sets": "a later thing"}});
    listed(&t, &list.to_string());
    assert_eq!(value(t.path(), "later-knob"), Ok("low".to_owned()));
    assert_eq!(
        value(t.path(), REVIEW_TIER),
        Ok("develop-to-main".to_owned())
    );
    let knobs = Knobs::of(t.path()).unwrap();
    assert!(knobs.has("later-knob") && knobs.has(REVIEW_TIER) && !knobs.has("scope"));
    assert_eq!(knobs.knob("later-knob").unwrap().sets, "a later thing");
}

// Would catch a brief's most jobs or the context cap still read from its constant, or a default moved in one place alone.
// Asserts SETTING_CHANGED_WITHOUT_TASK.read_from_the_record.
#[test]
fn a_set_count_is_what_the_next_brief_and_the_next_call_read() {
    use super::{context_cap_at, docs_apart_at, jobs_max_at, number};
    use super::{BRIEF_JOBS, BUILDER_CONTEXT_CAP, DOCS_APART_MIN};
    let (jobs, cap) = (crate::builder_brief::JOBS_MAX, crate::context::CAP_TOKENS);
    assert_eq!(built_in(BRIEF_JOBS).default, jobs.to_string());
    assert_eq!(built_in(BUILDER_CONTEXT_CAP).default, cap.to_string());
    assert_eq!(built_in(DOCS_APART_MIN).default, "10");
    let read = |at: &Path| (jobs_max_at(at), context_cap_at(at), docs_apart_at(at));
    assert_eq!(read(Path::new("/no/such/tree")), (jobs, cap, 10));
    let state = |v: &str| json!({"state": v});
    let set = json!({BRIEF_JOBS: state("5"), BUILDER_CONTEXT_CAP: state("400000"), DOCS_APART_MIN: state("25")});
    let (t, common) = recorded("knobs-counts", &set);
    // another tree of the repository reads the coordinator's record
    assert_eq!(read(&t.checkout), (5, 400_000, 25));
    write(t.path(), "{");
    assert_eq!(read(t.path()), (jobs, cap, 10));
    // a number may have a point, and is never under 0 nor without end
    let row = r#"{"x": {"takes": "number", "default": "2"}}"#;
    listed(&t, row);
    write(t.path(), &json!({"x": state("2.5")}).to_string());
    assert!((number(&common, "x", 1.0) - 2.5).abs() < 1e-9);
    write(t.path(), &json!({"x": state("-1")}).to_string());
    assert!((number(&common, "x", 1.0) - 1.0).abs() < 1e-9);
    let x = super::knob(t.path(), "x").unwrap();
    assert_eq!(["0", "3", "0.5"].map(|v| x.takes(v)), [const { Ok(()) }; 3]);
    let no = "x takes a number, 0 or more (2.5), not \"inf\"";
    assert_eq!(x.takes("inf"), Err(no.to_owned()));
}

// Every fault in the places of the tree `tree`: a row with none, a row whose sheet is not there, a sheet whose row does not say so, and
// one of the two other settings records with no line of its own in the folder's index.
fn misplaced(tree: &Path) -> Vec<String> {
    let knobs = Knobs::of(tree).unwrap();
    let mut out = Vec::new();
    let mut named = vec!["general".to_owned(), "CLAUDE".to_owned()];
    for name in knobs.names() {
        let k = knobs.knob(name).unwrap();
        let page = tree.join(SHEETS).join(format!("{name}.md")).exists();
        // a setting of a project's own, which this tree's list leaves to it
        if its(&name) && k.sets.is_empty() {
            continue;
        }
        match k.place {
            None => out.push(format!("{name}: {}", k.placed())),
            Some(Place::Sheet(shared)) => {
                if !tree.join(SHEETS).join(format!("{shared}.md")).exists() {
                    out.push(format!("{name}: {SHEETS}/{shared}.md is missing"));
                }
                named.push(shared);
            }
            Some(Place::General | Place::Never(_)) if page => {
                out.push(format!("{name}: has a sheet, so its place is sheet"));
            }
            Some(_) => {}
        }
    }
    for page in std::fs::read_dir(tree.join(SHEETS)).into_iter().flatten() {
        let stem = page
            .unwrap()
            .path()
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        if !named.contains(&stem) && !knobs.has(&stem) {
            out.push(format!("{SHEETS}/{stem}.md: no setting names it"));
        }
    }
    let index = std::fs::read_to_string(tree.join(".settings/CLAUDE.md")).unwrap_or_default();
    for record in ["step-back.toml", "builder-policy.toml"] {
        let entry = index
            .split("\n- ")
            .find(|e| e.starts_with(&format!("`{record}`")));
        if !entry.is_some_and(|e| e.contains("Its place - never moved: ")) {
            out.push(format!("{record}: .settings/CLAUDE.md gives it no place"));
        }
    }
    out
}

// What it would catch: a setting added with no word on how a value of it is judged, and a sheet or a row left behind by the other.
// Asserts SETTING_CHANGED_WITHOUT_TASK.placed_when_added.
#[test]
fn every_setting_has_its_place_and_every_sheet_its_setting() {
    let tree = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
    assert_eq!(misplaced(&tree), Vec::<String>::new());
    assert!(tree.join(SHEETS).join("general.md").exists());
}

// What it would catch: a check of the places that passes a row with none, an empty reason or a misspelled word.
// Asserts SETTING_CHANGED_WITHOUT_TASK.placed_when_added.
#[test]
fn a_setting_with_no_place_or_a_wrong_one_is_named_and_a_placed_one_passes() {
    let t = repo("knobs-placed");
    let built: Value = serde_json::from_str(BUILT_IN).unwrap();
    let judge = |places: &[(&str, Value)]| {
        let mut list = built.clone();
        for (_, row) in list.as_object_mut().unwrap() {
            row["place"] = json!("general");
        }
        for (name, place) in places {
            list[*name] = json!({"takes": "whole", "default": "0", "sets": "x", "place": place});
        }
        listed(&t, &list.to_string());
        misplaced(t.path())
    };
    let settings = t.path().join(".settings");
    assert_eq!(
        judge(&[]),
        ["step-back.toml", "builder-policy.toml"]
            .map(|r| format!("{r}: .settings/CLAUDE.md gives it no place"))
    );
    let index = "# x\n\n- `builder-policy.toml` - a\n  Its place - never moved: b\n- `step-back.toml` - c\n  Its place - never moved: d\n";
    std::fs::write(settings.join("CLAUDE.md"), index).unwrap();
    let never = json!("never moved: nobody asked");
    assert!(judge(&[("a", json!("general")), ("b", never.clone())]).is_empty());
    for bad in [
        Value::Null,
        json!("never moved: "),
        json!("Sheet"),
        json!("sheet: "),
        json!("sheet: ../a"),
    ] {
        assert_eq!(
            judge(&[("a", bad)]),
            ["a: NO PLACE: give its row of .settings/knobs.json a place - sheet, sheet: <page>, general or never moved: <why>"]
        );
    }
    assert_eq!(
        judge(&[("a", json!("sheet"))]),
        ["a: .settings/sheets/a.md is missing"]
    );
    std::fs::create_dir_all(settings.join("sheets")).unwrap();
    std::fs::write(settings.join("sheets/a.md"), "").unwrap();
    assert!(judge(&[("a", json!("sheet"))]).is_empty());
    assert_eq!(
        judge(&[("a", never)]),
        ["a: has a sheet, so its place is sheet"]
    );
    // a sheet that two share: both name its page, which is missing for each, and is nobody's once neither does
    let shared = json!("sheet: both");
    let two = [("a", json!("sheet")), ("b", shared.clone()), ("c", shared)];
    assert_eq!(
        judge(&two),
        ["b", "c"].map(|k| format!("{k}: .settings/sheets/both.md is missing"))
    );
    std::fs::write(settings.join("sheets/both.md"), "").unwrap();
    assert!(judge(&two).is_empty());
    assert_eq!(
        judge(&two[..1]),
        [".settings/sheets/both.md: no setting names it"]
    );
}

// What it would catch: a refusal of a switch's value that names the command of the tiers, which does not set it.
#[test]
fn a_refused_value_names_the_command_that_sets_the_setting() {
    let (t, _common) = recorded("knobs-set-by", &json!({"claims": {"state": "soon"}}));
    let row =
        json!({"takes": ["report", "clean"], "default": "report", "set-by": "make claims-clean"});
    listed(&t, &json!({"claims": row}).to_string());
    let err = value(t.path(), "claims").unwrap_err();
    assert!(err.ends_with(" - make claims-clean"), "{err}");
}

// Would catch: the share set to name the coordinator's or a queue's tree, a runner's refused, or the drive's folder given as a relative path.
// Asserts BUILD_CACHE_OUTLIVES_CONTAINER.outside_by_setting.
#[test]
fn the_builds_outside_take_builder_trees_or_none_and_an_absolute_folder() {
    let rows = tracked();
    let list = super::Knobs(std::sync::Arc::new(rows.as_object().unwrap().clone()));
    let trees = list.knob("builds-outside").unwrap();
    for good in ["none", "b1", "b1 b2 b12", "b1 land check check-develop"] {
        assert_eq!(trees.takes(good), Ok(()), "{good}");
    }
    for bad in ["", "b1 coordinator", "review", "b1,b2", "b1  b2"] {
        let held = trees
            .takes(bad)
            .unwrap_err()
            .contains("never the coordinator's");
        assert!(held, "{bad}");
    }
    let at = list.knob("builds-outside-at").unwrap();
    assert_eq!(at.takes("/ext/builds"), Ok(()));
    for bad in ["", "/", "ext/builds"] {
        let held_2 = at.takes(bad).unwrap_err().contains("absolute path");
        assert!(held_2, "{bad}");
    }
}
