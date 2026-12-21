// A day of the guard log packed as the host's nightly tidy packs it (483 T66), for the log's readers' tests: flat `<name>` files
// in `<dir>/archive/<day>.tar.gz`.

use std::path::Path;
use std::process::Command;

// `entries` (a file name and its text each) packed into `dir`'s `archive/<day>.tar.gz`.
pub fn pack(dir: &Path, day: &str, entries: &[(&str, &str)]) {
    let src = crate::checks::scratch("guard-log-day");
    for (n, text) in entries {
        std::fs::write(src.join(n), text).unwrap();
    }
    std::fs::create_dir_all(dir.join("archive")).unwrap();
    let names: Vec<&str> = entries.iter().map(|(n, _)| *n).collect();
    let done = Command::new("tar")
        .arg("-czf")
        .arg(dir.join("archive").join(format!("{day}.tar.gz")))
        .arg("-C")
        .arg(src.path())
        .args(&names)
        .status()
        .unwrap();
    assert!(done.success());
}
