//! An index in git's index format: each file's blob id beside the size, times and inode it had
//! when hashed, so a file that still looks the same is not read again. spottor keeps its own in
//! its directory in the git directory, and reads git's (versions 2 to 4) to take the hashes git
//! already has. Written as version 2, which `GIT_INDEX_FILE=... git ls-files --stage` reads.

use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::hash::{EntryMode, Format, ObjectId};
use crate::store::atomic::{WriteError, write_atomic};

/// The optional extension that holds spottor's fingerprint of git's filters: what decides how a
/// file's bytes become a blob. A capital first letter tells git it may ignore it.
const SETUP: &[u8; 4] = b"SPTR";

/// Why an index could not be used.
#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    /// The file could not be read.
    #[error("cannot read the index {}: {source}", path.display())]
    Io {
        /// The index.
        path: PathBuf,
        /// Why.
        #[source]
        source: io::Error,
    },
    /// The file is not an index this code reads.
    #[error("the index {} is unreadable: {why}", path.display())]
    Malformed {
        /// The index.
        path: PathBuf,
        /// Why.
        why: Unindexable,
    },
    /// The file could not be written.
    #[error("the index could not be written: {0}")]
    Write(#[from] WriteError),
    /// A count is past what git's format holds in 32 bits.
    #[error("the index cannot hold {what}: more than git's format holds")]
    TooBig {
        /// What is too big.
        what: &'static str,
    },
}

/// Why bytes are not an index of git's format this code reads.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum Unindexable {
    /// No signature, or too short to hold the header and checksum.
    #[error("not a git index")]
    NotIndex,
    /// The trailing checksum is not that of the bytes before it.
    #[error("its checksum does not match")]
    Checksum,
    /// A version other than 2 to 4.
    #[error("version {0} is not read")]
    Version(u32),
    /// An entry's object id does not fit the hash.
    #[error("a bad object id")]
    ObjectId,
    /// A version 4 entry strips more of the path before it than there is.
    #[error("a path prefix longer than the path before it")]
    Prefix,
    /// A split index: its entries live in another file.
    #[error("a split index is not read")]
    Split,
    /// An extension git needs to read, which this code does not.
    #[error("it needs the extension {name}", name = String::from_utf8_lossy(.0))]
    Extension([u8; 4]),
    /// The bytes end inside a field.
    #[error("it ends early")]
    Short,
    /// A path without the NUL that ends it.
    #[error("a path with no end")]
    Unterminated,
    /// A varint past what a `usize` holds.
    #[error("a varint too large")]
    Varint,
}

/// What the file system says of a file, as git's index keeps it (each number cut to 32 bits).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Stat {
    /// The time of the last change of its inode: seconds and nanoseconds.
    pub ctime: (u32, u32),
    /// The time of the last change of its content: seconds and nanoseconds.
    pub mtime: (u32, u32),
    /// The device.
    pub dev: u32,
    /// The inode.
    pub ino: u32,
    /// The mode, as git keeps it (`0o100644`, `0o100755`, `0o120000`).
    pub mode: u32,
    /// The owner.
    pub uid: u32,
    /// The group.
    pub gid: u32,
    /// The size in bytes.
    pub size: u32,
}

/// The low 32 bits of a number given by its little-endian bytes, as git keeps them.
#[cfg(unix)]
fn low_32(bytes: [u8; 8]) -> u32 {
    let [a, b, c, d, ..] = bytes;
    u32::from_le_bytes([a, b, c, d])
}

impl Stat {
    /// The stat of a file with this metadata and mode.
    pub fn of(meta: &fs::Metadata, mode: EntryMode) -> Stat {
        // Git keeps the low 32 bits of each number.
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            Stat {
                ctime: (
                    low_32(meta.ctime().to_le_bytes()),
                    low_32(meta.ctime_nsec().to_le_bytes()),
                ),
                mtime: (
                    low_32(meta.mtime().to_le_bytes()),
                    low_32(meta.mtime_nsec().to_le_bytes()),
                ),
                dev: low_32(meta.dev().to_le_bytes()),
                ino: low_32(meta.ino().to_le_bytes()),
                mode: mode.bits(),
                uid: meta.uid(),
                gid: meta.gid(),
                size: low_32(meta.len().to_le_bytes()),
            }
        }
        #[cfg(not(unix))]
        {
            let mtime = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or((0, 0), |d| (d.as_secs() as u32, d.subsec_nanos()));
            Stat {
                mtime,
                mode: mode.bits(),
                size: meta.len() as u32,
                ..Stat::default()
            }
        }
    }

    /// Whether a file that has this stat now still looks as it did when it had `self`. Git
    /// compares the same fields, but the device.
    fn same(&self, now: &Stat) -> bool {
        self.mtime == now.mtime
            && self.ctime == now.ctime
            && self.ino == now.ino
            && self.mode == now.mode
            && self.uid == now.uid
            && self.gid == now.gid
            && self.size == now.size
    }
}

/// One file of an index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    /// What the file looked like when it was hashed.
    pub stat: Stat,
    /// Its blob id.
    pub id: ObjectId,
}

/// An index: files by path, relative to the root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Index {
    /// The object format of its ids.
    pub format: Format,
    /// The files.
    pub entries: BTreeMap<String, Entry>,
    /// spottor's fingerprint of git's filters when the index was written, if it holds one.
    pub setup: Option<ObjectId>,
    /// When the file was last written (its own mtime), if it was read from a file. An entry
    /// whose file changed in that same tick or later may have changed again unseen.
    written: Option<(u32, u32)>,
}

impl Index {
    /// An empty index.
    pub fn new(format: Format) -> Index {
        Index {
            format,
            entries: BTreeMap::new(),
            setup: None,
            written: None,
        }
    }

    /// The index at `path`, or `None` when there is none.
    ///
    /// # Errors
    ///
    /// Fails with `IndexError::Io` when the file exists but cannot be read, and with
    /// `IndexError::Malformed` when it is not an index `Index::parse` reads.
    pub fn read(path: &Path, format: Format) -> Result<Option<Index>, IndexError> {
        let bytes = match fs::read(path) {
            Ok(b) => b,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(source) => {
                return Err(IndexError::Io {
                    path: path.to_owned(),
                    source,
                });
            }
        };
        let written = fs::metadata(path)
            .map(|m| Stat::of(&m, EntryMode::File).mtime)
            .map_err(|source| IndexError::Io {
                path: path.to_owned(),
                source,
            })?;
        let mut index = Index::parse(&bytes, format).map_err(|why| IndexError::Malformed {
            path: path.to_owned(),
            why,
        })?;
        index.written = Some(written);
        Ok(Some(index))
    }

    /// The blob id of the file at `path`, if the index has it and the file still looks as it
    /// did then. An entry that changed in the tick the index was written in, or later, is not
    /// trusted, as git does not trust it: the file may have changed again within the tick.
    pub fn fresh(&self, path: &str, now: &Stat) -> Option<ObjectId> {
        let e = self.entries.get(path)?;
        let racy = self.written.is_none_or(|w| e.stat.mtime >= w);
        (e.stat.same(now) && !racy).then_some(e.id)
    }

    /// Parse an index of git's format, versions 2 to 4. Entries git does not vouch for (a
    /// conflict, a file assumed unchanged, outside a sparse checkout, or only intended to be
    /// added) are left out. A split index is refused: its entries live in another file.
    ///
    /// # Errors
    ///
    /// Fails, saying why, when the bytes are not a git index of version 2 to 4, end early, hold
    /// a bad entry, do not match their checksum, are a split index, or need an extension this
    /// code does not read.
    pub fn parse(bytes: &[u8], format: Format) -> Result<Index, Unindexable> {
        let hash = format.size();
        if bytes.len() < 12 + hash || !bytes.starts_with(b"DIRC") {
            return Err(Unindexable::NotIndex);
        }
        let (body, trailer) = bytes.split_at(bytes.len() - hash);
        // A trailer of zeros is git's `index.skipHash`: no checksum to compare.
        if trailer.iter().any(|b| *b != 0) && format.digest(&[body]).bytes() != trailer {
            return Err(Unindexable::Checksum);
        }
        let mut r = Reader { bytes: body, at: 4 };
        let version = r.u32()?;
        if !(2..=4).contains(&version) {
            return Err(Unindexable::Version(version));
        }
        let count = r.u32()?;
        let mut index = Index::new(format);
        let mut previous: Vec<u8> = Vec::new();
        for _ in 0..count {
            let start = r.at;
            let mut stat = Stat {
                ctime: (r.u32()?, r.u32()?),
                mtime: (r.u32()?, r.u32()?),
                dev: r.u32()?,
                ino: r.u32()?,
                mode: r.u32()?,
                uid: r.u32()?,
                gid: r.u32()?,
                size: r.u32()?,
            };
            let id = ObjectId::from_bytes(r.take(hash)?).ok_or(Unindexable::ObjectId)?;
            let flags = r.u16()?;
            let extended = if version >= 3 && flags & 0x4000 != 0 {
                r.u16()?
            } else {
                0
            };
            let name = if version == 4 {
                let strip = r.varint()?;
                let mut name = std::mem::take(&mut previous);
                let keep = name.len().checked_sub(strip).ok_or(Unindexable::Prefix)?;
                name.truncate(keep);
                name.extend_from_slice(r.until_nul()?);
                name
            } else {
                let name = r.until_nul()?.to_vec();
                // Padded with NULs to a multiple of eight bytes, at least one of them.
                let len = r.at - start;
                r.take((8 - len % 8) % 8)?;
                name
            };
            previous.clone_from(&name);
            let stage = (flags >> 12) & 0x3;
            let assume_valid = flags & 0x8000 != 0;
            let skip_worktree = extended & 0x4000 != 0;
            let intent_to_add = extended & 0x2000 != 0;
            let file = matches!(stat.mode, 0o100644 | 0o100755 | 0o120000);
            if stage != 0 || assume_valid || skip_worktree || intent_to_add || !file {
                continue;
            }
            stat.mode = match stat.mode {
                0o100755 => EntryMode::Executable.bits(),
                0o120000 => EntryMode::Symlink.bits(),
                _ => EntryMode::File.bits(),
            };
            if let Ok(name) = String::from_utf8(name) {
                index.entries.insert(name, Entry { stat, id });
            }
        }
        while r.at < body.len() {
            let sig: [u8; 4] = r.array()?;
            let len = r.u32()? as usize;
            let data = r.take(len)?;
            match &sig {
                b"link" => return Err(Unindexable::Split),
                s if s == SETUP => index.setup = ObjectId::from_bytes(data),
                // An extension git needs to read (a lower-case first letter) cannot be skipped.
                [first, ..] if !first.is_ascii_uppercase() => {
                    return Err(Unindexable::Extension(sig));
                }
                _ => {}
            }
        }
        Ok(index)
    }

    /// The bytes of the index in git's format, version 2.
    ///
    /// # Errors
    ///
    /// Fails with `IndexError::TooBig` when the entries or the setup are too many to count in 32
    /// bits.
    pub fn to_bytes(&self) -> Result<Vec<u8>, IndexError> {
        let too_big = |what| move |_| IndexError::TooBig { what };
        let mut out = Vec::new();
        out.extend_from_slice(b"DIRC");
        out.extend_from_slice(&2u32.to_be_bytes());
        let count = u32::try_from(self.entries.len()).map_err(too_big("the entries"))?;
        out.extend_from_slice(&count.to_be_bytes());
        for (name, e) in &self.entries {
            let start = out.len();
            let s = &e.stat;
            for n in [
                s.ctime.0, s.ctime.1, s.mtime.0, s.mtime.1, s.dev, s.ino, s.mode, s.uid, s.gid,
                s.size,
            ] {
                out.extend_from_slice(&n.to_be_bytes());
            }
            out.extend_from_slice(e.id.bytes());
            // The length of a name, or 0xFFF for one that long or longer.
            let len = u16::try_from(name.len().min(0xFFF)).map_err(too_big("a name's length"))?;
            out.extend_from_slice(&len.to_be_bytes());
            out.extend_from_slice(name.as_bytes());
            // One to eight NULs, to a multiple of eight bytes.
            let used = out.len() - start;
            out.resize(start + (used + 8) / 8 * 8, 0);
        }
        if let Some(setup) = &self.setup {
            out.extend_from_slice(SETUP);
            let size = u32::try_from(setup.bytes().len()).map_err(too_big("the setup"))?;
            out.extend_from_slice(&size.to_be_bytes());
            out.extend_from_slice(setup.bytes());
        }
        let sum = self.format.digest(&[&out]);
        out.extend_from_slice(sum.bytes());
        Ok(out)
    }

    /// Write the index to `path`, at once.
    ///
    /// # Errors
    ///
    /// Fails with `IndexError::Write` when the file cannot be written.
    pub fn write(&self, path: &Path) -> Result<(), IndexError> {
        write_atomic(path, &self.to_bytes()?)?;
        Ok(())
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    /// The bytes not yet read; none once past the end.
    fn rest(&self) -> &'a [u8] {
        self.bytes.get(self.at..).unwrap_or_default()
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], Unindexable> {
        let out = self.rest().get(..n).ok_or(Unindexable::Short)?;
        self.at += n;
        Ok(out)
    }

    fn array<const N: usize>(&mut self) -> Result<[u8; N], Unindexable> {
        let out = *self.rest().first_chunk::<N>().ok_or(Unindexable::Short)?;
        self.at += N;
        Ok(out)
    }

    fn u32(&mut self) -> Result<u32, Unindexable> {
        Ok(u32::from_be_bytes(self.array()?))
    }

    fn u16(&mut self) -> Result<u16, Unindexable> {
        Ok(u16::from_be_bytes(self.array()?))
    }

    fn until_nul(&mut self) -> Result<&'a [u8], Unindexable> {
        let n = self
            .rest()
            .iter()
            .position(|b| *b == 0)
            .ok_or(Unindexable::Unterminated)?;
        let name = self.take(n)?;
        self.take(1)?;
        Ok(name)
    }

    /// Git's offset varint: seven bits a byte, high bit set on all but the last, one added per
    /// continuation.
    fn varint(&mut self) -> Result<usize, Unindexable> {
        let [mut c] = self.array()?;
        let mut val = usize::from(c & 0x7f);
        while c & 0x80 != 0 {
            [c] = self.array()?;
            val = val
                .checked_add(1)
                .and_then(|v| v.checked_mul(128))
                .ok_or(Unindexable::Varint)?
                + usize::from(c & 0x7f);
        }
        Ok(val)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(format: Format, size: u32, mtime: u32, text: &[u8]) -> Entry {
        Entry {
            stat: Stat {
                mtime: (mtime, 0),
                size,
                mode: EntryMode::File.bits(),
                ..Stat::default()
            },
            id: format.blob(text),
        }
    }

    #[test]
    fn an_index_reads_back_what_was_written() {
        for format in [Format::Sha1, Format::Sha256] {
            let mut index = Index::new(format);
            index
                .entries
                .insert("a/b.rs".into(), entry(format, 3, 10, b"abc"));
            index
                .entries
                .insert("z".repeat(70), entry(format, 1, 11, b"z"));
            index.setup = Some(format.blob(b"setup"));
            let back = Index::parse(&index.to_bytes().unwrap(), format).unwrap();
            assert_eq!(back.entries, index.entries);
            assert_eq!(back.setup, index.setup);
        }
    }

    #[test]
    fn a_damaged_index_does_not_read() {
        let mut index = Index::new(Format::Sha1);
        index
            .entries
            .insert("a".into(), entry(Format::Sha1, 1, 1, b"a"));
        let mut bytes = index.to_bytes().unwrap();
        bytes[20] ^= 1;
        assert_eq!(
            Index::parse(&bytes, Format::Sha1).err(),
            Some(Unindexable::Checksum)
        );
        assert_eq!(
            Index::parse(b"DIRC", Format::Sha1).err(),
            Some(Unindexable::NotIndex)
        );
        assert_eq!(
            Index::parse(&bytes[..30], Format::Sha1).err(),
            Some(Unindexable::NotIndex)
        );
    }

    #[test]
    fn an_entry_is_fresh_only_with_the_same_stat_before_the_index_was_written() {
        let mut index = Index::new(Format::Sha1);
        let e = entry(Format::Sha1, 3, 10, b"abc");
        index.entries.insert("f".into(), e);
        // Never read from a file: nothing says when it was written.
        assert_eq!(index.fresh("f", &e.stat), None);
        index.written = Some((11, 0));
        assert_eq!(index.fresh("f", &e.stat), Some(e.id));
        let grown = Stat { size: 4, ..e.stat };
        assert_eq!(index.fresh("f", &grown), None);
        // Changed in the tick the index was written: it may have changed again.
        index.written = Some((10, 0));
        assert_eq!(index.fresh("f", &e.stat), None);
    }

    #[test]
    fn a_varint_reads_as_git_writes_it() {
        // Git writes 128 as 0x80 0x00 and 300 as 0x81 0x2c.
        for (bytes, want) in [
            (&[0x05u8][..], 5),
            (&[0x80, 0x00], 128),
            (&[0x81, 0x2c], 300),
        ] {
            let mut r = Reader { bytes, at: 0 };
            assert_eq!(r.varint().unwrap(), want);
        }
    }
}
