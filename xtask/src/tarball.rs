//! A .tgz file, as npm installs packages from, a translation of v1's `src/node/tarball.ts`: a tar
//! archive in the POSIX ustar format, gzipped. The site publishes the command line this way, so
//! `npx` and `npm install` take it straight from statlab.cc. Every entry gets the same time, so the
//! same files always make the same bytes. Where it differs from v1: the gzip stream is
//! miniz_oxide's at level 9 rather than zlib's, so the bytes differ though the archive is the same.

use miniz_oxide::deflate::compress_to_vec;
use statlab_report::writers::zip::crc32;

pub struct TarFile<'a> {
    /// Its path in the archive, at most 99 bytes: npm expects package/...
    pub name: &'a str,
    pub data: &'a [u8],
    pub executable: bool,
}

const BLOCK: usize = 512;

/// A number as the format writes it: octal digits, zero-padded, then a NUL.
fn octal(value: u64, width: usize) -> String {
    format!("{value:0w$o}\0", w = width - 1)
}

fn header(name: &str, size: usize, mode: u64, mtime: u64) -> Result<[u8; BLOCK], String> {
    let mut block = [0u8; BLOCK];
    let mut put = |text: &str, at: usize| block[at..at + text.len()].copy_from_slice(text.as_bytes());
    if name.len() >= 100 {
        return Err(format!("The name {name} is too long for a tar archive."));
    }
    put(name, 0);
    put(&octal(mode, 8), 100);
    put(&octal(0, 8), 108); // owner
    put(&octal(0, 8), 116); // group
    put(&octal(size as u64, 12), 124);
    put(&octal(mtime, 12), 136);
    put("        ", 148); // the checksum counts its own field as spaces
    put("0", 156); // a regular file
    put("ustar\u{0}00", 257);
    let sum: u64 = block.iter().map(|&byte| u64::from(byte)).sum();
    let checksum = format!("{sum:06o}\0 ");
    block[148..148 + checksum.len()].copy_from_slice(checksum.as_bytes());
    Ok(block)
}

/// The files as a gzipped tar archive, each dated `mtime` (seconds since 1970).
pub fn tar_gz(files: &[TarFile], mtime: u64) -> Result<Vec<u8>, String> {
    let mut archive = Vec::new();
    for file in files {
        archive.extend_from_slice(&header(file.name, file.data.len(), if file.executable { 0o755 } else { 0o644 }, mtime)?);
        archive.extend_from_slice(file.data);
        let pad = (BLOCK - file.data.len() % BLOCK) % BLOCK;
        archive.extend(std::iter::repeat_n(0, pad));
    }
    archive.extend(std::iter::repeat_n(0, BLOCK * 2)); // the end of the archive
    Ok(gzip(&archive))
}

/// RFC 1952: a header with no name or time, the deflated data, its CRC-32 and its length.
fn gzip(data: &[u8]) -> Vec<u8> {
    let mut out = vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 2, 255];
    out.extend(compress_to_vec(data, 9));
    out.extend(crc32(data).to_le_bytes());
    out.extend((data.len() as u32).to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gunzip(bytes: &[u8]) -> Vec<u8> {
        let body = &bytes[10..bytes.len() - 8];
        let data = miniz_oxide::inflate::decompress_to_vec(body).unwrap();
        assert_eq!(bytes[bytes.len() - 8..bytes.len() - 4], crc32(&data).to_le_bytes());
        assert_eq!(bytes[bytes.len() - 4..], (data.len() as u32).to_le_bytes());
        data
    }

    #[test]
    fn writes_a_ustar_archive_npm_can_read() {
        let files = [
            TarFile { name: "package/package.json", data: b"{}\n", executable: false },
            TarFile { name: "package/statlab.cjs", data: &[7u8; 600], executable: true },
        ];
        let tar = gunzip(&tar_gz(&files, 499_162_500).unwrap());
        // Two headers, the data padded to blocks, and two empty blocks at the end.
        assert_eq!(tar.len(), BLOCK * (1 + 1 + 1 + 2 + 2));
        let first = &tar[..BLOCK];
        assert_eq!(&first[..20], b"package/package.json");
        assert_eq!(&first[100..108], b"0000644\0");
        assert_eq!(&first[124..136], b"00000000003\0");
        assert_eq!(&first[136..148], b"03560116604\0");
        assert_eq!(&first[257..265], b"ustar\x0000");
        // The checksum: the header's bytes summed, its own field as spaces.
        let mut blank = first.to_vec();
        blank[148..156].copy_from_slice(b"        ");
        let sum: u64 = blank.iter().map(|&byte| u64::from(byte)).sum();
        assert_eq!(&first[148..156], format!("{sum:06o}\0 ").as_bytes());
        assert_eq!(&tar[BLOCK..BLOCK + 3], b"{}\n");
        let second = &tar[2 * BLOCK..3 * BLOCK];
        assert_eq!(&second[100..108], b"0000755\0");
        assert_eq!(&second[124..136], b"00000001130\0");
        assert!(tar[3 * BLOCK..5 * BLOCK].starts_with(&[7u8; 600]));
        assert!(tar[5 * BLOCK - 424..].iter().all(|&byte| byte == 0));
    }

    #[test]
    fn makes_the_same_bytes_from_the_same_files() {
        let files = [TarFile { name: "package/a", data: b"a", executable: false }];
        assert_eq!(tar_gz(&files, 1).unwrap(), tar_gz(&files, 1).unwrap());
    }

    #[test]
    fn refuses_a_name_too_long_for_the_format() {
        let name = format!("package/{}", "a".repeat(92));
        assert!(tar_gz(&[TarFile { name: &name, data: b"", executable: false }], 0).is_err());
    }
}
