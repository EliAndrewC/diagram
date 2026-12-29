// The references regenerated at landing, only where a change moved them: the changed paths tell which new-layout idents'
// `refs.json` to write again - a file under its directory, a file its stored lists name, a file that names it now, a path its own
// files name - and only those are written, from one scan of the tree for them.

use super::super::{refresh_work, refs_reached, refs_stand, regenerate_refs, ASKED, DIR};
use super::layouts::new_ident;
use super::{ident, GOOD};
use crate::checks::tests::{based, commit, git, held as repo, put};
use karo_gate_core::ci::fixtures::task_files;

fn refs(root: &std::path::Path, name: &str) -> String {
    std::fs::read_to_string(root.join(format!("{DIR}/{name}/refs.json"))).unwrap()
}

fn changed(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| (*p).to_owned()).collect()
}

fn path(name: &str) -> String {
    format!("{DIR}/{name}/refs.json")
}

// The tree-wide greps the calls in `f` asked.
fn greps(f: impl FnOnce()) -> usize {
    ASKED.with(|a| a.borrow_mut().clear());
    f();
    ASKED.with(|a| a.borrow().iter().filter(|w| **w == "grep").count())
}

// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn a_file_that_begins_or_stops_naming_an_ident_writes_its_refs_and_no_other_s() {
    let root = repo("pi-refresh-named");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "SECOND_RULE");
    commit(&root);
    let second = refs(&root, "SECOND_RULE");
    // a file that begins to name NEW_RULE, and one naming SECOND_RULE the change does not hold: only NEW_RULE is written
    put(&root, "docs/a.md", "held by NEW_RULE.\n");
    put(&root, "docs/b.md", "and SECOND_RULE.\n");
    let written = refresh_work(&root, &changed(&["docs/a.md"])).unwrap();
    assert_eq!(written, vec![path("NEW_RULE")]);
    assert!(refs(&root, "NEW_RULE").contains("\"docs/a.md\""));
    assert_eq!(refs(&root, "SECOND_RULE"), second);
    // the same change again writes nothing: the file is current
    assert!(refresh_work(&root, &changed(&["docs/a.md"]))
        .unwrap()
        .is_empty());
    // a file that stops naming it - deleted - is found from the stored list, the file read no more
    std::fs::remove_file(root.join("docs/a.md")).unwrap();
    let written = refresh_work(&root, &changed(&["docs/a.md"])).unwrap();
    assert_eq!(written, vec![path("NEW_RULE")]);
    assert!(!refs(&root, "NEW_RULE").contains("\"docs/a.md\""));
}

// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn its_own_files_and_a_path_they_name_touch_an_ident() {
    let root = repo("pi-refresh-own");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "SECOND_RULE");
    // NEW_RULE's why.md names a path that does not stand yet
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        "Its tool is rust/gate/tool.rs.\n",
    );
    regenerate_refs(&root, &["NEW_RULE"]).unwrap();
    commit(&root);
    let before = refs(&root, "NEW_RULE");
    // the path added: NEW_RULE's `names` gains it, though no changed file names the ident
    put(&root, "rust/gate/tool.rs", "fn tool() {}\n");
    commit(&root);
    let written = refresh_work(&root, &changed(&["rust/gate/tool.rs"])).unwrap();
    assert_eq!(written, vec![path("NEW_RULE")]);
    assert!(refs(&root, "NEW_RULE").contains("rust/gate/tool.rs"));
    assert_ne!(refs(&root, "NEW_RULE"), before);
    // a change in SECOND_RULE's own directory touches it alone
    put(
        &root,
        &format!("{DIR}/SECOND_RULE/why.md"),
        "Built in 461 T129.\n",
    );
    commit(&root);
    let written = refresh_work(&root, &changed(&[&format!("{DIR}/SECOND_RULE/why.md")])).unwrap();
    assert_eq!(written, vec![path("SECOND_RULE")]);
    assert!(refs(&root, "SECOND_RULE").contains("461 T129"));
}

// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn nothing_touched_asks_no_grep_and_an_old_layout_ident_is_never_written() {
    let root = repo("pi-refresh-none");
    new_ident(&root, "NEW_RULE");
    ident(&root, "OLD_RULE", GOOD);
    put(&root, "docs/c.md", "names OLD_RULE alone.\n");
    commit(&root);
    let mut written = None;
    let asked = greps(|| {
        written = Some(refresh_work(&root, &changed(&["docs/c.md"])).unwrap());
    });
    assert_eq!(written, Some(Vec::new()));
    assert_eq!(asked, 0, "no ident touched, so the tree is not read");
    assert!(!root.join(format!("{DIR}/OLD_RULE/refs.json")).exists());
    // an old-layout ident named to the regeneration is passed over, as is one with no directory
    assert!(regenerate_refs(&root, &["OLD_RULE", "GONE_RULE"])
        .unwrap()
        .is_empty());
    // several touched idents are read by one grep
    put(&root, "docs/d.md", "NEW_RULE\n");
    new_ident(&root, "SECOND_RULE");
    put(&root, "docs/e.md", "SECOND_RULE\n");
    commit(&root);
    let asked = greps(|| {
        written = Some(refresh_work(&root, &changed(&["docs/d.md", "docs/e.md"])).unwrap());
    });
    assert_eq!(written, Some(vec![path("NEW_RULE"), path("SECOND_RULE")]));
    assert_eq!(asked, 1);
}

// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn a_refs_json_that_cannot_be_written_is_said() {
    let root = repo("pi-refresh-unwritable");
    new_ident(&root, "NEW_RULE");
    let at = root.join(path("NEW_RULE"));
    std::fs::remove_file(&at).unwrap();
    std::fs::create_dir(&at).unwrap();
    let said = regenerate_refs(&root, &["NEW_RULE"]).unwrap_err();
    let want = format!("{} could not be written: ", path("NEW_RULE"));
    assert!(said.starts_with(&want), "{said}");
}

// A file a stored citation or rule reference lists touches its ident when changed, gone or not: here a citer deleted.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn a_file_a_stored_citation_lists_touches_its_ident() {
    let root = repo("pi-refresh-cited");
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        &path("NEW_RULE"),
        "{\"citations\": [{\"file\": \"rust/gone.rs\"}], \"rules\": [{}]}\n",
    );
    commit(&root);
    let written = refresh_work(&root, &changed(&["rust/gone.rs"])).unwrap();
    assert_eq!(written, vec![path("NEW_RULE")]);
    assert!(!refs(&root, "NEW_RULE").contains("rust/gone.rs"));
}

// Three idents, SECOND_RULE's and THIRD_RULE's history naming NEW_RULE, their two lists current and NEW_RULE's `refs.json` not
// written yet, as a conversion leaves it.
fn a_new_list_naming_two(tag: &str) -> karo_os::tempdir::TempDir {
    let root = repo(tag);
    for name in ["NEW_RULE", "SECOND_RULE", "THIRD_RULE", "FAR_RULE"] {
        new_ident(&root, name);
    }
    std::fs::remove_file(root.join(path("NEW_RULE"))).unwrap();
    for name in ["SECOND_RULE", "THIRD_RULE"] {
        put(
            &root,
            &format!("{DIR}/{name}/history.md"),
            "## It follows NEW_RULE\n",
        );
    }
    regenerate_refs(&root, &["SECOND_RULE", "THIRD_RULE"]).unwrap();
    commit(&root);
    root
}

// Each of the two lists holds NEW_RULE's, and none moves when written once more.
fn settled(root: &std::path::Path) {
    let new = format!("\"{}\"", path("NEW_RULE"));
    for name in ["SECOND_RULE", "THIRD_RULE"] {
        assert!(refs(root, name).contains(&new), "{name}");
    }
    let all = ["FAR_RULE", "NEW_RULE", "SECOND_RULE", "THIRD_RULE"];
    assert_eq!(regenerate_refs(root, &all), Ok(Vec::new()));
}

// A new ident's `refs.json` names two others, whose lists were written before that file stood, so each is one line short until
// written again. The lists it names are written again until none moves, by one grep.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn the_lists_a_new_refs_json_names_are_written_again_until_none_moves() {
    let root = a_new_list_naming_two("pi-refresh-settled");
    let of_new = changed(&[&format!("{DIR}/NEW_RULE/why.md")]);
    let mut done = None;
    let asked = greps(|| done = Some(refresh_work(&root, &of_new).unwrap()));
    let want = ["NEW_RULE", "SECOND_RULE", "THIRD_RULE"].map(path).to_vec();
    assert_eq!(done, Some(want));
    assert_eq!(asked, 1);
    settled(&root);
}

// `make process-refs IDENT=` settles the lists it names too, saying each other list it wrote.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn make_process_refs_writes_the_lists_its_ident_s_names_too() {
    let root = a_new_list_naming_two("pi-refs-settled");
    let out = super::run(&root, &["--refs", "NEW_RULE"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    let also = format!(
        "check-process-idents: wrote {} too, which its references moved - commit them with it\n",
        ["SECOND_RULE", "THIRD_RULE"].map(path).join(", ")
    );
    assert!(out.stdout.ends_with(&also), "{}", out.stdout);
    settled(&root);
    // a second run moves nothing
    let again = super::run(&root, &["--refs", "NEW_RULE"]);
    assert!(again.stdout.contains("unchanged"), "{}", again.stdout);
    assert_eq!(again.stdout.lines().count(), 1, "{}", again.stdout);
}

// Two lists out of step settle, never trading places: one naming the other, which does not name it.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn two_lists_out_of_step_with_each_other_settle() {
    let root = repo("pi-refresh-trading");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "SECOND_RULE");
    let body = format!("{{\"named_by\": [\"{}\"]}}\n", path("SECOND_RULE"));
    put(&root, &path("NEW_RULE"), &body);
    commit(&root);
    let both = changed(&[&path("NEW_RULE"), &path("SECOND_RULE")]);
    assert!(!refresh_work(&root, &both).unwrap().is_empty());
    assert_eq!(
        regenerate_refs(&root, &["NEW_RULE", "SECOND_RULE"]),
        Ok(Vec::new())
    );
}

// A change under `specs/` alone that names an ident touches none, so no tree is read; a path there an ident's own files
// name, added, still moves its `names`.
// Asserts DECISION_FILES_HELD_TO_FORMAT.specs_left_out.
#[test]
fn a_change_under_specs_touches_an_ident_only_by_a_path_its_own_files_name() {
    let root = repo("pi-refresh-specs");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "SECOND_RULE");
    put(
        &root,
        &format!("{DIR}/SECOND_RULE/why.md"),
        "His words: specs/open/features/495-x/request.md.\n",
    );
    regenerate_refs(&root, &["SECOND_RULE"]).unwrap();
    task_files(&root.join("specs/open/features/495-x"), "under NEW_RULE\n");
    commit(&root);
    let mut written = None;
    let asked = greps(|| {
        let change = changed(&["specs/open/features/495-x/tasks.md"]);
        written = Some(refresh_work(&root, &change).unwrap());
    });
    assert_eq!(written, Some(Vec::new()));
    assert_eq!(asked, 0, "no ident touched, so the tree is not read");
    put(&root, "specs/open/features/495-x/request.md", "his words\n");
    commit(&root);
    let change = changed(&["specs/open/features/495-x/request.md"]);
    let written = refresh_work(&root, &change).unwrap();
    assert_eq!(written, vec![path("SECOND_RULE")]);
    assert!(refs(&root, "SECOND_RULE").contains("specs/open/features/495-x/request.md"));
}

// The read alone - a list as its generator writes it stands, one a new file moved does not, and neither is written; an
// ident with no new-layout directory has none to stand.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn a_list_stands_only_as_its_generator_writes_it_and_the_read_writes_nothing() {
    let root = repo("pi-refs-stand");
    new_ident(&root, "NEW_RULE");
    regenerate_refs(&root, &["NEW_RULE"]).unwrap();
    commit(&root);
    let was = refs(&root, "NEW_RULE");
    assert!(refs_stand(&root, "NEW_RULE"));
    put(&root, "docs/a.md", "held by NEW_RULE.\n");
    assert!(!refs_stand(&root, "NEW_RULE"));
    assert_eq!(refs(&root, "NEW_RULE"), was);
    assert!(!refs_stand(&root, "NO_RULE"));
}

// `--refresh-work BASE` writes the lists the tree's change against BASE moves - its untracked files read too - and says each
// written, so a hand-in can ask it of the tree's own build; a base git cannot read is a refusal, never an empty list.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn refresh_work_writes_the_lists_the_tree_moves_against_its_base_and_says_each() {
    use super::super::WRITTEN;
    let root = repo("pi-refresh-work");
    new_ident(&root, "NEW_RULE");
    commit(&root);
    put(&root, "docs/a.md", "held by NEW_RULE.\n");
    let _ = karo_base::untracked::scans();
    let out = super::run(&root, &["--refresh-work", "HEAD"]);
    assert_eq!(
        karo_base::untracked::scans(),
        1,
        "every reader shares one scan"
    );
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert_eq!(out.stdout, format!("{WRITTEN}{}\n", path("NEW_RULE")));
    assert!(refs(&root, "NEW_RULE").contains("\"docs/a.md\""));
    // written once, nothing more to say
    assert_eq!(super::run(&root, &["--refresh-work", "HEAD"]).stdout, "");
    let bad = super::run(&root, &["--refresh-work", "no-such-base"]);
    assert_eq!(bad.code, 1);
    assert!(
        bad.stderr.starts_with("check-process-idents: git diff"),
        "{}",
        bad.stderr
    );
    // no base named is the usage
    assert_eq!(super::super::cli(&["--refresh-work".to_owned()]).code, 2);
}

// Catches a carry skipping a list the move changed: a hand-in carried onto a moved `staging` writes its lists again only where an
// ident is touched by its work and by the move, told with no grep. A move of a spec file alone, one naming an ident the work does
// not touch, and a named path only modified leave them; a file naming the work's own ident, and a path its files name added, do not.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn a_move_shares_an_ident_with_the_work_only_where_it_touches_one_the_work_does() {
    let root = repo("pi-refresh-shared");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "SECOND_RULE");
    let why = format!("{DIR}/NEW_RULE/why.md");
    put(&root, &why, "Its tool is rust/gate/tool.rs.\n");
    put(&root, "rust/gate/tool.rs", "fn tool() {}\n");
    put(&root, "docs/a.md", "held by NEW_RULE.\n");
    put(&root, "docs/b.md", "and SECOND_RULE.\n");
    put(&root, "docs/c.md", "NEW_RULE again.\n");
    task_files(
        &root.join("specs/open/features/9001-x"),
        "- [ ] T02 NEW_RULE\n",
    );
    commit(&root);
    let work = (changed(&["docs/a.md"]), Vec::new());
    let asked = |moved: &[&str], placed: &[&str]| {
        super::super::refs_shared(&root, &work, &(changed(moved), changed(placed)))
    };
    let count = greps(|| {
        assert!(!asked(&["specs/open/features/9001-x/tasks.md"], &[]));
        assert!(!asked(&["docs/b.md"], &["docs/b.md"]));
        assert!(!asked(&["rust/gate/tool.rs"], &[]));
        assert!(asked(&["rust/gate/tool.rs"], &["rust/gate/tool.rs"]));
        assert!(asked(&["docs/b.md", "docs/c.md"], &[]));
        // work that only modified a path the ident names moves none of its list
        let tool = (changed(&["rust/gate/tool.rs"]), Vec::new());
        let theirs = (changed(&["docs/c.md"]), Vec::new());
        assert!(!super::super::refs_shared(&root, &tool, &theirs));
    });
    assert_eq!(count, 0);
}

// An ident naming a directory is touched where the change made it or emptied it, and not where other files stand in it: `names` holds
// the path in both states. Would catch every ident that names `docs/` assembled for one new file there, as each was until S2298, and a
// directory gone from a list or missing from it.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn a_directory_touches_an_ident_only_where_the_change_made_or_emptied_it() {
    let root = repo("pi-refresh-directory");
    new_ident(&root, "NEW_RULE");
    let why = format!("{DIR}/NEW_RULE/why.md");
    put(&root, &why, "Its files are in docs/kept and docs/made.\n");
    put(&root, "docs/kept/a.md", "a\n");
    commit(&root);
    regenerate_refs(&root, &["NEW_RULE"]).unwrap();
    commit(&root);
    let touched = || refs_reached(&root, "HEAD").unwrap();
    let holds = |dir: &str| refs(&root, "NEW_RULE").contains(&format!("\"{dir}\""));
    assert!(holds("docs/kept") && !holds("docs/made"));
    // another file where one stands
    put(&root, "docs/kept/b.md", "b\n");
    assert!(!touched());
    std::fs::remove_file(root.join("docs/kept/b.md")).unwrap();
    // a directory made
    put(&root, "docs/made/a.md", "a\n");
    assert!(touched());
    super::super::refresh_since(&root, "HEAD").unwrap();
    assert!(holds("docs/made"));
    commit(&root);
    // and one emptied
    std::fs::remove_file(root.join("docs/kept/a.md")).unwrap();
    git(&root, &["add", "-A"]);
    assert!(touched());
    super::super::refresh_since(&root, "HEAD").unwrap();
    assert!(!holds("docs/kept") && holds("docs/made"));
}

// Each source the lists' writer reads its own code from is in `WRITER`, which a hand-in asks to know whether an older build may write the
// lists. Would catch a module the writer begins to use that nobody lists. `tested` tells what a builder's check judges, and no list.
#[test]
fn the_writer_s_sources_are_each_listed() {
    let top = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let here = "src/checks/process_idents";
    let listed = |rel: &str| {
        let path = format!("rust/gate/crates/process_checks/{rel}");
        super::super::WRITER.contains(&path.as_str())
    };
    let used = karo_text::regex::build(
        r"(?:super|crate::checks)::(?:\{([a-z_, ]+)|([a-z_]+(?:::[a-z_]+)?))",
    )
    .unwrap();
    let mut seen = 0;
    for file in [
        "refs.rs",
        "refs/kept.rs",
        "refs/refresh.rs",
        "cite.rs",
        "rules.rs",
    ] {
        let text = std::fs::read_to_string(top.join(here).join(file)).unwrap();
        for found in used.captures_iter(&text).map_while(Result::ok) {
            let names = found.get(1).or_else(|| found.get(2)).unwrap().as_str();
            for name in names
                .split([',', ' '])
                .filter(|n| !n.is_empty() && *n != "tested")
            {
                let name = name.replace("::", "/");
                let own = [name.as_str(), name.split('/').next().unwrap()];
                let own = own.map(|n| format!("{here}/{n}.rs"));
                let wide = format!("src/checks/{name}.rs");
                let stand = own
                    .iter()
                    .chain([&wide])
                    .find(|rel| top.join(rel).is_file());
                assert!(stand.is_none_or(|rel| listed(rel)), "{file}: {name}");
                seen += usize::from(stand.is_some());
            }
        }
    }
    assert!(seen >= 5, "{seen}");
    for path in super::super::WRITER {
        assert!(top.join("../../../..").join(path).exists(), "{path}");
    }
}

// The one pattern the tree is grepped with finds each ident where one's name begins another's, as a pattern for each would.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn an_ident_whose_name_begins_another_s_is_found_beside_it() {
    let root = repo("pi-refresh-prefix");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "NEW_RULE_LONG");
    put(&root, "docs/a.md", "held by NEW_RULE_LONG.\n");
    put(&root, "docs/b.md", "NEW_RULE_LONG and NEW_RULE.\n");
    put(&root, "docs/c.md", "NEW_RULE_LONGER, ANEW_RULE\n");
    regenerate_refs(&root, &["NEW_RULE", "NEW_RULE_LONG"]).unwrap();
    let named = |name: &str| {
        let text = refs(&root, name);
        ["docs/a.md", "docs/b.md", "docs/c.md"].map(|f| text.contains(&format!("\"{f}\"")))
    };
    assert_eq!(named("NEW_RULE"), [false, true, false]);
    assert_eq!(named("NEW_RULE_LONG"), [true, true, false]);
}

// A line's words are looked up, not searched for: an ident is found at a line's start and end, beside any mark and any letter outside
// ASCII, in a file git calls binary too, and never inside a longer word.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn an_ident_is_found_as_a_whole_word_alone() {
    let root = repo("pi-refresh-words");
    new_ident(&root, "ONE_RULE");
    commit(&root);
    let files = [
        ("docs/alone.md", "ONE_RULE", true),
        ("docs/marks.md", "x (ONE_RULE.one), y\n", true),
        ("docs/accent.md", "\u{e9}ONE_RULE\u{e9}\n", true),
        ("docs/binary.dat", "\0-ONE_RULE\0", true),
        ("docs/before.md", "XONE_RULE _ONE_RULE 1ONE_RULE\n", false),
        ("docs/after.md", "ONE_RULES ONE_RULE_ ONE_RULE1\n", false),
        ("docs/second.md", "a_b, _ __ TWO_RULE ONE_RULE", true),
    ];
    for (path, text, _) in files {
        put(&root, path, text);
    }
    let paths = files.map(|(path, ..)| path);
    refresh_work(&root, &changed(&paths)).unwrap();
    let written = refs(&root, "ONE_RULE");
    for (path, _, named) in files {
        assert_eq!(written.contains(path), named, "{path}");
    }
}

// Catches a list a change moves left as it stood where the change holds no file of its decision, for `make builder-checks` asks nothing
// else to write one: a file that begins to name the decision, then one renamed. A list that stood wrong before the change is not the
// change's and stays, and a run with no list to write makes no search of the tree, as no decision's own files moved.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn the_lists_the_delta_touches_are_written_in_the_one_run() {
    let root = repo("pi-delta-one-run");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "OLD_RULE");
    put(&root, "docs/old.md", "under OLD_RULE\n");
    commit(&root);
    based(&root);
    let list = |name: &str| std::fs::read_to_string(root.join(format!("{DIR}/{name}/refs.json")));
    let old = list("OLD_RULE").unwrap();
    let wrote = format!("check-process-idents: written: {DIR}/NEW_RULE/refs.json\n");
    put(&root, "docs/a.md", "under NEW_RULE\n");
    let out = super::run(&root, &["--delta"]);
    assert_eq!(out.code, 0, "{}", out.stderr);
    assert!(out.stdout.starts_with(&wrote), "{}", out.stdout);
    assert!(list("NEW_RULE").unwrap().contains("docs/a.md"));
    assert_eq!(list("OLD_RULE").unwrap(), old);
    let once = greps(|| assert!(!super::run(&root, &["--delta"]).stdout.contains("written")));
    assert_eq!(once, 0);
    commit(&root);
    based(&root);
    git(&root, &["mv", "docs/a.md", "docs/b.md"]);
    let out = super::run(&root, &["--delta"]);
    assert!(
        out.stdout.starts_with(&wrote),
        "{}{}",
        out.stdout,
        out.stderr
    );
    let now = list("NEW_RULE").unwrap();
    assert!(now.contains("docs/b.md") && !now.contains("docs/a.md"));
}

// The hand-in's and a filing's lists, told from the base's and the files the work changed, are byte for byte those a reading of the whole tree writes,
// and the tree is not read. The work begins and stops naming an ident, cites one, cites two rules of one on a line, drops a citation, names a rule, deletes a file, moves
// another, adds a path an ident's own file names, and leaves a stale copy of a list the base has since moved. Would catch a changed
// file's old entry kept, a new one missed, and a list told from the work's copy and not the base's.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn a_hand_in_s_lists_told_from_its_base_are_what_the_whole_tree_says() {
    let root = repo("pi-refresh-kept");
    let idents = ["NEW_RULE", "SECOND_RULE", "THIRD_RULE"];
    for name in idents {
        new_ident(&root, name);
    }
    put(
        &root,
        "docs/stays.md",
        "NEW_RULE and THIRD_RULE.first\n<!-- PROCESS: NEW_RULE -->\n",
    );
    put(&root, "docs/stops.md", "NEW_RULE.one, once\n");
    put(&root, "docs/gone.md", "SECOND_RULE\n");
    put(&root, "docs/moves.md", "SECOND_RULE.two\n");
    put(
        &root,
        "scripts/a.sh",
        "# PROCESS: SECOND_RULE\n# PROCESS: NEW_RULE\n",
    );
    put(
        &root,
        &format!("{DIR}/THIRD_RULE/why.md"),
        "Its tool is rust/gate/tool.rs.\n",
    );
    regenerate_refs(&root, &idents).unwrap();
    commit(&root);
    // the work
    put(&root, "docs/stops.md", "no more\n");
    put(
        &root,
        "docs/begins.md",
        "THIRD_RULE.first and SECOND_RULE\n",
    );
    std::fs::remove_file(root.join("docs/gone.md")).unwrap();
    std::fs::rename(root.join("docs/moves.md"), root.join("docs/moved.md")).unwrap();
    put(
        &root,
        "scripts/a.sh",
        "# PROCESS: THIRD_RULE.first, THIRD_RULE.second\n  # PROCESS: NEW_RULE\necho\n",
    );
    put(&root, "rust/gate/tool.rs", "// PROCESS: SECOND_RULE\n");
    task_files(&root.join("specs/open/1-a"), "NEW_RULE\n");
    put(
        &root,
        &path("NEW_RULE"),
        &refs(&root, "NEW_RULE").replace("docs/stays.md", "docs/lost.md"),
    );
    assert_eq!(refs_reached(&root, "HEAD"), Ok(true));
    let asked = greps(|| {
        let written = super::super::refresh_since(&root, "HEAD").unwrap();
        assert_eq!(written, idents.map(path));
    });
    assert_eq!(asked, 0, "the tree is not read");
    let told = idents.map(|n| refs(&root, n));
    assert!(told[0].contains("docs/stays.md") && !told[0].contains("docs/lost.md"));
    // a whole reading finds nothing to write
    assert_eq!(regenerate_refs(&root, &idents), Ok(Vec::new()));
    assert_eq!(idents.map(|n| refs(&root, n)), told);
}

// A base's stale list is mended for good, though the work changes no file its entries name: an entry whose file now stands behind a link,
// so that git no longer lists it, goes from every list the next change writes; and a line the base lacks, holds too often or holds of a
// file that never named the ident is put right where the work mended the list. A work's copy that does not parse is told from the base's.
// Would catch a filing putting back what `make process-refs` took out (S1915).
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn a_mend_of_a_list_stale_at_the_base_is_kept() {
    let root = repo("pi-refresh-mend");
    new_ident(&root, "NEW_RULE");
    put(
        &root,
        "real/a.md",
        "NEW_RULE.one\n<!-- PROCESS: NEW_RULE -->\n",
    );
    put(&root, "docs/named.md", "NEW_RULE.two\n");
    put(&root, "docs/other.md", "no ident\n");
    std::os::unix::fs::symlink("../real", root.join("docs/old")).unwrap();
    regenerate_refs(&root, &["NEW_RULE"]).unwrap();
    let right = refs(&root, "NEW_RULE");
    assert!(right.contains("\"real/a.md\"") && right.contains("\"docs/named.md\""));
    // the folder's old name in the base's list, and no change but one file's
    put(
        &root,
        &path("NEW_RULE"),
        &right.replace("real/a.md", "docs/old/a.md"),
    );
    commit(&root);
    put(&root, "docs/begins.md", "NEW_RULE\n");
    super::super::refresh_since(&root, "HEAD").unwrap();
    let told = refs(&root, "NEW_RULE");
    assert!(told.contains("docs/begins.md") && !told.contains("docs/old/a.md"));
    std::fs::remove_file(root.join("docs/begins.md")).unwrap();
    // each stale base, mended by the work or its copy left broken
    let twice =
        "    {\n      \"file\": \"docs/named.md\",\n      \"rule\": \"NEW_RULE.two\"\n    }";
    assert!(right.contains(twice), "{right}");
    for (stale, work) in [
        (
            right.replace("docs/named.md", "docs/other.md"),
            right.as_str(),
        ),
        (right.replace("real/a.md", "docs/old/a.md"), &right),
        (right.replace(twice, &format!("{twice},\n{twice}")), &right),
        (right.clone(), "<<<<<<< ours\n"),
    ] {
        put(&root, &path("NEW_RULE"), &stale);
        commit(&root);
        put(&root, &path("NEW_RULE"), work);
        let asked = greps(|| {
            super::super::refresh_since(&root, "HEAD").unwrap();
        });
        assert_eq!(asked, 0);
        assert_eq!(refs(&root, "NEW_RULE"), right, "{stale}");
    }
}

// An ident the work adds has no list at the base, nor one whose stored list is broken there: a file the work leaves alone may name it, so
// the tree is read whole.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn a_list_the_base_lacks_has_the_whole_tree_read() {
    let root = repo("pi-refresh-unkept");
    new_ident(&root, "NEW_RULE");
    put(&root, "docs/a.md", "LATER_RULE, not yet decided\n");
    regenerate_refs(&root, &["NEW_RULE"]).unwrap();
    commit(&root);
    new_ident(&root, "LATER_RULE");
    let asked = greps(|| {
        super::super::refresh_since(&root, "HEAD").unwrap();
    });
    assert_eq!(asked, 1);
    assert!(refs(&root, "LATER_RULE").contains("docs/a.md"));
    commit(&root);
    for broken in [
        "{",
        r#"{"citations": [], "rules": [{"file": 1}], "named_by": []}"#,
    ] {
        put(&root, &path("NEW_RULE"), broken);
        commit(&root);
        put(&root, "docs/a.md", &format!("NEW_RULE {}\n", broken.len()));
        let asked = greps(|| {
            super::super::refresh_since(&root, "HEAD").unwrap();
        });
        assert_eq!(asked, 1, "{broken}");
        assert!(refs(&root, "NEW_RULE").contains("docs/a.md"));
    }
}

// A stored list that lacks a file naming its ident is no refusal, and the check over the whole tree says which it is: a hand-in and a
// filing tell each list from the one before it, so nothing else would show one gone wrong.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn a_list_out_of_step_is_named_by_the_check_over_the_whole_tree() {
    let root = repo("pi-refresh-out-of-step");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "SECOND_RULE");
    commit(&root);
    let said = "check-process-idents: 1 stored refs.json not as the whole tree writes it: NEW_RULE - `make process-refs IDENT=<each>`\n";
    let out = super::run(&root, &[]);
    assert!(!out.stdout.contains("not as the whole"), "{}", out.stdout);
    put(&root, "docs/a.md", "NEW_RULE\n");
    let out = super::run(&root, &[]);
    assert!(out.stdout.contains(said), "{}", out.stdout);
    assert!(!out.stderr.contains("refs.json"), "{}", out.stderr);
}

// A settings file added under the folder's new name touches the ident whose own words name it by the old one, past the link.
// Asserts DECISION_FILES_HELD_TO_FORMAT.touched_lists_alone.
#[test]
fn a_file_added_behind_a_link_touches_the_ident_naming_it_by_the_old_name() {
    let root = repo("pi-refresh-linked");
    new_ident(&root, "NEW_RULE");
    new_ident(&root, "SECOND_RULE");
    put(&root, ".settings/a.json", "{}\n");
    std::os::unix::fs::symlink("../.settings", root.join("docs/settings")).unwrap();
    put(
        &root,
        &format!("{DIR}/NEW_RULE/why.md"),
        "Its switch is docs/settings/b.json.\n",
    );
    regenerate_refs(&root, &["NEW_RULE", "SECOND_RULE"]).unwrap();
    commit(&root);
    assert!(!refs(&root, "NEW_RULE").contains("b.json"));
    put(&root, ".settings/b.json", "{}\n");
    commit(&root);
    let written = refresh_work(&root, &changed(&[".settings/b.json"])).unwrap();
    assert_eq!(written, vec![path("NEW_RULE")]);
    assert!(refs(&root, "NEW_RULE").contains("docs/settings/b.json"));
}

// Catches a stored list told by its lines that misses a citer or a namer, takes what the ident's own files name for one, or passes over
// a list that no tool wrote; and a citation given the line of another file.
// Asserts GATE_PREFLIGHT_FIRST.builder_checks_cheap_first.
#[test]
fn a_list_tells_the_files_it_holds_by_its_lines() {
    let root = repo("pi-refresh-lines");
    new_ident(&root, "NEW_RULE");
    let cited = super::cite("//", "NEW_RULE");
    let (one, two) = ("rust/gate/crates/y/src/a.rs", "rust/gate/crates/y/src/b.rs");
    put(&root, one, &format!("{cited}fn a() {{}}\n{cited}"));
    put(&root, two, &format!("fn b() {{}}\n{cited}"));
    put(&root, "docs/named.md", "NEW_RULE\n");
    regenerate_refs(&root, &["NEW_RULE"]).unwrap();
    let list = path("NEW_RULE");
    let text = std::fs::read_to_string(root.join(&list)).unwrap();
    assert_eq!(text.matches(cited.trim()).count(), 3, "{text}");
    // gone from the disk, so the list alone can tell them
    for file in [one, two, "docs/named.md"] {
        std::fs::remove_file(root.join(file)).unwrap();
    }
    let reached = |f: &str| super::super::refs::reached(&root, &[f.to_owned()], &[]);
    assert!(reached(one) && reached(two) && reached("docs/named.md"));
    assert!(!reached("rust/gate/crates/y/src/c.rs"));
    let whole: serde_json::Value = serde_json::from_str(&text).unwrap();
    put(&root, &list, &whole.to_string());
    assert!(reached(one) && reached("docs/named.md"));
    let own = "{\n  \"names\": [\n    {\n      \"name\": \"docs/named.md\"\n    }\n  ]\n}\n";
    put(&root, &list, own);
    assert!(!reached("docs/named.md"));
}
