use std::path::{Path, PathBuf};

// The Thumbnail Managing Standard 0.9.0's flavors and the pixels each holds (docs/linux-integration.md §4).
const FLAVORS: [(&str, u32); 4] = [
    ("normal", 128),
    ("large", 256),
    ("x-large", 512),
    ("xx-large", 1024),
];

/// The files that may hold `uri`'s thumbnail under the cache dir, from the flavor that covers `pixels` up.
pub fn candidates(cache: &Path, uri: &str, pixels: u32) -> Vec<PathBuf> {
    let name: String = md5(uri.as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    let first = FLAVORS
        .iter()
        .position(|(_, size)| *size >= pixels)
        .unwrap_or(FLAVORS.len() - 1);
    FLAVORS[first..]
        .iter()
        .map(|(flavor, _)| {
            cache
                .join("thumbnails")
                .join(flavor)
                .join(format!("{name}.png"))
        })
        .collect()
}

/// The text of the PNG `tEXt` chunk `key`, where the spec keeps `Thumb::URI` and `Thumb::MTime`.
pub fn text<'a>(png: &'a [u8], key: &str) -> Option<&'a str> {
    let mut rest = png.strip_prefix(b"\x89PNG\r\n\x1a\n")?;
    while rest.len() >= 12 {
        let length = u32::from_be_bytes(rest[..4].try_into().ok()?) as usize;
        let data = rest.get(8..8 + length)?;
        if &rest[4..8] == b"tEXt"
            && let Some(value) = data
                .strip_prefix(key.as_bytes())
                .and_then(|after| after.strip_prefix(b"\0"))
        {
            return std::str::from_utf8(value).ok();
        }
        rest = rest.get(12 + length..)?;
    }
    None
}

// RFC 1321, section 3: the spec names a thumbnail by the MD5 of its URI.
fn md5(message: &[u8]) -> [u8; 16] {
    const SHIFTS: [u32; 16] = [7, 12, 17, 22, 5, 9, 14, 20, 4, 11, 16, 23, 6, 10, 15, 21];
    let sines: Vec<u32> = (1..=64)
        .map(|i| (f64::from(i).sin().abs() * 4_294_967_296.0) as u32)
        .collect();
    let mut padded = message.to_vec();
    padded.push(0x80);
    while padded.len() % 64 != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&((message.len() as u64).wrapping_mul(8)).to_le_bytes());
    let mut state: [u32; 4] = [0x6745_2301, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    for block in padded.as_chunks::<64>().0 {
        let words: Vec<u32> = block
            .as_chunks::<4>()
            .0
            .iter()
            .map(|word| u32::from_le_bytes(*word))
            .collect();
        let [mut a, mut b, mut c, mut d] = state;
        for i in 0..64 {
            let (mix, index) = match i / 16 {
                0 => ((b & c) | (!b & d), i),
                1 => ((d & b) | (!d & c), (5 * i + 1) % 16),
                2 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | !d), (7 * i) % 16),
            };
            let sum = mix
                .wrapping_add(a)
                .wrapping_add(sines[i])
                .wrapping_add(words[index]);
            (a, d, c) = (d, c, b);
            b = b.wrapping_add(sum.rotate_left(SHIFTS[(i / 16) * 4 + i % 4]));
        }
        for (word, add) in state.iter_mut().zip([a, b, c, d]) {
            *word = word.wrapping_add(add);
        }
    }
    let mut digest = [0u8; 16];
    for (chunk, word) in digest.as_chunks_mut::<4>().0.iter_mut().zip(state) {
        *chunk = word.to_le_bytes();
    }
    digest
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(message: &str) -> String {
        md5(message.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect()
    }

    #[test]
    fn md5_matches_the_test_suite_of_rfc_1321() {
        assert_eq!(hex(""), "d41d8cd98f00b204e9800998ecf8427e");
        assert_eq!(hex("a"), "0cc175b9c0f1b6a831c399e269772661");
        assert_eq!(hex("abc"), "900150983cd24fb0d6963f7d28e17f72");
        assert_eq!(hex("message digest"), "f96b697d7cb7938d525a2f31aaf161d0");
        assert_eq!(
            hex("abcdefghijklmnopqrstuvwxyz"),
            "c3fcd3d76192e4007dfb496cca67e13b"
        );
        assert_eq!(
            hex(&"1234567890".repeat(8)),
            "57edf4a22be3c955ac49da2e2107b67a"
        );
    }

    #[test]
    fn candidates_start_at_the_flavor_that_covers_the_pixels() {
        let files = candidates(Path::new("/c"), "file:///home/a/b.png", 200);
        let name = format!("{}.png", hex("file:///home/a/b.png"));
        assert_eq!(files.len(), 3);
        assert_eq!(files[0], Path::new("/c/thumbnails/large").join(&name));
        assert_eq!(files[2], Path::new("/c/thumbnails/xx-large").join(&name));
        assert_eq!(candidates(Path::new("/c"), "x", 4096).len(), 1);
    }

    #[test]
    fn text_reads_a_text_chunk_and_skips_the_others() {
        let chunk = |kind: &[u8], data: &[u8]| {
            let mut bytes = (data.len() as u32).to_be_bytes().to_vec();
            bytes.extend_from_slice(kind);
            bytes.extend_from_slice(data);
            bytes.extend_from_slice(&[0; 4]);
            bytes
        };
        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        png.extend(chunk(b"IHDR", &[0; 13]));
        png.extend(chunk(b"tEXt", b"Thumb::URI\0file:///a"));
        png.extend(chunk(b"tEXt", b"Thumb::MTime\x001700000000"));
        png.extend(chunk(b"IEND", &[]));
        assert_eq!(text(&png, "Thumb::MTime"), Some("1700000000"));
        assert_eq!(text(&png, "Thumb::URI"), Some("file:///a"));
        assert_eq!(text(&png, "Thumb::Size"), None);
        assert_eq!(text(b"not a png", "Thumb::URI"), None);
    }
}
