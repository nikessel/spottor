//! The code mode of a requirement: one mode for its code, declared when it is built (anchored).

use crate::model::Spec;
use crate::model::history::{Mode, WriteAct};
use crate::model::id::{ItemId, RequirementId};
use crate::write::{ChangeError, Touch, Writer};

use super::ceiling::limits;

/// `--code-mode`, for the command that anchors a requirement to its code (flatten it in).
#[derive(Debug, Clone, Default, clap::Args)]
pub struct CodeModeArg {
    /// The mode the code was written at; defaults to the mode of the write, else the setup's default.
    #[arg(long, value_name = "MODE")]
    pub code_mode: Option<Mode>,
}

/// Record the code mode of a built requirement, inside a write's change.
///
/// The mode is the one declared, else the mode the write names, else the default of the setup for
/// the requirement. A mode above the requirement's ceiling is refused. Returns the mode recorded;
/// the caller's own touch (the anchoring write) records the write itself.
pub fn record_code_mode(
    spec: &mut Spec,
    id: &RequirementId,
    declared: Option<Mode>,
    writer: &Writer,
) -> Result<Mode, ChangeError> {
    let item = ItemId::Requirement(id.clone());
    let l = limits(spec, &Touch::Item(item.clone(), WriteAct::Linked));
    let mode = match declared {
        Some(m) => m,
        None => l.mode_of(writer.mode.as_ref()),
    };
    if l.is_above(&mode) {
        return Err(ChangeError::Refused(format!(
            "the code mode {mode} of {id} is above its ceiling {}; declare a lower one with --code-mode",
            l.resolved.ceiling.as_str()
        )));
    }
    let req = spec
        .requirements
        .get_mut(id)
        .ok_or(ChangeError::NoSuchItem(item))?;
    req.code_mode = mode.clone();
    Ok(mode)
}
