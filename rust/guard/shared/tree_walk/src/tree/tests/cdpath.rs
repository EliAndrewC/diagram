// 467 T10: a `cd` (or `pushd`) under a `CDPATH` - one the command sets or exports, or the environment's - goes where bash takes
// it, as bash 5.3.9 does (measured 2026-12-01, `t10-bash` in the builders' scratchpad): a word led by `/`, `./`, `../` or that is
// `.` or `..` reads no `CDPATH`; any other word tries each entry in order (an empty one, or `.`, where the shell stands; a
// relative one from there) and goes to the first that is a directory, else where the shell stands. The walk reads the disk as the
// hook runs, so it places the `cd` only where the FIRST entry's directory is there already - an entry missing now could be made
// by the command before its `cd` runs - and leaves it unplaced otherwise, never where the shell stands (the finding: from `/tmp/q`,
// `CDPATH=/diagram/.clones cd s && printf x > Makefile` writes the clone's `Makefile`, the walk placed it at `/tmp/q/s/Makefile`).

use super::super::walk;
use super::mirror;

fn first_write(cmd: &str, start: &str, main: &str) -> (Option<String>, &'static str) {
    let w = walk(cmd, Some(start), main, "/home/u");
    (w.targets[0].path.clone(), w.targets[0].class)
}

#[test]
fn a_cd_under_a_cdpath_goes_where_bash_takes_it() {
    let (dir, main, clone) = mirror("cdpath");
    let trees = format!("{main}/.worktrees");
    let q = dir.join("q").to_string_lossy().into_owned();
    std::fs::create_dir_all(format!("{q}/s")).unwrap();
    std::fs::create_dir_all(format!("{q}/mine")).unwrap();
    let into_clone = (Some(format!("{clone}/Makefile")), "clone");
    for cmd in [
        format!("CDPATH={trees} cd mine && printf x > Makefile"),
        format!("CDPATH={trees}:{q} cd mine && cp /tmp/x Makefile"),
        format!("export CDPATH={trees}; cd mine && touch Makefile"),
        format!("CDPATH=\"{trees}\" pushd mine && touch Makefile"),
        format!("CDPATH={main} cd .worktrees/mine && touch Makefile"),
    ] {
        assert_eq!(first_write(&cmd, &q, &main), into_clone, "{cmd}");
    }
    // a relative entry is read where the shell stands, an empty one or `.` is where it stands
    let from_dir = dir.to_string_lossy().into_owned();
    assert_eq!(
        first_write(
            "CDPATH=diagram/.worktrees cd mine && touch Makefile",
            &from_dir,
            &main
        ),
        into_clone
    );
    for cmd in [
        format!("CDPATH=:{trees} cd mine && touch Makefile"),
        format!("CDPATH=.:{trees} cd mine && touch Makefile"),
        // a word led by `./`, `../` or `/` reads no CDPATH
        format!("CDPATH={trees} cd ./mine && touch Makefile"),
        format!("CDPATH={trees} cd ../q/mine && touch Makefile"),
        format!("CDPATH={trees} cd {q}/mine && touch Makefile"),
    ] {
        assert_eq!(
            first_write(&cmd, &q, &main),
            (Some(format!("{q}/mine/Makefile")), "elsewhere"),
            "{cmd}"
        );
    }
}

#[test]
fn the_environments_cdpath_is_read_as_the_commands_is() {
    let (dir, main, clone) = mirror("cdpath-env");
    let q = dir.join("q").to_string_lossy().into_owned();
    std::fs::create_dir_all(format!("{q}/mine")).unwrap();
    l7r_base::env::set("CDPATH", format!("{main}/.worktrees"));
    let got = first_write("cd mine && printf x > Makefile", &q, &main);
    l7r_base::env::unset("CDPATH");
    assert_eq!(got, (Some(format!("{clone}/Makefile")), "clone"));
    // the command's own assignment overrides the environment's
    l7r_base::env::set("CDPATH", format!("{main}/.worktrees"));
    let got = first_write(&format!("CDPATH={q} cd mine && touch f"), &q, &main);
    l7r_base::env::unset("CDPATH");
    assert_eq!(got, (Some(format!("{q}/mine/f")), "elsewhere"));
}

#[test]
fn a_cd_the_walk_cannot_place_under_a_cdpath_is_unplaced_never_where_the_shell_stands() {
    let (dir, main, clone) = mirror("cdpath-unknown");
    let trees = format!("{main}/.worktrees");
    let q = dir.join("q").to_string_lossy().into_owned();
    std::fs::create_dir_all(format!("{q}/s")).unwrap();
    for cmd in [
        // the first entry's directory is not there now: the command could make it before its `cd`, so either may be taken
        format!("CDPATH={trees} cd s && printf x > Makefile"),
        format!("CDPATH={q}/none:{trees} cd mine && printf x > Makefile"),
        // a CDPATH, or a word, the walk cannot read
        "CDPATH=$(cat p) cd s && printf x > Makefile".to_owned(),
        format!("CDPATH={trees} cd s$X && printf x > Makefile"),
    ] {
        let w = walk(&cmd, Some(&q), &main, "/home/u");
        assert_eq!(w.targets[0].path, None, "{cmd}");
        assert_eq!(w.final_dir, None, "{cmd}");
    }
    // unplaced, a write lands where the shell was last KNOWN to be (spec 204's D6): standing in the mirror, it is the mirror's
    let w = walk(
        &format!("CDPATH={q}/none:{trees} cd mine && git commit -q"),
        Some(&main),
        &main,
        "/home/u",
    );
    assert_eq!(
        (w.targets[0].path.as_deref(), w.targets[0].class),
        (None, "main")
    );
    let _ = clone;
}

#[test]
fn a_cds_own_options_are_no_directory() {
    let (dir, main, _clone) = mirror("cd-options");
    let q = dir.join("q").to_string_lossy().into_owned();
    std::fs::create_dir_all(format!("{q}/s")).unwrap();
    for cmd in [
        format!("cd -P {q}/s && touch f"),
        format!("cd -L {q}/s && touch f"),
        format!("cd -Pe {q}/s && touch f"),
        format!("cd -- {q}/s && touch f"),
        format!("cd -P -- {q}/s && touch f"),
        "cd -P s && touch f".to_owned(),
    ] {
        assert_eq!(
            first_write(&cmd, &q, &main),
            (Some(format!("{q}/s/f")), "elsewhere"),
            "{cmd}"
        );
    }
}

// 467 T35: a `pushd`'s own options are no directory, as bash 5.3.9 takes them (measured 2026-12-01, `t35-bash` in the builders'
// scratchpad): `-n` (anywhere among its leading options) moves the shell nowhere; a stack index `+N`/`-N`, or no directory at all
// (the stack's top two swapped), moves it to a place of the stack the walk does not keep, so it is unplaced; any other option is
// refused and the shell stays; `--` ends the options. Before, `pushd -n x` moved the walk to `<here>/-n` and a bare `pushd` home.
#[test]
fn a_pushds_own_options_are_no_directory() {
    let (dir, main, _clone) = mirror("pushd-options");
    let q = dir.join("q").to_string_lossy().into_owned();
    std::fs::create_dir_all(format!("{q}/s")).unwrap();
    for cmd in [
        format!("pushd -n {q}/s && touch f"),
        format!("pushd -n -- {q}/s && touch f"),
        format!("pushd '-n' {q}/s && touch f"),
        format!("pushd -n -n {q}/s && touch f"),
        "pushd -n +1 && touch f".to_owned(),
        "pushd +1 -n && touch f".to_owned(),
        "pushd -n - && touch f".to_owned(),
        // refused by bash: the shell stays
        format!("pushd -x {q}/s && touch f"),
        format!("pushd -P {q}/s && touch f"),
        format!("pushd -nn {q}/s && touch f"),
        "pushd + && touch f".to_owned(),
    ] {
        assert_eq!(
            first_write(&cmd, &q, &main),
            (Some(format!("{q}/f")), "elsewhere"),
            "{cmd}"
        );
    }
    for cmd in [
        format!("pushd -- {q}/s && touch f"),
        "pushd -- s && touch f".to_owned(),
        format!("pushd {q}/s && touch f"),
    ] {
        assert_eq!(
            first_write(&cmd, &q, &main),
            (Some(format!("{q}/s/f")), "elsewhere"),
            "{cmd}"
        );
    }
    for cmd in [
        "pushd +1 && touch f",
        "pushd -1 && touch f",
        "pushd +0 s && touch f",
        "pushd && touch f",
        "pushd -- && touch f",
    ] {
        let w = walk(cmd, Some(&q), &main, "/home/u");
        assert_eq!(w.targets[0].path, None, "{cmd}");
        assert_eq!(w.final_dir, None, "{cmd}");
    }
}
