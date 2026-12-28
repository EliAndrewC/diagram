// The band's verdict on each kind of call: each stop-point step let through, each other kind refused.

use serde_json::json;

use serde_json::Value;

use super::{At, Band, MAKE};

// The handoff the cap's exit allows in these tests: outside /tmp, so a redirect to it passes as the handoff alone.
const HANDOFF: &str = "/c/.git/l7r-handoffs/T1-build.md";

// Whether `p` is the handoff the cap's exit allows.
fn is_handoff(p: &str) -> bool {
    p == HANDOFF
}

fn judge(tool: &str, ti: &Value) -> Band {
    let at = At {
        cwd: Some("/t"),
        home: "/home/b",
        handoff: &is_handoff,
        own: None,
    };
    super::judge(tool, ti, &at)
}

fn bash(cmd: &str) -> Band {
    judge("Bash", &json!({"command": cmd}))
}

#[test]
fn a_redirect_lands_only_under_tmp_or_in_the_handoff() {
    // Asserts BUILDER_CONTEXT_CAP.wrap_up_band.
    for cmd in [
        "make decide F=451 T=T1 > /tmp/t1-decide.log 2>&1",
        "make builder-checks >/dev/null 2>&1; tail -3 /tmp/claude-1000/-diagram/s/scratchpad/t1.log",
        "grep -n x /t/a.rs > /tmp/claude-1000/-diagram/s/scratchpad/t1-hits.txt",
        "make plan-delta F=451 2>/dev/null | tail -5",
        &format!("grep -c x /t/a.rs >> {HANDOFF}"),
        // a quoted `>` is no redirect
        "grep 'a > b.rs' /t/f",
        "make decide > \"/tmp/t1 decide.log\" 2>&1",
        "D=/tmp/x; grep x a > \"$D/h.txt\"",
        "make task-add F=451 TITLE=\"x -> y.rs, found by T1\"",
        // A `>& FILE` and a `cd`'s or `pushd`'s redirect are judged by where the walk places them.
        "tail -n 0 x >& /tmp/t460-x.log",
        "grep x a >&/tmp/t460-y.log",
        "cd /t > /tmp/t460-cd.log && make decide",
        "pushd /t >> /tmp/t460-pushd.log",
        "cd /tmp && cd /t > t460-before.log",
    ] {
        assert!(allowed(&bash(cmd)), "{cmd}");
    }
    let why = "(in the band a redirect lands only under /tmp, in the handoff or in the report)";
    for (cmd, place) in [
        (
            "tail -n 0 x > /t/rust/guard/src/a.rs",
            "/t/rust/guard/src/a.rs",
        ),
        ("grep '' a > b.rs", "/t/b.rs"),
        ("cd /t && make decide > rust/x.rs", "/t/rust/x.rs"),
        ("head -1 a >> /tmp/../diagram/x.rs", "/diagram/x.rs"),
        (
            "grep -c x a > /c/.git/l7r-handoffs/T2-other.md",
            "/c/.git/l7r-handoffs/T2-other.md",
        ),
        // a name no one assigns is empty, as bash reads it
        ("grep x a > $NOWHERE/b.rs", "/b.rs"),
        (
            "grep x a > $(head -1 p)/b.rs",
            "a place the guard cannot resolve",
        ),
        ("tail -n 0 x >& /t/rust/a.rs", "/t/rust/a.rs"),
        ("grep x a >&b.rs", "/t/b.rs"),
        // a `cd`'s redirect opens where the shell stood before it moved
        ("cd /tmp > rust/a.rs && make decide", "/t/rust/a.rs"),
        ("pushd /t >> /c/a.rs", "/c/a.rs"),
    ] {
        let (got, want) = (bash(cmd), no(&format!("a redirect writing {place} {why}")));
        assert_eq!(got, want, "{cmd}");
    }
}

// The hand-in's own command, whose last step copies the report into place, passes whole; a copy anywhere else is refused by its
// place. Would catch the refusal nine builders met on 2026-12-28, each sending its report's text again, and a copy over source.
#[test]
fn a_copy_lands_only_where_a_redirect_may() {
    // Asserts BUILDER_CONTEXT_CAP.wrap_up_band.
    for cmd in [
        &format!("cd /t && timeout 170 make builder-done T=S1 F=standalone MSG=\"x\" && cp /tmp/s1-report.md {HANDOFF}"),
        "cp -f /t/a.rs /tmp/a.rs",
        "make builder-checks > /tmp/c.log 2>&1; rc=$?; [ $rc = 0 ] && test -s /tmp/c.log && git log --oneline -1",
    ] {
        assert!(allowed(&bash(cmd)), "{cmd}");
    }
    let why = "(in the band a copy lands only under /tmp, in the handoff or in the report)";
    for (cmd, place) in [
        ("cp /tmp/a.rs /t/rust/a.rs", "/t/rust/a.rs"),
        (
            "make builder-done && timeout 9 cp /tmp/a.rs rust/a.rs",
            "/t/rust/a.rs",
        ),
        ("cp -t /t/rust /tmp/a.rs", "/t/rust"),
        ("X=1 cp /tmp/a /tmp/../t/a.rs", "/t/a.rs"),
        (
            "cp /tmp/a $(head -1 p)/b.rs",
            "a place the guard cannot resolve",
        ),
    ] {
        let (got, want) = (bash(cmd), no(&format!("a copy writing {place} {why}")));
        assert_eq!(got, want, "{cmd}");
    }
}

fn allowed(b: &Band) -> bool {
    matches!(b, Band::Allowed(_))
}

fn no(what: &str) -> Band {
    Band::Refused(what.to_owned())
}

#[test]
fn each_stop_point_step_is_let_through() {
    // Asserts BUILDER_CONTEXT_CAP.wrap_up_band.
    for &goal in MAKE {
        let cmd = format!("cd /t && export SPECIFY_FEATURE=451-x SPECIFY_FEATURE_DIRECTORY=specs/open/features/451-x && make {goal} F=451 T=T1");
        assert!(allowed(&bash(&cmd)), "{goal}");
    }
    for cmd in [
        "git status --short",
        "git -C /t diff --stat",
        "git --no-pager -c core.pager=cat diff",
        "cd /t && L7R_BLOCKS=none make plan-delta F=451 > /tmp/t1-delta.log 2>&1; tail -5 /tmp/t1-delta.log",
        "make builder-checks CRATE=\"rust/guard\" 2>&1 | grep -E 'FAILED|result' | head -20",
        "make task-add F=451 TITLE=\"the band; found by T1, see `make decide`\"",
        "make decide F=451 T=T1 # then the review",
        // The wait for that review's reply, bare and as the brief's foreground rule spells a wait.
        "make wait-reply FORM=plan-review OUTPUT=/tmp/claude-1/tasks/a.output REPLY=/tmp/claude-1/t1-review.md",
        "cd /t; timeout 170 make -s wait-reply FORM=plan-review OUTPUT=/tmp/a.output REPLY=/tmp/r.md 2>&1 | tail -3",
        // The hand-in, the stop point's last step.
        "cd /t && make builder-done T=T1 F=451 MSG=\"451 T1: the band\" GUARD=\"451 T1 the band edit\"",
        "T=T1",
    ] {
        assert!(allowed(&bash(cmd)), "{cmd}");
    }
    // what is let through is recorded as its command wrote it
    assert_eq!(
        bash("cd /t && make task-add F=451 TITLE=\"a b\""),
        Band::Allowed("cd /t; make task-add F=451 TITLE=\"a b\"".to_owned())
    );
    for tool in ["Read", "Grep"] {
        assert_eq!(judge(tool, &json!({})), Band::Allowed(tool.to_owned()));
    }
    let review = json!({"subagent_type": "spec-fidelity", "prompt": "  MODE 4: PLAN REVIEW of 3 changed block(s) of feature 451's plan"});
    let mut rule = review.clone();
    rule["subagent_type"] = json!("rule-check");
    assert!(allowed(&judge("Agent", &review)));
    assert!(allowed(&judge("Task", &review)));
    assert!(allowed(&judge("Agent", &rule)));
    rule["subagent_type"] = json!("plan-review");
    assert!(allowed(&judge("Agent", &rule)));
}

#[test]
fn every_other_kind_is_refused_naming_it() {
    // Asserts BUILDER_CONTEXT_CAP.wrap_up_band.
    for (cmd, what) in [
        ("make quick", "make quick"),
        ("cd /t && make decide F=1 T=T1 && make land", "make land"),
        ("make", "make .DEFAULT_GOAL"),
        ("cargo build", "`cargo build`"),
        ("make decide && rm -rf x", "`rm -rf x`"),
        ("make task-add TITLE=\"$(rm -rf z)\"", "`rm -rf z`"),
        ("bash -c \"make decide\"", "`bash -c \"make decide\"`"),
        // a quoted make target is no invocation: xargs is what runs
        ("xargs 'make decide'", "`xargs 'make decide'`"),
        ("git commit -m x", "`git commit -m x`"),
        ("git -C /t", "`git -C /t`"),
        ("git log --output=/t/x.rs", "`git log --output=/t/x.rs`"),
        ("git diff --output=/t/x.rs", "`git diff --output=/t/x.rs`"),
        ("popd", "`popd`"),
        ("", "an empty command"),
    ] {
        assert_eq!(bash(cmd), no(what), "{cmd}");
    }
    for (tool, ti, what) in [
        (
            "Edit",
            json!({"file_path": "/t/x.rs"}),
            "an Edit of /t/x.rs",
        ),
        (
            "Write",
            json!({"file_path": "/t/y.md"}),
            "a Write of /t/y.md",
        ),
        ("SendMessage", json!({"to": "a1"}), "a SendMessage call"),
        (
            "Agent",
            json!({"subagent_type": "claims-triage", "prompt": "MODE 4: PLAN REVIEW"}),
            "a dispatch of `claims-triage`",
        ),
        (
            "Agent",
            json!({"subagent_type": "spec-fidelity", "prompt": "MODE 1: an exception"}),
            "a dispatch of `spec-fidelity`",
        ),
        (
            "Agent",
            json!({"subagent_type": "general-purpose", "prompt": "build T2"}),
            "a dispatch of `general-purpose`",
        ),
    ] {
        assert_eq!(judge(tool, &ti), no(what));
    }
}

// The programs that only read pass the band, their redirects judged by place; each word that writes or runs a program,
// or that this reading does not know, is refused, naming the command.
#[test]
fn a_program_that_only_reads_passes_and_one_that_writes_is_refused() {
    // Asserts BUILDER_CONTEXT_CAP.wrap_up_band.
    for cmd in [
        "cut -d' ' -f1,3 /tmp/t82-a.log | sort -u | wc -l",
        "cat /t/specs/open/features/497-x/tasks.md | tr -s ' ' | head -3",
        "echo done; date +%H:%M:%S; ls -la /t/rust",
        "sed -n '10,40p' /t/a.rs",
        "sed -n -e '/^fn /,/^}/p' -e '$=' /t/a.rs 2>&1",
        "sed -E 's/(a|b)+/x/g; 1d; y/abc/xyz/' /t/a.rs > /tmp/t82-out.txt",
        "sed --quiet --expression='3,5{p;n}' --line-length 80 /t/a.rs",
        "sed -n '/x/I,+3p; \\,y,p; s,a,b,2p' /t/a.rs",
        "sed '/^#/ { :top; N; b top }; a after' /t/a.rs",
        "sed -nl 70 p /t/a",
        // a long option's value as the next word, a script in its cluster, an escaped delimiter, an unclosed `s`, an unclosed quote
        "sed --expression p /t/a",
        "sed -ep /t/a",
        "sed 's/a\\/b/c/' /t/a",
        "sed 's/a' /t/a",
        "sed -n '/a\\/b/p' /t/a",
        "sed -n p \"/t/a",
        "awk '$2 > 100 { print $1, $2 }' /tmp/t82-a.log",
        "awk -F, -v n=3 '{ if ($1 > n || $2 < 0) printf \"%s>\\n\", $3 }' /t/a.csv",
        "awk -F: -vx=1 -- '{print}' /t/a",
        "awk",
        "sort -k2,2n -t, /t/a.csv",
        "git diff --stat | cut -c1-80",
    ] {
        assert!(allowed(&bash(cmd)), "{cmd}");
    }
    for cmd in [
        "sed -i 's/a/b/' /t/a.rs",
        "sed -ni 's/a/b/' /t/a.rs",
        "sed --in-place=.bak 1d /t/a.rs",
        "sed -f /t/x.sed /t/a.rs",
        "sed -n 'w /t/b.rs' /t/a.rs",
        "sed 's/a/b/w /t/b.rs' /t/a.rs",
        "sed 's/.*/rm x/e' /t/a",
        "sed -e '1e rm x' /t/a",
        "sed 's' /t/a",
        "sed 'v' /t/a",
        "awk '{ print > \"/t/b.rs\" }' /t/a",
        "awk '{ print | \"sh\" }' /t/a",
        "awk 'BEGIN { system(\"rm x\") }'",
        "awk -i inplace '{print}' /t/a.rs",
        "awk --file=/t/x.awk /t/a",
        "sort -o /t/a.rs /t/a.rs",
        "sort -uo /t/a.rs /t/b",
        "sort --compress-program=sh /t/a",
        "date -s 12:00",
        "date --set=12:00",
    ] {
        // refused naming the command, as `shown` gives it back
        let (what, head) = (format!("{:?}", bash(cmd)), &cmd[..3]);
        let named = what.starts_with(&format!("Refused(\"`{head}"));
        assert!(named, "{cmd}: {what}");
    }
    // a read's redirect is judged by place, as every command's
    let why = "(in the band a redirect lands only under /tmp, in the handoff or in the report)";
    assert_eq!(
        bash("cat /tmp/t82-a > /t/rust/a.rs"),
        no(&format!("a redirect writing /t/rust/a.rs {why}"))
    );
}

// An Edit of the builder's own plan section - its unfilled stub or its written section, in its feature's open plan.md
// or a part it lists, in the tree its brief holds - passes; a source file, another task's section, a text standing in
// both, text not there, another feature's plan, a part no plan lists and a brief with no marker stay refused.
#[test]
fn an_edit_of_its_own_plan_section_passes_and_a_code_edit_is_refused() {
    // Asserts BUILDER_CONTEXT_CAP.wrap_up_band.
    use l7r_records::features::archive::plan_parts::{END, MARK};
    let dir = l7r_os::tempdir::TempDir::new("t82-band-plan");
    let tree = dir.path();
    let plan = tree.join("specs/open/features/497-x/plan.md");
    let part = tree.join("specs/open/features/497-x/plan/26-t81-to-t83.md");
    let unlisted = tree.join("specs/open/features/497-x/plan/27-t90.md");
    let other = tree.join("specs/open/features/498-y/plan.md");
    let sections = "### T81 the confine\n\nshared words\n\n### T82 (<why>)\n\nstub words\nshared words\n\n### T83 next\n\nlast\n";
    let listed = format!(
        "# Plan\n\n{MARK}\n- `plan/26-t81-to-t83.md`\n{END}\n\n### T84 written\n\nmy words\n"
    );
    for (p, text) in [
        (&plan, listed.as_str()),
        (&part, sections),
        (&unlisted, sections),
        (&other, sections),
    ] {
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
    let brief = format!(
        "BUILDER-BRIEF 497 T82,T84 KIND=fix JOBS=1 TREE={}\nSTOP POINT (fix): x",
        tree.display()
    );
    let own = super::plan::Own::of(&brief).unwrap();
    let edit = |file: &std::path::Path, old: &str| {
        let at = At {
            cwd: Some("/t"),
            home: "/home/b",
            handoff: &is_handoff,
            own: Some(&own),
        };
        let ti = json!({"file_path": file, "old_string": old, "new_string": "x"});
        super::judge("Edit", &ti, &at)
    };
    assert_eq!(
        edit(&part, "stub words"),
        Band::Allowed("an Edit of its own plan section".to_owned())
    );
    assert!(allowed(&edit(&part, "### T82 (<why>)\n\nstub")));
    assert!(allowed(&edit(&plan, "my words")));
    let source = tree.join("rust/a.rs");
    for (file, old) in [
        (&source, "stub words"),
        (&part, "shared words"),
        (&part, "### T83 next"),
        (&part, "absent"),
        (&part, ""),
        (&plan, "# Plan"),
        (&unlisted, "stub words"),
        (&other, "stub words"),
        (
            &tree.join("specs/open/features/497-x/gone/plan.md"),
            "stub words",
        ),
        (
            &tree.join("specs/open/features/497-x/tasks.md"),
            "stub words",
        ),
    ] {
        let want = no(&format!("an Edit of {}", file.display()));
        assert_eq!(edit(file, old), want, "{} {old:?}", file.display());
    }
    assert!(super::plan::Own::of("no marker\nSTOP POINT (fix): x").is_none());
    assert_eq!(own.tasks, ["T82", "T84"]);
}

// A task that is a file of its own has its section there: an Edit of its text passes, its stub or its written words, for a
// standalone task and a feature's. Its header and folded notes, another task's file, a finished one's, one whose header
// cannot be read and another feature's stay refused.
#[test]
fn an_edit_of_a_task_s_own_file_passes_past_its_header_and_notes_alone() {
    // Asserts BUILDER_CONTEXT_CAP.wrap_up_band.
    let dir = l7r_os::tempdir::TempDir::new("s104-band-own-file");
    let tree = dir.path();
    let write = |at: &str, text: &str| {
        let p = tree.join("specs").join(at);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, text).unwrap();
        p
    };
    let file = |id: &str| {
        format!(
            "---\nid: {id}\ntitle: a title\ntype: Lane\nkind: local/tooling\n---\n      folded in: a note\n\n### {} (<why>)\n\nstub words\n\nwords under no heading of its own\n",
            id.rsplit('.').next().unwrap()
        )
    };
    let own_of = |marker: &str| {
        let brief = format!(
            "BUILDER-BRIEF {marker} KIND=fix JOBS=1 TREE={}",
            tree.display()
        );
        super::plan::Own::of(&brief).unwrap()
    };
    let edit = |own: &super::plan::Own, file: &std::path::Path, old: &str| {
        let at = At {
            cwd: Some("/t"),
            home: "/home/b",
            handoff: &is_handoff,
            own: Some(own),
        };
        let ti = json!({"file_path": file, "old_string": old, "new_string": "x"});
        allowed(&super::judge("Edit", &ti, &at))
    };
    let mine = write("open/standalone-tasks/S104.md", &file("S104"));
    let other = write("open/standalone-tasks/S105.md", &file("S105"));
    let done = write("closed/standalone-tasks/S106.md", &file("S106"));
    let broken = write("open/standalone-tasks/S107.md", "no header\n\nstub words\n");
    let alone = own_of("standalone S104,S106,S107");
    for (at, old, want) in [
        (&mine, "stub words", true),
        (&mine, "### S104 (<why>)", true),
        (&mine, "words under no heading", true),
        (&mine, "kind: local/tooling", false),
        (&mine, "folded in: a note", false),
        // the header's own `S104` too, so not every place is in the section
        (&mine, "S104", false),
        (&mine, "absent", false),
        (&mine, "", false),
        (&other, "stub words", false),
        (&done, "stub words", false),
        (&broken, "stub words", false),
    ] {
        assert_eq!(edit(&alone, at, old), want, "{} {old:?}", at.display());
    }
    let mine = write("open/features/498-y/tasks/F498.T06.md", &file("F498.T06"));
    let other = write("open/features/498-y/tasks/F498.T07.md", &file("F498.T07"));
    let theirs = write("open/features/499-z/tasks/F499.T06.md", &file("F499.T06"));
    let feature = own_of("498 T06");
    assert!(edit(&feature, &mine, "stub words"));
    assert!(!edit(&feature, &mine, "title: a title"));
    assert!(!edit(&feature, &other, "stub words"));
    assert!(!edit(&feature, &theirs, "stub words"));
}

// An escaped delimiter must not be read as the end of a sed script's part: `s/a\/b/c/` only reads, and a `w` flag past
// the escape still writes.
#[test]
fn a_sed_part_is_read_past_an_escaped_delimiter() {
    // Asserts BUILDER_CONTEXT_CAP.wrap_up_band.
    assert!(super::reads::reads("sed 's/a\\/b/c/' /t/a"));
    assert!(!super::reads::reads("sed 's/a\\/b/c/w /t/x' /t/a"));
}
