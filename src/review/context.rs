//! The review of contexts: when an owner last saw an item, whether an agent changed it alone since,
//! and when its context is due for another look.

use jiff::civil::Date;

use crate::diag::{Code, Ctx, Diagnostic, Subject};
use crate::model::context::code_pin;
use crate::model::history::{Author, Rung, WriteAct, WriteRecord};
use crate::model::kinds::Core;
use crate::model::{ItemRef, Spec};
use crate::store::layout;

/// When the owner last saw an item, from what is recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Seen {
    /// The date of the latest write by a person, write by an agent at a rung below `autonomous`,
    /// or review entry by a person; `None` when the owner has not seen it.
    pub last: Option<Date>,
    /// Whether an agent changed what the item says at `autonomous` after that.
    pub changed_since: bool,
}

/// Whether a write shows that the owner took part in it.
fn with_owner(w: &WriteRecord) -> bool {
    match &w.author {
        Author::Person { .. } => true,
        Author::Agent { .. } => w.mode.rung().is_some_and(|r| r < Rung::Autonomous),
    }
}

/// When the owner last saw an item, and whether an agent changed it alone since.
pub fn seen(core: &Core) -> Seen {
    let reviews: Vec<Date> = core.context.reviews.iter().map(|r| r.date).collect();
    let mut last: Option<Date> = reviews.iter().max().copied();
    let mut at: Option<usize> = None;
    for (i, w) in core.writes.iter().enumerate() {
        // The write that recorded a person's review shows it, at whatever mode the agent wrote.
        let review = w.act == WriteAct::Reviewed && reviews.contains(&w.date);
        if with_owner(w) || review {
            last = last.max(Some(w.date));
            at = Some(i);
        }
    }
    let Some(date) = last else {
        return Seen {
            last: None,
            changed_since: false,
        };
    };
    let after = at.map_or(0, |i| i + 1);
    let changed_since = core.writes.iter().skip(after).any(|w| {
        matches!(w.act, WriteAct::Created | WriteAct::Amended) && !with_owner(w) && w.date >= date
    });
    Seen {
        last,
        changed_since,
    }
}

/// Why an item's context is due for another look: what changed since it was last written or
/// checked. Empty when it is current, or was never written against a revision.
pub fn due_reasons(spec: &Spec, item: ItemRef<'_>) -> Vec<String> {
    let context = &item.core().context;
    let Some(as_of) = &context.as_of else {
        return Vec::new();
    };
    let mut out = Vec::new();
    if as_of.revision != item.revision() {
        out.push("the item was rephrased".to_owned());
    }
    if as_of.code != code_pin(spec, item) {
        out.push("its anchored code changed".to_owned());
    }
    for r in &context.refs {
        if let Some(target) = spec.item(&r.item)
            && target.revision() != r.revision
        {
            out.push(format!("{} changed", r.item));
        }
    }
    out
}

/// Each live item whose context is due, as one warning listing what changed.
pub fn context_due(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        if item.core().status.is_retired() {
            continue;
        }
        let reasons = due_reasons(spec, item);
        if reasons.is_empty() {
            continue;
        }
        out.push(
            Diagnostic::new(
                Code::ContextDue,
                Subject::Item(id.clone()),
                format!(
                    "the context of {id} is due for another look: {}",
                    reasons.join("; ")
                ),
            )
            .at(ctx.spec_dir.join(layout::item_path(&id)))
            .help(format!(
                "revise it with `spottor context {id}` and remove what no longer applies, or mark it current with `spottor context {id} --reviewed`"
            )),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::context::{ContextReview, ReviewOutcome};
    use crate::model::history::{Answer, Mode, PickFirst};

    fn agent() -> Author {
        Author::Agent {
            name: "claude".into(),
            model: "m".into(),
            acting_for: "ann".into(),
        }
    }

    fn write(day: i8, act: WriteAct, mode: Mode, author: Author) -> WriteRecord {
        WriteRecord {
            date: Date::constant(2026, 11, day),
            act,
            mode,
            author,
            why: None,
            release: None,
        }
    }

    #[test]
    fn an_item_only_an_agent_wrote_alone_was_never_seen() {
        let mut core = Core::proposed("t".into(), Date::constant(2026, 11, 1));
        core.writes
            .push(write(1, WriteAct::Created, Mode::Autonomous, agent()));
        assert_eq!(seen(&core).last, None);
        assert!(!seen(&core).changed_since);
    }

    #[test]
    fn a_review_entry_shows_it_and_a_later_change_alone_is_marked() {
        let mut core = Core::proposed("t".into(), Date::constant(2026, 11, 1));
        core.writes
            .push(write(1, WriteAct::Created, Mode::Autonomous, agent()));
        core.writes
            .push(write(3, WriteAct::Reviewed, Mode::Autonomous, agent()));
        core.context.reviews.push(ContextReview {
            date: Date::constant(2026, 11, 3),
            by: "ann".into(),
            outcome: ReviewOutcome::Agreed,
            note: String::new(),
        });
        assert_eq!(seen(&core).last, Some(Date::constant(2026, 11, 3)));
        assert!(!seen(&core).changed_since);
        core.writes
            .push(write(3, WriteAct::Amended, Mode::Autonomous, agent()));
        assert!(seen(&core).changed_since);
        core.writes.push(write(
            4,
            WriteAct::Amended,
            Mode::seen(Answer::RecommendAgentFirst(PickFirst::Took)),
            agent(),
        ));
        let s = seen(&core);
        assert_eq!(s.last, Some(Date::constant(2026, 11, 4)));
        assert!(!s.changed_since);
    }
}
