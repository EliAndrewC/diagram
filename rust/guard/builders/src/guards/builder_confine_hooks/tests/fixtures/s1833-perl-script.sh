cd /karo/.worktrees/b13; cat > /tmp/standalone-s1817-e3.pl <<'EOP'
undef $/;
sub ed { my($f,@p)=@_; open F,$f or die; $_=<F>; close F; while(my($a,$b)=splice(@p,0,2)){ my $i=index($_,$a); die "missing in $f: $a" if $i<0; substr($_,$i,length $a)=$b } open F,">$f"; print F $_; close F }
ed("rust/gate/crates/lane_dispatch/src/dispatch/run/landing.rs",
"(its tasks.md, its parts and its archive) on `branch` under\n// `common`, by one `git grep`; none where git cannot run.",
"(its tasks.md, its parts and its archive) on `branch` under\n// `common`, by one `git grep`, and those of its finished tasks that are files of their own ([`filed`]); none where git cannot run.",
<<'A',<<'B',
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|l| l.split_once(']').map(|(_, id)| id.trim().to_owned()))
        .collect()
}
A
    let mut ids = filed(common, branch, feature);
    let lines = String::from_utf8_lossy(&out.stdout);
    ids.extend(
        lines
            .lines()
            .filter_map(|l| l.split_once(']').map(|(_, id)| id.trim().to_owned())),
    );
    ids
}

// The ids of feature `feature`'s finished tasks that have a file of their own on `branch`; of the standalone ones, for their key.
fn filed(common: &Path, branch: &str, feature: &str) -> Vec<String> {
    let Ok(home) = lookup::feature(lookup::At::Rev(common, branch), feature) else {
        return Vec::new();
    };
    let files = task_view::of_named(common, branch, &home.name);
    let done = files.iter().filter(|f| !f.open);
    done.map(|f| task_view::own_id(f).to_owned()).collect()
}
B
"use karo_lane::pool_hold::run::Run;\n","use karo_lane::pool_hold::run::Run;\nuse karo_records::features::{lookup, task_view};\n") if 0;
EOP
echo; perl -e '
undef $/;
sub ed { my($f,@p)=@_; open F,$f or die; $_=<F>; close F; while(@p){ my($a,$b)=splice(@p,0,2); my $i=index($_,$a); die "missing in $f: $a" if $i<0; substr($_,$i,length $a)=$b } open F,">$f"; print F $_; close F }
sub rd { open G,$_[0]; my $x=<G>; close G; $x }
my $q=chr(39);
my $L="rust/gate/crates/lane_dispatch/src/dispatch/run/landing.rs";
ed($L,"by one `git grep`; none where git cannot run.","by one `git grep`, and those of its finished tasks that have a file of their own ([`filed`]); none where git\n// cannot run.",
"    String::from_utf8_lossy(&out.stdout)\n        .lines()\n        .filter_map(|l| l.split_once(${q}]${q}).map(|(_, id)| id.trim().to_owned()))\n        .collect()\n}\n",
"    let mut ids = filed(common, branch, feature);
    let lines = String::from_utf8_lossy(&out.stdout);
    let boxes = lines.lines().filter_map(|l| l.split_once(${q}]${q}));
    ids.extend(boxes.map(|(_, id)| id.trim().to_owned()));
    ids
}

// The ids of feature `feature`${q}s finished tasks that have a file of their own on `branch`; the standalone ones, for their key.
fn filed(common: &Path, branch: &str, feature: &str) -> Vec<String> {
    let Ok(home) = lookup::feature(lookup::At::Rev(common, branch), feature) else {
        return Vec::new();
    };
    let files = task_view::of_named(common, branch, &home.name);
    let done = files.iter().filter(|f| !f.open);
    done.map(|f| task_view::own_id(f).to_owned()).collect()
}
","use karo_lane::pool_hold::run::Run;\n","use karo_lane::pool_hold::run::Run;\nuse karo_records::features::{lookup, task_view};\n");
my $W="rust/guard/shared/lane/src/wait_for.rs";
ed($W,"use karo_lane_facts::wait_cond::{parse, Cond};\n","use karo_lane_facts::wait_cond::{parse, Cond};\nuse karo_records::features::lookup;\nuse karo_text::py_text::is_standalone;\n",
"archive) for a column-0 box of each id, open or ticked.","archive) for a column-0 box of each id, open or ticked; one with no box there is looked up as a file of its own.",
"    let found = |t: &String| {\n","    let filed = |t: &String| {
        let word = if is_standalone(t) {
            t.clone()
        } else {
            format!(\"F{feature}.{t}\")
        };
        lookup::task(lookup::At::Rev(common, DEVELOP), &word).is_ok()
    };
    let found = |t: &String| {\n",
"                    == Some(t.as_str())\n            })\n","                    == Some(t.as_str())\n            })\n            || filed(t)\n");
my $T="rust/guard/shared/lane/src/wait_for/tests.rs";
ed($T,"        assert_eq!(held(\"on-develop:483 T40\"), None);\n    }\n","        assert_eq!(held(\"on-develop:483 T40\"), None);
    }

    // Catches a wait on a task that is a file of its own running to its ceiling though develop holds the file (S1817).
    // Asserts its rule.
    #[test]
    fn a_task_with_a_file_of_its_own_is_found_on_develop() {
        let t = TempDir::new(\"wait-for-on-develop-file\");
        let (tree, common) = real(&t);
        let files = [
            (\"specs/open/features/483-x/tasks/F483.T38.md\", \"x\\n\"),
            (\"specs/open/standalone-tasks/S7.md\", \"x\\n\"),
            (\"specs/closed/standalone-tasks/S8.md\", \"x\\n\"),
        ];
        let sha = commit(&tree, &files, \"files\");
        set(&tree, \"refs/heads/develop\", &sha);
        let held = |cond: &str| holds(&common, &parse(cond).unwrap().unwrap()).unwrap();
        assert!(held(\"on-develop:483 T38\").is_some());
        assert!(held(\"on-develop:standalone S7 S8\").is_some());
        assert_eq!(held(\"on-develop:standalone S7 S9\"), None);
        assert_eq!(held(\"on-develop:483 T39\"), None);
    }
");
my $R="rust/gate/crates/lane_dispatch/src/dispatch/run/tests.rs";
ed($R,"// Asserts its rule.\n#[test]\nfn a_list_set_again_before","// Catches a run list of tasks with files of their own never said to have landed (S1817).
// Asserts its rule.
#[test]
fn a_finished_task_with_a_file_of_its_own_counts_as_ticked() {
    let (t, common) = repo(\"s1817-landed\");
    for at in [
        \"open/features/477-lane/tasks/F477.T1\",
        \"open/features/477-lane/tasks/closed/F477.T2\",
        \"open/standalone-tasks/S3\",
        \"closed/standalone-tasks/S4\",
    ] {
        let id = at.rsplit(${q}/${q}).next().unwrap();
        let file = t.path().join(format!(\"specs/{at}.md\"));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, format!(\"---\\nid: {id}\\ntitle: a\\n---\\n\")).unwrap();
    }
    git(t.path(), &[\"add\", \"-A\"]);
    git(t.path(), &[\"commit\", \"-q\", \"-m\", \"tasks\"]);
    git(t.path(), &[\"branch\", \"develop\"]);
    let on = |key: &str, id: &str| ticked_on(&common, \"develop\", key, &[id.to_owned()]);
    assert!(on(\"477\", \"T2\") && on(\"standalone\", \"S4\"));
    assert!(!on(\"477\", \"T1\") && !on(\"standalone\", \"S3\"));
    run_list(&common, &[\"standalone S4\", \"477 T2\"], \"u1\");
    assert_eq!(landed(&common, \"2026-12-25T23:00:00Z\").len(), 2);
}

// Asserts its rule.
#[test]
fn a_list_set_again_before");
my $B="scripts/container/research-any.md";
ed($B,"one with a file of its own by `make tick F=<feature, or standalone> T=<task> NOTE=\"<what was\n  verified>\"`, and commit.",
"and commit. A standalone task, `S<n>`, is not taken by `make tick` yet (S1759):\n  add `verify: <what was verified>` to its header and `git mv` its file to `specs/closed/standalone-tasks/`.");
'; git diff --stat; git grep -n "fn verify\|closed/standalone" -- rust/gate/crates/land_filing/src | grep -v tests | head