// Which shell writes are writes of a guard file: a script file's, one in scratch, one quoted in a program, and what is left alone.

use super::*;

#[test]
fn text_being_stored_names_a_guard_without_writing_one() {
    assert_eq!(
        v("cat >> /tmp/p.py <<'EOF'\n(root / 'scripts' / 'x-hooks.sh').write_text('y')\nEOF"),
        "ok"
    );
    assert_eq!(v("tee /tmp/p.py <<'EOF'\nopen('Makefile', 'w')\nEOF"), "ok");
    assert_eq!(
        v("cat > /tmp/p <<\"EOF\"\nopen('Makefile', 'w')\nEOF"),
        "ok"
    );
    assert_eq!(v("cat > /tmp/p <<\\EOF\nopen('Makefile', 'w')\nEOF"), "ok");
    assert_eq!(
        v("cat > /tmp/p <<EOF\nopen('Makefile', 'w')\nEOF"),
        "guard-write"
    );
    assert_eq!(
        v("python3 - <<'EOF'\n(root / 'x-hooks.sh').write_text('y')\nEOF"),
        "guard-write"
    );
    assert_eq!(v("cat >> Makefile <<'EOF'\nx\nEOF"), "guard-write");
    assert_eq!(
        v("cat <<'EOF' | python3\nopen('Makefile', 'w')\nEOF"),
        "guard-write"
    );
    assert_eq!(
        v("cat > /tmp/x.py <<'EOF'\nopen('Makefile', 'w')\nEOF\npython3 /tmp/x.py"),
        "guard-write"
    );
    assert_eq!(v("cat <<'EOF'\nopen('Makefile', 'w')\nEOF"), "ok");
    assert_eq!(
        v("S=/tmp/a; cat >> $S/p.py <<'EOF'\n('x-hooks.sh').write_text('y')\nEOF"),
        "ok"
    );
    assert_eq!(
        v("cat > /tmp/x.py <<'EOF' && python3 /tmp/x.py\nopen('Makefile', 'w')\nEOF"),
        "guard-write"
    );
    assert_eq!(
        v("cat > /tmp/g_1.py <<'EOF'\nopen('Makefile', 'w')\nEOF\npython3 /tmp/g_*.py"),
        "guard-write"
    );
}

#[test]
fn the_storing_target_is_a_plain_word_and_the_terminator_is_as_bash_reads_it() {
    let body = "open('Makefile', 'w')";
    assert_eq!(
        v(&format!("cat > >(bash) <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("tee >(bash) >/dev/null <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("cat > $(mktemp) <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("S=$(pwn); cat > $S/x <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(v(&format!("tee -a /tmp/a $S/b <<'EOF'\n{body}\nEOF")), "ok");
    for (opener, end) in [
        ("'END-MSG'", "END-MSG"),
        ("\"END MSG\"", "END MSG"),
        ("\\EOF.1", "EOF.1"),
    ] {
        let stored = format!("cat > /tmp/x <<{opener}\n{body}\n{end}");
        assert_eq!(v(&stored), "ok", "{stored}");
        let run_on = format!("cat > /tmp/x <<{opener}\na\n{end}\n{body}\n{end}");
        assert_eq!(v(&run_on), "guard-write", "{run_on}");
    }
    // bash takes a backslash out of this delimiter, so the text may end sooner than its spelling says
    assert_eq!(
        v(&format!("cat > /tmp/x <<\"E\\\\F\"\n{body}\nE\\\\F")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("PATH=/x; cat > /tmp/f <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("LD_PRELOAD=/x; cat > /tmp/f <<'EOF'\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!(
            "work_dir=/x; S=/y; cat > $S/f <<'EOF'\n{body}\nEOF"
        )),
        "ok"
    );
    assert_eq!(v(&format!("cat <<'EOF' > ${{S}}/x\n{body}\nEOF\n")), "ok");
    assert_eq!(v(&format!("cat > /tmp/x <<-'EOF'\n{body}\n\tEOF")), "ok");
    assert_eq!(
        v(&format!("cat > /tmp/x <<'EOF'\n{body}\n\tEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("cat > /tmp/x <<'EOF'\na\nEOF\n{body}\nEOF")),
        "guard-write"
    );
    assert_eq!(
        v(&format!("cat > /tmp/x <<-'EOF'\na\n\tEOF\n{body}\nEOF")),
        "guard-write"
    );
}

// A guard file read, named in stored text, or a file that is not a guard written, is left alone. `review-gate.sh` and its suite are
// among the last: neither is on the guard list (`guard_file_hooks::held`).
#[test]
fn a_guard_file_read_or_mentioned_and_a_non_guard_written_are_left_alone() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for cmd in [
        "cp Makefile /tmp/x",
        "cp scripts/hooks/a-hooks.sh /tmp/x",
        "grep -n x Makefile > /tmp/out",
        "sed -n 1,5p Makefile",
        "cat .claude/settings.json | head",
        "diff .settings/switches.toml /tmp/x > /tmp/d",
        "cat > /tmp/notes <<'EOF'\nMakefile .settings/switches.toml\nEOF",
        "sed -i s/a/b/ tests/hooks/test-a-hooks.sh",
        "python3 - <<'EOF'\nprint(open('Makefile').read())\nEOF",
        "cd .settings && cat switches.toml > /tmp/x",
        "chmod +x scripts/hooks/a-hooks.sh",
        "echo 'sed -i s/a/b/ Makefile'",
        "make guard-edit FILE=Makefile WHY=\"a reason here\"",
        "python3 - <<'EOF'\np='rust/guard/src/guards/make_only_hooks/tests.rs'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "python3 -c \"open('rust/guard/src/shared/tests/tree.rs','w').write('x')\"",
        "python3 -c \"open('rust/guard/src/guards/tests.rs','w').write('x')\"",
        "cd /x && python3 - <<'EOF'\np='scripts/gates/review-gate.sh'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "cd /x && python3 - <<'EOF'\np='tests/hooks/test-review-gate.sh'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "cat > scripts/gates/review-gate.sh <<'EOF'\nx\nEOF",
        "cd .claude && cat > settings.local.json <<'EOF'\nx\nEOF",
        "cd tests/hooks && cat > test-a-hooks.sh <<'EOF'\nx\nEOF",
        // the dispatcher's suite is no dispatcher, nor is a hooks suite's scratch directory the launcher
        "python3 - <<'EOF'\np='tests/hooks/test-l7r-guard.sh'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "sed -i s/a/b/ tests/hooks/test-l7r-guard.sh",
        "echo x > /tmp/l7r-hooks-suite-pair-hooks.sh-1/x",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}

#[test]
fn the_guards_own_sources_are_guard_writes_from_the_shell_but_their_tests_are_not() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    // the walk judges by `guard_file_hooks::held`
    for cmd in [
        "sed -i s/a/b/ rust/guard/src/guards/make_only_hooks.rs",
        "cat > scripts/hooks/l7r-guard.sh <<'EOF'\nx\nEOF",
        "cat > scripts/hooks/l7r-hook <<'EOF'\nx\nEOF",
        "cat > scripts/hooks/l7r-kept.sh <<'EOF'\nx\nEOF",
        "python3 - <<'EOF'\np='scripts/hooks/l7r-hook'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
        "cd rust/guard && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "cd rust/guard/src/shared && tee tree.rs",
        "cd rust/guard/shared/src && tee tree.rs",
        "sed -i s/a/b/ rust/guard/shared/text/src/env.rs",
        "cd rust/guard/shared && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        // a piece of the split shared crate
        "cd rust/guard/shared/queue/src && tee handout.rs",
        "cd rust/guard/shared/queue && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "sed -i s/a/b/ rust/guard/shared/hooks/src/guards/house_style_words.tsv",
        // a family of the split guard crate
        "cd rust/guard/session/src/guards && tee wake_calls_hooks.rs",
        "cd rust/guard/tree_rules && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "sed -i s/a/b/ rust/guard/run_state/src/guards/pair_hooks.rs",
        // four more families
        "cd rust/guard/command_rules/src/guards && tee no_poll_hooks.rs",
        "cd rust/guard/upkeep && cat >> Cargo.toml <<'EOF'\nx\nEOF",
        "cd rust/guard/builders/src/guards && tee pool_idle_hooks.rs",
        "cd rust/guard/questions && cat >> Cargo.toml <<'EOF'\nx\nEOF",
    ] {
        assert_eq!(v(cmd), "guard-write", "{cmd}");
    }
    for cmd in [
        "cat >> rust/guard/src/guards/make_only_hooks/tests.rs <<'EOF'\nx\nEOF",
        "cd rust/guard/src/shared/tests && tee tree.rs",
        "cd rust/guard/shared/lane/src/context && tee tests.rs",
        "cd rust/guard/questions/src/guards/wake_calls_hooks && tee tests.rs",
        "grep -n held rust/guard/src/guards/guard_file_hooks.rs",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}

// Catches a guard file that `guard_files::named` holds and `GUARD_FILE` leaves out, as `l7r-kept.sh` was: these writes the walk does not
// place, so the pattern alone judges them. The last form names the file by its own name after a `cd`, which catches one that `GUARD_NAMES`
// and `SOURCE_NAMES` leave out. Every file of the tree that the list holds is asked, so none of the lists can part from it.
#[test]
fn a_write_the_walk_cannot_place_is_a_guard_write_for_every_guard_file() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../..");
    let listed = std::process::Command::new("git")
        .args(["-C", root, "ls-files", "--cached", "--others"])
        .arg("--exclude-standard")
        .output()
        .unwrap();
    let files = String::from_utf8_lossy(&listed.stdout).into_owned();
    let held: Vec<&str> = files
        .lines()
        .filter(|p| l7r_paths::guard_files::named(&format!("/{p}")))
        .collect();
    for path in [
        "Makefile",
        ".claude/settings.json",
        "scripts/hooks/l7r-guard.sh",
        "scripts/hooks/l7r-kept.sh",
        "scripts/hooks/l7r-hook",
        ".settings/project/guards.toml",
    ] {
        assert!(held.contains(&path), "{path}");
    }
    let mut passed = Vec::new();
    for path in held {
        let (dir, base) = path.rsplit_once('/').unwrap_or((".", path));
        for cmd in [
            format!("find . -name x -exec sed -i s/a/b/ {path} \\;"),
            format!("D=$(git rev-parse --show-toplevel); sed -i s/a/b/ $D/{path}"),
            format!("uv run python - <<'EOF'\nopen('{path}','w').write('x')\nEOF"),
            format!("cd {dir} && cat > {base} <<'EOF'\nx\nEOF"),
        ] {
            if v(&cmd) != "guard-write" {
                passed.push(cmd);
            }
        }
    }
    assert!(passed.is_empty(), "{passed:#?}");
    // a suite whose name ends as a dispatcher's does is none
    let suite = "find . -name x -exec sed -i s/a/b/ tests/hooks/test-l7r-kept.sh \\;";
    assert_eq!(v(suite), "ok", "{suite}");
}

// A Python program run from a script file is read as one run from stdin is - the command's own heredoc that writes its path, else the
// file as it stands at the call - so a script that writes a guard file is a guard write, and one that only reads a guard file, or whose
// path is computed or absent, is left alone.
#[test]
fn a_script_file_that_writes_a_guard_file_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let d = l7r_os::tempdir::TempDir::new("make-only-t02");
    let s = d.display().to_string();
    let edit = "p='scripts/hooks/l7r-hook'; s=open(p).read()\nopen(p,'w').write(s)";
    std::fs::write(d.join("edit.py"), edit).unwrap();
    std::fs::write(
        d.join("read.py"),
        "print(open('scripts/hooks/l7r-hook').read())",
    )
    .unwrap();
    let join = "import pathlib\nroot = pathlib.Path('.')\nhook = (root / 'scripts' / 'house-style-hooks.sh').read_text()\nif \"gm-request.md\" in hook: pass\nopen('/tmp/t45-o', 'w').write(hook)";
    std::fs::write(d.join("join.py"), join).unwrap();
    let argv = "import subprocess\nold = ['scripts/hooks/l7r-guard.sh', '--only', 'x']\nsubprocess.run(old, input='{}')";
    for cmd in [
        format!("python3 {s}/edit.py"),
        format!("cat > {s}/fresh.py <<'EOF'\n{edit}\nEOF\npython3 {s}/fresh.py"),
    ] {
        assert_eq!(v(&cmd), "guard-write", "{cmd}");
    }
    for cmd in [
        format!("python3 {s}/read.py"),
        format!("cat > {s}/fresh2.py <<'EOF'\nprint(open('Makefile').read())\nEOF\npython3 {s}/fresh2.py"),
        "python3 $S/walk.py".to_owned(),
        format!("python3 {s}/absent.py"),
        // a guard file read through a join, and an argument list run, from a script file
        format!("python3 {s}/join.py"),
        format!("cat > {s}/join2.py <<'EOF'\n{join}\nEOF\npython3 {s}/join2.py"),
        format!("cat > {s}/argv.py <<'EOF'\n{argv}\nEOF\npython3 {s}/argv.py"),
    ] {
        assert_eq!(v(&cmd), "ok", "{cmd}");
    }
}

// What the interpreter readers must leave alone: a tee or a copy outside the guard files, a Python program that reads a guard file
// (where the shell stands in a guard directory too), one that reads a guard file and writes elsewhere, a shell or Perl body that only
// reads, a loop writing scratch.
#[test]
fn reads_and_writes_elsewhere_through_an_interpreter_are_left_alone() {
    for cmd in [
        "echo x | tee /tmp/t33/out.txt",
        "cp rust/guard/src/guards/make_only_hooks.rs /tmp/x",
        "cd rust/guard/src/guards && python3 -c \"print(open('make_only_hooks.rs').read()[:5])\"",
        "cd rust/guard/src/guards && python3 - <<'EOF'\nprint(open('make_only_hooks.rs').read())\nEOF",
        "python3 - <<'EOF'\nimport json\nd = json.load(open('.claude/settings.json'))\nprint(d)\nEOF",
        "python3 - <<'EOF'\ns = open('rust/guard/src/guards/make_only_hooks.rs').read()\nopen('/tmp/x', 'w').write(s)\nEOF",
        "python3 - <<'EOF'\nfrom pathlib import Path\nt = Path('Makefile').read_text()\nPath('/tmp/targets').write_text(t)\nEOF",
        "bash -c 'grep -n x Makefile'",
        "bash <<'EOF'\ncat Makefile > /tmp/x\nEOF",
        "for f in a b; do echo $f > /tmp/$f; done",
        "for f in Makefile .settings/switches.toml; do wc -l $f; done",
        "perl -ne 'print' Makefile",
        "sh -c 'echo hi'",
        // a hook run by subprocess, and a hook payload that names a file
        "python3 - <<'EOF'\nimport subprocess\nsubprocess.run(['scripts/hooks/a-hooks.sh', 'pretool'], input='{}', text=True)\nEOF",
        "cd /tmp && python3 -c \"import json; print(json.dumps({'file_path': '/x/scripts/hooks/gate-hooks.sh'}))\"",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
}

// A guard file's name written in scratch is no guard write: a literal `/tmp` place, a `$(mktemp -d)` one, a copy of
// `rust/gate/crates/trials/work-budget.json` into a `$(mktemp -d ...)` preview, a scratch copy of a guard source, quoted or not, and a Python
// program's write standing in scratch. The same write is still judged by its name in a project tree, under a prefix nothing places
// (`$CLAUDE_PROJECT_DIR`, read as unassigned), and beside a write the walk cannot place or cannot see (a `find -exec`'s).
#[test]
fn a_guard_files_name_written_in_scratch_is_no_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.scratch_free.
    for cmd in [
        "printf x > /tmp/q/Makefile",
        "T=$(mktemp -d); git init -q $T; printf 'all:\\n' > $T/Makefile",
        "S=$(mktemp -d /tmp/t226/preview.XXXX); mkdir -p $S/dev; cp rust/gate/crates/trials/work-budget.json $S/rust/gate/crates/trials/work-budget.json",
        "cd /tmp/q && sed -i s/a/b/ Makefile",
        "cp /tmp/x /tmp/t42/src/rust/guard/src/guards/a.rs",
        "printf 'all:\\n' > /tmp/q/Makefile",
        "sed -i 's/a/b/' /tmp/q/Makefile",
        "echo \"x\" > /tmp/q/Makefile 2>&1",
        "if true; then printf 'x' > /tmp/q/Makefile 2>/dev/null; fi",
        "echo x &>/tmp/q/Makefile",
        "cd /tmp/q && sed -i '491s|a = 0;|b|' rust/guard/src/guards/a_hooks.rs && sed -n 489,493p rust/guard/src/guards/a_hooks.rs",
        "cd /tmp/q && python3 -c \"import json;d=json.load(open('.settings/switches.toml'));json.dump(d,open('.settings/switches.toml','w'))\"",
    ] {
        let got = v(cmd);
        assert_eq!(got, "ok", "{cmd}");
    }
    for cmd in [
        "printf x > /diagram/.clones/s/Makefile",
        "echo x > $CLAUDE_PROJECT_DIR/Makefile",
        "F=$(ls); sed -i s/a/b/ $F/Makefile",
        "printf x > /tmp/q/Makefile; F=$(ls); sed -i s/a/b/ $F/Makefile",
        "cp Makefile /tmp/q/Makefile; ls | xargs sed -i s/a/b/ Makefile",
        "cp Makefile /tmp/q/Makefile; ls | xargs sed -i 's/a/b/' Makefile",
        "sed -i 's/a/b/' /tmp/q/Makefile; F=$(ls); sed -i 's/a/b/' $F/Makefile",
        "sed -i s/a/b/ /tmp/q/Makefile; cd $X && sed -i s/a/b/ Makefile",
        "cd /tmp/q && python3 -c \"open('Makefile','w')\"; ls | xargs python3 -c \"open('Makefile','w')\"",
        "python3 -c \"open('Makefile','w').write('x')\"",
        "cd /tmp/q && python3 -c \"import os; os.chdir('/diagram/.clones/s'); open('Makefile','w')\"",
        "cd /tmp/q && python3 - <<'EOF'\nimport os; os.chdir('/diagram/.clones/s'); open('Makefile','w')\nEOF",
        "cd /tmp/q && CDPATH=/diagram/.clones cd s && printf x > Makefile",
        "cd /tmp/q && CDPATH=/diagram/.clones cd s && cp /tmp/x Makefile",
        "cd /tmp/q && CDPATH=/diagram/.clones cd s && python3 -c \"open('Makefile','w')\"",
    ] {
        let got = v(cmd);
        assert_eq!(got, "guard-write", "{cmd}");
    }
}

// A builder's shell write of a guard's source in its own tree passes, and one that also writes a file that acts there at once, or another
// tree's guard, does not.
#[test]
fn a_builders_write_of_a_guards_source_in_its_tree_passes() {
    // Asserts GUARD_EDIT_STATES_REASON.builders_source_at_hand_in.
    let b = "cd /diagram/.worktrees/b6;";
    let py = "python3 - <<'E'\ndef sub(p,a,b):\n    s=open(p).read(); open(p,'w').write(s.replace(a,b))\nsub('rust/guard/src/lib.rs','a','b')";
    for (cmd, want) in [
        (format!("{b} sed -i s/a/b/ rust/guard/src/lib.rs"), "ok"),
        (format!("{b} {py}\nE"), "ok"),
        (
            format!("{b} {py}\nsub('Makefile','a','b')\nsub('scripts/make/a.mk','a','b')\nE"),
            "ok",
        ),
        (
            format!("{b} {py}\nsub('.claude/settings.json','a','b')\nE"),
            "guard-write",
        ),
        (
            format!("cd /w/.worktrees/coordinator; {py}\nsub('Makefile','a','b')\nE"),
            "guard-write",
        ),
        (
            format!("{b} sed -i s/a/b/ rust/guard/src/lib.rs scripts/hooks/l7r-hook"),
            "guard-write",
        ),
        (
            format!("cd /diagram/.worktrees/coordinator; {py}\nE"),
            "guard-write",
        ),
        (
            format!("{b} sed -i s/a/b/ ../coordinator/rust/guard/src/lib.rs"),
            "guard-write",
        ),
    ] {
        let got = v(&cmd);
        assert_eq!(got, want, "{cmd}");
    }
}

// Catches a `sed -i` of an ordinary file refused for the guard file that the next line only reads, and one that a `\` carries onto the
// next line, where the guard file stands, let through.
#[test]
fn a_sed_is_read_to_the_end_of_its_own_command() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let c = "cd /w;";
    for (cmd, want) in [
        (
            "sed -i 's/a/b/' notes.md\ngrep -n x scripts/make/a.mk",
            "ok",
        ),
        (
            "sed -i 's/a/b/' notes.md\nsed -i 's/a/b/' scripts/make/a.mk",
            "guard-write",
        ),
        (
            "sed -i 's/a/b/' notes.md \\\n  scripts/make/a.mk",
            "guard-write",
        ),
        (
            "find . -name x -exec sed -i s/a/b/ \\\n Makefile \\;",
            "guard-write",
        ),
    ] {
        assert_eq!(v(&format!("{c} {cmd}")), want, "{cmd}");
    }
}

// A write into a scratch git worktree of a project repository is a guard write, since its commits reach that repository: the worktree
// on disk, its `.git` pointer read, and one the command itself makes, which no pointer shows yet, so a command naming a `worktree add`
// is judged by the file's name alone. Scratch beside it stays scratch.
#[test]
fn a_write_into_a_project_repositorys_worktree_in_scratch_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.scratch_free.
    let d = world("worktree");
    let place = l7r_os::tempdir::TempDir::new("guard-makeonly-worktree-place");
    let s = place.canonicalize().unwrap();
    l7r_text::env::set("TMPDIR", std::env::temp_dir());
    std::fs::create_dir_all(d.join(".git/worktrees/w")).unwrap();
    std::fs::write(d.join(".git/worktrees/w/commondir"), "../..").unwrap();
    std::fs::create_dir_all(s.join("wt")).unwrap();
    std::fs::write(
        s.join("wt/.git"),
        format!("gitdir: {}/.git/worktrees/w\n", d.display()),
    )
    .unwrap();
    let w = s.join("wt").display().to_string();
    for cmd in [
        format!("printf x > {w}/Makefile"),
        format!("cp /tmp/x {w}/rust/guard/src/guards/a.rs"),
        format!("cd {w} && sed -i s/a/b/ Makefile"),
        format!("cd {w} && python3 -c \"open('Makefile','w')\""),
        "git -C /diagram/.clones/s worktree add --detach /tmp/q HEAD && printf x > /tmp/q/Makefile"
            .to_owned(),
    ] {
        let got = v(&cmd);
        assert_eq!(got, "guard-write", "{cmd}");
    }
    let beside = v(&format!("printf x > {}/Makefile", s.display()));
    assert_eq!(beside, "ok");
}

// A walked write named like a guard file that is none (a `GUARD_NAMES` suffix, not `named`) clears only the text pattern's hit on its
// own statement, never one beside it that the walk cannot see or place. Were the whole command cleared,
// `echo x > /tmp/q/rolls.py; find . -name Makefile -exec sed -i s/a/b/ Makefile \;` would pass.
#[test]
fn a_name_like_a_guard_files_clears_only_its_own_write() {
    let missed: Vec<(&str, &str)> = [
        "cp a /tmp/q/settings.json; ls | xargs sed -i s/a/b/ .claude/settings.json",
        "cp a web/settings.json; ls | xargs sed -i s/a/b/ .claude/settings.json",
        "printf x > web/settings.json; F=$(ls); sed -i s/a/b/ $F/.claude/settings.json",
        "echo x > /tmp/q/rolls.py; find . -name Makefile -exec sed -i s/a/b/ Makefile \\;",
        "cd /tmp/q && CDPATH=/diagram/.clones cd s && cp a web/settings.json; ls | xargs sed -i s/a/b/ .claude/settings.json",
    ]
    .map(|cmd| (cmd, "guard-write"))
    .into_iter()
    .chain(
        [
        "printf x > web/settings.json",
        "sed -i s/a/b/ web/settings.json",
        "echo x | tee web/settings.json",
        "cp a /tmp/q/settings.json; sed -i s/a/b/ web/settings.json",
        "echo x > /tmp/q/rolls.py && sed -i s/a/b/ /tmp/q/settings.json",
        ]
        .map(|cmd| (cmd, "ok")),
    )
    .filter(|(cmd, want)| v(cmd) != *want)
    .collect();
    assert_eq!(missed, Vec::<(&str, &str)>::new());
}

// A scratch write of a guard file's name is no guard write however long its statement: the hit pairs with the segment whole, so its last
// word, the path, is not lost to the walk's 120-character cut, which a long `TMPDIR` alone can reach. A long statement into a project
// tree stays a guard write.
#[test]
fn a_scratch_write_past_the_segments_cut_is_no_guard_write() {
    let deep = format!("/tmp/{}", "d".repeat(130));
    for cmd in [
        format!("printf x > {deep}/Makefile"),
        format!("sed -i s/a/b/ {deep}/Makefile"),
        format!("cp /tmp/x {deep}/rust/guard/src/guards/a.rs"),
    ] {
        assert!(cmd.chars().count() > 120);
        let got = v(&cmd);
        assert_eq!(got, "ok", "{cmd}");
    }
    let tree = v(&format!(
        "printf x > /diagram/.clones/s/{}/../Makefile",
        "d".repeat(130)
    ));
    assert_eq!(tree, "guard-write");
}

// The Python patterns read a program's code, not its string literals: a program that writes a plan and whose replacement text quotes
// `open('Makefile','w')` inside a double-quoted string names a guard file without writing one. The same calls as code, a literal that is
// the path of the write, and a mention beside a real write stay refused.
#[test]
fn a_python_write_quoted_in_a_programs_string_is_no_guard_write() {
    let plan = "p='specs/open/features/451-time-retro-and-efficiency/plan.md'\ns=open(p).read()";
    let mut got = Vec::new();
    for body in [
        "s=s.replace('x', \"a probe, open('Makefile','w') inside\")",
        "s=s.replace('x', \"Path('Makefile').write_text('y') as text\")",
        "s=s.replace('x', \"m = 'Makefile'; open(m, 'w')\")",
        "s=s.replace('x', '''a probe, open(\"Makefile\",\"w\")''')",
        "s=s.replace('x', \"\"\"\nm = '.settings/switches.toml'\nm.write_text('y')\n\"\"\")",
        "s=s.replace('x', \"a \\\" open('Makefile','w')\")",
        "s=s.replace('x', 'y')  # not open('Makefile','w')",
    ] {
        let cmd = format!("python3 - <<'EOF'\n{plan}\n{body}\nopen(p,'w').write(s)\nEOF");
        got.push((v(&cmd), "ok", cmd));
    }
    for body in [
        "open('Makefile','w').write('x')",
        "open( \"Makefile\" , mode='w')",
        "from pathlib import Path\nPath('Makefile').write_text('x')",
        "m = 'Makefile'\nopen(m, 'w')",
        "m = '.settings/switches.toml'\nm.write_text('y')",
        "s=s.replace('x', \"open('Makefile','w')\")\nopen('Makefile','w').write(s)",
        // a string the line ends before it closes is read to the line's end, as Python reads it, and one the program never closes to its end
        "s='unclosed\nopen('Makefile','w')",
        "open('Makefile','w')\ns='''never closed",
    ] {
        let cmd = format!("python3 - <<'EOF'\n{plan}\n{body}\nEOF");
        got.push((v(&cmd), "guard-write", cmd));
    }
    let wrong: Vec<_> = got.iter().filter(|(v, want, _)| v != want).collect();
    assert_eq!(wrong, Vec::<&(String, &str, String)>::new());
}

// Would catch: a guard file written by a path in pieces, no text of the command holding it whole. The first is what S1363 ran on
// 2026-12-27, let through with no reason given.
#[test]
fn a_guard_files_path_in_pieces_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let py = |body: &str| v(&format!("cd /x && python3 - <<'E'\n{body}\nE"));
    const SUB: &str = "def sub(p,prs):\n    t=open(p).read()\n    for a,b in prs: t=t.replace(a,b)\n    open(p,'w').write(t)\nG='rust/guard/'\n";
    for call in [
        "sub(G+'command_rules/src/guards/gate_hooks.rs',[('a b','c')])",
        "for p in ['run_state/src/guards/measure_hooks.rs']: sub(G+p,[])",
        "for c in crates: sub(f'{G}{c}/src/lib.rs',[])",
        "sub('scripts/'+'make/gate.mk',[])",
        "for p in ['run_state/src/guards/measure_hooks.rs']: sub('rust/guard/%s' % p,[])",
        "for c in crates: sub('rust/guard/{}/src/lib.rs'.format(c),[])",
    ] {
        assert_eq!(py(&format!("{SUB}{call}")), "guard-write", "{call}");
    }
    for call in [
        "sub(G+'command_rules/src/guards/gate_hooks/tests.rs',[])",
        "print(open(G+'command_rules/src/guards/gate_hooks.rs').read()); sub('docs/a.md',[])",
        "sub('rust/gate/crates/'+'core/src/lib.rs',[])",
        "for c in crates: print(open('rust/guard/%s/src/lib.rs' % c).read()); sub('docs/a.md',[])",
        // the root this program holds is no value of another path's place, which would start that path over
        "for c in crates: sub('rust/gate/crates/{}/src/lib.rs'.format(c),[])",
        "for c in crates: sub(f'rust/gate/crates/{c}/src/lib.rs',[])",
    ] {
        assert_eq!(py(&format!("{SUB}{call}")), "ok", "{call}");
    }
    for cmd in [
        "cd rust/guard && sed -i s/a/b/ command_rules/src/guards/gate_hooks.rs",
        "cd rust/guard && python3 -c \"open('command_rules/src/lib.rs','w')\"",
        "G=rust/guard; sed -i s/a/b/ $G/command_rules/src/lib.rs",
    ] {
        assert_eq!(v(cmd), "guard-write", "{cmd}");
    }
    // a program that joins no guard file's path is not read for one by the directory it stands in
    let cmd = "python3 -c \"open('/tmp/'+'o','w').write(','.join(x))\"";
    assert_eq!(classify_at(cmd, "/x/rust/guard/shared/os/src"), "ok");
}

// Would catch: a guard file written by a Perl, Ruby or Node program that joins its path from pieces, which passed with no reason until
// S2114; or a program refused that writes elsewhere, or only reads by a piece it computes.
#[test]
fn a_guard_files_path_in_pieces_of_another_language_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for cmd in [
        "perl -e 'my $G = \"rust/guard/\"; open(F, \">\", $G . \"os/src/a.rs\"); print F 1'",
        "perl -e '$G = \"rust/guard\"; open F, \">$G/os/src/a.rs\"'",
        "perl -e \"\\$G = 'rust/guard'; open(F, '>', \\\"\\$G/os/src/a.rs\\\")\"",
        "perl - <<'E'\nmy $G = '.settings/';\nfor my $n (@ARGV, 'switches.toml') { open(my $f, '>', \"$G$n\"); }\nE",
        "ruby -e 'G = \"rust/guard\"; File.write(\"#{G}/os/src/a.rs\", \"x\")'",
        "ruby - <<'E'\nG = 'rust/guard'\n%w[a b].each do |n|\n  File.open(\"#{G}/#{n}/src/a.rs\", 'w') { |f| f }\nend\nE",
        "node -e 'const g = \"rust/guard\"; fs.writeFileSync(`${g}/os/src/a.rs`, t)'",
        "node <<'E'\nconst g = 'rust/guard'\nfor (const n of names) {\n  const p = path.join(g, `os/src/${n}.rs`)\n  fs.writeFileSync(p, t)\n}\nE",
        "bash -c 'node -e \"fs.writeFileSync(\\\"Make\\\" + \\\"file\\\", t)\"'",
    ] {
        assert_eq!(v(cmd), "guard-write", "{cmd}");
    }
    for cmd in [
        "perl -e '$G = \"rust/gate/\"; open(F, \">\", $G . \"os/src/a.rs\")'",
        "perl -e '$G = \"rust/guard/\"; open(F, \"<\", \"$G$n/src/a.rs\"); print <F>'",
        "ruby -e 'G = \"rust/guard\"; ns.each { |n| puts File.read(\"#{G}/#{n}/src/a.rs\") }'",
        "node -e 'const g = \"rust/guard\"; names.map(n => fs.readFileSync(`${g}/${n}/src/a.rs`))'",
        "node -e 'process.chdir(\"/tmp\"); console.log(\"a\" + \"b\")'",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
    // standing among the sources, a word it joins is no file there, and a file it joins is one
    let there = |cmd: &str| classify_at(cmd, "/x/rust/guard/shared/os/src");
    assert_eq!(there("perl -e 'print \"a\" . \"b\", \",\"'"), "ok");
    assert_eq!(
        there("perl -e 'open(F, \">\", \"a\" . \".rs\")'"),
        "guard-write"
    );
}

// Would catch: a Perl edit of a test refused for a guard file its replacement text names, which no comment passed where the file was the
// root Makefile (S2055; the first three are commands of 2026-12-24 and 2026-12-26); or an edit of a guard file, or a program that opens one, let through.
#[test]
fn a_guard_file_named_in_a_perl_edits_text_is_no_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    for cmd in [
        "perl -0pi -e 's|    let x = world\\(\"a\"\\);\\n|    put(&root, \"Makefile\", \"quick:\\\\n\\\\t\\@true\\\\n\");\\n| or die' rust/gate/crates/task_add/src/task_add/tests/e2e.rs",
        "cd /tmp; perl -0pi -e '\ns|(  \\]) \\{\\n(  put\\(&root, \"Makefile\", &format!\\(\"q\"\\)\\);\\n\\})|$1},\"]\"),(q{$2|;\n' /diagram/x/tests/a.rs",
        "T=rust/guard/command_rules/src/guards/make_only_hooks/tests\nperl -0pi -e \"s|d=\\{\\{'tests':T\\+'/writes.rs','at':'Makefile'\\}\\}|d=[T+'/writes.rs','{HOOKS}.rs','Makefile']|; s/d\\['what'\\]/d[1]/; s/d\\['at'\\]/d[2]/\" $T/guard_writes.rs",
        "perl -pi -e 's|a|Path(\"Makefile\").write_text(y)|' tests/a.py",
        "perl -pi - a.md <<'E'\ns/a/'.settings\\/switches.toml'/;\nE",
    ] {
        assert_eq!(v(cmd), "ok", "{cmd}");
    }
    for cmd in [
        "perl -pi -e 's/a/\"b\"/' Makefile",
        "perl -pi -e 's/a/\"Makefile\"/' rust/guard/shared/os/src/log.rs",
        "perl -pi -e 's/a/b/; open(F, \">\", \"Makefile\")' a.md",
        "perl -pi -e 's/a/b/' a.md; python3 -c \"Path('Makefile').write_text(y)\"",
        "perl -pi -e 'BEGIN { @ARGV = (\"Makefile\") } s/a/b/' a.md",
    ] {
        assert_eq!(v(cmd), "guard-write", "{cmd}");
    }
}

// Would catch: a joined path's refusal that its reason does not clear, however the join is spelled, or that a marker among the pieces
// clears.
#[test]
fn a_reason_clears_the_refusal_of_a_path_in_pieces() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let d = world("pieces");
    for path in [
        "G+'command_rules/src/lib.rs'",
        "f'{G}command_rules/src/lib.rs'",
        "Path(G) / 'command_rules/src/lib.rs'",
        "os.path.join(G, 'command_rules/src/lib.rs')",
        "'%scommand_rules/src/lib.rs' % G",
        "'{}command_rules/src/lib.rs'.format(G)",
    ] {
        let cmd = |text: &str| {
            format!("python3 -c \"G='rust/guard/'; open({path},'w').write('{text}')\"")
        };
        let marked = run(&cmd("# GUARD_EDIT_OK: a reason here"), &d);
        assert!(refused(&marked, "GUARD FILE written"), "{path}: {marked:?}");
        let given = format!("{} # GUARD_EDIT_OK: a reason here", cmd("x"));
        assert!(run(&given, &d).is_empty(), "{path}");
    }
}

// Would catch: a program that writes a decision's `ident.json`, a guard file's path standing in it as text, refused as a write of that
// guard file. The first three are the shapes refused on 2026-12-24 (S1330).
#[test]
fn a_guard_file_named_in_the_data_a_program_writes_elsewhere_is_no_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    const HOOKS: &str = "rust/guard/command_rules/src/guards/make_only_hooks";
    let data = format!("import json\nT='{HOOKS}'\nd=[T+'/writes.rs','{HOOKS}.rs','Makefile']\n");
    let run = |write: &str| v(&format!("cd /x && python3 - <<'E'\n{data}{write}\nE"));
    for write in [
        "open('docs/process/A/ident.json','w').write(json.dumps(d,indent=2)+'\\n')",
        "p='docs/process/A/ident.json'; s=open(p).read()\ns=s.replace('\"tests\": []',json.dumps(d)); json.loads(s); open(p,'w').write(s)",
        "for i,w in [('A',1),('B',2)]:\n    p=f'docs/process/{i}/ident.json'; s=open(p).read()\n    open(p,'w').write(s+w)",
        "from pathlib import Path\nPath('docs/process/A/ident.json').write_text(json.dumps(d))",
        "def ed(p,a,b):\n    s=open(p).read(); assert a in s; open(p,'w').write(s.replace(a,b,1))\ned('docs/process/A/why.md','x',d[0])",
        "def fill(i,rows):\n    p='docs/process/'+i+'/ident.json'; open(p,'w').write(rows)\nfill('A',d[1])\nfill('B',d[1])",
    ] {
        assert_eq!(run(write), "ok", "{write}");
    }
    for write in [
        "open(d[1],'w').write('x')",
        "open('docs/process/A/ident.json','w').write('x'); open(d[2],'w').write('x')",
        "for i in ['A']: open(T+'/'+i,'w')",
        "def ed(p,s): open(p,'w').write(s)\ned('docs/process/A/why.md','x')\ned(d[1],'x')",
        "def ed(p,s): open(p,'w').write(s)\ned('docs/process/A/why.md','x')\ned(T+'/writes.rs','x')",
    ] {
        assert_eq!(run(write), "guard-write", "{write}");
    }
}

// Would catch: a guard's source written with no reason by a command that names only the rest of its path, the shell standing in
// `rust/guard` or going there from beside it. The program and the second `sed` are shapes the week's transcripts held on 2026-12-27.
#[test]
fn a_guards_source_named_from_where_the_shell_stands_is_a_guard_write() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let py = |body: &str| format!("python3 - <<'E'\n{body}\nE");
    let edit = |path: &str| {
        py(&format!(
            "p='{path}'\ns=open(p).read()\nopen(p,'w').write(s)"
        ))
    };
    let sed = |path: &str| format!("sed -i s/a/b/ {path}");
    for (at, cmd, want) in [
        ("rust/guard", sed("command_rules/src/lib.rs"), "guard-write"),
        (
            "rust/guard/shared/hooks/src",
            sed("timing.rs"),
            "guard-write",
        ),
        ("rust/guard/shared", edit("lane/src/a.rs"), "guard-write"),
        ("rust/guard/shared/os/src", edit("log.rs"), "guard-write"),
        (
            "rust",
            format!("cd guard && {}", sed("session/src/lib.rs")),
            "guard-write",
        ),
        (
            "rust/gate",
            format!("cd ../guard && {}", sed("session/src/lib.rs")),
            "guard-write",
        ),
        (
            "",
            format!("cd rust && cd guard && {}", sed("session/src/lib.rs")),
            "guard-write",
        ),
        ("rust/guard", sed("command_rules/src/a/tests.rs"), "ok"),
        ("rust/guard", sed("command_rules/README.md"), "ok"),
        (
            "rust/guard/shared/os/src",
            "cat log.rs > /tmp/a".to_owned(),
            "ok",
        ),
        ("rust/guard/shared/os/src", edit("log/tests.rs"), "ok"),
        ("rust/gate", sed("src/lib.rs"), "ok"),
        ("rust/guards", sed("src/lib.rs"), "ok"),
    ] {
        assert_eq!(classify_at(&cmd, &format!("/x/{at}")), want, "{at}: {cmd}");
    }
}

// Would catch: a program that stands among a guard's sources and writes none of them refused for a word in it, read as a file of that
// directory; or a file it does write there no longer counted, its name made of a placeholder, a glob or a directory.
#[test]
fn a_word_of_a_program_is_no_file_of_the_directory_it_stands_in() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let own = "def put(p,t): open(p,'w').write(t)\n";
    for (body, want) in [
        ("put('a/tests.rs', ','.join(x))", "ok"),
        ("put('a/tests.rs', x.rstrip('\\n').split('\\n')[0])", "ok"),
        ("put('a/tests.rs', x.encode('utf-8'))", "ok"),
        ("put('log.rs', ','.join(x))", "guard-write"),
        ("for n in x: put(f'{n}', '')", "guard-write"),
        ("for n in glob('*'): put(n, '')", "guard-write"),
        ("for n in x: put('log/'+n, '')", "guard-write"),
    ] {
        let cmd = format!("python3 - <<'E'\n{own}{body}\nE");
        for at in ["src", "src/log"] {
            let at = format!("/x/rust/guard/shared/os/{at}");
            assert_eq!(classify_at(&cmd, &at), want, "{at}: {body}");
        }
    }
    // a directory on disk holds the files a program lists there, though the word alone is spelled like any other
    let d = world("words");
    let src = d.join("rust/guard/shared/os/src");
    std::fs::create_dir_all(src.join("inner")).unwrap();
    let asks = |word: &str| {
        let body = format!("for p in pathlib.Path('{word}').iterdir(): p.write_text('')");
        super::super::interp::program_names_guard(&body, src.to_str(), true)
    };
    let kept = super::super::interp::program_names_named("open(p,'w')", src.to_str());
    assert_eq!((asks("inner"), asks("outer"), kept), (true, false, false));
}

// Would catch: a script that only counts refused as a write of a make file it names, as S862's `count.py` was (S2340), with a comment
// or without; or the same script no longer refused once it writes that file.
#[test]
fn a_script_that_only_reads_writes_no_guard_file_it_names() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let d = world("counts");
    let script = d.join("count.py");
    let reads = "import subprocess, sys\ndef g(*a):\n    return subprocess.run(['git', '-C', sys.argv[1], *a], text=True).stdout\n\
        for line in open('/x/log'):\n    print('the files it moved', line.startswith(('scripts/make/a.mk', 'Makefile')))\n";
    let judged = |text: &str, note: &str| {
        std::fs::write(&script, text).unwrap();
        let cmd = format!(
            "timeout 170 python3 -I {} /x 2026-11-28{note}",
            script.display()
        );
        classify_at(&cmd, d.to_str().unwrap())
    };
    // the comment is taken, where a write of the project's Makefile would refuse it (`root-makefile-comment`)
    let note = " # GUARD_EDIT_OK: the script only reads";
    assert_eq!(judged(reads, ""), "ok");
    assert_eq!(judged(reads, note), "guard-edit-ok");
    for write in [
        "open('Makefile', 'w').write('x')",
        "p = 'scripts/make/a.mk'\nopen(p, 'a')",
        "subprocess.run(['sed', '-i', 's/a/b/', 'Makefile'])",
        "g('checkout', '--', 'Makefile')",
    ] {
        assert_ne!(judged(&format!("{reads}{write}\n"), ""), "ok", "{write}");
    }
}

// Would catch: a held file written by the program a Python program runs passed, since its name was read as data (S2797); or a held file
// that program only reads or runs refused.
#[test]
fn a_held_file_a_subprocess_writes_is_written() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let wrong: Vec<_> = [
        (
            "subprocess.run(['sed','-i','s/a/b/','.claude/settings.json'])",
            true,
        ),
        (
            "c = ['cp', '/tmp/x', 'Makefile']\nsubprocess.run(c, check=True)",
            true,
        ),
        ("subprocess.check_call(['tee', 'Makefile'], stdin=f)", true),
        ("subprocess.run(['cp', 'Makefile', '/tmp/x'])", false),
        ("subprocess.run(['make', '-f', 'Makefile', 'help'])", false),
        (
            "subprocess.run(['sed', '-i', 's/a/b/', '/tmp/q/Makefile'])",
            false,
        ),
    ]
    .iter()
    .filter(|(body, writes)| {
        let cmd = format!("python3 - <<'EOF'\nimport subprocess\n{body}\nEOF");
        (v(&cmd) == "guard-write") != *writes
    })
    .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
}

// Would catch: a held file written by a command that a Python program spells passed, since the file was no literal of its own (S2801); or
// such a command that writes none refused.
#[test]
fn a_held_file_a_program_s_command_writes_is_written() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let d = guarded("by-command");
    let here = d.to_str().unwrap();
    let wrong: Vec<_> = [
        ("os.system('sed -i s/a/b/ Makefile')", true),
        (
            "subprocess.run(['bash','-c','sed -i s/a/b/ Makefile'])",
            true,
        ),
        ("subprocess.run('sed -i s/a/b/ Makefile', shell=True)", true),
        ("subprocess.run(['rm','-r','scripts/make'])", true),
        (
            "subprocess.run(['cp','/tmp/rust.mk','-t','scripts/make'])",
            true,
        ),
        (
            "S='sed'\nsubprocess.run([S,'-i','s/a/b/','Makefile'])",
            true,
        ),
        (
            "subprocess.run([*pre,'sed','-i','s/a/b/','Makefile'])",
            true,
        ),
        (
            "def sh(c):\n    subprocess.run(c, shell=True)\nsh('rm -r scripts/make')",
            true,
        ),
        (
            "os.system(\"python3 -c \\\"open('Makefile','w')\\\"\")",
            true,
        ),
        ("os.system('cat Makefile')", false),
        ("os.system('cp Makefile /tmp/x')", false),
        ("subprocess.run(['cp','Makefile',to])", false),
        ("subprocess.run(['rm','-r','docs'])", false),
        (
            "subprocess.run('sed -i s/a/b/ Makefile', shell=True, cwd='/tmp/q')",
            false,
        ),
        ("d = tempfile.mkdtemp()\nos.system(f'cp /tmp/x {d}/Makefile')", false),
        ("d = tempfile.mkdtemp()\nos.system(f'echo x > {d}/Makefile')", false),
        ("d = tempfile.mkdtemp()\nos.chdir(d)\nos.system('echo x > Makefile')", false),
        ("d = tempfile.mkdtemp()\nsubprocess.run('git init && echo x > Makefile', shell=True, cwd=d)", false),
        ("os.system('echo x > Makefile')\nos.chdir(tempfile.mkdtemp())", true),
        ("os.chdir('docs')\nos.system('echo x > ../Makefile')", true),
        ("r = os.path.join(tempfile.mkdtemp(), 'repo')\nos.system(f'echo x > {r}/Makefile')", false),
        ("r = Path(tempfile.mkdtemp()) / 'repo'\nsubprocess.run('echo x > Makefile', shell=True, cwd=r)", false),
        ("d = tempfile.mkdtemp()\nd = tempfile.mkdtemp()\nos.system(f'echo x > {d}/Makefile')", false),
        ("print('sed -i s/a/b/ Makefile')", false),
    ]
    .iter()
    .filter(|(body, writes)| {
        let cmd = format!("python3 - <<'EOF'\nimport os, subprocess\n{body}\nEOF");
        (classify_at(&cmd, here) == "guard-write") != *writes
    })
    .collect();
    assert!(wrong.is_empty(), "{wrong:?}");
    for (cmd, want) in [
        (
            "python3 -c \"import os; os.system('sed -i s/a/b/ Makefile')\"",
            "guard-write",
        ),
        (
            "bash -c 'python3 -c \"import os; os.system(\\\"rm -r scripts/make\\\")\"'",
            "guard-write",
        ),
        (
            "cd docs && python3 -c \"import os; os.system('sed -i s/a/b/ ../Makefile')\"",
            "guard-write",
        ),
        (
            "cd docs && python3 -c \"import os; os.system('rm a.md')\"",
            "ok",
        ),
        // a Perl, Ruby or Node program's commands too (S2812)
        (
            "perl -e 'system(\"sed -i s/a/b/ Makefile\")'",
            "guard-write",
        ),
        ("perl -e 'system(\"cat Makefile\")'", "ok"),
    ] {
        assert_eq!(classify_at(cmd, here), want, "{cmd}");
    }
}

// Would catch: a trailing comment passing a write of the Makefile that a Python program's command makes (S2801).
#[test]
fn no_comment_passes_a_makefile_a_program_s_command_writes() {
    // Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
    let d = guarded("by-command-comment");
    let refused = |run: &str| {
        let cmd = format!("python3 -c \"import os; os.system('{run}')\" # GUARD_EDIT_OK: a reason of several words");
        let input = json!({"tool_input": {"command": cmd}, "cwd": d.to_str().unwrap()});
        let event = Event {
            name: "PreToolUse".to_owned(),
            input,
        };
        let ctx = Ctx {
            tree: d.to_path_buf(),
            here: d.to_path_buf(),
        };
        judge(&event, &Session::from_input(&event.input), &ctx)
            .iter()
            .any(|a| matches!(a, Answer::Refuse(text) if text.contains("no GUARD_EDIT_OK comment passes")))
    };
    assert!(refused("sed -i s/a/b/ Makefile"));
    assert!(!refused("sed -i s/a/b/ .claude/settings.json"));
}

// A repository with two make pieces, a guard's source, a folder of no guard file and one git ignores, and beside it in scratch a copy of
// each kind to put in.
fn guarded(tag: &str) -> l7r_os::tempdir::Held<PathBuf> {
    let d = world(tag);
    for rel in [
        "rust/guard/shared/a/src/lib.rs",
        "docs/a.md",
        "out/scripts/make/y.mk",
        "in/make/new.mk",
        "in/plain/a.md",
        "wt/.git/none",
        "wt/Makefile",
    ] {
        std::fs::create_dir_all(d.join(rel).parent().unwrap()).unwrap();
        std::fs::write(d.join(rel), "x").unwrap();
    }
    std::fs::write(d.join(".gitignore"), "out\nin\nwt\n").unwrap();
    let at = d.to_string_lossy().into_owned();
    for args in [
        &["init", "-q"][..],
        &["add", "Makefile", "scripts", "docs"],
        &["commit", "-qm", "one"],
    ] {
        l7r_os::testkit::git::run(&at, args);
    }
    d
}

// Would catch: a guard file removed, moved, or put in place through a directory or a glob passed, as `rm -r scripts/make` was where
// `rm scripts/make/rust.mk` was refused (S2091); or a removal, a move or a copy that meets no guard file refused.
#[test]
fn a_guard_file_reached_through_a_directory_is_written() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    // Asserts WHO_MAY_WRITE_WHERE.make_only.
    let d = guarded("by-dir");
    let judged = |cmd: &str| classify_at(cmd, d.to_str().unwrap());
    let wrong: Vec<_> = [
        ("rm -r scripts/make", true),
        ("sudo rm -rf scripts/", true),
        ("rm -rf script*", true),
        ("rm scripts/make/*", true),
        ("rm -r rust/guard/shared", true),
        ("mv rust/guard /tmp/x", true),
        ("mv scripts old", true),
        ("cd scripts && rm -r make", true),
        ("D=scripts/make; rm -r $D", true),
        ("for f in docs scripts; do rm -r $f; done", true),
        ("bash -c 'rm -r scripts/make'", true),
        ("rm -rf .", true),
        ("cp /tmp/rust.mk scripts/make/", true),
        ("cp /tmp/rust.mk scripts/make", true),
        ("cp -t scripts/make /tmp/rust.mk", true),
        ("mv /tmp/rust.mk scripts/make/", true),
        ("rsync /tmp/rust.mk scripts/make/", true),
        ("install -m 644 /tmp/Makefile .", true),
        ("cp $D/*.mk scripts/make/", true),
        ("cp in/make/* scripts/make/", true),
        ("cp -r in/make scripts/", true),
        ("cp -a in/make/. scripts/make", true),
        ("rsync -a in/make/ scripts/make", true),
        ("cp -r in/make new/scripts/make", true),
        ("find scripts -name '*.mk' -delete", true),
        ("find scripts -name '*.mk' | xargs rm", true),
        ("find scripts -name '*.md' -delete", false),
        ("find scripts -name '*.mk'", false),
        (
            "cd $(mktemp -d) && cp -r /x/scripts . && rm -r scripts",
            false,
        ),
        (
            "git worktree add /tmp/q && cp /tmp/x/Makefile /tmp/q/",
            true,
        ),
        ("rm -r scripts/make/", true),
        ("rm scripts/make", false),
        ("rm -rf docs", false),
        ("rm -rf out", false),
        ("rm -rf wt", false),
        ("rm -rf gone /tmp/l7r-none", false),
        ("mv docs notes", false),
        ("cp -r scripts /tmp/x/", false),
        ("cp /tmp/rust.mk /tmp/q/scripts/make/", false),
        ("cp /tmp/a.md scripts/make/", false),
        ("cp in/make scripts/", false),
        ("cp -r in/plain scripts/", false),
        ("cp in/plain/* docs/", false),
        ("cp -r scripts/make/. docs", false),
        ("git rm -r scripts/make", true),
        ("git rm scripts/make/x.mk", true),
        ("git rm Makefile", true),
        ("git mv scripts old", true),
        ("git mv docs/a.md scripts/make/b.mk", true),
        ("git checkout HEAD~1 -- scripts", true),
        ("git restore -s HEAD~1 Makefile", true),
        ("git clean -fd rust", true),
        ("bash -c 'git rm -r scripts'", true),
        ("git checkout -- Makefile", false),
        ("git checkout --theirs -- Makefile", false),
        ("git restore --ours scripts", false),
        ("git checkout main", false),
        ("git rm -rn scripts", false),
        ("git clean -fd docs", false),
        ("git mv docs notes", false),
        ("git rm -r docs", false),
        ("echo rm -r scripts/make", false),
    ]
    .into_iter()
    .filter(|(cmd, held)| (judged(cmd) != "ok") != *held)
    .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// Would catch: a make piece removed or put in through its directory passed by the comment, which passes no write of one by its name.
#[test]
fn the_comment_passes_no_make_piece_reached_through_its_directory() {
    // Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
    let d = guarded("by-dir-comment");
    let note = " # GUARD_EDIT_OK: the pieces are laid out anew";
    for cmd in [
        "rm -r scripts/make",
        "cp /tmp/rust.mk scripts/make/",
        "bash -c 'rm -r scripts'",
    ] {
        let got = run(&format!("{cmd}{note}"), &d);
        assert!(
            refused(&got, "which no GUARD_EDIT_OK comment passes"),
            "{cmd}"
        );
    }
    assert!(run(&format!("rm -r rust/guard/shared{note}"), &d).is_empty());
}

// Would catch: a make piece that no command can remove, since the Edit tool cannot and no comment passes it; or a permit for one file that
// lets a git command take another.
#[test]
fn a_permit_for_each_file_passes_a_git_command_that_takes_it() {
    // Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
    let d = guarded("by-git-permit");
    let judged = |cmd: &str| classify_at(cmd, d.to_str().unwrap());
    let grant = |rel: &str| {
        let file = d.join(rel).to_string_lossy().into_owned();
        let why = "the piece is not needed".to_owned();
        let said = crate::guards::guard_file_hooks::cli(&["grant".to_owned(), file, why]);
        assert_eq!(said.code, 0, "{}", said.stderr);
    };
    grant("scripts/make/x.mk");
    assert_eq!(judged("git rm scripts/make/x.mk"), "ok");
    assert_eq!(judged("git rm -r scripts/make"), "ok");
    assert_eq!(judged("git rm -r scripts Makefile"), "guard-write");
    assert_eq!(judged("rm -r scripts/make"), "guard-write");
    let commented = "git rm Makefile # GUARD_EDIT_OK: the file is laid out anew";
    let got = run(commented, &d);
    assert!(refused(&got, "which no GUARD_EDIT_OK comment passes"));
    grant("Makefile");
    assert!(run(commented, &d).is_empty());
}

// A program's reader joins each directory it binds with each name, so `docs/process` met `rust/guard/...`; no guard stands there.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_trees_guard_name_set_under_a_directory_inside_it_is_no_guard_file() {
    let dir = guarded("glued");
    let w = dir.display().to_string();
    std::fs::create_dir_all(dir.join("rust/guard")).unwrap();
    std::fs::create_dir_all(dir.join("docs")).unwrap();
    let write = |at: &str| {
        classify_at(
            &format!("python3 - <<'E'\nopen('{at}','w').write('x')\nE"),
            &w,
        )
    };
    assert_eq!(write("docs/rust/guard/shared/os/src/cpu.rs"), "ok");
    assert_eq!(write("rust/guard/shared/os/src/cpu.rs"), "guard-write");
    assert_eq!(
        write(".worktrees/new/rust/guard/shared/os/src/cpu.rs"),
        "guard-write"
    );
}

// S2055's and S2438's: a text that is only stored runs nothing, though the command goes on; one that the command runs, or that the
// shell expands, is still read.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_heredoc_that_is_only_stored_writes_no_guard_file() {
    let py = "p='scripts/make/builders.mk'\nopen(p,'w').write('x')";
    let stored = |file: &str, mark: &str, after: &str| {
        v(&format!("cat > {file} <<{mark}\n{py}\nE\n{after}"))
    };
    assert_eq!(stored("/tmp/q/mk.py", "'E'", "echo ok"), "ok");
    assert_eq!(
        stored(
            "/tmp/q/report.md",
            "'E'",
            "cp /tmp/q/report.md /tmp/q/kept.md"
        ),
        "ok"
    );
    assert_eq!(
        stored("/tmp/q/mk.py", "'E'", "python3 /tmp/q/mk.py"),
        "guard-write"
    );
    assert_eq!(stored("/tmp/q/mk.py", "E", "echo ok"), "guard-write");
    assert_eq!(stored("tools/mk.py", "'E'", "echo ok"), "guard-write");
}

// T33's: `> /tmp/s.$n` in a loop over suite names ends a scratch name in `l7r-hook`.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_scratch_name_ending_in_the_launchers_name_is_no_guard_file() {
    assert_eq!(
        v("for n in l7r-hook one; do echo $n > /tmp/q/s.$n; done"),
        "ok"
    );
    assert_eq!(v("echo x > scripts/hooks/l7r-hook"), "guard-write");
}

// S1981's: a command that says `worktree add` judges scratch by name alone, but a builder's own recipe is no scratch.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_builders_own_recipe_passes_beside_a_worktree_add() {
    let cmd = "echo 'git worktree add'; sed -i s/a/b/ scripts/make/hooks-test.mk; git worktree add -q /tmp/q/t";
    assert_eq!(classify_at(cmd, "/w/.worktrees/b4"), "ok");
}

// S2091's: a heredoc spelled inside a `printf` string, storing prose under `/tmp`; the same string run by Python, stored as a
// script or printing something else is read.
// Asserts GUARD_EDIT_STATES_REASON.shell_route.
#[test]
fn a_heredoc_spelled_in_a_string_writes_no_guard_file() {
    let spelled = |file: &str, mark: &str, line: &str| {
        v(&format!(
            "printf 'cat > {file} <<{mark}\\nprose: `Path(\"Makefile\").write_text(y)`\\n{line}E\\n' | bash one.sh"
        ))
    };
    let quoted = "'\"'E'\"'";
    assert_eq!(spelled("/tmp/q/x.md", quoted, ""), "ok");
    assert_eq!(spelled("/tmp/q/x.py", quoted, ""), "guard-write");
    assert_eq!(spelled("docs/x.md", quoted, ""), "guard-write");
    assert_eq!(spelled("/tmp/q/x.md", "E", ""), "guard-write");
    assert_eq!(spelled("/tmp/q/x.md", quoted, "E\\n"), "guard-write");
    assert_eq!(spelled("/tmp/q/x.md", quoted, "\\x45\\n"), "guard-write");
}

// Would catch: the loops of a command read in every combination again, which held the guard past 240 s on one command (S2811), a loop
// in a stored data file read as the shell's, or a write through loops one inside another no longer seen.
#[test]
fn loops_side_by_side_are_read_apart_and_nested_ones_together() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let readings = |cmd: &str| crate::guards::make_only_hooks::interp::loop_expansions(cmd).len();
    let side = "for a in 1 2 3; do echo $a done; done\nfor b in 4 5; do echo ${b}; done";
    assert_eq!(readings(side), 5);
    assert_eq!(
        readings("for a in 1 2; do for b in 3 4 5; do echo $a$b; done; done"),
        11
    );
    assert_eq!(
        readings("for a in 1 2; do echo $a; for b in 3; do echo $b"),
        5
    );
    let stored = |file: &str| {
        format!("cat > /tmp/x/{file} <<'E'\nfor f in a b; do echo $f; done\nE\npython3 t.py")
    };
    assert_eq!(readings(&stored("t.rs")), 0);
    assert_eq!(readings(&stored("t.sh")), 2);
    assert_eq!(
        readings(&format!("{}\nbash -x /tmp/x/t.rs", stored("t.rs"))),
        2
    );
    assert_eq!(
        readings(&format!("{}\nsource /tmp/x/t.rs", stored("t.rs"))),
        2
    );
    for (cmd, want) in [
        // a loop done leaves its last word in its variable
        (
            "for d in docs scripts; do :; done; for f in make; do tee $d/$f/gate.mk; done",
            "guard-write",
        ),
        (
            "for d in scripts; do :; done; for d in notes; do :; done; for f in make; do tee /tmp/$d/$f/a; done",
            "ok",
        ),
        (
            "for d in scripts; do for f in make; do sed -i s/a/b/ $d/$f/gate.mk; done; done",
            "guard-write",
        ),
        (
            "for d in scripts; do echo done; for f in make; do tee $d/$f/gate.mk; done; done",
            "guard-write",
        ),
        (
            "for a in x y; do echo $a; done; for f in Makefile; do tee $f; done",
            "guard-write",
        ),
        (
            "for f in Makefile; do bash -c \"tee $f\"; done",
            "guard-write",
        ),
        (
            "for a in x y; do echo $a; done; for f in notes; do tee /tmp/$f; done",
            "ok",
        ),
    ] {
        assert_eq!(v(cmd), want, "{cmd}");
    }
}
