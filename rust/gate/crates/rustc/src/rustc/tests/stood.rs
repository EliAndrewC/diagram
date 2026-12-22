// A STAND SAYS WHEN ITS GREEN WAS KEPT (477 T91): `<check> unchanged on <crate> - its last green result stands` names the time the
// standing key was kept, read from that key's own kept line. WHY: 477 T86's builder read a stand on its own builder-checks run 1
// green (12:48:29-34Z, its test lines cut off by `tail -8`, the log then overwritten by run 2) as stale and filed T87, which found
// no stale key; the line gave no way to tell. The kept file's mtime would not do: a later key kept after it, or a stand on a passed
// binary keeping its key again, moves the mtime past the standing key's own green.

use super::kept::binary_world;
use super::*;

// The kept file of `cmd` for crate `a` of a `kept_crates` tree.
fn kept_file(root: &Path, cmd: &str) -> PathBuf {
    root.join(".git/rust-checks").join(format!("{cmd}-a"))
}

#[test]
fn a_stand_names_when_its_green_was_kept_from_the_key_s_own_line() {
    let (root, world) = binary_world();
    let before = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    let after = before + 600;
    // each kept line is its key and the second it was kept
    let text = std::fs::read_to_string(kept_file(&root, "test")).unwrap();
    let line = text.lines().last().unwrap().to_owned();
    let (key, secs) = line.split_once(' ').unwrap();
    let secs: u64 = secs.parse().unwrap();
    assert!((before..after).contains(&secs), "{line}");
    let again = answer(&world, "test", &[], false);
    let (year, month, day, hour, min, sec) = l7r_base::log::civil(secs);
    let stamp = format!("{year:04}-{month:02}-{day:02}T{hour:02}:{min:02}:{sec:02}Z");
    let want = format!(
        "rust-checks: test unchanged on rust/a - its last green result stands (kept {stamp}, "
    );
    assert!(again.stdout.contains(&want), "{}", again.stdout);
    // the key's own time, not the file's: an old green, its file written now
    std::fs::write(kept_file(&root, "test"), format!("{key} 1000000000\n")).unwrap();
    let old = answer(&world, "test", &[], false);
    let want =
        "test unchanged on rust/a - its last green result stands (kept 2001-09-09T01:46:40Z, ";
    assert!(old.stdout.contains(want), "{}", old.stdout);
    // a key kept before lines carried their time still stands, and says so
    std::fs::write(kept_file(&root, "test"), format!("{key}\n")).unwrap();
    let bare = answer(&world, "test", &[], false);
    let want =
        "test unchanged on rust/a - its last green result stands (kept at an unrecorded time)\n";
    assert!(bare.stdout.contains(want), "{}", bare.stdout);
}

// A stand on a passed binary (the key moved, the binary did not) names the binary's green, and keeps the key with that time.
#[test]
fn a_stand_on_a_passed_binary_names_the_binary_s_green() {
    let (root, world) = binary_world();
    assert_eq!(answer(&world, "test", &[], false).code, 0);
    let binary = root.join(".git/rust-checks/binary-a");
    let text = std::fs::read_to_string(&binary).unwrap();
    let (key, _) = text.lines().last().unwrap().split_once(' ').unwrap();
    std::fs::write(&binary, format!("{key} 1000000000\n")).unwrap();
    std::fs::write(root.join("rust/a/src/lib.rs"), "//! moved\n").unwrap();
    let rebuilt = answer(&world, "test", &[], false);
    let want =
        "test unchanged on rust/a - its last green result stands (kept 2001-09-09T01:46:40Z, ";
    assert!(rebuilt.stdout.contains(want), "{}", rebuilt.stdout);
    let again = answer(&world, "test", &[], false);
    assert!(again.stdout.contains(want), "{}", again.stdout);
}

#[test]
fn a_kept_time_s_age_reads_in_its_largest_whole_unit() {
    let ago = super::super::kept::stood::ago;
    let cases = [
        (0, "0 s ago"),
        (119, "119 s ago"),
        (120, "2 min ago"),
        (7_199, "119 min ago"),
        (7_200, "2 h ago"),
        (172_799, "47 h ago"),
        (172_800, "2 days ago"),
    ];
    for (secs, said) in cases {
        assert_eq!(ago(secs), said);
    }
}

// A cargo as `BINARY_CARGO`, its test run red while the file `host` lies beside it: a state of the machine no key of a crate reads.
const HOST_CARGO: &str = r#"d=$(dirname "$0")
[ "$1" = clippy ] && exit 101
case "$1 $2" in
  "test --no-run") echo '{"executable":"'"$d"'/exe","target":{"kind":["lib"],"name":"a"}}';;
  "test --tests") [ -f "$d/host" ] && exit 101; echo 'test result: ok. 1 passed';;
esac
exit 0"#;

// 501 T60: what a test depends on outside the tree changes under an unchanged crate. A kept green cannot see it and stands; a fresh run
// is red, and drops that green, by its key and by its binary, so the next run that is not fresh runs the tests again.
#[test]
fn a_fresh_red_over_a_standing_green_drops_it() {
    let (root, _, _) = kept_crates();
    let world = world_with(&root, HOST_CARGO);
    test_binary(&world.target.join("exe"), "one");
    let a = ["rust/a".to_owned()];
    assert_eq!(answer(&world, "test", &a, false).code, 0);
    let fresh = world_with(&root, HOST_CARGO).map(|w| World {
        no_reuse: true,
        ..w
    });
    std::fs::write(fresh.target.join("host"), "").unwrap();
    // a fresh red of another check takes no test green, and the kept one stands though the host changed
    assert_eq!(answer(&fresh, "lint", &a, false).code, 1);
    let stands = answer(&world, "test", &a, false);
    assert!(stands.stdout.contains("test unchanged on rust/a"));
    let before = super::kept::test_runs(&world);
    let red = answer(&fresh, "test", &a, false);
    assert_eq!(red.code, 1, "{}", red.stdout);
    assert!(!kept_file(&root, "test").exists() && !kept_file(&root, "binary").exists());
    let again = answer(&world, "test", &a, false);
    assert!(!again.stdout.contains("unchanged"), "{}", again.stdout);
    assert_eq!(super::kept::test_runs(&world), before + 1);
}
