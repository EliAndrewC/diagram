// The sed-address rule's readings: the commands it refuses, and what it must pass.

use super::{empty_address, past, short_flags, Next};

// Asserts SHELL_COMMAND_CHECKED_FIRST.sed_address.
#[test]
fn a_script_opening_on_a_variable_that_may_be_empty_is_refused() {
    for cmd in [
        // `n` is empty where the grep finds no open task, as for one already ticked
        "f=specs/open/features/500-x/tasks.md; n=$(grep -nE \"^- \\[ \\] T09 \" $f | cut -d: -f1); sed -i \"${n}s/\\$/ - the fix/\" $f; git add $f",
        "sed -i \"$n s/a/b/\" f",
        "cd x && \\\n sed -i \\\n \"${n}s/^/x/\" f",
        "sed -i $n'd' f",
        "sed -i.bak -e \"${n}d\" f",
        "sed -Ei \"$(grep -n x f | head -1)s/a/b/\" f",
        "sed --in-place --expression=s/x/y/ -e \"${n}d\" f",
        "cd /t && env LC_ALL=C sed -n -i \"${line}p\" f",
        "/usr/bin/sed --in-place=.b \"${n}d\" f",
        // the script glued to its option, whatever is quoted
        "sed -i -e${n}d f",
        "sed -i -e\"${n}d\" f",
        "sed -i \"-e${n}d\" f",
        "sed -i \"-e\"$n'd' f",
        "sed -i -ne\"$(grep -n x f | head -1)p\" f",
        "sed -i -es/a/b/ -e${n}d f",
        "sed -i --expression=${n}d f",
        "sed --expression=\"${n}d\" -i f",
        // behind a wrapper with its own options and their values
        "grep -lZ x * | xargs -0 sed -i ${n}d",
        "ls | xargs -r -n 1 sed -i \"${n}d\"",
        "ls | xargs -I {} sed -i \"${n}d\" {}",
        "sudo -u x sed -i ${n}d f",
        "sudo --user=x -- sed -i ${n}d f",
        "env -u A B=1 sed -i ${n}d f",
        "sudo -E env -i /usr/bin/sed -i ${n}d f",
        "timeout -k 5 60 sed -i ${n}d f",
        "nice -n 5 sed -i ${n}d f",
        "command sed -i ${n}d f",
        "flock -w 5 /tmp/l sed -i ${n}d f",
        // behind the script's own words, a `(` or a `case` pattern
        "if a; then sed -i ${n}d f; fi",
        "if a; then b; else sed -i \"${n}d\" f; fi",
        "for f in a b; do sed -i ${n}d $f; done",
        "{ sed -i ${n}d f; }",
        "(sed -i ${n}d f)",
        "( sudo -u x sed -i ${n}d f )",
        "case $x in a) sed -i ${n}d f;; esac",
    ] {
        let said = empty_address(cmd).unwrap_or_default();
        assert!(said.contains("`${n:?}`"), "{cmd}");
    }
    let said = empty_address("sed -i \"${n}s/a/b/\" f").unwrap_or_default();
    assert!(said.contains("the script `\"${n}s/a/b/\"`"), "{said}");
    let said = empty_address("sed -i --expression=\"${n}d\" f").unwrap_or_default();
    assert!(said.contains("the script `\"${n}d\"`"), "{said}");
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.sed_address.
#[test]
fn an_address_that_cannot_be_empty_or_no_edit_in_place_passes() {
    for cmd in [
        // the fix the refusal names, a default, arithmetic, and sed's own `$` (the last line) in single quotes
        "sed -i \"${n:?}s/a/b/\" f",
        "sed -i \"${n:-1}d\" f",
        "sed -i \"$((n+1))d\" f",
        "sed -i '$d' f",
        "sed -i 's/a/b/' \"$f\"",
        // no edit in place: what it prints is all it changes
        "sed -n \"${n}p\" f",
        "sed \"${n}d\" f > g",
        "sed -l 3 \"${n}d\" f",
        // the script from a file, or glued to its option: the operand is a file, not a script
        "sed -i -f s.sed \"$f\"",
        "sed -i --file=s.sed \"$f\"",
        "sed -i -es/a/b/ \"$f\"",
        "sed -i -fs.sed \"$f\"",
        "sed -i -f$f g",
        // a glued script that cannot be empty, holds no shell variable, or edits nothing in place
        "sed -i -e\"${n:?}d\" f",
        "sed -i -e'$d' f",
        "sed -i '-e$d' f",
        "sed -i -e\\$d f",
        "sed -i --expression='$d' f",
        "sed -n -e${n}p f",
        "sed --in-place --file s.sed \"$f\"",
        "sed -i --line-length 3 's/a/b/' \"$f\"",
        "sed -i --posix 's/a/b/' \"$f\"",
        // a mention, and no sed at all
        "echo \"sed -i ${n}d f\"",
        "grep sed $f",
        // behind a wrapper: a safe script, no edit in place, sed as an option's value or a lookup, another program, and no program
        "ls | xargs -0 sed -i \"${n:?}d\"",
        "ls | xargs -0 sed -n \"${n}p\"",
        "sudo -u sed tee -i ${n}d f",
        "command -v sed -i ${n}d",
        "ls | xargs -0 grep sed -i ${n}d",
        "echo $f sed | xargs -0",
        "sed -i 's/a/b/' f",
        "sed -i -- 's/a/b/' f",
        "sed",
    ] {
        assert_eq!(empty_address(cmd), None, "{cmd}");
    }
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.sed_address.
#[test]
fn a_short_option_word_reads_as_sed_reads_it() {
    assert_eq!(short_flags("i.bak"), (true, Next::Operand));
    assert_eq!(short_flags("nE"), (false, Next::Operand));
    assert_eq!(short_flags("ne"), (false, Next::Script));
    assert_eq!(short_flags("es/a/b/"), (false, Next::Glued(2)));
    assert_eq!(short_flags("nes/a/b/"), (false, Next::Glued(3)));
    assert_eq!(short_flags("fs.sed"), (false, Next::FileGiven));
    assert_eq!(short_flags("f"), (false, Next::File));
    assert_eq!(short_flags("l"), (false, Next::Skip));
    assert_eq!(short_flags("l80"), (false, Next::Operand));
}

// Asserts SHELL_COMMAND_CHECKED_FIRST.sed_address.
#[test]
fn a_glued_script_keeps_the_quote_it_stands_in() {
    for (raw, script) in [
        ("-e${n}d", "${n}d"),
        ("-e\"${n}d\"", "\"${n}d\""),
        ("\"-e${n}d\"", "\"${n}d\""),
        ("'-e$d'", "'$d'"),
        ("\\-e\\$d", "\\$d"),
        ("-e\"it's\"", "\"it's\""),
        ("-e''", ""),
    ] {
        assert_eq!(past(raw, 2), script, "{raw}");
    }
}
