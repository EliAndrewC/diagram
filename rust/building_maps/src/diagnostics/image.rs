// A render read as RGB for the two diagnostics, and the class id map a page carries ([`decode_idmap`]). The pixels are meant to be those
// that PIL, Python's image library, gives for `Image.open(...).convert("RGB")`; the tests hold each format and mode in `image/pil.json` to
// PIL's own reading, exactly but for JPEG, whose decoders round differently.
//
// Every PNG form is read here: a palette expanded, a low-depth gray scaled to 8 bits, alpha dropped and never composited, and a 16-bit
// sample cut to its high byte, except 16-bit gray, which PIL reads as `I;16` and clips at 255. Every other format goes through the `image`
// crate, but for the TIFF and icon forms it refuses ([`tiff_past_the_crate`], [`ico_png`]).
//
// Research: the diagnostics' images - NONE: decoding, no map decision

use std::sync::LazyLock;

use fancy_regex::Regex;
use l7r_gate_research::pyre::py;
use l7r_gate_research::Error;

use crate::raster::encode::Rgb;

static IDMAP: LazyLock<Regex> =
    LazyLock::new(|| py(r#""idmap":\s*"data:image/png;base64,([A-Za-z0-9+/=]+)""#));
static PALETTE: LazyLock<Regex> = LazyLock::new(|| py(r#""palette":\s*(\{[^{}]*\})"#));
static STEP: LazyLock<Regex> = LazyLock::new(|| py(r#""step":\s*(\d+)"#));

// `bytes` (the file at `path`) as RGB.
//
// # Errors
// Bytes that are no image read here (`PIL.UnidentifiedImageError`), or an image that does not decode.
pub fn rgb(bytes: &[u8], path: &str) -> Result<Rgb, Error> {
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return other(bytes, path);
    }
    let broken = |e: &dyn std::fmt::Display| Error::new("OSError", format!("broken PNG file: {e}"));
    let mut decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().map_err(|e| broken(&e))?;
    let source = reader.info().color_type;
    let mut buf = vec![0; reader.output_buffer_size().unwrap_or(0)];
    let frame = reader.next_frame(&mut buf).map_err(|e| broken(&e))?;
    let wide = frame.bit_depth == png::BitDepth::Sixteen;
    let channels = frame.color_type.samples();
    let (width, height) = (frame.width as usize, frame.height as usize);
    let sample = |px: &[u8], i: usize| -> u8 {
        if !wide {
            return px[i];
        }
        let v = u16::from_be_bytes([px[2 * i], px[2 * i + 1]]);
        if source == png::ColorType::Grayscale {
            u8::try_from(v.min(255)).unwrap_or(255) // PIL's `I;16` to RGB: clipped, not scaled
        } else {
            px[2 * i] // `;16B` raw modes: the high byte
        }
    };
    let step = channels * if wide { 2 } else { 1 };
    let mut data = Vec::with_capacity(width * height * 3);
    for row in buf[..frame.buffer_size()].chunks(frame.line_size) {
        for px in row[..width * step].chunks(step) {
            if channels < 3 {
                data.extend([sample(px, 0); 3]);
            } else {
                data.extend([sample(px, 0), sample(px, 1), sample(px, 2)]);
            }
        }
    }
    Ok(Rgb {
        width,
        height,
        data,
    })
}

// Any other format the `image` crate reads, as PIL's `convert("RGB")` makes it: gray replicated, alpha dropped and never composited, a
// 16-bit gray clipped at 255 as PIL's `I;16` is, any other 16-bit sample cut to its high byte, CMYK as PIL inverts it.
fn other(bytes: &[u8], path: &str) -> Result<Rgb, Error> {
    let unidentified = || {
        Error::new(
            "PIL.UnidentifiedImageError",
            format!(
                "cannot identify image file {}",
                karo_text::py_text::repr(path)
            ),
        )
    };
    // a TGA has no magic number of its own, so it is known by its name
    let format = image::guess_format(bytes)
        .or_else(|_| {
            image::ImageFormat::from_path(path)
                .map_err(|_| ())
                .and_then(|f| {
                    if f == image::ImageFormat::Tga {
                        Ok(f)
                    } else {
                        Err(())
                    }
                })
        })
        .map_err(|()| unidentified())?;
    if format == image::ImageFormat::Ico {
        if let Some(png) = ico_png(bytes) {
            return rgb(png, path);
        }
    }
    if format == image::ImageFormat::Tiff {
        if let Some(read) = tiff_past_the_crate(bytes)? {
            return Ok(read);
        }
    }
    let decoded = image::load_from_memory_with_format(bytes, format)
        .map_err(|e| Error::new("OSError", format!("{format:?} file does not decode: {e}")))?;
    let (width, height) = (decoded.width() as usize, decoded.height() as usize);
    let data = match decoded {
        image::DynamicImage::ImageLuma16(g) => g
            .as_raw()
            .iter()
            .flat_map(|v| [u8::try_from((*v).min(255)).unwrap_or(255); 3])
            .collect(),
        other => other.to_rgb8().into_raw(),
    };
    Ok(Rgb {
        width,
        height,
        data,
    })
}

// The TIFF forms that PIL reads and the `image` crate refuses; `None` for every other TIFF, which is the crate's to read.
//
// - Gray with an unassociated alpha (PIL's `LA`): its gray replicated, its alpha dropped.
// - An 8-bit palette (PIL's `P`): its indices are decoded as gray levels by the `tiff` crate, the `image` crate's own decoder, from a copy
//   that says it is gray ([`said_gray`]), and each is looked up in the color map at its high byte, as PIL reads it.
//
// Any other palette form (PIL's `P;1` to `P;4`, `PA`) is refused, its bits a sample named.
fn tiff_past_the_crate(bytes: &[u8]) -> Result<Option<Rgb>, Error> {
    use tiff::tags::Tag;
    let broken =
        |e: tiff::TiffError| Error::new("OSError", format!("Tiff file does not decode: {e}"));
    let mut d = tiff::decoder::Decoder::new(std::io::Cursor::new(bytes)).map_err(broken)?;
    let (w, h) = d.dimensions().map_err(broken)?;
    let (width, height) = (w as usize, h as usize);
    let photometric = d
        .find_tag_unsigned::<u16>(Tag::PhotometricInterpretation)
        .map_err(broken)?;
    let extra = d
        .find_tag_unsigned_vec::<u16>(Tag::ExtraSamples)
        .map_err(broken)?;
    let gray_alpha = matches!(
        d.colortype(),
        Ok(tiff::ColorType::Multiband {
            bit_depth: 8,
            num_samples: 2
        })
    );
    if photometric == Some(1) && gray_alpha && extra.as_deref() == Some(&[2]) {
        let mut la = vec![0; width * height * 2];
        d.read_image_bytes(&mut la).map_err(broken)?;
        let data = la.chunks(2).flat_map(|px| [px[0]; 3]).collect();
        return Ok(Some(Rgb {
            width,
            height,
            data,
        }));
    }
    if photometric != Some(3) {
        return Ok(None);
    }
    let bits = d
        .find_tag_unsigned_vec::<u16>(Tag::BitsPerSample)
        .map_err(broken)?;
    if bits.as_deref() != Some(&[8]) {
        return Err(Error::new(
            "OSError",
            format!(
                "a TIFF palette image of {:?} bits a sample is not read here: PIL's 8-bit palette (`P`) is the one palette form read",
                bits.unwrap_or_default()
            ),
        ));
    }
    let map = d.get_tag_u16_vec(Tag::ColorMap).map_err(broken)?;
    let plane = map.len() / 3;
    // never `None` on a palette the decoder has read; an empty copy would be the decoder's refusal
    let gray = said_gray(bytes).unwrap_or_default();
    let mut indices = vec![0; width * height];
    tiff::decoder::Decoder::new(std::io::Cursor::new(gray))
        .and_then(|mut g| g.read_image_bytes(&mut indices))
        .map_err(broken)?;
    let at = |i: usize| map.get(i).map_or(0, |v| v.to_be_bytes()[0]);
    let data = indices
        .iter()
        .flat_map(|&i| [0, plane, 2 * plane].map(|p| at(p + usize::from(i))))
        .collect();
    Ok(Some(Rgb {
        width,
        height,
        data,
    }))
}

// A copy of a classic TIFF (a 4-byte offset, a 2-byte count, 12-byte entries; the one form the `image` crate identifies) whose first
// image's photometric interpretation says gray (1), so the `tiff` crate decodes a palette's indices as gray levels, in either byte order;
// `None` where the file names no photometric interpretation, which a palette the decoder has read always does.
fn said_gray(bytes: &[u8]) -> Option<Vec<u8>> {
    // `MM` big-endian, `II` little: the decoder has already read the header
    let big = bytes.first() == Some(&b'M');
    let read = |at: usize, width: usize| -> Option<usize> {
        let b = bytes.get(at..at + width)?;
        let mut v = [0u8; 4];
        let v = if big {
            v[4 - width..].copy_from_slice(b);
            u32::from_be_bytes(v)
        } else {
            v[..width].copy_from_slice(b);
            u32::from_le_bytes(v)
        };
        usize::try_from(v).ok()
    };
    // the first directory's offset at byte 4; a tag's value after its tag, type and count
    let ifd = read(4, 4)?;
    let at = (0..read(ifd, 2)?)
        .map(|i| ifd + 2 + 12 * i)
        .find(|&e| read(e, 2) == Some(262))?
        + 8;
    let mut out = bytes.to_vec();
    out[at..at + 2].copy_from_slice(&if big { [0, 1] } else { [1, 0] });
    Some(out)
}

// The largest image of an icon, by its area and then its depth as PIL picks it, where that image is a PNG: it is then read as any PNG is
// here, because the `image` crate refuses a PNG in an icon that is not RGBA, and PIL writes such a one for an RGB image.
fn ico_png(bytes: &[u8]) -> Option<&[u8]> {
    let n = usize::from(u16::from_le_bytes([*bytes.get(4)?, *bytes.get(5)?]));
    let entry = |i: usize| -> Option<(u32, u16, usize, usize)> {
        let e = bytes.get(6 + 16 * i..6 + 16 * (i + 1))?;
        let side = |b: u8| if b == 0 { 256 } else { u32::from(b) };
        let len = u32::from_le_bytes([e[8], e[9], e[10], e[11]]) as usize;
        let at = u32::from_le_bytes([e[12], e[13], e[14], e[15]]) as usize;
        Some((
            side(e[0]) * side(e[1]),
            u16::from_le_bytes([e[6], e[7]]),
            at,
            len,
        ))
    };
    let (_, _, at, len) = (0..n)
        .filter_map(entry)
        .max_by_key(|(area, bpp, _, _)| (*area, *bpp))?;
    bytes
        .get(at..at + len)
        .filter(|d| d.starts_with(b"\x89PNG\r\n\x1a\n"))
}

// Base64 in the standard alphabet, as Python's `base64.b64decode` reads it.
//
// # Errors
// Incorrect padding.
pub fn b64decode(text: &str) -> Result<Vec<u8>, Error> {
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    // a character outside the alphabet is dropped (`binascii`'s non-strict mode); the data then pads out by its `=`s or is refused
    let sextets: Vec<u8> = text.bytes().filter_map(value).collect();
    let pads = text.bytes().filter(|b| *b == b'=').count();
    let padded = match sextets.len() % 4 {
        0 => true,
        2 => pads >= 2,
        3 => pads >= 1,
        _ => false,
    };
    if !padded {
        return Err(Error::new("binascii.Error", "Incorrect padding"));
    }
    let mut out = Vec::with_capacity(sextets.len() * 3 / 4);
    for chunk in sextets.chunks(4) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0_u32, |n, (i, &s)| n | (u32::from(s) << (18 - 6 * i)));
        out.extend(&n.to_be_bytes()[1..chunk.len()]);
    }
    Ok(out)
}

// A palette entry's key as the attribution sorts and reads it: `(green, red)` - the palette's row, then its red value.
pub type Key = (i64, i64);

// A palette key as the page writes it: `"red"` on the palette's first row, `"red,green"` past it, where the page has more than 63 kinds
// and the green channel counts the rows (`palette_key` in `raster.rs`). Both halves are read, because a page of that many kinds answers
// by both channels (`keyAtPoint` in `page.js`).
//
// # Errors
// A key of neither form, in the words of Python's `int()`.
pub fn palette_key_of(k: &str) -> Result<Key, Error> {
    let bad = || {
        Error::new(
            "ValueError",
            format!(
                "invalid literal for int() with base 10: {}",
                karo_text::py_text::repr(k)
            ),
        )
    };
    let (red, green) = k.split_once(',').unwrap_or((k, "0"));
    let int = |s: &str| super::args::py_int(s).map_err(|_| bad());
    Ok((int(green)?, int(red)?))
}

// The class id map a page carries: its red and green channels row by row, `{(green, red): class key}` and the palette step.
#[derive(Debug)]
pub struct IdMap {
    pub width: usize,
    pub height: usize,
    pub red: Vec<u8>,
    pub green: Vec<u8>,
    pub palette: Vec<(Key, String)>,
    pub step: i64,
}

// The page's id map decoded: the first `"idmap"`, `"palette"` and `"step"` in its text, none where any is missing (a page rendered
// without its raster).
//
// # Errors
// The id map no PNG or no base64, the palette no JSON object, or a key of neither form ([`palette_key_of`]).
pub fn decode_idmap(html: &str) -> Result<Option<IdMap>, Error> {
    let first = |re: &Regex| re.captures(html).ok().flatten().map(|c| c[1].to_owned());
    let (Some(data), Some(palette), Some(step)) = (first(&IDMAP), first(&PALETTE), first(&STEP))
    else {
        return Ok(None);
    };
    let png = rgb(&b64decode(&data)?, "<the id map>")?;
    let object = karo_text::pyjson::loads(&palette)
        .map_err(|e| Error::new("json.decoder.JSONDecodeError", e.to_string()))?;
    let mut keys = Vec::new();
    for (k, v) in object.as_object().into_iter().flatten() {
        keys.push((palette_key_of(k)?, karo_text::pyjson::py_str(v)));
    }
    Ok(Some(IdMap {
        width: png.width,
        height: png.height,
        red: png.data.iter().step_by(3).copied().collect(),
        green: png.data.iter().skip(1).step_by(3).copied().collect(),
        palette: keys,
        step: step.parse().unwrap_or(0),
    }))
}

#[cfg(test)]
pub(crate) mod tests;
