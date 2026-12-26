// BYTES READ AS TEXT, bad UTF-8 replaced, as `String::from_utf8_lossy` reads them, and faster where all of it is good: the standard function
// walks every byte, and one ranking read tens of megabytes of git's replies and of logs by it, a fourteenth of its instructions (S1810,
// 2026-12-25). Good text is told by one pass of `from_utf8`, which takes plain letters many at a time.

// `bytes` as text, the buffer itself where it is good UTF-8.
#[must_use]
pub fn owned(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned())
}

// `bytes` as text, copied.
#[must_use]
pub fn text(bytes: &[u8]) -> String {
    let good = std::str::from_utf8(bytes).map(str::to_owned);
    good.unwrap_or_else(|_| String::from_utf8_lossy(bytes).into_owned())
}

#[cfg(test)]
mod tests {
    // Would catch: bad bytes lost or refused where the standard reading replaces them, or good text changed.
    #[test]
    fn bytes_read_as_the_standard_reading_reads_them() {
        for bytes in [
            &b"plain"[..],
            "caf\u{e9} \u{5c71}".as_bytes(),
            b"a\xffb\xc3",
            b"",
        ] {
            let same = String::from_utf8_lossy(bytes);
            assert_eq!(super::text(bytes), same);
            assert_eq!(super::owned(bytes.to_vec()), same);
        }
    }
}
