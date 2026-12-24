// The sed-address rule's readings: the commands it refuses, and what it must pass.

use super::{empty_address, short_flags, Next};

// Asserts SHELL_COMMAND_CHECKED_FIRST.sed_address.
#[test]
fn a_script_opening_on_a_variable_that_may_be_empty_is_refused() {
    for cmd in [
        // `n` is empty where the grep finds no open task, as for one already ticked
        "f=specs/500-x/tasks.md; n=$(grep -nE \"^- \\[ \\] T09 \" $f | cut -d: -f1); sed -i \"${n}s/\\$/ - the fix/\" $f; git add $f",
        "sed -i \"$n s/a/b/\" f",
        "sed -i $n'd' f",
        "sed -i.bak -e \"${n}d\" f",
        "sed -Ei \"$(grep -n x f | head -1)s/a/b/\" f",
        "sed --in-place --expression=s/x/y/ -e \"${n}d\" f",
        "cd /t && env LC_ALL=C sed -n -i \"${line}p\" f",
        "/usr/bin/sed --in-place=.b \"${n}d\" f",
    ] {
        let said = empty_address(cmd).unwrap_or_default();
        assert!(said.contains("`${n:?}`"), "{cmd}");
    }
    let said = empty_address("sed -i \"${n}s/a/b/\" f").unwrap_or_default();
    assert!(said.contains("the script `\"${n}s/a/b/\"`"), "{said}");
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
        "sed --in-place --file s.sed \"$f\"",
        "sed -i --line-length 3 's/a/b/' \"$f\"",
        "sed -i --posix 's/a/b/' \"$f\"",
        // a mention, and no sed at all
        "echo \"sed -i ${n}d f\"",
        "grep sed $f",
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
    assert_eq!(short_flags("es/a/b/"), (false, Next::Given));
    assert_eq!(short_flags("fs.sed"), (false, Next::Given));
    assert_eq!(short_flags("f"), (false, Next::File));
    assert_eq!(short_flags("l"), (false, Next::Skip));
    assert_eq!(short_flags("l80"), (false, Next::Operand));
}
