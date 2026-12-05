//! Git's object ids: a blob for content, a tree for a directory, in the object format of the
//! repository (SHA-1, or SHA-256), as `git hash-object` computes them.

use std::fmt;

use sha1::{Digest, Sha1};
use sha2::Sha256;

use crate::model::kinds::ContentHash;

/// The hash a repository names its objects by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Format {
    /// SHA-1, 20 bytes: git's default.
    Sha1,
    /// SHA-256, 32 bytes: a repository made with `git init --object-format=sha256`.
    Sha256,
}

impl Format {
    /// The length of an id in bytes.
    pub fn size(self) -> usize {
        match self {
            Format::Sha1 => 20,
            Format::Sha256 => 32,
        }
    }

    /// The format named as git names it (`sha1`, `sha256`), in any case.
    pub fn named(name: &str) -> Option<Format> {
        match name.trim().to_ascii_lowercase().as_str() {
            "sha1" => Some(Format::Sha1),
            "sha256" => Some(Format::Sha256),
            _ => None,
        }
    }

    /// The hash of some bytes, as the raw digest of this format.
    pub fn digest(self, bytes: &[&[u8]]) -> ObjectId {
        let mut out = [0u8; 32];
        match self {
            Format::Sha1 => {
                let mut h = Sha1::new();
                for b in bytes {
                    h.update(b);
                }
                out[..20].copy_from_slice(&h.finalize());
            }
            Format::Sha256 => {
                let mut h = Sha256::new();
                for b in bytes {
                    h.update(b);
                }
                out.copy_from_slice(&h.finalize());
            }
        }
        ObjectId {
            format: self,
            bytes: out,
        }
    }

    /// The id of an object of `kind` (`blob`, `tree`) with this content, as git computes it.
    pub fn object(self, kind: &str, content: &[u8]) -> ObjectId {
        let header = format!("{kind} {}\0", content.len());
        self.digest(&[header.as_bytes(), content])
    }

    /// The blob id of some bytes (`git hash-object`).
    pub fn blob(self, bytes: &[u8]) -> ObjectId {
        self.object("blob", bytes)
    }

    /// The id of a tree with these entries, sorted the way git sorts them (a directory sorts as
    /// if its name ended in `/`).
    pub fn tree(self, entries: Vec<TreeEntry>) -> ObjectId {
        self.object("tree", &tree_content(entries))
    }
}

/// A git object id.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId {
    format: Format,
    /// The digest, in the first [`Format::size`] bytes.
    bytes: [u8; 32],
}

impl fmt::Debug for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ObjectId({})", self.hex())
    }
}

impl ObjectId {
    /// The id of these raw bytes, in the format their length names.
    pub fn from_bytes(raw: &[u8]) -> Option<ObjectId> {
        let format = match raw.len() {
            20 => Format::Sha1,
            32 => Format::Sha256,
            _ => return None,
        };
        let mut bytes = [0u8; 32];
        for (b, r) in bytes.iter_mut().zip(raw) {
            *b = *r;
        }
        Some(ObjectId { format, bytes })
    }

    /// The format of the id.
    pub fn format(&self) -> Format {
        self.format
    }

    /// The raw bytes: 20 for SHA-1, 32 for SHA-256.
    pub fn bytes(&self) -> &[u8] {
        match self.format {
            Format::Sha1 => &self.bytes[..20],
            Format::Sha256 => &self.bytes,
        }
    }

    /// Lower-case hex digits: 40 for SHA-1, 64 for SHA-256.
    pub fn hex(&self) -> String {
        self.bytes().iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Parse 40 or 64 hex digits.
    pub fn parse(s: &str) -> Option<ObjectId> {
        if !matches!(s.len(), 40 | 64) || !s.is_ascii() {
            return None;
        }
        let raw: Option<Vec<u8>> = (0..s.len() / 2)
            .map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok())
            .collect();
        ObjectId::from_bytes(&raw?)
    }

    /// Whether a reviewed hash names this object (a reviewed hash may be a prefix of the id).
    pub fn matches(&self, reviewed: &ContentHash) -> bool {
        self.hex().starts_with(reviewed.as_str())
    }

    /// The id as a reviewed hash for the spec.
    pub fn content_hash(&self) -> ContentHash {
        match ContentHash::parse(&self.hex()) {
            Ok(h) => h,
            // Forty or sixty-four lower-case hex digits are always a content hash (12 to 64 of
            // them).
            Err(_) => unreachable!("an object id's hex digits form a content hash"),
        }
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.hex())
    }
}

/// The mode of an entry in a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryMode {
    /// A plain file.
    File,
    /// An executable file.
    Executable,
    /// A symbolic link (its blob is the link's target).
    Symlink,
    /// A directory.
    Tree,
}

impl EntryMode {
    fn octal(self) -> &'static str {
        match self {
            EntryMode::File => "100644",
            EntryMode::Executable => "100755",
            EntryMode::Symlink => "120000",
            EntryMode::Tree => "40000",
        }
    }

    /// The mode as git's index holds it (`0o100644`, ...).
    pub fn bits(self) -> u32 {
        match self {
            EntryMode::File => 0o100644,
            EntryMode::Executable => 0o100755,
            EntryMode::Symlink => 0o120000,
            EntryMode::Tree => 0o040000,
        }
    }
}

/// One entry of a tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeEntry {
    /// The name, one path component.
    pub name: String,
    /// The mode.
    pub mode: EntryMode,
    /// The object.
    pub id: ObjectId,
}

/// The raw content of a tree object with these entries (for writing it into git).
pub fn tree_content(mut entries: Vec<TreeEntry>) -> Vec<u8> {
    entries.sort_by_key(|e| {
        let mut k = e.name.as_bytes().to_vec();
        if e.mode == EntryMode::Tree {
            k.push(b'/');
        }
        k
    });
    let mut content = Vec::new();
    for e in &entries {
        content.extend_from_slice(e.mode.octal().as_bytes());
        content.push(b' ');
        content.extend_from_slice(e.name.as_bytes());
        content.push(0);
        content.extend_from_slice(e.id.bytes());
    }
    content
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_empty_blob_and_tree_have_gits_ids() {
        assert_eq!(
            Format::Sha1.blob(b"").hex(),
            "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"
        );
        assert_eq!(
            Format::Sha1.tree(Vec::new()).hex(),
            "4b825dc642cb6eb9a060e54bf8d69288fbee4904"
        );
        assert_eq!(
            Format::Sha1.blob(b"hello\n").hex(),
            "ce013625030ba8dba906f756967f9e9ca394464a"
        );
    }

    #[test]
    fn the_empty_blob_and_tree_have_gits_sha256_ids() {
        assert_eq!(
            Format::Sha256.blob(b"").hex(),
            "473a0f4c3be8a93681a267e3b1e9a7dcda1185436fe141f7749120a303721813"
        );
        assert_eq!(
            Format::Sha256.tree(Vec::new()).hex(),
            "6ef19b41225c5369f1c104d45d8d85efa9b057b53b14b4b9b939dd74decc5321"
        );
    }

    #[test]
    fn a_reviewed_prefix_matches_its_id() {
        let id = Format::Sha1.blob(b"hello\n");
        assert!(id.matches(&ContentHash::parse("ce013625030b").unwrap()));
        assert!(!id.matches(&ContentHash::parse("ce013625030c").unwrap()));
        assert_eq!(ObjectId::parse(&id.hex()), Some(id));
        let long = Format::Sha256.blob(b"hello\n");
        assert_eq!(ObjectId::parse(&long.hex()), Some(long));
        assert_eq!(long.bytes().len(), 32);
    }
}
