//! Git's object ids: a blob for content, a tree for a directory (SHA-1, as `git hash-object`).

use std::fmt;

use sha1::{Digest, Sha1};

use crate::model::kinds::ContentHash;

/// A git object id (SHA-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ObjectId([u8; 20]);

impl ObjectId {
    /// The id of an object of `kind` (`blob`, `tree`) with this content, as git computes it.
    pub fn of(kind: &str, content: &[u8]) -> ObjectId {
        let mut h = Sha1::new();
        h.update(kind.as_bytes());
        h.update(b" ");
        h.update(content.len().to_string().as_bytes());
        h.update([0u8]);
        h.update(content);
        ObjectId(h.finalize().into())
    }

    /// The raw 20 bytes.
    pub fn bytes(&self) -> &[u8; 20] {
        &self.0
    }

    /// Forty lower-case hex digits.
    pub fn hex(&self) -> String {
        self.0.iter().map(|b| format!("{b:02x}")).collect()
    }

    /// Parse forty hex digits.
    pub fn parse(s: &str) -> Option<ObjectId> {
        if s.len() != 40 || !s.is_ascii() {
            return None;
        }
        let mut out = [0u8; 20];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
        }
        Some(ObjectId(out))
    }

    /// Whether a reviewed hash names this object (a reviewed hash may be a prefix of the id).
    pub fn matches(&self, reviewed: &ContentHash) -> bool {
        self.hex().starts_with(reviewed.as_str())
    }

    /// The id as a reviewed hash for the spec.
    pub fn content_hash(&self) -> ContentHash {
        match ContentHash::parse(&self.hex()) {
            Ok(h) => h,
            // Forty lower-case hex digits are always a content hash (12 to 64 of them).
            Err(_) => unreachable!("forty hex digits form a content hash"),
        }
    }
}

impl fmt::Display for ObjectId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.hex())
    }
}

/// The blob id of some bytes (`git hash-object`).
pub fn blob_id(bytes: &[u8]) -> ObjectId {
    ObjectId::of("blob", bytes)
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

/// The id of a tree with these entries, sorted the way git sorts them (a directory sorts as if
/// its name ended in `/`).
pub fn tree_id(entries: Vec<TreeEntry>) -> ObjectId {
    ObjectId::of("tree", &tree_content(entries))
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
            blob_id(b"").hex(),
            "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"
        );
        assert_eq!(
            tree_id(Vec::new()).hex(),
            "4b825dc642cb6eb9a060e54bf8d69288fbee4904"
        );
        assert_eq!(
            blob_id(b"hello\n").hex(),
            "ce013625030ba8dba906f756967f9e9ca394464a"
        );
    }

    #[test]
    fn a_reviewed_prefix_matches_its_id() {
        let id = blob_id(b"hello\n");
        assert!(id.matches(&ContentHash::parse("ce013625030b").unwrap()));
        assert!(!id.matches(&ContentHash::parse("ce013625030c").unwrap()));
        assert_eq!(ObjectId::parse(&id.hex()), Some(id));
    }
}
