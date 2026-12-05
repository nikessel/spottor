//! Words for the model's values, as the views and `show` print them.

use crate::model::history::{Author, WriteAct};
use crate::model::id::ItemId;
use crate::model::kinds::{DimensionKind, Enforcer, LockIn, Risk, Verdict};
use crate::model::lifecycle::{Lifecycle, RetireCause};
use crate::model::lock::Lock;
use crate::model::point::{Act, DeferTarget, Event, Point, StateReached};
use crate::model::revision::Revision;

/// A risk word.
pub fn risk(r: Risk) -> &'static str {
    match r {
        Risk::Low => "low",
        Risk::Medium => "medium",
        Risk::High => "high",
        Risk::Critical => "critical",
    }
}

/// A lock-in word: the kind of release that can undo the choice.
pub fn lock_in(l: LockIn) -> &'static str {
    match l {
        LockIn::Patch => "patch",
        LockIn::Minor => "minor",
        LockIn::Major => "major",
        LockIn::Never => "never",
    }
}

/// Whether an item is locked, and why: `not locked`, `locked at 1.3.0` or `locked by hand: WHY`,
/// led by the revision locked where the item changed since (its revision now is `now`).
pub fn lock(lock: Option<&Lock>, now: &Revision) -> String {
    match lock {
        None => "not locked".to_owned(),
        Some(l) if l.changed(now) => {
            format!("changed since revision {}; {}", l.revision, l.by)
        }
        Some(l) => l.by.to_string(),
    }
}

/// A release review's answer for one item: `locked` or `not locked`, with a rating or risk the
/// review set.
pub fn release_verdict(v: &crate::model::kinds::ReleaseVerdict) -> String {
    let mut out = if v.locked { "locked" } else { "not locked" }.to_owned();
    if let Some(l) = v.lock_in {
        out.push_str(&format!(", lock-in {}", lock_in(l)));
    }
    if let Some(r) = v.risk {
        out.push_str(&format!(", risk {}", risk(r)));
    }
    out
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
        WriteAct::Loosened => "loosened",
        WriteAct::Context => "context",
        WriteAct::Locked => "locked",
        WriteAct::Unlocked => "unlocked",
        WriteAct::Released => "released",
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
        } => format!("{name} ({model}) for {acting_for}"),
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
/// Inside a code span (between backtick runs of one length) `<` and `>` stay as written, since
/// markdown shows a code span as it is and would show `&lt;` there.
pub fn inline(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len());
    let mut rest: &[char] = &chars;
    // The length of the backtick run that closes the open code span.
    let mut open: Option<usize> = None;
    while let Some((&c, tail)) = rest.split_first() {
        if c == '`' {
            let (run, after) = backtick_run(rest);
            match open {
                Some(n) if n == run => open = None,
                Some(_) => {}
                None if closes(after, run) => open = Some(run),
                None => {}
            }
            out.extend(std::iter::repeat_n('`', run));
            rest = after;
            continue;
        }
        match c {
            '\n' | '\r' => out.push(' '),
            '|' => out.push_str("\\|"),
            '<' if open.is_none() => out.push_str("&lt;"),
            '>' if open.is_none() => out.push_str("&gt;"),
            other => out.push(other),
        }
        rest = tail;
    }
    out
}

/// A word with its first letter in upper case.
pub fn capitalized(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// Markdown text of many lines made safe for a page: each line outside a fenced code block as
/// `inline` makes it, so lists and paragraphs keep their lines; the lines of a fenced block as
/// written, indented by `indent`, with every line.
pub fn block(s: &str, indent: &str) -> Vec<String> {
    let mut fence: Option<&str> = None;
    let mut out = Vec::new();
    for line in s.trim().lines() {
        let t = line.trim_start();
        let run = t.len() - t.trim_start_matches(['`', '~']).len();
        let marker = &t[..run];
        let opens = run >= 3
            && marker
                .chars()
                .all(|c| c == marker.chars().next().unwrap_or('`'));
        let text = match fence {
            Some(f) => {
                if opens && marker.starts_with(f) && t[run..].trim().is_empty() {
                    fence = None;
                }
                line.to_owned()
            }
            None if opens => {
                fence = Some(marker);
                line.to_owned()
            }
            None => inline(line),
        };
        if text.is_empty() {
            out.push(String::new());
        } else {
            out.push(format!("{indent}{text}"));
        }
    }
    if let Some(f) = fence {
        out.push(format!("{indent}{f}"));
    }
    out
}

/// Text as one code span, made safe as `inline` makes it: the fence is one backtick longer than
/// the longest run in the text.
pub fn code(s: &str) -> String {
    let mut longest = 0;
    let mut run = 0;
    for c in s.chars() {
        run = if c == '`' { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    let fence = "`".repeat(longest + 1);
    let pad = if s.starts_with('`') || s.ends_with('`') {
        " "
    } else {
        ""
    };
    inline(&format!("{fence}{pad}{s}{pad}{fence}"))
}

/// Whether a backtick run of exactly `run` backticks comes later in `rest`.
fn closes(mut rest: &[char], run: usize) -> bool {
    while let Some((&c, tail)) = rest.split_first() {
        if c == '`' {
            let (n, after) = backtick_run(rest);
            if n == run {
                return true;
            }
            rest = after;
        } else {
            rest = tail;
        }
    }
    false
}

/// The length of the backtick run that starts `s`, and what follows it.
fn backtick_run(mut s: &[char]) -> (usize, &[char]) {
    let mut run = 0;
    while let ['`', tail @ ..] = s {
        run += 1;
        s = tail;
    }
    (run, s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inline_text_cannot_break_a_table_or_inject_html() {
        assert_eq!(inline("a | b\n<c>"), "a \\| b &lt;c&gt;");
    }

    #[test]
    fn a_code_span_keeps_its_angle_brackets_and_a_lone_backtick_opens_none() {
        assert_eq!(inline("run `a <b> | c` <d>"), "run `a <b> \\| c` &lt;d&gt;");
        assert_eq!(inline("``x ` <y>`` <z>"), "``x ` <y>`` &lt;z&gt;");
        assert_eq!(inline("a ` <b>"), "a ` &lt;b&gt;");
        assert_eq!(code("<A<'a>>::f"), "`<A<'a>>::f`");
        assert_eq!(code("a`b"), "``a`b``");
    }
}
