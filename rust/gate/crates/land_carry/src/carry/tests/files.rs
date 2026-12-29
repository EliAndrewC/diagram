// The carry's rules for files outside a feature's spec directory: the generated target page is regenerated, a passage both
// sides changed stops, of two added blocks both are kept, and a file of one record a line keeps the records of both sides.

use std::path::{Path, PathBuf};

use karo_os::tempdir::TempDir;

use super::super::super::tests::has;
use super::super::words::Prose;
use super::super::{added, records, words, Form};
use super::{carried_by_every_rule as carried, commit, git, trees};

const PAGE: &str = "docs/generated/make-targets.html";
const ALPHA: &str = "alpha:  ## [project] does alpha\n\t@true\n\n";

fn read(root: &Path, rel: &str) -> String {
    std::fs::read_to_string(root.join(rel)).unwrap()
}

// Files that both trees changed from one base, each as `(path, [base, the clone's, the builder's])`, the builder's commit holding a
// code file too. Returns the clone and the carry's reply.
fn met(tag: &str, files: &[(&str, [&str; 3])]) -> (TempDir, PathBuf, (i32, String, String)) {
    let (dir, root, builder) = trees(tag);
    let side =
        |n: usize| -> Vec<(&str, &str)> { files.iter().map(|(rel, t)| (*rel, t[n])).collect() };
    commit(&root, "the base", &side(0));
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    let mut theirs = side(2);
    theirs.push(("rust/held.rs", "fn held() {}\n"));
    commit(&builder, "T9: built", &theirs);
    commit(&root, "landed here first", &side(1));
    let said = carried(&root, &builder);
    (dir, root, said)
}

// A target's block of a Makefile.
fn target(name: &str) -> String {
    format!(
        "# {name}'s own comment\n.PHONY: {name}\n{name}:  ## [project] does {name}\n\t@true\n\n"
    )
}

#[test]
fn the_generated_page_is_regenerated_from_the_merged_makefile_never_merged() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    // each tree adds a target's block at one place of the Makefile and regenerates the page from its own Makefile. This test catches a
    // carry that stops on the page. The right page can only be generated, since no merge of the two gives it
    let (ours, theirs) = (target("sampler"), target("builder-brief"));
    let (_dir, root, (code, out, err)) = met(
        "carry-page",
        &[
            (
                "Makefile",
                [
                    ALPHA,
                    &format!("{ALPHA}{ours}"),
                    &format!("{ALPHA}{theirs}"),
                ],
            ),
            (
                PAGE,
                [
                    "the base's page\n",
                    "the clone's page\n",
                    "the builder's page\n",
                ],
            ),
        ],
    );
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    assert_eq!(out.lines().count(), 1);
    has(
        &out,
        "; resolved Makefile (both sides' added blocks), docs/generated/make-targets.html (regenerated)\n",
    );
    assert_eq!(read(&root, "Makefile"), format!("{ALPHA}{ours}{theirs}"));
    assert_eq!(karo_gate_cohort::make_docs::check(&root).code, 0);
    let page = read(&root, PAGE);
    assert!(page.contains("sampler") && page.contains("builder-brief"));
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

#[test]
fn a_page_regenerated_to_the_clones_own_text_is_still_verified() {
    // The end's check must hold a page regenerated to what the clone already held, though the carry did not move it and it is not the
    // commit's content either
    let (dir, root, builder) = trees("carry-page-ours");
    commit(
        &root,
        "the base",
        &[("Makefile", ALPHA), (PAGE, "the base's page\n")],
    );
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    commit(
        &builder,
        "T9: built",
        &[(PAGE, "the builder's stale page\n")],
    );
    assert_eq!(karo_gate_cohort::make_docs::write(&root).code, 0);
    let current = read(&root, PAGE);
    commit(&root, "the page regenerated here", &[]);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(
        &out,
        "its 1 non-spec file(s) in HEAD; resolved docs/generated/make-targets.html (regenerated)\n",
    );
    assert_eq!(read(&root, PAGE), current);
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
    drop(dir);
}

// 481 T13's hand-in (6fe702abc3): of "06 to 08", one side made "07 and 08" and the other "06 and 08". Merged by words that read "07 and
// 08", the task's edit gone, since both had made "to" into "and".
#[test]
fn prose_both_sides_changed_stops_and_nothing_is_resolved() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    let row = "| `guide/` | the guards, parts 06 to 08 |\n";
    let help = "tree:   ## [project] a free tree held by the task   T=<task>\n\t@true\n";
    let doc = "// The pool: a tree is handed out warm.\nfn pool() {}\n";
    let list = "- one\n";
    let (_dir, root, (code, out, err)) = met(
        "carry-prose-stop",
        &[
            ("docs/list.md", [list, "- one\n- two\n", "- one\n- three\n"]),
            (
                "docs/row.md",
                [
                    row,
                    &row.replace("06 to", "07 and"),
                    &row.replace("06 to", "06 and"),
                ],
            ),
            // changes that do not meet stop too, in a help line and a comment
            (
                "scripts/make/x.mk",
                [
                    help,
                    &help.replace("a free", "a warm free"),
                    &help.replace("the task ", "the task named "),
                ],
            ),
            (
                "rust/pool.rs",
                [
                    doc,
                    &doc.replace("The pool", "The clone's pool"),
                    &doc.replace("out warm", "out warm and clean"),
                ],
            ),
        ],
    );
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    for said in [
        "docs/row.md (both sides changed the passage at `| `guide/` | the guards, parts 06 to 08 |`)",
        "scripts/make/x.mk (both sides changed the passage at `tree:   ## [project] a free tree held by the task   T=<task>`)",
        "rust/pool.rs (both sides changed the passage at `// The pool: a tree is handed out warm.`)",
        " - nothing was resolved\n",
    ] {
        has(&err, said);
    }
    assert!(read(&root, "docs/list.md").contains("<<<<<<<"));
    assert!(root.join(".git/CHERRY_PICK_HEAD").exists());
}

#[test]
fn a_list_takes_both_sides_bullets() {
    let list = "# Notes\n\n- one\n- two\n";
    let ours = format!("{list}- three, the clone's\n");
    let theirs = format!("{list}- four, the builder's\n  with its second line\n");
    let (_dir, root, (code, out, err)) =
        met("carry-list", &[("docs/list.md", [list, &ours, &theirs])]);
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, "; resolved docs/list.md (both sides' added blocks)\n");
    assert_eq!(
        read(&root, "docs/list.md"),
        format!("{ours}- four, the builder's\n  with its second line\n")
    );
}

#[test]
fn a_line_per_record_file_keeps_both_sides_appended_records_and_drops_what_either_pruned() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    // in one file each tree appends records, one of the clone's being the very line the builder appended; in the other each tree prunes
    // records of its own from one stretch
    let line = |n: u32| format!("{{\"n\": {n}}}\n");
    let of = |ns: &[u32]| ns.iter().map(|n| line(*n)).collect::<String>();
    let (_dir, root, (code, out, err)) = met(
        "carry-records",
        &[
            (
                "dev/pruned.jsonl",
                [
                    &of(&[1, 2, 3, 4, 5, 6]),
                    &of(&[1, 4, 5, 6]),
                    &of(&[1, 2, 3, 6]),
                ],
            ),
            (
                "dev/skips.jsonl",
                [&of(&[1, 2]), &of(&[1, 2, 3, 3]), &of(&[1, 2, 3])],
            ),
        ],
    );
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, "; resolved dev/pruned.jsonl (both sides' records), dev/skips.jsonl (both sides' records)\n");
    assert_eq!(read(&root, "dev/pruned.jsonl"), of(&[1, 6]));
    assert_eq!(read(&root, "dev/skips.jsonl"), of(&[1, 2, 3, 3, 3]));
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

#[test]
fn a_page_that_cannot_be_regenerated_and_a_file_with_no_rule_stop_with_the_pick_standing() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    // no Makefile to generate the page from
    let (_dir, root, (code, out, err)) = met(
        "carry-page-stop",
        &[(
            PAGE,
            [
                "the base's page\n",
                "the clone's page\n",
                "the builder's page\n",
            ],
        )],
    );
    assert_eq!((code, out.as_str()), (2, ""), "{err}");
    has(&err, "carry: docs/generated/make-targets.html was not regenerated, the pick's other conflicts resolved and staged - make-docs: no Makefile at ");
    has(&err, " - regenerate it (`make docs`), `git add` it and `git -c core.editor=true cherry-pick --continue`\n");
    assert!(root.join(".git/CHERRY_PICK_HEAD").exists());
    let (_dir, root, (code, _, err)) =
        met("carry-no-rule", &[("notes.txt", ["a\n", "b\n", "c\n"])]);
    assert_eq!(code, 2);
    has(
        &err,
        &format!(
            "in notes.txt ({}) - nothing was resolved\n",
            super::super::NOT_HELD
        ),
    );
    assert!(read(&root, "notes.txt").contains("<<<<<<<"));
}

#[test]
fn a_files_kind_is_read_from_its_name() {
    let kinds: Vec<Option<Prose>> = [
        "Makefile",
        "rust/gate/Makefile",
        "docs/a.md",
        "rust/a.rs",
        "dev/a.jsonl",
        "LICENSE",
    ]
    .iter()
    .map(|path| words::kind(path))
    .collect();
    let (make, md, rs) = (
        Some(Prose::Makefile),
        Some(Prose::Markdown),
        Some(Prose::Rust),
    );
    assert_eq!(kinds, [make, make, md, rs, None, None]);
}

#[test]
fn words_are_merged_never_by_choosing() {
    let merged = |base: &str, ours: &str, theirs: &str| words::merged(base, ours, theirs);
    assert_eq!(words::tokens("a  b\n c"), ["a", "  ", "b", "\n ", "c"]);
    assert!(words::tokens("").is_empty());
    // a change made by both sides is made once, beside one that only the builder made
    assert_eq!(
        merged("one two three\n", "one 2 three\n", "one 2 three four\n").as_deref(),
        Some("one 2 three four\n")
    );
    // each side's words added at one point are both kept, the clone's first
    assert_eq!(
        merged("one |\n", "one ours |\n", "one theirs |\n").as_deref(),
        Some("one ours theirs |\n")
    );
    // an insertion of one side inside what the other replaced is no merge, while one beside it, with the words between unchanged, is made
    let (base, ours) = ("one two three four\n", "one two 2.5 three four\n");
    assert_eq!(merged(base, ours, "one 2 four\n"), None);
    assert_eq!(
        merged(base, ours, "one 2 3 four\n").as_deref(),
        Some("one 2 2.5 3 four\n")
    );
}

// The text of a diff3 merge: `plain`, then one conflict of the three sides.
fn conflict(plain: &str, ours: &str, base: &str, theirs: &str) -> String {
    format!("{plain}<<<<<<< ours\n{ours}||||||| base\n{base}=======\n{theirs}>>>>>>> theirs\n")
}

#[test]
fn added_blocks_are_kept_both_only_where_the_files_kind_says_what_a_block_is() {
    let make =
        |ours: &str, theirs: &str| added::merged(&conflict("", ours, "", theirs), Prose::Makefile);
    // no blank line is added where neither side ended with one
    assert_eq!(
        make("a:  ## does a\n\t@true\n", "b:  ## does b\n\t@true\n"),
        Ok((
            "a:  ## does a\n\t@true\n\nb:  ## does b\n\t@true\n".to_owned(),
            "both sides' added blocks"
        ))
    );
    assert_eq!(
        make("a:\n\t@true\n", "# a comment\n"),
        Err("both sides added lines at one place, not each a target's whole block".to_owned())
    );
    assert_eq!(
        make("a:\n\t@true\n", "\t@false\nb:\n"),
        Err("both sides added lines at one place, not each a target's whole block".to_owned())
    );
    assert_eq!(
        make("a:\n\t@true\n", "b:\n\t@true\na: b\n"),
        Err("both sides added the target `a`".to_owned())
    );
    let rust = added::merged(&conflict("", "fn a() {}\n", "", "fn b() {}\n"), Prose::Rust);
    assert_eq!(
        rust,
        Err("both sides added lines at one place of a source file".to_owned())
    );
    // one passage both sides changed stops the file, though its other hunk has a rule
    let text = conflict("# Notes\n", "- one, ours\n", "", "- two, theirs\n")
        + &conflict("\nplain\n", "a b c\n", "a b\n", "z a b\n");
    assert_eq!(
        added::merged(&text, Prose::Markdown),
        Err("both sides changed the passage at `a b`".to_owned())
    );
}

// Two rewrites of process decisions in flight each named a rule at one place of a test file, and the hand-in stopped (519 T85).
#[test]
fn lines_that_only_name_a_rule_are_kept_from_both_sides_each_once() {
    let line = |rule: &str| format!("// {} {rule}\n", "Asserts");
    let cites = |rule: &str| format!("    // {}ESS: {rule}\n", "PROC");
    let rust = |ours: &str, theirs: &str| {
        let text = conflict("", ours, "", theirs) + "#[test]\n";
        added::merged(&text, Prose::Rust).map(|(text, _)| text)
    };
    let (mine, yours) = (line("A_RULE.first_part."), line("B_RULE.second_part."));
    assert_eq!(rust(&mine, &yours), Ok(format!("{mine}{yours}#[test]\n")));
    // a line both sides hold is kept once, where neither side's lines hold the other's
    let shared = line("A_RULE.one and `A_RULE.two`.");
    assert_eq!(
        rust(&format!("{shared}{mine}"), &format!("{yours}{shared}")),
        Ok(format!("{shared}{mine}{yours}#[test]\n"))
    );
    let (one, two) = (cites("A_RULE"), cites("`A_RULE.two`"));
    assert_eq!(rust(&one, &two), Ok(format!("{one}{two}#[test]\n")));
    // any other line on either side stops as before: code, a comment of words, a label that is no ident, a mark that names nothing
    let stop = Err("both sides added lines at one place of a source file".to_owned());
    for other in [
        "fn a() {}\n".to_owned(),
        "// a comment\n".to_owned(),
        cites("GUESS"),
        cites("A_RULE - and why"),
        cites(""),
    ] {
        assert_eq!(rust(&mine, &format!("{yours}{other}")), stop, "{other}");
        assert_eq!(rust(&format!("{other}{mine}"), &yours), stop, "{other}");
    }
    // a Makefile's comments, and a script's, which no kind of prose takes
    let hashed = |text: &str| text.replace("//", "#");
    let (mine, yours) = (hashed(&mine), hashed(&yours));
    let text = conflict("", &mine, "", &yours);
    let both = format!("{mine}{yours}");
    assert_eq!(
        added::merged(&text, Prose::Makefile),
        Ok((both.clone(), "both sides' added blocks"))
    );
    assert_eq!(
        added::held_only(&text),
        Ok((both, "both sides' lines naming a rule"))
    );
    let changed = conflict("", &mine, "# was\n", &yours);
    assert!(added::held_only(&changed).is_err());
    let coded = conflict("", &mine, "", "true\n");
    assert!(added::held_only(&coded).is_err());
}

#[test]
fn a_record_changed_in_place_or_added_inside_the_file_stops() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    let stop = Err("a record changed in place or added inside the file, not appended".to_owned());
    assert_eq!(
        records::merged("1\n2\n3\n", "1\n2\n3\n4\n", "1\ntwo\n3\n"),
        stop
    );
    assert_eq!(records::merged("1\n2\n", "0\n1\n2\n", "1\n2\n3\n"), stop);
    // the last record was changed where it stood, which is no append: the other side's appended record would stand before it
    assert_eq!(records::merged("1\n2\n", "1\n3\n", "1\n2\n4\n"), stop);
    assert_eq!(records::merged("1\n", "", ""), Ok(String::new()));
}

#[test]
fn an_ident_s_refs_json_is_regenerated_from_the_merged_tree_never_merged() {
    // a landing commits a regenerated refs.json on main and `make file-staged` one on staging, so a take of main meets both sides'
    // lists. This test catches a carry that stops on the list, which its generator can write again
    let (card, why) = (
        "docs/process/HELD_RULE/CLAUDE.md",
        "docs/process/HELD_RULE/why.md",
    );
    let refs = "docs/process/HELD_RULE/refs.json";
    let (_dir, root, (code, out, err)) = met(
        "carry-refs",
        &[
            (card, ["the summary\n", "the summary\n", "the summary\n"]),
            (why, ["Why.\n", "Why.\n", "Why.\n"]),
            ("docs/a.md", ["", "HELD_RULE here\n", ""]),
            ("docs/b.md", ["", "", "and HELD_RULE\n"]),
            (
                refs,
                [
                    "{\n  \"named_by\": []\n}\n",
                    "{\n  \"named_by\": [\n    \"docs/a.md\"\n  ]\n}\n",
                    "{\n  \"named_by\": [\n    \"docs/b.md\"\n  ]\n}\n",
                ],
            ),
        ],
    );
    assert_eq!((code, err.as_str()), (0, ""), "{out}");
    has(&out, &format!("{refs} (regenerated)"));
    let text = read(&root, refs);
    has(&text, "\"docs/a.md\"");
    has(&text, "\"docs/b.md\"");
    assert_eq!(git(&root, &["status", "--porcelain"]), "");
}

#[test]
fn a_refs_json_whose_ident_no_longer_stands_new_stops_naming_it() {
    // the refs.json of a directory that holds no new-layout ident is regenerated by nothing, so the carry stops
    let refs = "docs/process/GONE_RULE/refs.json";
    let (_dir, _root, (code, out, err)) = met(
        "carry-refs-gone",
        &[(refs, ["{}\n", "{\"a\": 1}\n", "{\"b\": 2}\n"])],
    );
    assert_ne!(code, 0, "{out}");
    has(
        &format!("{out}{err}"),
        "refs.json (no new-layout ident stands to regenerate it from)",
    );
}

#[test]
fn an_ident_s_history_keeps_the_entry_each_side_added_at_its_end() {
    // Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
    // two tasks that changed one decision each wrote their entry at the end of its history. This test catches a hand-in that stops there
    let history = "docs/process/HELD_RULE/history.md";
    let base = "## The first (S1)\n\n- **Taken**: it.\n";
    let [ours, theirs] = ["S2", "S3"].map(|t| format!("\n## Another ({t})\n\n- **Taken**: {t}.\n"));
    let sides = [base, &format!("{base}{ours}"), &format!("{base}{theirs}")];
    let (_dir, root, (code, out, err)) = met("carry-history", &[(history, sides)]);
    assert_eq!(code, 0, "{err}");
    has(&out, &format!("{history} (both sides' entries)"));
    assert_eq!(read(&root, history), format!("{base}{ours}{theirs}"));
    // a line one side wrote in the entry above is that entry's change alone
    let loose = format!("{base}- **Reopens**: never.\n");
    let sides_of = [base, sides[1], &loose];
    let (_dir, root, (code, _, err)) = met("carry-history-loose", &[(history, sides_of)]);
    assert_eq!(code, 0, "{err}");
    assert_eq!(read(&root, history), format!("{loose}{ours}"));
    // the same words in another file, and an entry both wrote under one heading, are left to a hand
    let other = "docs/process/HELD_RULE/why.md";
    let same = theirs.replace("(S3)", "(S2)");
    for (tag, path, last) in [
        ("carry-history-other", other, sides[2]),
        ("carry-history-same", history, &format!("{base}{same}")),
    ] {
        let (_dir, _root, (code, _, err)) = met(tag, &[(path, [sides[0], sides[1], last])]);
        assert_eq!(code, 2, "{tag}");
        has(&err, path);
    }
}

// Catches a hand-in stopped because both sides rolled one history over, each into a part of the same number, and an entry only one
// of them moved, or only one part holds, lost.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn a_history_both_sides_rolled_over_keeps_every_entry_once() {
    let dir = "docs/process/HELD_RULE";
    let (history, part) = (format!("{dir}/history.md"), format!("{dir}/history/01.md"));
    let file = |tasks: &[u32]| {
        let all: Vec<String> = tasks
            .iter()
            .map(|t| format!("## Entry (S{t})\n\n- S{t}.\n"))
            .collect();
        all.join("\n")
    };
    // the clone moved entry 1 and wrote 4; the builder moved `moved` and wrote 5, or left 9 in its part alone
    for (tag, moved, stop) in [
        ("carry-rolled", vec![1, 2], false),
        ("carry-rolled-lost", vec![1, 9], true),
    ] {
        let (_dir, root, builder) = trees(tag);
        commit(&root, "the base", &[(&history, &file(&[1, 2, 3]))]);
        git(&builder, &["merge", "-q", "--ff-only", "main"]);
        let work = [(&*history, &*file(&[3, 5])), (&*part, &*file(&moved))];
        commit(&builder, "S5: built", &work);
        let first = [(&*history, &*file(&[2, 3, 4])), (&*part, &*file(&[1]))];
        commit(&root, "landed here first", &first);
        let (code, out, err) = carried(&root, &builder);
        if stop {
            assert_eq!(code, 2, "{out}");
            has(&err, "only one holds the entry as it is in: ## Entry (S9)");
            continue;
        }
        assert_eq!(code, 0, "{err}");
        assert_eq!(read(&root, &history), file(&[2, 3, 4, 5]));
        assert_eq!(read(&root, &part), file(&[1]));
    }
    // a part of theirs that ours lacks holds an entry ours rolled over too
    let (_dir, root, builder) = trees("carry-rolled-twice");
    commit(&root, "the base", &[(&history, &file(&[1, 2, 3]))]);
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    let second = format!("{dir}/history/02.md");
    let work = [
        (&*history, &*file(&[3])),
        (&*part, &*file(&[1])),
        (&*second, &*file(&[2])),
    ];
    commit(&builder, "S5: built", &work);
    let first = [(&*history, &*file(&[3, 4])), (&*part, &*file(&[1, 2]))];
    commit(&root, "landed here first", &first);
    let (code, out, err) = carried(&root, &builder);
    assert_eq!(code, 2, "{out}");
    has(&err, "into parts of two numbers: ## Entry (S2)");
}

// Catches a right resolution refused because the history rolled over meanwhile, and one that dropped an entry passed.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.carry_verified.
#[test]
fn a_history_s_change_is_held_in_whichever_part_it_stands() {
    use super::super::history::kept;
    let dir = "docs/process/HELD_RULE";
    let (history, second) = (format!("{dir}/history.md"), format!("{dir}/history/02.md"));
    let (_dir, root, builder) = trees("history-held");
    let base = "## A (S1)\n\n- a\n";
    commit(&root, "the base", &[(&history, base)]);
    git(&builder, &["merge", "-q", "--ff-only", "main"]);
    let wrote = "## B (S2)\n\n- b\n";
    commit(&builder, "S2: built", &[(&history, wrote), (&second, base)]);
    let sha = git(&builder, &["rev-parse", "HEAD"]);
    let asked = |path: &str, form| kept(&root, &sha, path, form);
    assert_eq!(asked(&history, Form::Commit), Ok(false));
    // `staging` keeps what the builder moved in a part of another number, and the file rolled over whole
    let third = format!("{dir}/history/03.md");
    commit(
        &root,
        "rolled",
        &[
            (&history, "## C (S3)\n"),
            (&third, &format!("{base}\n{wrote}")),
        ],
    );
    for form in [Form::Commit, Form::NoCommit] {
        assert_eq!(asked(&history, form), Ok(true));
        assert_eq!(asked(&second, form), Ok(true));
    }
    assert_eq!(
        asked("docs/process/HELD_RULE/why.md", Form::Commit),
        Ok(false)
    );
    assert_eq!(asked(&third, Form::Commit), Ok(false));
}

// Catches two findings on one audit page, or two rows of a list of files, stopping a hand-in, and either kept where the two cannot be
// told apart.
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn an_audit_page_s_findings_and_a_list_s_rows_are_kept_from_both_sides() {
    assert_eq!(
        words::kind("docs/process/audits/a/b.md"),
        Some(Prose::Audit)
    );
    let on = |kind, ours: &str, theirs: &str| {
        added::merged(&conflict("", ours, "", theirs), kind).map(|(text, _)| text)
    };
    let audit = |ours: &str, theirs: &str| on(Prose::Audit, ours, theirs);
    let (a, b) = ("\n## A\n\nfound a\n", "\nS2: found b\n");
    assert_eq!(audit(a, b), Ok(format!("{a}{b}")));
    assert_eq!(
        audit("found a\n\n", "found b\n\n"),
        Ok("found a\n\nfound b\n\n".to_owned())
    );
    // a list's lines still go by block
    assert_eq!(
        audit("- a\n- b\n", "- b\n- c\n"),
        Ok("- a\n- b\n- c\n".to_owned())
    );
    // no paragraph of its own, one heading on both sides, and a page that is no audit
    let stop = |line: &str| Err(format!("an added line that is no list line: {line}"));
    assert_eq!(audit("found a\n", b), stop("found a"));
    assert_eq!(audit(a, "\n## A\n\nfound c\n"), stop("## A"));
    assert_eq!(on(Prose::Markdown, a, b), stop("## A"));
    let rows = |ours: &str, theirs: &str| on(Prose::Markdown, ours, theirs);
    let (x, y) = ("| `x.rs` | x |\n", "| `y.rs` | y |\n");
    assert_eq!(rows(x, y), Ok(format!("{x}{y}")));
    assert_eq!(rows(x, "| `x.rs` | z |\n"), stop("| `x.rs` | x |"));
    assert_eq!(rows(x, "| 2 | z |\n"), stop("| `x.rs` | x |"));
}

// Two tasks each put a variable's name at the end of the Makefile's `FREE_TEXT`, one line to git (S2388).
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn names_both_sides_added_to_a_makefile_s_list_are_kept() {
    let on = |kind, [base, ours, theirs]: [&str; 3]| {
        added::merged(&conflict("", ours, base, theirs), kind).map(|(text, _)| text)
    };
    let make = |sides| on(Prose::Makefile, sides);
    let sides = [
        "\tLEFT QUOTE\n",
        "\tLEFT QUOTE FILES\n",
        "\tLEFT NEW QUOTE FILES X_2\n",
    ];
    assert_eq!(make(sides), Ok("\tLEFT QUOTE FILES NEW X_2\n".to_owned()));
    let wrapped = ["\tLEFT \\\n", "\tLEFT A \\\n", "\tLEFT B \\\n"];
    assert_eq!(make(wrapped), Ok("\tLEFT A B \\\n".to_owned()));
    // a name taken out, any other word, and a file that is no Makefile
    let stop = Err("both sides changed the passage at `LEFT QUOTE`".to_owned());
    assert_eq!(make([sides[0], "\tLEFT\n", sides[2]]), stop);
    assert_eq!(make([sides[0], sides[1], "\tLEFT\n"]), stop);
    assert_eq!(make([sides[0], sides[1], "\tLEFT QUOTE lower\n"]), stop);
    assert_eq!(on(Prose::Markdown, sides), stop);
}

// Two filings each gave an open task a wait: one line to git, on which hand-ins stopped (S2764).
// Asserts UNFINISHED_CARRY_LANDS_NOTHING.conflict_ruled_or_stopped.
#[test]
fn the_waits_both_sides_gave_a_task_are_kept_beside_its_other_fields_and_notes() {
    let task = |waits: &str, kind: &str, note: &str, why: &str| {
        format!("---\nid: S1\nwaits-on: {waits}\nkind: {kind}\n---\n\n{note}### S1 ({why})\n")
    };
    let (one, two) = (
        "specs/open/standalone-tasks/S1.md",
        "specs/open/standalone-tasks/S2.md",
    );
    let fields = [
        task("S3 S4", "a", "", "x"),
        task("S3, S4, S5", "a", "", "x"),
        task("S4 S6", "b", "", "x"),
    ];
    let noted = "      folded in: more\n\n";
    let notes = [
        task("S3", "a", "", "<why>"),
        task("S3 S4", "a", noted, "<why>"),
        task("S3 S5", "a", "", "filled"),
    ];
    let (_dir, root, (code, out, err)) = met(
        "carry-waits",
        &[
            (one, [&fields[0], &fields[1], &fields[2]]),
            (two, [&notes[0], &notes[1], &notes[2]]),
        ],
    );
    assert_eq!(code, 0, "{out}{err}");
    has(&out, "the lists of its header by entry");
    assert_eq!(read(&root, one), task("S4, S5, S6", "b", "", "x"));
    assert_eq!(read(&root, two), task("S3 S4 S5", "a", noted, "filled"));
}
