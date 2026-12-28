//! A minimal ZIP writer (stored, not compressed) for the report bundle, from v1's `src/report/zip.ts`.
//! Every format the bundle holds is either small or already compressed, and stored entries keep this
//! a few dozen lines. (`statlab_data::files::zip` writes Excel's archives, deflated and dated 1980, so
//! the two stay apart as in v1.) Entries are dated in local time, here UTC moved by the offset the
//! caller gives.

use statlab_data::js;

/// A file for the archive.
pub struct ZipFile {
    /// Path inside the archive, with forward slashes.
    pub name: String,
    pub data: Vec<u8>,
}

/// CRC-32 (the ZIP and PNG polynomial).
pub fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (n, entry) in table.iter_mut().enumerate() {
        let mut c = n as u32;
        for _ in 0..8 {
            c = if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *entry = c;
    }
    let mut crc = 0xffff_ffffu32;
    for &byte in data {
        crc = table[((crc ^ u32::from(byte)) & 0xff) as usize] ^ (crc >> 8);
    }
    crc ^ 0xffff_ffff
}

/// Date and time in MS-DOS format (local time, two-second steps, 1980 at the earliest), for a time
/// in milliseconds since 1970 and the local time's offset in minutes east of UTC.
fn dos_time(time: f64, offset: f64) -> (u16, u16) {
    let Some(date) = js::UtcDate::new(time + offset * 60_000.0).filter(|_| js::time_clip(time).is_some()) else {
        // An Invalid Date's parts are NaN, which the shifts make 0.
        return (0, 0);
    };
    let year = date.year.max(1980.0) as i64;
    let time = ((date.hours as i64) << 11) | ((date.minutes as i64) << 5) | (date.seconds / 2.0).floor() as i64;
    let day = (((year - 1980) as i32).wrapping_shl(9) as i64) | (((date.month + 1.0) as i64) << 5) | date.day as i64;
    (time as u16, day as u16)
}

/// The files as a ZIP archive. Names are UTF-8 (flag bit 11).
pub fn zip(files: &[ZipFile], time: f64, offset: f64) -> Vec<u8> {
    let (time, day) = dos_time(time, offset);
    let mut locals: Vec<u8> = Vec::new();
    let mut centrals: Vec<u8> = Vec::new();
    let mut offset: u32 = 0;
    for file in files {
        let name = file.name.as_bytes();
        let crc = crc32(&file.data);
        let size = file.data.len() as u32;
        let mut local = Vec::with_capacity(30 + name.len());
        local.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        local.extend_from_slice(&20u16.to_le_bytes()); // version needed: 2.0
        local.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8 names
        local.extend_from_slice(&0u16.to_le_bytes()); // stored
        local.extend_from_slice(&time.to_le_bytes());
        local.extend_from_slice(&day.to_le_bytes());
        local.extend_from_slice(&crc.to_le_bytes());
        local.extend_from_slice(&size.to_le_bytes());
        local.extend_from_slice(&size.to_le_bytes());
        local.extend_from_slice(&(name.len() as u16).to_le_bytes());
        local.extend_from_slice(&0u16.to_le_bytes());
        local.extend_from_slice(name);
        let local_length = local.len() as u32;
        locals.extend_from_slice(&local);
        locals.extend_from_slice(&file.data);

        centrals.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        centrals.extend_from_slice(&20u16.to_le_bytes()); // made by: MS-DOS, 2.0
        centrals.extend_from_slice(&20u16.to_le_bytes());
        centrals.extend_from_slice(&0x0800u16.to_le_bytes());
        centrals.extend_from_slice(&0u16.to_le_bytes());
        centrals.extend_from_slice(&time.to_le_bytes());
        centrals.extend_from_slice(&day.to_le_bytes());
        centrals.extend_from_slice(&crc.to_le_bytes());
        centrals.extend_from_slice(&size.to_le_bytes());
        centrals.extend_from_slice(&size.to_le_bytes());
        centrals.extend_from_slice(&(name.len() as u16).to_le_bytes());
        centrals.extend_from_slice(&[0; 12]); // extra, comment, disk, attributes
        centrals.extend_from_slice(&offset.to_le_bytes());
        centrals.extend_from_slice(name);
        offset = offset.wrapping_add(local_length).wrapping_add(size);
    }
    let mut out = locals;
    let central_size = centrals.len() as u32;
    out.extend_from_slice(&centrals);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&central_size.to_le_bytes());
    out.extend_from_slice(&offset.to_le_bytes());
    out.extend_from_slice(&[0; 2]);
    out
}
