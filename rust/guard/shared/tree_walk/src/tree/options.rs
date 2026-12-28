// The options of the tools that write files, read once for the walk and the guards beside it: which words are an option's value, which
// name a file, and so which files a tool writes. An option missing here is read as one that takes no value.

// The options of `tool` that take a value: the letters that take the next word where none is attached, those that take only what is
// attached, and the names that take the next word.
fn valued(tool: &str) -> (&'static str, &'static str, &'static [&'static str]) {
    match tool {
        "cp" | "ln" | "mv" => (
            "St",
            "",
            &[
                "--target-directory",
                "--suffix",
                "--no-preserve",
                "--sparse",
            ],
        ),
        "install" => (
            "mogSt",
            "",
            &[
                "--target-directory",
                "--mode",
                "--owner",
                "--group",
                "--suffix",
                "--strip-program",
            ],
        ),
        // its `-t` keeps times
        "rsync" => (
            "efBTM",
            "",
            &[
                "--rsh",
                "--filter",
                "--exclude",
                "--include",
                "--exclude-from",
                "--include-from",
                "--files-from",
                "--rsync-path",
                "--backup-dir",
                "--suffix",
                "--temp-dir",
                "--partial-dir",
                "--log-file",
                "--chmod",
                "--chown",
                "--link-dest",
                "--compare-dest",
                "--copy-dest",
                "--max-size",
                "--min-size",
                "--timeout",
                "--port",
                "--bwlimit",
                "--out-format",
                "--max-delete",
                "--block-size",
                "--password-file",
                "--modify-window",
                "--usermap",
                "--groupmap",
            ],
        ),
        "mkdir" => ("m", "", &["--mode"]),
        "touch" => ("dtr", "", &["--date", "--time", "--reference"]),
        "truncate" => ("sr", "", &["--size", "--reference"]),
        "chmod" => ("", "", &["--reference"]),
        "chown" => ("", "", &["--reference", "--from"]),
        "sed" => ("efl", "i", &["--expression", "--file", "--line-length"]),
        "perl" => ("eEI", "iMmxFCD", &[]),
        "vim" | "vi" => ("cSuUiT", "", &["--cmd"]),
        "nano" => ("CJQTXYfors", "", &[]),
        "emacs" => (
            "",
            "",
            &[
                "-l",
                "-f",
                "-L",
                "-load",
                "-funcall",
                "-eval",
                "--load",
                "--funcall",
                "--eval",
            ],
        ),
        _ => ("", "", &[]),
    }
}

// Whether `word` is an option of `tool` in `names`, whole or cut short as GNU's tools read it; `rsync` reads none cut short, and
// `install --strip` is an option of its own.
fn is_named(tool: &str, word: &str, names: &[&str]) -> bool {
    let cut = tool != "rsync" && word != "--strip" && word.len() > 3 && word.starts_with("--");
    names
        .iter()
        .any(|n| *n == word || (cut && n.starts_with(word)))
}

// Of `args`, the words after a tool's name: its options that hold a value, each by its letter or its name with that value, and the words
// that are neither an option nor an option's value.
type Read<'a> = (Vec<(&'a str, &'a str)>, Vec<&'a str>);
fn read<'a>(tool: &str, args: &[&'a str]) -> Read<'a> {
    let (next, attached, names) = valued(tool);
    let (mut values, mut ops, mut it) = (Vec::new(), Vec::new(), args.iter().copied());
    while let Some(w) = it.next() {
        if w == "--" {
            ops.extend(it.by_ref());
        } else if is_named(tool, w, names) {
            values.extend(it.next().map(|v| (w, v)));
        } else if w.starts_with("--") {
            values.extend(w.split_once('='));
        } else if let Some(cluster) = w.strip_prefix('-').filter(|c| !c.is_empty()) {
            // the first letter that takes a value takes the rest of the cluster, or the next word where nothing is left
            if let Some(k) = cluster.find(|c| next.contains(c) || attached.contains(c)) {
                let (letter, rest) = cluster[k..].split_at(1);
                let value = match rest {
                    "" if next.contains(letter) => it.next(),
                    _ => Some(rest),
                };
                values.extend(value.map(|v| (letter, v)));
            }
        } else {
            ops.push(w);
        }
    }
    (values, ops)
}

// The directory the own option of a copying `tool` names for what it takes (`-t d`, `-td`, `--target-directory=d`; a `rsync` has none),
// and its operands among `args`, the words after its name.
#[must_use]
pub fn operands<'a>(tool: &str, args: &[&'a str]) -> (Option<&'a str>, Vec<&'a str>) {
    let (values, ops) = read(tool, args);
    let into = values
        .iter()
        .rfind(|(o, _)| tool != "rsync" && (*o == "t" || o.starts_with("--t")));
    (into.map(|(_, d)| *d), ops)
}

// The files `tool` writes of its `args`: where a copy goes, the last of its operands where no option names the place; an `mv`'s sources
// too, since it takes them away, and then its destination; the files past a `sed`'s or a `perl`'s script and past a mode or an owner;
// else every operand.
// PROCESS: README_WRITTEN_BY_GM.destination_judged, SESSION_WRITES_IN_OWN_TREE.landing_judged
pub(super) fn written<'a>(tool: &str, args: &[&'a str]) -> Vec<&'a str> {
    let (values, mut ops) = read(tool, args);
    let has = |options: &[&str]| values.iter().any(|(o, _)| options.contains(o));
    let own_first = match tool {
        "sed" | "perl" => !has(&["e", "E", "f", "--expression", "--file"]),
        // a mode may lead with `-` (`chmod -x F`), which no option of chmod's spells
        "chmod" => {
            let mode = |t: &&str| t.starts_with('-') && super::CHMOD_MODE.is_match(t);
            !has(&["--reference"]) && !args.iter().take_while(|t| **t != "--").any(mode)
        }
        "chown" => !has(&["--reference"]),
        _ => false,
    };
    ops.drain(..usize::from(own_first).min(ops.len()));
    let copies = super::FILE_TOOLS_LAST.contains(&tool);
    if copies || tool == "mv" {
        ops.extend(operands(tool, args).0);
    }
    ops.retain(|t| !matches!(*t, "''" | "\"\""));
    if copies {
        ops.drain(..ops.len().saturating_sub(1));
    }
    ops
}

#[cfg(test)]
mod tests {
    use super::super::walk;

    // Catches a source taken for the place written, or an option's value for either, whichever tool holds it.
    // Asserts README_WRITTEN_BY_GM.destination_judged, SESSION_WRITES_IN_OWN_TREE.landing_judged.
    #[test]
    fn a_tool_writes_its_operands_and_none_of_its_options_values() {
        for (cmd, wrote) in [
            ("cp -t /tmp docs/README.md", &["/tmp"][..]),
            ("cp -t docs /tmp/a.md", &["/w/docs"]),
            ("cp -vtdocs /tmp/a.md", &["/w/docs"]),
            ("cp /tmp/a.md -at docs > /log", &["/w/docs", "/log"]),
            ("cp --target-directory docs /tmp/a.md", &["/w/docs"]),
            ("ln -s --target-directory=docs /tmp/a.md", &["/w/docs"]),
            ("install --target=docs /tmp/a.md", &["/w/docs"]),
            ("D=docs; cp -t \"$D\" /tmp/a.md", &["/w/docs"]),
            ("mv -t/d /a /b", &["/a", "/b", "/d"]),
            // an option's value is no operand, and its letters are no options
            ("cp /a /d -S .bak", &["/d"]),
            ("cp /a /d --suffix .bak", &["/d"]),
            ("cp --suffix=.t /a /d", &["/d"]),
            ("install -ostaff -m 644 /a /d", &["/d"]),
            ("install /a /d -m 644", &["/d"]),
            ("rsync -at /a /d", &["/d"]),
            ("rsync -a /a /d --exclude x --max-delete 5 -e ssh", &["/d"]),
            // the other tools' values, by letter, by name and cut short
            ("mkdir -m 755 /d", &["/d"]),
            ("mkdir -pm 755 /d", &["/d"]),
            ("mkdir --mode 755 /d", &["/d"]),
            ("touch --date yesterday /d", &["/d"]),
            ("touch -d yesterday -r /ref /d", &["/d"]),
            ("truncate --size 0 /d", &["/d"]),
            ("truncate --si 0 /d", &["/d"]),
            ("chown --from a b /d", &["/d"]),
            ("chown --reference /ref /d", &["/d"]),
            ("chmod --reference=/ref /d", &["/d"]),
            ("chmod -R -x /d", &["/d"]),
            ("chmod 644 /d", &["/d"]),
            ("chmod -- -x /d", &["/d"]),
            ("sed -i -Ee s/a/b/ -e s/b/c/ /d", &["/d"]),
            ("sed -i.bef s/a/b/ /d", &["/d"]),
            ("sed -i -f prog /d", &["/d"]),
            ("sed -i --expression=s/a/b/ /d", &["/d"]),
            ("perl -Mre -pi -we s/a/b/ -I lib /d", &["/d"]),
            ("vim -c wq /d", &["/d"]),
            ("nano -T 4 /d", &["/d"]),
            ("emacs -batch -l x.el /d", &["/d"]),
            ("install --strip /a /d", &["/d"]),
            // past a `--` nothing is an option
            ("cp -- -t /d", &["/d"]),
            ("cp -t", &[]),
        ] {
            let found = walk(cmd, Some("/w"), "/m", "/h").targets;
            let paths: Vec<_> = found.iter().filter_map(|t| t.path.as_deref()).collect();
            assert_eq!(paths, wrote, "{cmd}");
        }
    }
}
