use super::{kind, numbered, text, Kind, Reader};

fn shared(number: &str) -> bool {
    number == "196"
}

fn human(t: &str) -> String {
    numbered(t, Reader::Human, &shared)
}

#[test]
fn a_reference_by_path_is_its_number() {
    for (from, to) in [
        ("specs/498-a-b", "F498"),
        ("specs/498-a-b/", "F498"),
        ("see specs/498-a-b/spec.md.", "see F498/spec.md."),
        ("specs/498-a-b/plan/", "F498/plan/"),
        ("/karo/specs/498-a/spec.md", "F498/spec.md"),
        ("HEAD:specs/498-a/spec.md", "HEAD:F498/spec.md"),
        ("specs/open/features/498-a/tasks/F498.T06.md", "F498.T06"),
        (
            "specs/closed/features/498-a/tasks/closed/F498.T06.md",
            "F498.T06",
        ),
        ("specs/open/standalone-tasks/S123.md", "S123"),
        ("specs/open/standalone-tasks/S123a.md", "S123a"),
        ("specs/196-x/spec.md", "196-x/spec.md"),
        (
            "[the spec](../../specs/498-a/spec.md#goal)",
            "the spec (F498/spec.md)",
        ),
        ("[it](specs/498-a/spec.md)", "it (F498/spec.md)"),
        // no reference of this repository's, or none at all
        ("$W/specs/498-a/spec.md", "$W/specs/498-a/spec.md"),
        ("{root}/specs/498-a", "{root}/specs/498-a"),
        ("specs/task-map.tsv", "specs/task-map.tsv"),
        ("no path", "no path"),
    ] {
        assert_eq!(human(from), to, "{from}");
    }
}

#[test]
fn a_pattern_is_the_new_layout_s_and_a_program_s_takes_both_folders() {
    for (from, doc, code) in [
        (
            "specs/<feature>/spec.md",
            "specs/open/features/<feature>/spec.md",
            "specs/?*/features/<feature>/spec.md",
        ),
        (
            "specs/{name}/",
            "specs/open/features/{name}/",
            "specs/?*/features/{name}/",
        ),
        (
            "specs/*/x",
            "specs/open/features/*/x",
            "specs/?*/features/*/x",
        ),
        (
            "specs/$F/x",
            "specs/open/features/$F/x",
            "specs/?*/features/$F/x",
        ),
        (
            r"specs/(\d{3})-",
            r"specs/.{4,6}/features/(\d{3})-",
            r"specs/.{4,6}/features/(\d{3})-",
        ),
        (
            r"specs/[^/]+/",
            r"specs/.{4,6}/features/[^/]+/",
            r"specs/.{4,6}/features/[^/]+/",
        ),
        (
            "specs/{open,closed}/features/*",
            "specs/{open,closed}/features/*",
            "specs/{open,closed}/features/*",
        ),
    ] {
        assert_eq!(human(from), doc, "{from}");
        assert_eq!(numbered(from, Reader::Code, &shared), code, "{from}");
    }
    let shell = |t| numbered(t, Reader::Shell("$"), &shared);
    assert_eq!(shell("ls specs/*/x"), "ls specs/?*/features/*/x");
    assert_eq!(shell("ls specs/<f>/x"), "ls specs/open/features/<f>/x");
}

// a code pattern that turned to one folder alone would lose the closed features
#[test]
fn a_program_s_pattern_finds_a_closed_feature() {
    let turned = numbered(r"^specs/(\d{3})-", Reader::Code, &shared);
    let re = super::re(&turned);
    for folder in ["open", "closed"] {
        assert!(re
            .is_match(&format!("specs/{folder}/features/312-x"))
            .unwrap());
    }
}

#[test]
fn a_command_asks_the_lookup() {
    let make = numbered("cat specs/498-a/x", Reader::Shell("$$"), &shared);
    assert_eq!(make, "cat $$(scripts/gates/karo-gate.sh find F498/x)");
}

fn whole(path: &str, t: &str) -> String {
    text(t, kind(path).unwrap(), &shared, &|_, _| false)
}

#[test]
fn a_document_keeps_what_is_no_reference_of_its_own() {
    let find = "$(scripts/gates/karo-gate.sh find F498/a)";
    let doc =
        "in specs/498-x/a, he said \"see specs/498-x/a\nand specs/498-x/b\" of specs/498-x/a\n\
> specs/498-x/a\n\
run `cat specs/498-x/a` now\n\
<!-- SOURCE: GM NOTES -->\n```\ncat specs/498-x/a\n```\n<!-- END SOURCE -->\n\
```\n$ cat specs/498-x/a\ncat specs/498-x/a\nspecs/498-x/a was read\n```\n\
```sh\nfoo specs/498-x/a\n```\n\
````json\n{\"a\": \"specs/498-x/a\"}\n```\nspecs/498-x/a\n````\n\
specs/498-x/a\n\
## Review history\nspecs/498-x/a\n```sh\ncat specs/498-x/a\n```\n## Next\nspecs/498-x/a\n";
    let want = format!(
        "in F498/a, he said \"see specs/498-x/a\nand specs/498-x/b\" of F498/a\n\
> specs/498-x/a\n\
run `cat {find}` now\n\
<!-- SOURCE: GM NOTES -->\n```\ncat specs/498-x/a\n```\n<!-- END SOURCE -->\n\
```\n$ cat {find}\ncat {find}\nspecs/498-x/a was read\n```\n\
```sh\nfoo {find}\n```\n\
````json\n{{\"a\": \"F498/a\"}}\n```\nF498/a\n````\n\
F498/a\n\
## Review history\nspecs/498-x/a\n```sh\ncat specs/498-x/a\n```\n## Next\nF498/a\n"
    );
    assert_eq!(whole("docs/a.md", doc), want);
    assert_eq!(whole("docs/a.md", "none\n"), "none\n");
}

#[test]
fn code_is_turned_but_for_a_test_s_strings() {
    let code = "// of specs/498-x\nlet a = \"specs/498-x/a\";\n#[cfg(test)]\nlet a = \"specs/498-x/a\";\n// specs/498-x\n";
    let want =
        "// of F498\nlet a = \"F498/a\";\n#[cfg(test)]\nlet a = \"specs/498-x/a\";\n// F498\n";
    assert_eq!(whole("rust/a.rs", code), want);
    let fixture = "let a = \"specs/498-x/a\";\n";
    for path in [
        "rust/a/tests.rs",
        "rust/a/b_tests.rs",
        "rust/a/testkit.rs",
        "rust/a/case_tables/b.rs",
    ] {
        assert_eq!(whole(path, fixture), fixture, "{path}");
    }
    // a test module whose name does not say so, known by its first test; one that holds its own is code up to it
    let alone = format!("{fixture}#[test]\nfn a() {{}}\n");
    assert_eq!(whole("rust/a/held.rs", &alone), alone);
    let own = format!("{fixture}#[cfg(test)]\nmod t {{\n#[test]\nfn a() {{}}\n}}\n");
    assert!(whole("rust/a/held.rs", &own).starts_with("let a = \"F498/a\";\n"));
}

#[test]
fn a_line_the_caller_keeps_stays() {
    let doc = "specs/498-x\nspecs/499-x\n";
    let keep = |was: &str, is: &str| was.contains("498") && is == "F498\n";
    assert_eq!(
        text(doc, Kind::Markdown, &shared, &keep),
        "specs/498-x\nF499\n"
    );
}

#[test]
fn a_record_is_no_kind() {
    karo_project::testkit::shop();
    for path in [
        ".tooling/logs/a.md",
        "docs/process/X/history.md",
        "docs/process/X/measurements/a.md",
        "specs/498-x/request.md",
        "specs/498-x/archive/tasks-done/1.md",
        "rust/a/fixtures/a.rs",
        "specs/498-x/tasks-done.md",
        "specs/498-x/notes.txt",
        "docs/a.json",
    ] {
        assert_eq!(kind(path), None, "{path}");
    }
    let code = |comment, reader| {
        Some(Kind::Code {
            comment,
            test: false,
            reader,
        })
    };
    for (path, want) in [
        ("CLAUDE.md", Some(Kind::Markdown)),
        ("rust/a.rs", code("//", Reader::Code)),
        ("scripts/a.sh", code("#", Reader::Shell("$"))),
        ("Makefile", code("#", Reader::Shell("$$"))),
        ("scripts/make/x.mk", code("#", Reader::Shell("$$"))),
        ("scripts/a.py", code("#", Reader::Code)),
        (".settings/a.json", code("#", Reader::Code)),
        (".settings/a.json", code("#", Reader::Code)),
        ("ledgers/buildings/types.json", code("#", Reader::Human)),
        ("ledgers/buildings/types.json", code("#", Reader::Human)),
    ] {
        assert_eq!(kind(path), want, "{path}");
    }
}
