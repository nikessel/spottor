//! The code mode: the mode a piece of anchored code was written at, held once on its code record
//! however many requirements name it, and declared when a requirement is anchored to it.

use crate::model::Spec;
use crate::model::history::{Mode, WriteAct};
use crate::model::id::{ItemId, RequirementId};
use crate::model::kinds::{CodeRecord, ContentHash, Selector};
use crate::write::{ChangeError, Touch, Writer};

use super::ceiling::limits;

/// `--code-mode`, for the command that anchors a requirement to its code (flatten it in).
#[derive(Debug, Clone, Default, clap::Args)]
pub struct CodeModeArg {
    /// The mode the code was written at; new code defaults to the mode of the write, else the
    /// setup's default, and code that already has a record keeps its mode.
    #[arg(long, value_name = "MODE", value_parser = crate::model::history::new_mode)]
    pub code_mode: Option<Mode>,
}

/// What became of a code record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recorded {
    /// A new record, with this mode.
    New(Mode),
    /// The record was there and keeps its mode.
    Kept(Mode),
    /// The record was there, and its mode changed to the one declared.
    Changed {
        /// The mode it had.
        from: Mode,
        /// The mode it has now.
        to: Mode,
    },
}

impl Recorded {
    /// The mode the record has now.
    pub fn mode(&self) -> &Mode {
        match self {
            Recorded::New(m) | Recorded::Kept(m) | Recorded::Changed { to: m, .. } => m,
        }
    }
}

/// Record the code a requirement names, inside a write's change.
///
/// New code gets the mode declared, else the mode the write names, else the default of the setup
/// for the requirement, with the hash given. Code that already has a record keeps its hash, and
/// keeps its mode unless one is declared. The ceilings are held by [`hold_to_ceilings`] once the
/// change is made.
pub fn record_code(
    spec: &mut Spec,
    id: &RequirementId,
    sel: &Selector,
    hash: ContentHash,
    declared: Option<&Mode>,
    writer: &Writer,
) -> Recorded {
    if let Some(r) = spec.code.get_mut(sel) {
        return match declared {
            Some(m) if *m != r.mode => {
                let from = std::mem::replace(&mut r.mode, m.clone());
                Recorded::Changed {
                    from,
                    to: m.clone(),
                }
            }
            _ => Recorded::Kept(r.mode.clone()),
        };
    }
    let mode = match declared {
        Some(m) => m.clone(),
        None => {
            let touch = Touch::Item(ItemId::Requirement(id.clone()), WriteAct::Linked);
            limits(spec, &touch).mode_of(writer.mode.as_ref())
        }
    };
    spec.code.insert(
        sel.clone(),
        CodeRecord {
            hash,
            mode: mode.clone(),
        },
    );
    Recorded::New(mode)
}

/// Refuse a change that leaves the mode of any of this code above the ceiling of a live
/// requirement that names it.
pub fn hold_to_ceilings<'a>(
    spec: &Spec,
    code: impl IntoIterator<Item = &'a Selector>,
) -> Result<(), ChangeError> {
    for sel in code {
        let Some(record) = spec.code.get(sel) else {
            continue;
        };
        for (id, req) in spec.naming(sel) {
            if req.core.status.is_retired() {
                continue;
            }
            let touch = Touch::Item(ItemId::Requirement(id.clone()), WriteAct::Linked);
            let l = limits(spec, &touch);
            if l.is_above(&record.mode) {
                return Err(ChangeError::Refused(format!(
                    "the code mode {} of {sel} is above the ceiling {} of {id}, which names it; declare a lower one with --code-mode",
                    record.mode,
                    l.resolved.ceiling.as_str()
                )));
            }
        }
    }
    Ok(())
}
