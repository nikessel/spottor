//! Drift: whether an anchor's content is as reviewed, moved, changed, gone or unreadable; and the
//! diff from the reviewed content where git holds it.

use std::collections::BTreeSet;

use super::content::ContentError;
use super::resolve::{Relocation, ResolveError, Resolver, Selected, Selection};
use super::selector::Target;
use crate::model::kinds::ContentHash;
use crate::write::diff::unified;

/// The most lines of diff a report shows.
pub const DIFF_LINES: usize = 60;

/// The state of one anchor.
#[derive(Debug)]
pub enum Status {
    /// The content is as reviewed.
    InStep(Selected),
    /// The content changed since review.
    Drifted {
        /// What it selects now.
        now: Selected,
        /// The reviewed block was found at several other places (not guessed).
        found_at: usize,
    },
    /// The reviewed content is found once, at another place.
    Moved(Target),
    /// The selector selects nothing, and the content is not found elsewhere.
    Lost(ResolveError),
    /// The content cannot be read (a file that does not parse, a parser not allowed).
    Unreadable(ResolveError),
}

/// The state of an anchor with this selector and reviewed hash.
///
/// # Errors
///
/// Fails with the `ContentError` of a working tree whose files cannot be listed, read or hashed; a
/// selector that selects nothing or cannot be read is a status, not an error.
pub fn status(
    res: &Resolver<'_>,
    t: &Target,
    reviewed: &ContentHash,
) -> Result<Status, ContentError> {
    let relocate = |res: &Resolver<'_>| match res.relocate(t, reviewed) {
        Ok(r) => Ok(r),
        Err(ResolveError::Content(c)) => Err(c),
        // The search found nothing it could read.
        Err(_) => Ok(Relocation::NotFound),
    };
    match res.select(t) {
        Ok(now) if now.id.matches(reviewed) => Ok(Status::InStep(now)),
        Ok(now) => Ok(match relocate(res)? {
            Relocation::Moved(to) if to != *t => Status::Moved(to),
            Relocation::Several(n) => Status::Drifted { now, found_at: n },
            _ => Status::Drifted { now, found_at: 0 },
        }),
        Err(ResolveError::Content(c)) => Err(c),
        Err(e) if e.is_unreadable() => Ok(Status::Unreadable(e)),
        Err(e) => Ok(match relocate(res)? {
            Relocation::Moved(to) if to != *t => Status::Moved(to),
            _ => Status::Lost(e),
        }),
    }
}

fn clip(diff: String) -> String {
    let lines: Vec<&str> = diff.lines().collect();
    let Some((shown, more)) = lines
        .split_at_checked(DIFF_LINES)
        .filter(|(_, more)| !more.is_empty())
    else {
        return diff;
    };
    let mut out = shown.join("\n");
    out.push_str(&format!("\n… {} more lines", more.len()));
    out
}

/// The diff from the reviewed content to the current one, where git holds the reviewed content.
///
/// # Errors
///
/// Fails with the `ContentError` of a working tree whose files cannot be listed, read or hashed, or
/// of git when it fails to look up or read the reviewed object.
pub fn reviewed_diff(
    res: &Resolver<'_>,
    t: &Target,
    reviewed: &ContentHash,
    now: &Selected,
) -> Result<Option<String>, ContentError> {
    let file;
    let blob = match &now.content {
        Selection::Blob(bytes) => Some(bytes),
        Selection::File(f) => {
            file = res.wt.content(f.as_str())?;
            Some(&file)
        }
        Selection::Tree(_) => None,
    };
    match blob {
        Some(bytes) => {
            let Some(old) = res.wt.held_blob(reviewed.as_str())? else {
                return Ok(None);
            };
            let d = unified(
                &t.to_string(),
                Some(&String::from_utf8_lossy(&old)),
                Some(&String::from_utf8_lossy(bytes)),
            );
            Ok(Some(clip(d)))
        }
        None => {
            let Some(old) = res.wt.held_tree(reviewed.as_str())? else {
                return Ok(None);
            };
            let dir = t.path().as_str();
            let mut now_files = std::collections::BTreeMap::new();
            let under = res.wt.files_under(dir)?;
            for (f, id) in under.iter().zip(res.wt.blobs(&under)?) {
                now_files.insert(f[dir.len() + 1..].to_owned(), id.hex());
            }
            let names: BTreeSet<&String> = old.keys().chain(now_files.keys()).collect();
            let mut out = String::new();
            for n in names {
                match (old.get(n), now_files.get(n)) {
                    (Some(a), Some(b)) if a != b => {
                        let path = format!("{dir}/{n}");
                        let new = res.wt.content(&path)?;
                        match res.wt.held_blob(a)? {
                            Some(o) => out.push_str(&unified(
                                &path,
                                Some(&String::from_utf8_lossy(&o)),
                                Some(&String::from_utf8_lossy(&new)),
                            )),
                            None => out.push_str(&format!("changed {path}\n")),
                        }
                    }
                    (Some(_), None) => out.push_str(&format!("removed {dir}/{n}\n")),
                    (None, Some(_)) => out.push_str(&format!("added {dir}/{n}\n")),
                    _ => {}
                }
            }
            Ok(Some(clip(out)))
        }
    }
}
