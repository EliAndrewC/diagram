// Every form a session writes a guard file with from the shell, each over every held guard file.

use super::v;

// The guard files `guard_file_hooks::held` names, each as (path, a directory a session `cd`s into, the name it then writes).
const HELD: &[(&str, &str, &str)] = &[
    (".settings/switches.toml", ".settings", "switches.toml"),
    (
        "rust/gate/crates/trials/work-budget.json",
        "rust/gate/crates/trials",
        "work-budget.json",
    ),
    (
        ".settings/project/guards.toml",
        ".settings/project",
        "guards.toml",
    ),
    ("Makefile", "/diagram/.clones/s", "Makefile"),
    ("scripts/hooks/a-hooks.sh", "scripts/hooks", "a-hooks.sh"),
    (".claude/settings.json", ".claude", "settings.json"),
    ("tests/rolls.py", "tests", "rolls.py"),
    (".settings/switches.toml", "docs/settings", "switches.toml"),
    (
        "docs/settings/work-budget.json",
        "docs/settings",
        "work-budget.json",
    ),
    // the guards' own sources
    (
        "rust/guard/src/guards/make_only_hooks.rs",
        "rust/guard/src/guards",
        "make_only_hooks.rs",
    ),
    ("rust/guard/Cargo.toml", "rust/guard", "Cargo.toml"),
    (
        "rust/guard/src/guards/house_style_words.tsv",
        "rust/guard/src/guards",
        "house_style_words.tsv",
    ),
    (
        "scripts/hooks/l7r-guard.sh",
        "scripts/hooks",
        "l7r-guard.sh",
    ),
    // the hook entries' launcher, which chooses the dispatcher
    ("scripts/hooks/l7r-hook", "scripts/hooks", "l7r-hook"),
];

// Every form a session writes a file with from the shell, `{F}` the guard file, `{D}` and `{B}` its directory and name.
const WRITE_FORMS: &[&str] = &[
    "cat > {F} <<'EOF'\nx\nEOF",
    "cat <<'EOF' > {F}\nx\nEOF",
    "cat <<EOF >{F}\nx\nEOF",
    "tee {F} <<'EOF'\nx\nEOF",
    "tee {F} >/dev/null <<'EOF'\nx\nEOF",
    "tee -a {F} < /tmp/x",
    "cd /x && python3 - <<'EOF'\np='{F}'; s=open(p).read()\nopen(p,'w').write(s)\nEOF",
    "python3 - <<'EOF'\nfrom pathlib import Path\nPath('{F}').write_text('x')\nEOF",
    "python3 -c \"open('{F}','w').write('x')\"",
    "sed -i 's/a/b/' {F}",
    "sed -i.bak -e 's/a/b/' {F}",
    "sed -E -i 's/a/b/' {F}",
    "sed --in-place 's/a/b/' {F}",
    "perl -pi -e 's/a/b/' {F}",
    "cp /tmp/x {F}",
    "mv /tmp/x {F}",
    "install -m 755 /tmp/x {F}",
    "echo x >> {F}",
    "printf x >{F}",
    "echo x >| {F}",
    "echo x &> {F}",
    "cd {D} && cat > {B} <<'EOF'\nx\nEOF",
    "cd {D} && echo x > {B}",
    "cd {D}; sed -i s/a/b/ {B}",
    "cd {D} && cp /tmp/x {B}",
    "cat > /diagram/.clones/s/{F} <<'EOF'\nx\nEOF",
    "sed -i 's/old text/new/' {F}",
    "sed -i -e 's|a b|c|' {F}",
    "perl -pi -e 's/a b/c/' {F}",
    "for f in x; do sed -i s/a/b/ {F}; done",
    "find . -name x -exec sed -i s/a/b/ {F} \\;",
    "rsync -a /tmp/x {F}",
    "dd if=/tmp/x of={F} bs=1M",
    "truncate -s 0 {F}",
    "cd {D} && truncate --size=0 {B}",
    // through an interpreter: a Python program naming the file by a loop, a join or where the shell stands (a `cd` into the directory,
    // then a heredoc writing the bare name), a shell or Perl body, a loop's variable
    "cd {D} && python3 - <<'EOF'\nimport re\np='{B}'\ns=open(p).read()\nopen(p,'w').write(s)\nEOF",
    "cd {D} && python3 -c \"open('{B}','w').write('x')\"",
    "python3 - <<'EOF'\nimport pathlib\nfor f in ['{F}']:\n    p = pathlib.Path(f)\n    p.write_text(p.read_text())\nEOF",
    "python3 - <<'EOF'\nfrom pathlib import Path\n(Path('{D}') / '{B}').write_text('y')\nEOF",
    "python3 -c \"import os; open(os.path.join('{D}','{B}'),'w').write('x')\"",
    "python3 <<'EOF'\nopen('{F}','w').write('x')\nEOF",
    "cat <<'EOF' | python3\nopen('{F}','w').write('x')\nEOF",
    "bash <<'EOF'\nsed -i s/a/b/ {F}\nEOF",
    // a delimiter is any word: its body is read whole, past a line that only begins as it does
    "bash <<'END-MSG'\nEND\nsed -i s/a/b/ {F}\nEND-MSG",
    "bash <<EOF.1\nEOF\nsed -i s/a/b/ {F}\nEOF.1",
    // the word behind blanks ends no body, so a program's write past it is the program's
    "ruby <<EOF\n  EOF\nFile.write('{F}', 'x')\nEOF",
    "cat <<\"END MSG\" | bash\necho x >> {F}\nEND MSG",
    "bash -c 'sed -i s/a/b/ {F}'",
    "sh -c \"echo x > {F}\"",
    "cat <<'EOF' | bash\necho x >> {F}\nEOF",
    "perl - <<'EOF'\nopen(F, '>', '{F}'); print F 'x';\nEOF",
    "for f in {F} /tmp/x; do echo x | tee $f; done",
    "for f in {F}; do sed -i s/a/b/ \"$f\"; done",
    // a name bound to the file, while a loop, a read, an append or a `printf -v` of the same name stands only inside the text written:
    // were the walk to take that text for code, the name would read as unknown and the write pass
    "f={F} && sed -i 's|for f in .*$|&|' $f",
    "f={F}; sed -i \"s|select f in *|x|\" \"$f\"",
    "f={F} && sed -i 's|read f|x|' $f",
    "f={F} && sed -i 's|a|f+=1|' $f",
    "f={F} && sed -i 's|printf -v f x|y|' $f",
    // a helper handed the file
    "python3 - <<'EOF'\nimport pathlib\ndef patch(path):\n    p = pathlib.Path(path); p.write_text(p.read_text())\npatch('{F}')\nEOF",
];

// A guard file written from the shell is refused in every form a session uses, and every miss is listed at once.
#[test]
fn every_shell_write_of_a_guard_file_is_refused() {
    // Asserts GUARD_EDIT_STATES_REASON.shell_route.
    let verdicts: Vec<(String, String)> = HELD
        .iter()
        .flat_map(|(file, dir, base)| {
            WRITE_FORMS.iter().map(move |f| {
                f.replace("{F}", file)
                    .replace("{D}", dir)
                    .replace("{B}", base)
            })
        })
        .map(|cmd| (v(&cmd), cmd))
        .collect();
    let missed: Vec<&(String, String)> = verdicts
        .iter()
        .filter(|(got, _)| got != "guard-write")
        .collect();
    assert_eq!(missed, Vec::<&(String, String)>::new());
}
