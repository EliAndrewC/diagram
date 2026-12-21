// A day's archive read in memory (483 T66): `gzip -dc` decompresses it and its tar blocks are walked here, each regular file handed
// on by its base name with its bytes, so no entry touches the disk. WHY: unpacking the 30 archives of 2026-12-21 (172,439 entries,
// 17 MB packed, 121 MB unpacked) into a scratch directory took 49.6 s, nearly all of it creating and removing files (24.4 s of
// system time); decompressing them to a pipe took 9.6 s (`time` over a loop of `tar -xzf` against one of `tar -xzOf`, 2026-12-21).
//
// The tidy packs with GNU tar's default here, a POSIX (pax) archive: each file's header is preceded by an extended header (`x`) whose
// `path=` record, where present, names it. A GNU long name (`L`) is read the same way, and a `ustar` prefix field is joined to the
// name; every other kind (a directory, a link, a global header) is passed over.

use std::path::Path;
use std::process::Command;

// The tar format's block.
// PROCESS: NONE (the format's, no process decision)
const BLOCK: usize = 512;

// Each regular file `archive` holds, by base name, with its bytes; false (and nothing handed on) where it does not decompress.
pub(super) fn files(archive: &Path, mut f: impl FnMut(&str, &[u8])) -> bool {
    let Ok(out) = Command::new("gzip").arg("-dc").arg(archive).output() else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    walk(&out.stdout, &mut f);
    true
}

// The tar blocks of `data`, each regular file handed to `f`; a cut or unreadable header ends the walk.
fn walk(data: &[u8], f: &mut impl FnMut(&str, &[u8])) {
    let mut at = 0;
    let mut long: Option<String> = None;
    while let Some(header) = data.get(at..at + BLOCK) {
        if header.iter().all(|&b| b == 0) {
            return;
        }
        let Some(size) = octal(&header[124..136]) else {
            return;
        };
        let start = at + BLOCK;
        let Some(body) = data.get(start..start + size) else {
            return;
        };
        match header[156] {
            b'x' => long = pax_path(body).or(long),
            b'L' => long = Some(cstr(body)),
            b'0' | 0 => {
                let name = long.take().unwrap_or_else(|| name(header));
                f(base(&name), body);
            }
            _ => long = None,
        }
        at = start + size.div_ceil(BLOCK) * BLOCK;
    }
}

// The header's name, its `ustar` prefix joined before it.
fn name(header: &[u8]) -> String {
    let name = cstr(&header[..100]);
    let prefix = cstr(&header[345..500]);
    if header[257..262] == *b"ustar" && !prefix.is_empty() {
        format!("{prefix}/{name}")
    } else {
        name
    }
}

// The last component of a path in the archive (`./x.json` and `x.json` alike).
fn base(name: &str) -> &str {
    name.trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or(name)
}

// The text up to the first NUL.
fn cstr(bytes: &[u8]) -> String {
    let end = bytes.iter().position(|&b| b == 0).unwrap_or(bytes.len());
    String::from_utf8_lossy(&bytes[..end]).into_owned()
}

// A size field: octal digits, spaces and NULs around them; none where it is not (a base-256 size, far past any entry's).
fn octal(field: &[u8]) -> Option<usize> {
    let text = cstr(field);
    let digits = text.trim();
    if digits.is_empty() {
        return Some(0);
    }
    usize::from_str_radix(digits, 8).ok()
}

// The `path` of a pax extended header: its records each `<length> <key>=<value>\n`.
fn pax_path(body: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(body);
    text.lines()
        .filter_map(|record| record.split_once(' ')?.1.strip_prefix("path="))
        .next_back()
        .map(str::to_owned)
}

#[cfg(test)]
mod tests;
