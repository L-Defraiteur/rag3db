//! Bounded ZIP directory/part reader. No extraction to disk, ZIP64, encryption or links.
use std::io::{self, Read, Seek, SeekFrom};
#[derive(Debug)]
pub(crate) enum Error {
    Io(io::Error),
    Invalid,
    Unsupported,
    Limit,
}
impl From<io::Error> for Error {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
pub(crate) type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Clone)]
pub(crate) struct Entry {
    pub name: String,
    pub size: usize,
    compressed: usize,
    crc: u32,
    method: u16,
    flags: u16,
    offset: u64,
}
fn u16at(b: &[u8], n: usize) -> u16 {
    u16::from_le_bytes([b[n], b[n + 1]])
}
fn u32at(b: &[u8], n: usize) -> u32 {
    u32::from_le_bytes(b[n..n + 4].try_into().unwrap())
}
pub(crate) fn safe_part(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('/')
        && !name.contains('\\')
        && !name.contains('\0')
        && name
            .trim_end_matches('/')
            .split('/')
            .all(|c| !c.is_empty() && c != "." && c != "..")
}
pub(crate) fn directory<R: Read + Seek>(
    r: &mut R,
    max_entries: usize,
    max_bytes: usize,
) -> Result<Vec<Entry>> {
    let len = r.seek(SeekFrom::End(0))?;
    if len < 22 {
        return Err(Error::Invalid);
    }
    let tail_len = len.min(65557) as usize;
    if tail_len > max_bytes {
        return Err(Error::Limit);
    }
    r.seek(SeekFrom::Start(len - tail_len as u64))?;
    let mut tail = vec![0; tail_len];
    r.read_exact(&mut tail)?;
    let i = (0..=tail_len - 22)
        .rev()
        .find(|&i| {
            tail[i..i + 4] == *b"PK\x05\x06" && i + 22 + u16at(&tail, i + 20) as usize == tail_len
        })
        .ok_or(Error::Invalid)?;
    if u16at(&tail, i + 4) != 0
        || u16at(&tail, i + 6) != 0
        || u16at(&tail, i + 8) != u16at(&tail, i + 10)
    {
        return Err(Error::Unsupported);
    }
    if i >= 20 && tail[i - 20..i - 16] == *b"PK\x06\x07" {
        return Err(Error::Unsupported);
    }
    let count = u16at(&tail, i + 10) as usize;
    let size = u32at(&tail, i + 12) as usize;
    let start = u32at(&tail, i + 16) as u64;
    if count == 65535 || size == u32::MAX as usize || start == u32::MAX as u64 {
        return Err(Error::Unsupported);
    }
    if count > max_entries || size > max_bytes {
        return Err(Error::Limit);
    }
    let eocd = len - tail_len as u64 + i as u64;
    if start.checked_add(size as u64) != Some(eocd)
        || count.checked_mul(46).is_none_or(|n| n > size)
    {
        return Err(Error::Invalid);
    }
    r.seek(SeekFrom::Start(start))?;
    let mut bytes = vec![0; size];
    r.read_exact(&mut bytes)?;
    let mut entries = Vec::with_capacity(count);
    let mut pos = 0;
    for _ in 0..count {
        if pos + 46 > bytes.len() || bytes[pos..pos + 4] != *b"PK\x01\x02" {
            return Err(Error::Invalid);
        }
        let flags = u16at(&bytes, pos + 8);
        let method = u16at(&bytes, pos + 10);
        let n = u16at(&bytes, pos + 28) as usize;
        let extra = u16at(&bytes, pos + 30) as usize;
        let comment = u16at(&bytes, pos + 32) as usize;
        let end = pos
            .checked_add(46 + n + extra + comment)
            .ok_or(Error::Invalid)?;
        if end > bytes.len() {
            return Err(Error::Invalid);
        }
        let name = std::str::from_utf8(&bytes[pos + 46..pos + 46 + n])
            .map_err(|_| Error::Unsupported)?
            .to_owned();
        if !safe_part(&name) || entries.iter().any(|e: &Entry| e.name == name) {
            return Err(Error::Invalid);
        }
        let size = u32at(&bytes, pos + 24) as usize;
        let compressed = u32at(&bytes, pos + 20) as usize;
        let offset = u32at(&bytes, pos + 42) as u64;
        if flags & 1 != 0
            || ![0, 8].contains(&method)
            || size == u32::MAX as usize
            || compressed == u32::MAX as usize
            || u16at(&bytes, pos + 34) != 0
        {
            return Err(Error::Unsupported);
        }
        if offset.checked_add(30).is_none_or(|end| end > start) {
            return Err(Error::Invalid);
        }
        entries.push(Entry {
            name,
            size,
            compressed,
            crc: u32at(&bytes, pos + 16),
            method,
            flags,
            offset,
        });
        pos = end;
    }
    if pos != bytes.len() {
        return Err(Error::Invalid);
    }
    Ok(entries)
}
pub(crate) fn part<R: Read + Seek>(
    r: &mut R,
    e: &Entry,
    max_input: usize,
    max_output: usize,
) -> Result<Vec<u8>> {
    if e.size > max_output || e.compressed > max_input {
        return Err(Error::Limit);
    }
    r.seek(SeekFrom::Start(e.offset))?;
    let mut header = [0; 30];
    r.read_exact(&mut header)?;
    if header[..4] != *b"PK\x03\x04"
        || u16at(&header, 6) != e.flags
        || u16at(&header, 8) != e.method
    {
        return Err(Error::Invalid);
    }
    let n = u16at(&header, 26) as usize;
    let extra = u16at(&header, 28) as usize;
    if n > max_input || extra > max_input {
        return Err(Error::Limit);
    }
    let mut name = vec![0; n];
    r.read_exact(&mut name)?;
    if name != e.name.as_bytes() {
        return Err(Error::Invalid);
    }
    r.seek(SeekFrom::Current(extra as i64))?;
    if e.flags & 8 == 0
        && (u32at(&header, 14) != e.crc
            || u32at(&header, 18) as usize != e.compressed
            || u32at(&header, 22) as usize != e.size)
    {
        return Err(Error::Invalid);
    }
    let mut compressed = vec![0; e.compressed];
    r.read_exact(&mut compressed)?;
    let out = if e.method == 0 {
        compressed
    } else {
        let mut out = Vec::new();
        flate2::read::DeflateDecoder::new(compressed.as_slice())
            .take(max_output as u64 + 1)
            .read_to_end(&mut out)
            .map_err(|_| Error::Invalid)?;
        out
    };
    if out.len() > max_output {
        return Err(Error::Limit);
    }
    if out.len() != e.size || crc32fast::hash(&out) != e.crc {
        return Err(Error::Invalid);
    }
    Ok(out)
}
