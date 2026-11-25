//! Words for the model's values, as the views and `show` print them.

use crate::model::history::{Author, Delegation, WriteAct};
use crate::model::id::ItemId;
use crate::model::kinds::{DimensionKind, Enforcer, LockIn, Risk, Verdict};
use crate::model::lifecycle::{Lifecycle, RetireCause};
use crate::model::point::{Act, DeferTarget, Event, Point, StateReached};

/// A risk word.
pub fn risk(r: Risk) -> &'static str {
    match r {
        Risk::Low => "low",
        Risk::Medium => "medium",
        Risk::High => "high",
        Risk::Critical => "critical",
    }
}

/// A lock-in word.
pub fn lock_in(l: LockIn) -> &'static str {
    match l {
        LockIn::Cheap => "cheap",
        LockIn::Costly => "costly",
        LockIn::OneWay => "one-way",
    }
}

/// A dimension kind word.
pub fn dimension_kind(k: DimensionKind) -> &'static str {
    match k {
        DimensionKind::Load => "load",
        DimensionKind::Fault => "fault",
    }
}

/// The name of an act that can be deferred.
pub fn act(a: Act) -> &'static str {
    match a {
        Act::Decide => "decide",
        Act::Build => "build",
        Act::Review => "review",
        Act::Refine => "refine",
    }
}

/// What a write did, in a word.
pub fn write_act(a: WriteAct) -> &'static str {
    match a {
        WriteAct::Created => "created",
        WriteAct::Amended => "amended",
        WriteAct::Status => "status",
        WriteAct::Linked => "linked",
        WriteAct::Unlinked => "unlinked",
        WriteAct::Reviewed => "reviewed",
        WriteAct::Deferred => "deferred",
        WriteAct::Moved => "moved",
        WriteAct::Setup => "setup",
    }
}

/// The lifecycle state without its date.
pub fn state(l: &Lifecycle) -> &'static str {
    match l {
        Lifecycle::Proposed { .. } => "proposed",
        Lifecycle::Active { .. } => "active",
        Lifecycle::Later { .. } => "later",
        Lifecycle::Retired { .. } => "retired",
    }
}

/// How an id is written where it appears in a text: with its title, as a link, or bare.
pub type Label<'a> = &'a dyn Fn(&ItemId) -> String;

/// The lifecycle state with its date (and cause).
pub fn status(l: &Lifecycle, label: Label<'_>) -> String {
    match l {
        Lifecycle::Retired { since, cause } => {
            format!("retired {since} ({})", cause_text(cause, label))
        }
        other => format!("{} since {}", state(other), other.since()),
    }
}

/// Why an item retired.
pub fn cause_text(c: &RetireCause, label: Label<'_>) -> String {
    match c {
        RetireCause::SupersededBy(id) => format!("superseded by {}", label(id)),
        RetireCause::Deleted => "deleted".to_owned(),
        RetireCause::Answered => "answered".to_owned(),
        RetireCause::Finished => "finished".to_owned(),
        RetireCause::Abandoned => "abandoned".to_owned(),
        RetireCause::Refuted => "refuted".to_owned(),
        RetireCause::Other(t) => t.to_string(),
    }
}

fn state_reached(s: StateReached) -> &'static str {
    match s {
        StateReached::Active => "active",
        StateReached::Retired => "retired",
        StateReached::Answered => "answered",
        StateReached::Finished => "finished",
        StateReached::Confirmed => "confirmed",
        StateReached::Refuted => "refuted",
    }
}

/// A point: its date, or the event it waits for.
pub fn point(p: &Point, label: Label<'_>) -> String {
    match p {
        Point::Date(d) => d.to_string(),
        Point::Event(e) => event(e, label),
    }
}

/// An event, in words.
pub fn event(e: &Event, label: Label<'_>) -> String {
    match e {
        Event::Reaches { item, state } => {
            format!("when {} is {}", label(item), state_reached(*state))
        }
        Event::ReportWritten { report } => {
            format!("when {} is written", label(&ItemId::Report(report.clone())))
        }
        Event::GradeReaches { item, confidence } => {
            format!(
                "when the grade of {} reaches {}",
                label(item),
                confidence.as_str()
            )
        }
        Event::AreaBuilt { area } => format!("when area {area} is built"),
        Event::DeferralBack { target, act: a } => {
            let t = match target {
                DeferTarget::Item(i) => label(i),
                DeferTarget::Area(c) => format!("area {c}"),
            };
            format!("when the deferred {} of {t} comes back", act(*a))
        }
        Event::Named { name } => format!("when event `{}` fires", name.as_str()),
    }
}

/// An enforcer with its reason.
pub fn enforcer(e: &Enforcer) -> String {
    match e {
        Enforcer::Construction => "construction".to_owned(),
        Enforcer::Analysis { why_not_stronger } => format!("analysis ({why_not_stronger})"),
        Enforcer::Test { why_not_stronger } => format!("test ({why_not_stronger})"),
        Enforcer::Inspection { why_not_stronger } => format!("inspection ({why_not_stronger})"),
    }
}

/// The class of an enforcer, in a word.
pub fn enforcer_class(e: &Enforcer) -> &'static str {
    match e {
        Enforcer::Construction => "construction",
        Enforcer::Analysis { .. } => "analysis",
        Enforcer::Test { .. } => "test",
        Enforcer::Inspection { .. } => "inspection",
    }
}

/// An author: a person, or an agent and whom it acted for.
pub fn author(a: &Author) -> String {
    match a {
        Author::Person { name } => name.clone(),
        Author::Agent {
            name,
            model,
            acting_for,
            delegation,
        } => {
            let d = match delegation {
                Delegation::Delegated => ", delegated",
                Delegation::Kept => "",
            };
            format!("{name} ({model}) for {acting_for}{d}")
        }
    }
}

/// An assumption's verdict.
pub fn verdict(v: &Verdict) -> String {
    match v {
        Verdict::Open => "open".to_owned(),
        Verdict::Confirmed { on } => format!("confirmed {on}"),
        Verdict::Refuted { on } => format!("refuted {on}"),
    }
}

/// Text made safe for one markdown line or table cell: no line breaks, no table bars, no HTML.
pub fn inline(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\n' | '\r' => out.push(' '),
            '|' => out.push_str("\\|"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_text_cannot_break_a_table_or_inject_html() {
        assert_eq!(inline("a | b\n<c>"), "a \\| b &lt;c&gt;");
    }
}
