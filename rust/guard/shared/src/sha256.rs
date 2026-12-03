//! SHA-256 (FIPS 180-4), for the one hash a guard writes into a file name (`pair-hooks`' bypass log: `<utc>-<sha256[:6]>.json`) -
//! a few lines here rather than a crate for six hex digits.

const K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

#[cfg(target_arch = "x86_64")]
use std::arch::is_x86_feature_detected;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::{
    __m128i, _mm_add_epi32, _mm_alignr_epi8, _mm_blend_epi16, _mm_loadu_si128, _mm_set_epi64x,
    _mm_sha256msg1_epu32, _mm_sha256msg2_epu32, _mm_sha256rnds2_epu32, _mm_shuffle_epi32,
    _mm_shuffle_epi8, _mm_storeu_si128,
};

/// The blocks of `data` (a whole number of 64-byte blocks) folded into the state: on the CPU's SHA instructions where it has them,
/// else a round at a time. The rounds in Rust cost about 4,400 instructions a block, 290M of the claims walk's 2,206M; the SHA
/// instructions about 150 (462 T605, callgrind 2026-11-29). `fast` is the detection's answer, given so a test runs both ways.
fn compress_all(h: &mut [u32; 8], data: &[u8], fast: bool) {
    #[cfg(target_arch = "x86_64")]
    if fast {
        // SAFETY: `fast` is true only where `sha_ni()` found every feature `compress_ni` enables
        unsafe { compress_ni(h, data) };
        return;
    }
    let _ = fast;
    for block in data.chunks_exact(64) {
        compress(h, block);
    }
}

/// Whether this CPU has the SHA extensions and the SSE levels their rounds use, asked once.
fn sha_ni() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        static HAS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *HAS.get_or_init(|| {
            is_x86_feature_detected!("sha")
                && is_x86_feature_detected!("sse4.1")
                && is_x86_feature_detected!("ssse3")
        })
    }
    #[cfg(not(target_arch = "x86_64"))]
    false
}

/// The state folded over `data`'s whole 64-byte blocks on the x86 SHA extensions (Intel's published sequence: the state held as ABEF
/// and CDGH, four rounds a schedule word). An item of this file, in no module of its own, so the digests' and views' reach tests read
/// it as the hashed code it is (462 T605's repair: an inline `mod` and its `use super::K` read there as reaches outside the set).
///
/// # Safety
///
/// The CPU has the `sha`, `sse2`, `ssse3` and `sse4.1` features.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "sha,sse2,ssse3,sse4.1")]
unsafe fn compress_ni(h: &mut [u32; 8], data: &[u8]) {
    // each 32-bit word's bytes reversed: the message is big-endian
    let swap = _mm_set_epi64x(0x0c0d_0e0f_0809_0a0b, 0x0405_0607_0001_0203);
    // SAFETY: every load and store is of 16 bytes inside the 32-byte state, the 64-byte block or the 256-byte `K`
    unsafe {
        let at: *mut __m128i = h.as_mut_ptr().cast();
        let dcba = _mm_loadu_si128(at);
        let efgh = _mm_shuffle_epi32(_mm_loadu_si128(at.add(1)), 0x1b);
        let cdab = _mm_shuffle_epi32(dcba, 0xb1);
        let mut abef = _mm_alignr_epi8(cdab, efgh, 8);
        let mut cdgh = _mm_blend_epi16(efgh, cdab, 0xf0);
        let k: *const __m128i = K.as_ptr().cast();
        for block in data.chunks_exact(64) {
            let (abef_was, cdgh_was) = (abef, cdgh);
            let words: *const __m128i = block.as_ptr().cast();
            let mut w = [0, 1, 2, 3].map(|i| _mm_shuffle_epi8(_mm_loadu_si128(words.add(i)), swap));
            for i in 0..16 {
                let wi = if i < 4 {
                    w[i]
                } else {
                    let next = _mm_sha256msg2_epu32(
                        _mm_add_epi32(
                            _mm_sha256msg1_epu32(w[0], w[1]),
                            _mm_alignr_epi8(w[3], w[2], 4),
                        ),
                        w[3],
                    );
                    w = [w[1], w[2], w[3], next];
                    next
                };
                let t = _mm_add_epi32(wi, _mm_loadu_si128(k.add(i)));
                cdgh = _mm_sha256rnds2_epu32(cdgh, abef, t);
                abef = _mm_sha256rnds2_epu32(abef, cdgh, _mm_shuffle_epi32(t, 0x0e));
            }
            abef = _mm_add_epi32(abef, abef_was);
            cdgh = _mm_add_epi32(cdgh, cdgh_was);
        }
        let feba = _mm_shuffle_epi32(abef, 0x1b);
        let dchg = _mm_shuffle_epi32(cdgh, 0xb1);
        _mm_storeu_si128(at, _mm_blend_epi16(feba, dchg, 0xf0));
        _mm_storeu_si128(at.add(1), _mm_alignr_epi8(dchg, feba, 8));
    }
}

/// One 64-byte block folded into the state, a round at a time: where the CPU has no SHA extensions.
fn compress(h: &mut [u32; 8], block: &[u8]) {
    let mut w = [0u32; 64];
    for (i, word) in block.chunks_exact(4).enumerate() {
        w[i] = u32::from_be_bytes([word[0], word[1], word[2], word[3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16]
            .wrapping_add(s0)
            .wrapping_add(w[i - 7])
            .wrapping_add(s1);
    }
    let mut v = *h;
    for i in 0..64 {
        let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
        let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
        let t1 = v[7]
            .wrapping_add(s1)
            .wrapping_add(ch)
            .wrapping_add(K[i])
            .wrapping_add(w[i]);
        let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
        let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
        let t2 = s0.wrapping_add(maj);
        v = [
            t1.wrapping_add(t2),
            v[0],
            v[1],
            v[2],
            v[3].wrapping_add(t1),
            v[4],
            v[5],
            v[6],
        ];
    }
    for (a, b) in h.iter_mut().zip(v) {
        *a = a.wrapping_add(b);
    }
}

/// The hex digest of `data`.
#[must_use]
pub fn hex(data: &[u8]) -> String {
    hex_with(data, sha_ni())
}

/// A review's content key of a sheet whose drawing and notes are these bytes (an absent file's are none): the first 16 hex digits of
/// each file's name, a NUL, its bytes and a NUL, the drawing first. The reviews crate keys a verdict to it (`prereq::files_key`) and
/// the scratch sweep reads it to tell a review snapshot that still carries a verdict (473 T09), so the two never drift apart.
#[must_use]
pub fn sheet_key(sheet: &str, svg: &[u8], notes: &[u8]) -> String {
    let mut data = Vec::new();
    for (name, bytes) in [
        (format!("{sheet}.svg"), svg),
        (format!("{sheet}.notes.md"), notes),
    ] {
        data.extend_from_slice(name.as_bytes());
        data.push(0);
        data.extend_from_slice(bytes);
        data.push(0);
    }
    hex(&data)[..16].to_owned()
}

/// [`hex`], on the SHA instructions or not as `fast` says.
fn hex_with(data: &[u8], fast: bool) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    // the whole blocks read where they lie; only the tail is copied, to be padded
    let whole = data.len() - data.len() % 64;
    let rest = &data[whole..];
    compress_all(&mut h, &data[..whole], fast);
    let mut tail = [0u8; 128];
    tail[..rest.len()].copy_from_slice(rest);
    tail[rest.len()] = 0x80;
    let used = if rest.len() < 56 { 64 } else { 128 };
    let bits = (data.len() as u64).wrapping_mul(8);
    tail[used - 8..used].copy_from_slice(&bits.to_be_bytes());
    compress_all(&mut h, &tail[..used], fast);
    let mut out = String::with_capacity(64);
    for byte in h.iter().flat_map(|x| x.to_be_bytes()) {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{hex, hex_with, sheet_key};

    #[test]
    fn a_sheet_s_key_hashes_its_two_files_named() {
        assert_eq!(
            sheet_key("s", b"x", b"x"),
            hex(b"s.svg\0x\0s.notes.md\0x\0")[..16]
        );
        assert_eq!(sheet_key("s", b"", b"").len(), 16);
    }

    #[test]
    fn the_standards_vectors() {
        assert_eq!(
            hex(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }

    #[test]
    fn every_padding_boundary_digests_as_sha256sum_does() {
        // byte i is i * 31 % 251; each digest is `sha256sum`'s of the same bytes (462 T605): one block, the padding's two-block turn at
        // 56, a whole block, past it, and many blocks
        let cases = [
            (
                55,
                "5458389fd37b67768b5f165f23d2c9022c09c6e72f11f2c2fe5758d0836e7fb2",
            ),
            (
                56,
                "abbbbc5fbfb4258624e16b44a1ab421bf5b2a4cd1658aaed6e2c790705a5c513",
            ),
            (
                63,
                "6c620e057c22f5d3ed1a3ddbbbfd5644b531af3d1ca9a276eadc4efbdb5122a5",
            ),
            (
                64,
                "37fd14d59d20906ab02c3e8b5b7ccf56cd026f9ed2777c0e4b413f22bdb4823e",
            ),
            (
                65,
                "f6cc2c6adcdc6aba12e9588dabfb605def0f1ec6def93ebaccedcaab728cae9e",
            ),
            (
                119,
                "4d44da4b99e65c9845a922dee0c8095b902f5e06df648af0a4e0a0d461df4ea9",
            ),
            (
                1000,
                "f3f55c45264850b8475533289ff43ab81fa1eb3bf781267db645e1ce0c193379",
            ),
        ];
        for (n, want) in cases {
            let data: Vec<u8> = (0..n)
                .map(|i: u32| u8::try_from(i * 31 % 251).unwrap())
                .collect();
            assert_eq!(hex(&data), want, "{n} bytes");
            // the rounds in Rust, which a CPU with the SHA extensions never takes otherwise
            let slow = hex_with(&data, false);
            assert_eq!(slow, want, "{n} bytes, in Rust");
        }
    }
}
