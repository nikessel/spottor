//! Whether an act of an item or area is deferred on a date, and the warnings that holds back.
//!
//! An act is deferred while a deferral of it has not come back: one held by the item itself, or
//! one held by the item's area (a deferred area defers each of its items with it).

use jiff::civil::Date;

use super::points::Clock;
use crate::diag::{Code, Ctx, Diagnostic, Level, Subject};
use crate::model::Spec;
use crate::model::id::{AreaCode, ItemId};
use crate::model::point::{Act, Deferral};

/// Who holds the deferral that defers an act.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holder<'a> {
    /// The item itself.
    Item(&'a Deferral),
    /// The item's area, or the area asked about.
    Area(&'a AreaCode, &'a Deferral),
}

impl<'a> Holder<'a> {
    /// The deferral.
    pub fn deferral(self) -> &'a Deferral {
        match self {
            Holder::Item(d) | Holder::Area(_, d) => d,
        }
    }
}

fn waiting<'a>(clock: &Clock<'_>, deferrals: &'a [Deferral], act: Act) -> Option<&'a Deferral> {
    deferrals
        .iter()
        .find(|d| d.act == act && clock.came(&d.until).is_none())
}

/// The deferral that holds an act of an area on a date, if any.
pub fn area_deferred<'a>(
    spec: &'a Spec,
    area: &AreaCode,
    act: Act,
    today: Date,
) -> Option<Holder<'a>> {
    let clock = Clock::new(spec, today);
    let (code, entry) = spec.areas.get_key_value(area)?;
    waiting(&clock, &entry.area.deferrals, act).map(|d| Holder::Area(code, d))
}

/// The deferral that holds an act of an item on a date, if any: its own, else its area's.
pub fn deferred<'a>(spec: &'a Spec, item: &ItemId, act: Act, today: Date) -> Option<Holder<'a>> {
    let clock = Clock::new(spec, today);
    if let Some(i) = spec.item(item)
        && let Some(d) = waiting(&clock, &i.core().deferrals, act)
    {
        return Some(Holder::Item(d));
    }
    area_deferred(spec, item.area()?, act, today)
}

/// Whether a diagnostic is held back: it is about an act its subject has deferred, and it is a
/// warning. A due item is held back at any level, since deferring a review is a recorded snooze.
pub fn held_back(spec: &Spec, ctx: &Ctx<'_>, d: &Diagnostic) -> bool {
    let Some(act) = d.act else {
        return false;
    };
    let level = crate::auto::policy::level_of(&ctx.config.lints, spec, d);
    let warning = level == Level::Warn || d.code == Code::DueForReview;
    warning
        && match &d.subject {
            Subject::Item(id) => deferred(spec, id, act, ctx.today).is_some(),
            Subject::Area(code) => area_deferred(spec, code, act, ctx.today).is_some(),
            Subject::File(_) | Subject::Spec => false,
        }
}
