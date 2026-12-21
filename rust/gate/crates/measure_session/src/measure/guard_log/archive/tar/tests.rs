// A day's archive read in memory (483 T66): each of GNU tar's forms - pax, GNU long names, a ustar prefix - names its files as `tar`
// would unpack them, and a cut or foreign archive ends the walk.

use std::path::Path;
use std::process::Command;

use super::{files, walk, BLOCK};

// `tar -czf` of `names` (paths under `src`) in `format`, into `out`.
fn pack(src: &Path, out: &Path, format: &str, names: &[&str]) {
    let done = Command::new("tar")
        .arg(format!("--format={format}"))
        .arg("-czf")
        .arg(out)
        .arg("-C")
        .arg(src)
        .args(names)
        .status()
        .unwrap();
    assert!(done.success());
}

fn read(archive: &Path) -> (bool, Vec<(String, String)>) {
    let mut got = Vec::new();
    let ok = files(archive, |n, b| {
        got.push((n.to_owned(), String::from_utf8_lossy(b).into_owned()));
    });
    got.sort();
    (ok, got)
}

fn pair(n: &str, b: &str) -> (String, String) {
    (n.to_owned(), b.to_owned())
}

#[test]
fn every_format_tar_writes_names_its_files_by_base_name() {
    let src = crate::checks::scratch("tar-src");
    let deep = format!("{}/{}", "d".repeat(90), "e".repeat(90));
    std::fs::create_dir_all(src.join(&deep)).unwrap();
    let long = "x".repeat(120) + ".json";
    std::fs::write(src.join("a.json"), "{\"a\": 1}").unwrap();
    std::fs::write(src.join(&long), "").unwrap();
    std::fs::write(src.join(&deep).join("b.json"), "b".repeat(700)).unwrap();
    let want = vec![
        pair("a.json", "{\"a\": 1}"),
        pair("b.json", &"b".repeat(700)),
    ];
    for format in ["posix", "gnu", "ustar"] {
        let out = src.join(format!("{format}.tar.gz"));
        let mut names = vec!["a.json".to_owned(), deep.clone()];
        if format != "ustar" {
            names.push(long.clone());
        }
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        pack(src.path(), &out, format, &refs);
        let (ok, got) = read(&out);
        let mut expected = want.clone();
        if format != "ustar" {
            expected.push(pair(&long, ""));
        }
        assert!(ok, "{format}");
        assert_eq!(got, expected, "{format}");
    }
}

#[test]
fn an_archive_that_does_not_decompress_hands_on_nothing() {
    let src = crate::checks::scratch("tar-bad");
    let bad = src.join("bad.tar.gz");
    std::fs::write(&bad, "not gzip").unwrap();
    assert_eq!(read(&bad), (false, Vec::new()));
    assert_eq!(read(&src.join("absent.tar.gz")), (false, Vec::new()));
}

// One header block of a regular file `name` of `size` bytes, its size field `field` where given.
fn header(name: &str, field: &[u8], kind: u8) -> Vec<u8> {
    let mut h = vec![0u8; BLOCK];
    h[..name.len()].copy_from_slice(name.as_bytes());
    h[124..124 + field.len()].copy_from_slice(field);
    h[156] = kind;
    h
}

fn walked(data: &[u8]) -> Vec<String> {
    let mut got = Vec::new();
    walk(data, &mut |n, b| {
        got.push(format!("{n}={}", String::from_utf8_lossy(b)));
    });
    got
}

#[test]
fn a_cut_or_unreadable_header_ends_the_walk() {
    // an empty size field is a file of no bytes; a directory is passed over
    let mut data = header("./e.json", b"", 0);
    data.extend(header("dir/", b"0000000\0", b'5'));
    // a base-256 size, past any entry's, ends it
    let mut big = data.clone();
    big.extend(header("big.json", &[0x80, 0, 0, 1], b'0'));
    big.extend(header("after.json", b"1\0", b'0'));
    assert_eq!(walked(&big), vec!["e.json=".to_owned()]);
    // a body cut short ends it
    let mut cut = data.clone();
    cut.extend(header("c.json", b"0000010\0", b'0'));
    cut.extend(b"abc");
    assert_eq!(walked(&cut), vec!["e.json=".to_owned()]);
    // a header cut short ends it, as the end of the data does
    data.extend([1u8; 100]);
    assert_eq!(walked(&data), vec!["e.json=".to_owned()]);
}
