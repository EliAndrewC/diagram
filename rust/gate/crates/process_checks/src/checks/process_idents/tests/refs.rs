// An ident's references, a generated `refs.json`: `check process-idents --refs <IDENT>`, `make process-refs IDENT=`, writes each
// citation of it, each file outside its directory and `specs/` naming it, and each path and feature and task id its own files name into
// `docs/process/<IDENT>/refs.json`, a second run writing the same bytes; the check assembles it afresh and refuses a new-layout
// ident whose file is missing or stale.

use serde_json::json;

use super::super::refs::MARKED;
use super::super::DIR;
use super::layouts::{new_ident, NEW_SUMMARY};
use super::{cite, ident, refused, run, GOOD};
use crate::checks::tests::{commit, git, held as repo, put};

const GUARD: &str = "rust/guard/src/guards/some_hooks.rs";

fn porcelain(root: &std::path::Path) -> String {
    git(root, &["status", "--porcelain"])
}

fn stored(root: &std::path::Path, name: &str) -> String {
    std::fs::read_to_string(root.join(format!("{DIR}/{name}/refs.json"))).unwrap()
}

#[test]
fn the_references_are_its_citers_its_namers_and_what_its_own_files_name() {
    let root = repo("pi-refs");
    new_ident(&root, "NEW_RULE");
    ident(&root, "OTHER_RULE", GOOD);
    put(
        &root,
        &format!("{DIR}/OTHER_RULE/decision.md"),
        "Writes are held by NEW_RULE.\nNot NEW_RULE_TWO.\n",
    );
    put(&root, "docs/unrelated.md", "names NEW_RULE_TWO, not it\n");
    put(
        &root,
        GUARD,
        &format!("fn a() {{}}\n{}", cite("//", "NEW_RULE")),
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        &format!("Built in 461 T129, widened by 461 T148, T255 and 464 T84.\nSee `{DIR}/OTHER_RULE/decision.md`, the guard ({GUARD}:NAME), rust/guard/ and rust/gate/gone.rs.\nIts tool, measurements/tool.py, its own {DIR}/NEW_RULE/ and {DIR}/NEW_RULE/why.md, and 461 T148 again.\n"),
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/tool.py"),
        "# 12345 T1 is no id here: five digits\n",
    );
    put(&root, ".gitignore", "ignored.md\n");
    commit(&root);
    // an untracked file is read as the citations' reader reads one, so committing it changes nothing; an ignored one is not
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/untracked.md"),
        "477 T9\n",
    );
    put(&root, "docs/also.md", "Untracked, it names NEW_RULE.\n");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/measurements/ignored.md"),
        "478 T1\n",
    );
    put(&root, "ignored.md", "NEW_RULE\n");
    let out = run(&root, &["--refs", "NEW_RULE"]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    assert_eq!(
        out.stdout,
        format!("check-process-idents: wrote {DIR}/NEW_RULE/refs.json - 1 citation(s), 3 file(s) naming it outside {DIR}/NEW_RULE/, 8 reference(s) in its own files, 0 rule reference(s) outside it\n")
    );
    assert!(out.stderr.is_empty(), "{}", out.stderr);
    let why = format!("{DIR}/NEW_RULE/why.md");
    let name = |file: &str, n: &str| json!({"file": file, "name": n});
    let expected = json!({
        "derived_unchecked": MARKED,
        "citations": [{"file": GUARD, "citation": format!("// {}: NEW_RULE", "PROCESS")}],
        "named_by": ["docs/also.md", format!("{DIR}/OTHER_RULE/decision.md"), GUARD],
        "names": [
            name(&format!("{DIR}/NEW_RULE/history.md"), "483 T06"),
            name(&format!("{DIR}/NEW_RULE/measurements/untracked.md"), "477 T9"),
            name(&why, &format!("{DIR}/OTHER_RULE/decision.md")),
            name(&why, "rust/guard"),
            name(&why, GUARD),
            name(&why, "461 T129"),
            name(&why, "461 T148"),
            name(&why, "464 T84"),
        ],
        "rules": [],
    });
    let text = stored(&root, "NEW_RULE");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&text).unwrap(),
        expected
    );
    assert!(text.ends_with("}\n"), "{text}");
    // a second run writes the same bytes and says so; committing the untracked files changes nothing
    let before = porcelain(&root);
    let again = run(&root, &["--refs", "NEW_RULE"]);
    assert_eq!(
        again.stdout,
        format!("check-process-idents: {DIR}/NEW_RULE/refs.json unchanged - 1 citation(s), 3 file(s) naming it outside {DIR}/NEW_RULE/, 8 reference(s) in its own files, 0 rule reference(s) outside it\n")
    );
    assert_eq!(stored(&root, "NEW_RULE"), text);
    assert_eq!(porcelain(&root), before);
    commit(&root);
    // refs.json fresh; its why.md naming task ids is the format's refusal alone (`why_no_ids`)
    let out = run(&root, &[]);
    let refusals: Vec<&str> = out
        .stderr
        .lines()
        .filter(|l| !l.contains("problem(s)"))
        .collect();
    assert_eq!(refusals.len(), 2, "{}", out.stderr);
    assert!(
        refusals.iter().all(|l| l.contains("`why_no_ids`")),
        "{}",
        out.stderr
    );
}

#[test]
fn an_ident_referenced_by_nothing_writes_empty_lists() {
    let root = repo("pi-refs-none");
    new_ident(&root, "LONE_RULE");
    put(
        &root,
        &format!("{DIR}/LONE_RULE/history.md"),
        "## A choice\n",
    );
    let out = run(&root, &["--refs", "LONE_RULE"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(
        stored(&root, "LONE_RULE"),
        format!("{{\n  \"derived_unchecked\": \"{MARKED}\",\n  \"citations\": [],\n  \"named_by\": [],\n  \"names\": [],\n  \"rules\": []\n}}\n")
    );
}

#[test]
fn the_check_refuses_a_new_layout_ident_whose_refs_json_is_missing_or_stale() {
    let root = repo("pi-refs-stale");
    new_ident(&root, "NEW_RULE");
    assert_eq!(run(&root, &[]).code, 0);
    let file = root.join(format!("{DIR}/NEW_RULE/refs.json"));
    let fresh = std::fs::read_to_string(&file).unwrap();
    std::fs::remove_file(&file).unwrap();
    let out = run(&root, &[]);
    refused(&out, &format!("{DIR}/NEW_RULE/ has no refs.json - write it with make process-refs IDENT=NEW_RULE: generated from the files, never by hand (483 plan D10)"));
    assert!(out.stderr.contains("1 problem(s)"), "{}", out.stderr);
    // edited by hand
    std::fs::write(&file, fresh.replace("483 T06", "483 T07")).unwrap();
    refused(&run(&root, &[]), &format!("{DIR}/NEW_RULE/refs.json is stale, its names differing from what the files say now - rewrite it with make process-refs IDENT=NEW_RULE, never by hand (483 plan D10)"));
    // the same lists, laid out otherwise
    let compact: serde_json::Value = serde_json::from_str(&fresh).unwrap();
    std::fs::write(&file, compact.to_string()).unwrap();
    refused(
        &run(&root, &[]),
        &format!("{DIR}/NEW_RULE/refs.json is stale, its text differing"),
    );
    std::fs::write(&file, "not json").unwrap();
    refused(
        &run(&root, &[]),
        &format!(
            "{DIR}/NEW_RULE/refs.json is stale, its citations, named_by, names and rules differing from what the files say now"
        ),
    );
    // its own file newly naming an id
    std::fs::write(&file, &fresh).unwrap();
    // history.md, the one own file that names ids (why.md's are refused: `why_no_ids`)
    let history = format!("{DIR}/NEW_RULE/history.md");
    let entry = std::fs::read_to_string(root.join(&history)).unwrap();
    put(&root, &history, &entry.replace("483 T06", "461 T1"));
    refused(
        &run(&root, &[]),
        "refs.json is stale, its names differing from",
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    assert_eq!(run(&root, &[]).code, 0);
    // a refs.json that cannot be written is said so
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();
    let blocked = run(&root, &["--refs", "NEW_RULE"]);
    assert_eq!(blocked.code, 1);
    assert!(
        blocked.stderr.starts_with(&format!(
            "check-process-idents: {DIR}/NEW_RULE/refs.json could not be written: "
        )),
        "{}",
        blocked.stderr
    );
}

// One derived list's case: `NEW_RULE` with a card naming the rule `carries`, its refs.json written; then `elsewhere`, a file
// outside its directory changed so `list` moves at the tree, passes, as does `list` edited alone; `list` left out is refused by
// name, as is the stored list `names` differing beside the edit, naming `names` alone, and the file's mark edited.
fn only_a_derived_list_differing_passes(slug: &str, list: &str, elsewhere: (&str, &str)) {
    let root = repo(slug);
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        &format!("{NEW_SUMMARY}\n\n**The rule.** Held.\n\n- `carries`: a carry.\n"),
    );
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let file = root.join(format!("{DIR}/NEW_RULE/refs.json"));
    let fresh = std::fs::read_to_string(&file).unwrap();
    // a file elsewhere changed, the stored list now short of it
    put(&root, elsewhere.0, elsewhere.1);
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{list}: {}", out.stderr);
    let moved: serde_json::Value =
        serde_json::from_str(&run_refs_text(&root, &file, &fresh)).unwrap();
    let was: serde_json::Value = serde_json::from_str(&fresh).unwrap();
    assert_ne!(moved[list], was[list], "{list} never moved");
    // the list edited alone passes; left out, or the mark edited, it is refused
    let write = |v: &serde_json::Value| {
        std::fs::write(&file, serde_json::to_string_pretty(v).unwrap() + "\n").unwrap();
    };
    let mut edited = was.clone();
    edited[list] = json!([{"file": "docs/gone.md", "rule": "gone"}]);
    write(&edited);
    assert_eq!(run(&root, &[]).code, 0, "{list} edited");
    let mut gone = edited.clone();
    gone.as_object_mut().unwrap().shift_remove(list);
    write(&gone);
    refused(
        &run(&root, &[]),
        &format!(
            "{DIR}/NEW_RULE/refs.json is stale, its {list} differing from what the files say now"
        ),
    );
    let mut unmarked = edited.clone();
    unmarked["derived_unchecked"] = json!("checked");
    write(&unmarked);
    refused(
        &run(&root, &[]),
        &format!("{DIR}/NEW_RULE/refs.json is stale, its text differing"),
    );
    // the stored list differing beside it is refused by name, the derived one never named
    edited["names"] = json!([]);
    std::fs::write(&file, serde_json::to_string_pretty(&edited).unwrap() + "\n").unwrap();
    refused(
        &run(&root, &[]),
        &format!(
            "{DIR}/NEW_RULE/refs.json is stale, its names differing from what the files say now"
        ),
    );
}

// The tree's refs.json as `make process-refs` writes it now, `fresh` put back after.
fn run_refs_text(root: &std::path::Path, file: &std::path::Path, fresh: &str) -> String {
    assert_eq!(run(root, &["--refs", "NEW_RULE"]).code, 0);
    let now = std::fs::read_to_string(file).unwrap();
    std::fs::write(file, fresh).unwrap();
    now
}

// `named_by` is derived from the whole tree, so any change of a batch touching a file naming the ident moves it at the batch's
// combined tree: never compared, or one builder's hand-in would be refused for another's change.
#[test]
fn a_refs_json_differing_only_in_named_by_passes_and_one_differing_in_names_is_refused() {
    only_a_derived_list_differing_passes(
        "pi-refs-named-by",
        "named_by",
        ("docs/new.md", "NEW_RULE\n"),
    );
}

// `citations` is read from the citing files outside the ident's directory, as derived as `named_by`, so it is never compared.
#[test]
fn a_refs_json_differing_only_in_citations_passes_and_one_differing_in_names_is_refused() {
    only_a_derived_list_differing_passes(
        "pi-refs-citations",
        "citations",
        (GUARD, &cite("//", "NEW_RULE")),
    );
}

// `rules` is every `<IDENT>.<rule>` outside the ident's directory, so it too is derived and never compared: a batch would be refused
// as stale for a reference another of its tasks wrote.
#[test]
fn a_refs_json_differing_only_in_rules_passes_and_one_differing_in_names_is_refused() {
    only_a_derived_list_differing_passes(
        "pi-refs-rules",
        "rules",
        ("docs/elsewhere.md", "Held by `NEW_RULE.carries`.\n"),
    );
}

#[test]
fn an_old_layout_ident_takes_no_refs_json() {
    let root = repo("pi-refs-old");
    ident(&root, "OLD_RULE", GOOD);
    let out = run(&root, &["--refs", "OLD_RULE"]);
    assert_eq!(out.code, 2);
    assert_eq!(out.stderr, format!("check-process-idents: OLD_RULE is of the old layout - refs.json is written for a new-layout ident alone until the rollout (483 plan D10, spec FR-001)\n"));
    assert!(!root.join(format!("{DIR}/OLD_RULE/refs.json")).exists());
    assert_eq!(run(&root, &[]).code, 0);
    put(&root, &format!("{DIR}/OLD_RULE/refs.json"), "{}\n");
    refused(
        &run(&root, &[]),
        &format!("{DIR}/OLD_RULE/refs.json is not one of an ident's files"),
    );
}

#[test]
fn an_ident_with_no_directory_or_no_ident_exits_2() {
    let root = repo("pi-refs-args");
    let missing = run(&root, &["--refs", "MISSING_RULE"]);
    assert_eq!(missing.code, 2);
    assert_eq!(missing.stderr, format!("check-process-idents: MISSING_RULE has no directory {DIR}/MISSING_RULE/ - name an ident that stands (ls {DIR}/)\n"));
    let bad = run(&root, &["--refs", "../x"]);
    assert_eq!(bad.code, 2);
    assert!(
        bad.stderr.contains("../x has no directory"),
        "{}",
        bad.stderr
    );
    assert_eq!(run(&root, &["--refs"]).code, 2);
    assert_eq!(run(&root, &["--refs", "--view"]).code, 2);
    assert_eq!(run(&root, &["--refs", "A_RULE", "root", "extra"]).code, 2);
}

// A file of its own that is no text (a measurement's binary) names nothing, and the rest are read past it.
#[test]
fn a_file_of_its_own_that_is_no_text_names_nothing() {
    let root = repo("pi-refs-binary");
    new_ident(&root, "NEW_RULE");
    let at = root.join(format!("{DIR}/NEW_RULE/measurements"));
    std::fs::create_dir_all(&at).unwrap();
    std::fs::write(at.join("run.bin"), [0xff, 0xfe, 0x00, 0x34]).unwrap();
    let out = run(&root, &["--refs", "NEW_RULE"]);
    assert_eq!(out.code, 0, "{}{}", out.stdout, out.stderr);
    let names = serde_json::from_str::<serde_json::Value>(&stored(&root, "NEW_RULE")).unwrap()
        ["names"]
        .clone();
    assert_eq!(
        names,
        json!([{"file": format!("{DIR}/NEW_RULE/history.md"), "name": "483 T06"}])
    );
}

// A file under `specs/` naming an ident or citing a rule of it adds nothing to its refs.json, and a
// rule it names that the card lacks is no refusal; a path under `specs/` the ident's own file names stays in `names`.
// Asserts DECISION_FILES_HELD_TO_FORMAT.specs_left_out.
#[test]
fn a_spec_file_s_references_are_left_out_and_a_decision_s_own_to_one_stays() {
    let root = repo("pi-refs-specs");
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        &format!("{DIR}/NEW_RULE/CLAUDE.md"),
        &format!("{NEW_SUMMARY}\n\n**The rule.** Held.\n\n- `carries`: a carry.\n"),
    );
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        "His words: specs/open/features/495-x/request.md.\n",
    );
    put(
        &root,
        "specs/open/features/495-x/request.md",
        "NEW_RULE, he said.\n",
    );
    put(
        &root,
        "specs/open/features/495-x/tasks.md",
        "Held by `NEW_RULE.carries` and `NEW_RULE.no_such`.\n",
    );
    std::fs::write(
        root.join("specs/open/features/495-x/run.bin"),
        b"\0 NEW_RULE \0",
    )
    .unwrap();
    // `specs` at the tree's top alone: another directory of the name is read
    put(&root, "docs/specs/a.md", "Held by `NEW_RULE.carries`.\n");
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let refs: serde_json::Value = serde_json::from_str(&stored(&root, "NEW_RULE")).unwrap();
    assert_eq!(refs["named_by"], json!(["docs/specs/a.md"]));
    assert_eq!(
        refs["rules"],
        json!([{"file": "docs/specs/a.md", "rule": "NEW_RULE.carries"}])
    );
    assert_eq!(refs["citations"], json!([]));
    let own = json!({"file": format!("{DIR}/NEW_RULE/why.md"), "name": "specs/open/features/495-x/request.md"});
    assert!(refs["names"].as_array().unwrap().contains(&own), "{refs}");
    let out = run(&root, &[]);
    assert_eq!(out.code, 0, "{}", out.stderr);
}

// A folder moved behind a link is listed by git under its new name alone. A file of it, or a folder in it, that an ident's own words
// name by either name stays in `names`, as it is written there; one that does not stand is in neither.
#[test]
fn a_path_named_by_its_folder_s_old_name_is_listed_past_the_link() {
    let root = repo("pi-refs-linked");
    new_ident(&root, "NEW_RULE");
    put(&root, ".settings/sheets/general.md", "a sheet\n");
    put(&root, "map-data/pool.json", "{}\n");
    std::fs::create_dir_all(root.join("l7r")).unwrap();
    std::os::unix::fs::symlink("../.settings", root.join("docs/settings")).unwrap();
    std::os::unix::fs::symlink("../map-data", root.join("l7r/diagram")).unwrap();
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        "Read from docs/settings/sheets/general.md, `docs/settings/sheets/`, .settings/sheets/general.md and l7r/diagram/pool.json; never docs/settings/gone.json, .settings/gone.json or docs/settings-old/sheets.\n",
    );
    commit(&root);
    assert_eq!(run(&root, &["--refs", "NEW_RULE"]).code, 0);
    let refs: serde_json::Value = serde_json::from_str(&stored(&root, "NEW_RULE")).unwrap();
    let why = format!("{DIR}/NEW_RULE/why.md");
    let named: Vec<&str> = refs["names"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["file"] == why.as_str())
        .map(|n| n["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        named,
        [
            ".settings/sheets/general.md",
            "docs/settings/sheets",
            "docs/settings/sheets/general.md",
            "l7r/diagram/pool.json",
        ]
    );
}
