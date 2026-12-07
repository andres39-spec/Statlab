//! ZIP archives for Excel workbooks. Reading is a translation of fflate's `unzip` and `inflate`
//! (0.8), which v1's Excel reader (read-excel-file) uses: the end-of-central-directory record found
//! by searching back from the end, ZIP64 sizes and offsets where the record says so, names in UTF-8
//! when the entry's flag says so and in Latin-1 otherwise, stored or deflated entries, and fflate's
//! leniency with damaged ones (no CRC check, reads past the end as 0), so a damaged workbook reads
//! or fails as in v1. Writing gives a plain archive of entries deflated by miniz_oxide, as v1's
//! writer (write-excel-file, through fflate's `zip`) gives deflated entries, with every entry dated
//! 1980-01-01, so the same worksheet always gives the same bytes; the archives differ from v1's
//! byte for byte, but not the files in them.

use miniz_oxide::deflate::compress_to_vec;

/// Why an archive could not be read; read-excel-file says "Couldn't unzip `.xlsx` file contents"
/// for all of fflate's own errors.
pub const INVALID_ZIP: &str = "Couldn't unzip `.xlsx` file contents";

/// What V8 says when a typed array's `set` would write past its end, as fflate's inflate does
/// for a stored block longer than the entry's size; read-excel-file passes it on as it is.
const OUT_OF_BOUNDS: &str = "offset is out of bounds";

/// A byte, or 0 past the end, as JavaScript's `d[b] | …` reads an undefined element.
fn byte(d: &[u8], b: usize) -> u32 {
    d.get(b).map_or(0, |&x| u32::from(x))
}

fn b2(d: &[u8], b: usize) -> usize {
    (byte(d, b) | byte(d, b.saturating_add(1)) << 8) as usize
}

fn b4(d: &[u8], b: usize) -> u64 {
    u64::from(byte(d, b) | byte(d, b.saturating_add(1)) << 8 | byte(d, b.saturating_add(2)) << 16 | byte(d, b.saturating_add(3)) << 24)
}

fn b8(d: &[u8], b: usize) -> u64 {
    b4(d, b) + b4(d, b.saturating_add(4)) * 4_294_967_296
}

/// The text of a name: UTF-8 (the WHATWG decoder, which replaces what is not) or Latin-1.
fn name_text(bytes: &[u8], utf8: bool) -> String {
    if utf8 { String::from_utf8_lossy(bytes).into_owned() } else { bytes.iter().map(|&b| char::from(b)).collect() }
}

// fflate's inflate (0.8), as `inflateSync(data, { out: new Uint8Array(size) })` runs it: into a
// buffer of the entry's declared size, where writes past the end are lost and reads past it give 0,
// with bits past the end of the input read as 0, and no check of the CRC. A damaged entry can so
// give text, as in v1, rather than an error.

const FLEB: [u32; 32] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0, 0, 0, 0];
const FDEB: [u32; 32] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13, 0, 0];
const CLIM: [usize; 19] = [16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15];
/// fflate's `fl` and `fd`, as its `freb` builds them (with `fl[28] = 258`); `fd` has no element 31,
/// so a distance code of 31 copies undefined, which is 0.
const FL: [u32; 31] =
    [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258, 260, 261];
const FD: [u32; 31] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385,
    24577, 32769,
];

/// fflate's `rev`: the 15 low bits of `i` reversed.
fn rev(i: usize) -> usize {
    let mut x = ((i & 0xAAAA) >> 1) | ((i & 0x5555) << 1);
    x = ((x & 0xCCCC) >> 2) | ((x & 0x3333) << 2);
    x = ((x & 0xF0F0) >> 4) | ((x & 0x0F0F) << 4);
    (((x & 0xFF00) >> 8) | ((x & 0x00FF) << 8)) >> 1
}

/// fflate's `hMap` for reading: each code, bits reversed, gives `symbol << 4 | length`. Its
/// counters are 16-bit; a code past 15 bits (an over-full table) lands on element 0.
fn h_map(cd: &[u8], mb: u32) -> Vec<u16> {
    let mb = mb as usize;
    let mut l = vec![0u16; mb];
    for &c in cd {
        if c != 0 {
            l[usize::from(c) - 1] = l[usize::from(c) - 1].wrapping_add(1);
        }
    }
    let mut le = vec![0u16; mb];
    for i in 1..mb {
        le[i] = (u32::from(le[i - 1]) + u32::from(l[i - 1])).wrapping_shl(1) as u16;
    }
    let mut co = vec![0u16; 1 << mb];
    let rvb = 15 - mb;
    for (i, &c) in cd.iter().enumerate() {
        if c != 0 {
            let sv = ((i << 4) | usize::from(c)) as u16;
            let r = mb - usize::from(c);
            let slot = &mut le[usize::from(c) - 1];
            let mut v = usize::from(*slot) << r;
            *slot = slot.wrapping_add(1);
            let m = v | ((1 << r) - 1);
            while v <= m {
                let index = if v < 32768 { rev(v) >> rvb } else { 0 };
                co[index] = sv;
                v += 1;
            }
        }
    }
    co
}

fn bits(d: &[u8], p: usize, m: u32) -> u32 {
    let o = p / 8;
    ((byte(d, o) | byte(d, o + 1) << 8) >> (p & 7)) & m
}

fn bits16(d: &[u8], p: usize) -> u32 {
    let o = p / 8;
    (byte(d, o) | byte(d, o + 1) << 8 | byte(d, o + 2) << 16) >> (p & 7)
}

/// The output buffer: its declared size, filled as far as written.
struct Out {
    size: usize,
    bytes: Vec<u8>,
}

impl Out {
    fn get(&self, i: usize) -> u8 {
        self.bytes.get(i).copied().unwrap_or(0)
    }
    fn set(&mut self, i: usize, value: u8) {
        if i < self.size {
            if i >= self.bytes.len() {
                self.bytes.resize(i + 1, 0);
            }
            self.bytes[i] = value;
        }
    }
}

enum Inflate {
    /// One of fflate's own errors.
    Flate,
    /// Another JavaScript error, with its message.
    Other(&'static str),
}

/// fflate's `inflt(dat, { i: 2 }, new Uint8Array(size))`.
fn inflate(dat: &[u8], size: usize) -> Result<Vec<u8>, Inflate> {
    let sl = dat.len();
    if sl == 0 {
        // The whole buffer, unwritten.
        let mut zeros = Vec::new();
        zeros.try_reserve_exact(size).map_err(|_| Inflate::Other("Array buffer allocation failed"))?;
        zeros.resize(size, 0);
        return Ok(zeros);
    }
    let mut buf = Out { size, bytes: Vec::new() };
    let (fixed_l, fixed_d) = {
        let mut flt = [0u8; 288];
        flt[..144].fill(8);
        flt[144..256].fill(9);
        flt[256..280].fill(7);
        flt[280..].fill(8);
        (h_map(&flt, 9), h_map(&[5u8; 32], 5))
    };
    let tbts = sl * 8;
    let (mut pos, mut bt) = (0usize, 0usize);
    loop {
        let final_block = bits(dat, pos, 1);
        let kind = bits(dat, pos + 1, 3);
        pos += 3;
        let (lm, dm, lbt, dbt): (Vec<u16>, Vec<u16>, u32, u32);
        match kind {
            0 => {
                let s = pos.div_ceil(8) + 4;
                let l = (byte(dat, s - 4) | byte(dat, s - 3) << 8) as usize;
                let t = s + l;
                if t > sl {
                    return Err(Inflate::Flate);
                }
                // `buf.set(dat.subarray(s, t), bt)`, which throws if it would not fit.
                if bt + l > size {
                    return Err(Inflate::Other(OUT_OF_BOUNDS));
                }
                for (k, &b) in dat[s..t].iter().enumerate() {
                    buf.set(bt + k, b);
                }
                bt += l;
                pos = t * 8;
                if final_block != 0 {
                    break;
                }
                continue;
            }
            1 => (lm, dm, lbt, dbt) = (fixed_l.clone(), fixed_d.clone(), 9, 5),
            2 => {
                let h_lit = bits(dat, pos, 31) as usize + 257;
                let h_cl_len = bits(dat, pos + 10, 15) as usize + 4;
                let tl = h_lit + bits(dat, pos + 5, 31) as usize + 1;
                pos += 14;
                let mut ldt = vec![0u8; tl];
                let mut clt = [0u8; 19];
                for i in 0..h_cl_len {
                    clt[CLIM[i]] = bits(dat, pos + i * 3, 7) as u8;
                }
                pos += h_cl_len * 3;
                let clb = u32::from(*clt.iter().max().unwrap_or(&0));
                let clbmsk = (1u32 << clb) - 1;
                let clm = h_map(&clt, clb);
                let mut i = 0;
                while i < tl {
                    let r = clm[bits(dat, pos, clbmsk) as usize];
                    pos += usize::from(r & 15);
                    let s = r >> 4;
                    if s < 16 {
                        ldt[i] = s as u8;
                        i += 1;
                    } else {
                        let (mut c, mut n) = (0u8, 0usize);
                        if s == 16 {
                            n = 3 + bits(dat, pos, 3) as usize;
                            pos += 2;
                            // `ldt[i - 1]`, undefined (so 0) at the start.
                            c = if i > 0 { ldt[i - 1] } else { 0 };
                        } else if s == 17 {
                            n = 3 + bits(dat, pos, 7) as usize;
                            pos += 3;
                        } else if s == 18 {
                            n = 11 + bits(dat, pos, 127) as usize;
                            pos += 7;
                        }
                        for _ in 0..n {
                            if i < tl {
                                ldt[i] = c;
                            }
                            i += 1;
                        }
                    }
                }
                let (lt, dt) = ldt.split_at(h_lit);
                lbt = u32::from(*lt.iter().max().unwrap_or(&0));
                dbt = u32::from(dt.first().map_or(0, |_| *dt.iter().max().unwrap_or(&0)));
                lm = h_map(lt, lbt);
                dm = h_map(dt, dbt);
            }
            _ => return Err(Inflate::Flate),
        }
        if pos > tbts {
            return Err(Inflate::Flate);
        }
        let (lms, dms) = ((1u32 << lbt) - 1, (1u32 << dbt) - 1);
        loop {
            let c = lm[(bits16(dat, pos) & lms) as usize];
            let sym = usize::from(c >> 4);
            pos += usize::from(c & 15);
            if pos > tbts || c == 0 {
                return Err(Inflate::Flate);
            }
            if sym < 256 {
                buf.set(bt, sym as u8);
                bt += 1;
            } else if sym == 256 {
                break;
            } else {
                let mut add = sym as u32 - 254;
                if sym > 264 {
                    let i = sym - 257;
                    let b = FLEB[i];
                    add = bits(dat, pos, (1 << b) - 1) + FL[i];
                    pos += b as usize;
                }
                let d = dm[(bits16(dat, pos) & dms) as usize];
                let dsym = usize::from(d >> 4);
                if d == 0 {
                    return Err(Inflate::Flate);
                }
                pos += usize::from(d & 15);
                // `fd[31]` is undefined, and so the distance NaN.
                let mut dt = FD.get(dsym).map(|&v| v as usize);
                if dsym > 3 {
                    let b = FDEB[dsym];
                    dt = dt.map(|v| v + (bits16(dat, pos) & ((1 << b) - 1)) as usize);
                    pos += b as usize;
                }
                if pos > tbts {
                    return Err(Inflate::Flate);
                }
                let end = bt + add as usize;
                match dt {
                    Some(dt) if bt < dt => return Err(Inflate::Flate),
                    Some(dt) => {
                        while bt < end {
                            let value = buf.get(bt - dt);
                            buf.set(bt, value);
                            bt += 1;
                        }
                    }
                    None => {
                        while bt < end {
                            buf.set(bt, 0);
                            bt += 1;
                        }
                    }
                }
            }
        }
        if final_block != 0 {
            break;
        }
    }
    // `buf.subarray(0, bt)`.
    let mut out = buf.bytes;
    out.resize(bt.min(size), 0);
    Ok(out)
}

/// Every entry, by name, in the order fflate's `unzip` hands them over, and their bytes:
/// read-excel-file means to keep only `.xml` and `.xml.rels` files, but its `unzipAsync` does not
/// pass that filter on, so every entry is inflated, and a damaged one fails the workbook. Entries of 512 KiB and more that deflate well go to a worker, so they come after
/// the others, and so do their errors; fflate's own errors are `INVALID_ZIP`, and those it throws
/// while reading the directory come before any entry's.
pub fn unzip(data: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let invalid = || INVALID_ZIP.to_owned();
    if data.len() < 22 {
        return Err(invalid());
    }
    let mut e = data.len() - 22;
    while b4(data, e) != 0x0605_4B50 {
        if e == 0 || data.len() - e > 65558 {
            return Err(invalid());
        }
        e -= 1;
    }
    let mut count = b2(data, e + 8) as u64;
    if count == 0 {
        return Ok(Vec::new());
    }
    let mut o = b4(data, e + 16);
    let mut zip64 = e >= 20 && b4(data, e - 20) == 0x0706_4B50;
    if zip64 {
        let ze = usize::try_from(b4(data, e - 12)).unwrap_or(usize::MAX);
        zip64 = b4(data, ze) == 0x0606_4B50;
        if zip64 {
            count = b4(data, ze.saturating_add(32));
            o = b4(data, ze.saturating_add(48));
        }
    }
    let (mut small, mut large) = (Vec::new(), Vec::new());
    let (mut small_error, mut large_error): (Option<String>, Option<String>) = (None, None);
    for _ in 0..count {
        let b = usize::try_from(o).unwrap_or(usize::MAX);
        let name_length = b2(data, b.saturating_add(28));
        let extra_length = b2(data, b.saturating_add(30));
        let name_start = b.saturating_add(46);
        let name_bytes = data.get(name_start.min(data.len())..name_start.saturating_add(name_length).min(data.len())).unwrap_or(&[]);
        let name = name_text(name_bytes, b2(data, b.saturating_add(8)) & 2048 != 0);
        let es = name_start.saturating_add(name_length);
        let (mut compressed, mut size, mut offset) =
            (b4(data, b.saturating_add(20)), b4(data, b.saturating_add(24)), b4(data, b.saturating_add(42)));
        let wide = [compressed, size, offset].map(|v| v == 0xFFFF_FFFF);
        if zip64 && wide.iter().any(|&w| w) {
            // fflate's `z64hs`, which throws "invalid zip data" when no ZIP64 field is there.
            let end = es.saturating_add(extra_length);
            let mut x = es;
            let mut found = false;
            while x.saturating_add(4) < end {
                if b2(data, x) == 1 {
                    let (nsu, nsc) = (usize::from(wide[1]), usize::from(wide[0]));
                    if wide[0] {
                        compressed = b8(data, x + 4 + 8 * nsu);
                    }
                    if wide[1] {
                        size = b8(data, x + 4);
                    }
                    if wide[2] {
                        offset = b8(data, x + 4 + 8 * (nsu + nsc));
                    }
                    found = true;
                    break;
                }
                x = x.saturating_add(4 + b2(data, x.saturating_add(2)));
            }
            if !found {
                return Err(invalid());
            }
        }
        let method = b2(data, b.saturating_add(10));
        o = es.saturating_add(extra_length).saturating_add(b2(data, b.saturating_add(32))) as u64;
        let local = usize::try_from(offset).unwrap_or(usize::MAX);
        let start =
            local.saturating_add(30).saturating_add(b2(data, local.saturating_add(26))).saturating_add(b2(data, local.saturating_add(28)));
        let end = start.saturating_add(usize::try_from(compressed).unwrap_or(usize::MAX)).min(data.len());
        // `subarray` and `slice` give nothing where the start is past the end.
        let bytes = data.get(start..end).unwrap_or(&[]);
        let su = usize::try_from(size).unwrap_or(usize::MAX);
        let (into, error) = if method == 8 && !(size < 524_288 || compressed as f64 > 0.8 * size as f64) {
            (&mut large, &mut large_error)
        } else {
            (&mut small, &mut small_error)
        };
        let content = match method {
            0 => Ok(bytes.to_vec()),
            8 => inflate(bytes, su).map_err(|e| match e {
                Inflate::Flate => invalid(),
                Inflate::Other(message) => message.to_owned(),
            }),
            // fflate's "unknown compression type", which has a code, so read-excel-file's own message.
            _ => Err(invalid()),
        };
        match content {
            Ok(content) => into.push((name, content)),
            Err(message) => {
                error.get_or_insert(message);
            }
        }
        // Past the end of the data every entry reads as this one did, an empty file with no name,
        // which fflate's object of files keeps once; so stop, rather than run through a count of
        // up to 2^64 (a 102-byte ZIP64 directory claiming 0xFFFFFFFF entries ran out of memory).
        if b >= data.len() {
            break;
        }
    }
    if let Some(error) = small_error.or(large_error) {
        return Err(error);
    }
    small.append(&mut large);
    Ok(small)
}

/// CRC-32 (the ZIP and PNG polynomial).
fn crc32(bytes: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (n, entry) in table.iter_mut().enumerate() {
        let mut c = n as u32;
        for _ in 0..8 {
            c = if c & 1 == 1 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *entry = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc = table[((crc ^ u32::from(b)) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

/// A ZIP archive of these files, deflated, in this order.
pub fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
    // 1980-01-01 00:00, as MS-DOS dates count.
    const TIME: u16 = 0;
    const DATE: u16 = 1 << 5 | 1;
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, content) in files {
        let packed = compress_to_vec(content, 6);
        let crc = crc32(content);
        let offset = out.len() as u32;
        let utf8: u16 = if name.is_ascii() { 0 } else { 2048 };
        let mut header = Vec::new();
        header.extend_from_slice(&20u16.to_le_bytes()); // version needed
        header.extend_from_slice(&utf8.to_le_bytes());
        header.extend_from_slice(&8u16.to_le_bytes()); // deflate
        header.extend_from_slice(&TIME.to_le_bytes());
        header.extend_from_slice(&DATE.to_le_bytes());
        header.extend_from_slice(&crc.to_le_bytes());
        header.extend_from_slice(&(packed.len() as u32).to_le_bytes());
        header.extend_from_slice(&(content.len() as u32).to_le_bytes());
        header.extend_from_slice(&(name.len() as u16).to_le_bytes());
        header.extend_from_slice(&0u16.to_le_bytes()); // extra field

        out.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        out.extend_from_slice(&header);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&packed);

        central.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&header);
        central.extend_from_slice(&0u16.to_le_bytes()); // comment
        central.extend_from_slice(&0u16.to_le_bytes()); // disk
        central.extend_from_slice(&0u16.to_le_bytes()); // internal attributes
        central.extend_from_slice(&0u32.to_le_bytes()); // external attributes
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let start = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}
