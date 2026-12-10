//! `show`: one item with its links both ways, its revision, its writes and what comes back when.

use std::collections::BTreeMap;

use jiff::civil::Date;
use serde::Serialize;

use super::text;
use crate::anchor::{Build, build_of};
use crate::model::context::{Context, ContextLevel};
use crate::model::graph::{Graph, links_of};
use crate::model::history::WriteRecord;
use crate::model::id::ItemId;
use crate::model::kinds::{CheckInOf, Chosen, LockIn, OptionKey, Options};
use crate::model::point::{Event, Point};
use crate::model::revision::Revision;
use crate::model::spec::Fate;
use crate::model::{ItemKind, ItemRef, Spec};

/// Why an id cannot be shown.
#[derive(Debug, thiserror::Error)]
pub enum ShowError {
    /// No item has the id, and no tombstone keeps it.
    #[error("{0} names no item in this spec")]
    NoSuchItem(ItemId),
    /// The item was erased.
    #[error("{id} was erased on {since}; its id is never given again")]
    Erased {
        /// The id.
        id: ItemId,
        /// When.
        since: Date,
    },
    /// The item moved to an id that names no item.
    #[error("{from} moved to {to}, which names no item")]
    MovedToNothing {
        /// The old id.
        from: ItemId,
        /// The id it moved to.
        to: ItemId,
    },
    /// Tombstones that lead back to an id already followed.
    #[error("the moves from {0} form a loop")]
    MoveLoop(ItemId),
    /// The item could not be turned into JSON.
    #[error("cannot write {id} as JSON: {source}")]
    Json {
        /// The id.
        id: ItemId,
        /// The cause.
        #[source]
        source: serde_json::Error,
    },
}

/// Find the item `id` names, following moves; also returns the old ids passed on the way.
///
/// # Errors
///
/// Fails with `ShowError::NoSuchItem` when no item or tombstone has the id, `ShowError::Erased`
/// when the item was erased, `ShowError::MovedToNothing` when a move leads to an id that names no
/// item, and `ShowError::MoveLoop` when the moves loop.
pub fn find<'a>(
    spec: &'a Spec,
    id: &ItemId,
) -> Result<(ItemId, ItemRef<'a>, Vec<ItemId>), ShowError> {
    let mut current = id.clone();
    let mut via = Vec::new();
    loop {
        if let Some(item) = spec.item(&current) {
            return Ok((current, item, via));
        }
        match spec.tombstones.get(&current) {
            None if via.is_empty() => return Err(ShowError::NoSuchItem(current)),
            None => {
                return Err(ShowError::MovedToNothing {
                    from: via.last().cloned().unwrap_or_else(|| id.clone()),
                    to: current,
                });
            }
            Some(t) => match &t.fate {
                Fate::Erased => {
                    return Err(ShowError::Erased {
                        id: current,
                        since: t.since,
                    });
                }
                Fate::MovedTo(to) => {
                    if via.contains(to) || *to == current {
                        return Err(ShowError::MoveLoop(id.clone()));
                    }
                    via.push(current);
                    current = to.clone();
                }
            },
        }
    }
}

impl ShowError {
    /// Wrap a JSON error met while writing `id`.
    pub fn from_json(id: &ItemId) -> impl FnOnce(serde_json::Error) -> ShowError + '_ {
        move |source| ShowError::Json {
            id: id.clone(),
            source,
        }
    }
}

/// The state of a link's pin against its target now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkState {
    /// The target is as it was when the link was reviewed.
    Current,
    /// The target changed since: the pinned revision is not its revision now.
    Stale {
        /// The target's revision now.
        now: Revision,
    },
    /// The link pins no revision (an answer, a report a spike wrote).
    Unpinned,
    /// The target is retired.
    Retired,
    /// No item has the target id.
    Missing,
}

/// A guard of the non-goal shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct GuardShown {
    /// How `anchor` names it: `WONT-NNN/gN`.
    pub id: String,
    /// The sentence.
    pub text: String,
    /// What enforces it: `CLASS: SELECTOR` each.
    pub enforcers: Vec<String>,
}

/// A link from the item shown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkOut {
    /// What the link means: `refines`, `cites`, `rests on`, `serves`, `answers`, ...
    pub role: &'static str,
    /// The target.
    pub id: ItemId,
    /// The target's title, when it exists.
    pub title: Option<String>,
    /// The revision the link pins.
    pub pinned: Option<Revision>,
    /// How the pin stands.
    pub state: LinkState,
}

/// A link to the item shown, from another item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LinkIn {
    /// What the link means, read from the other item.
    pub role: &'static str,
    /// The item linking here.
    pub id: ItemId,
    /// Its title.
    pub title: String,
}

/// Where a wait stands today.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum When {
    /// The point has passed: due since this date.
    Due {
        /// Since when.
        since: Date,
    },
    /// The point is still ahead.
    Waiting {
        /// Until when.
        until: Date,
    },
    /// It waits for an event this command does not resolve (see `spottor check`).
    Event {
        /// The event, in words.
        event: String,
        /// The date it comes back anyway, for a named event.
        backstop: Option<Date>,
    },
}

/// Something of the item that comes back at a point.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Watch {
    /// What comes back.
    pub what: String,
    /// The point, in words.
    pub point: String,
    /// Where it stands today.
    pub when: When,
}

/// How much of an item `show` prints: its context up to a level, and a decision with or without
/// its choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Depth {
    /// The deepest level of context printed.
    pub level: ContextLevel,
    /// Leave out the choice of a decision: its ruling, the chosen option, the reasons and the
    /// reviews.
    pub blind: bool,
}

impl Default for Depth {
    fn default() -> Depth {
        Depth {
            level: ContextLevel::Record,
            blind: false,
        }
    }
}

/// The choice of a decision: the option taken and why each other one was not.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Choice {
    /// The chosen option and why.
    pub chosen: Chosen,
    /// Why each other option was rejected.
    pub rejected: BTreeMap<OptionKey, String>,
}

/// How far a requirement is built, as `show` prints it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "state")]
pub enum BuildState {
    /// No implementation anchor.
    Planned,
    /// Built in part.
    Partly {
        /// What of the statement the code does not do yet.
        unbuilt: String,
    },
    /// Built in full.
    Built,
}

impl From<Build<'_>> for BuildState {
    fn from(b: Build<'_>) -> BuildState {
        match b {
            Build::Planned => BuildState::Planned,
            Build::Partly(missing) => BuildState::Partly {
                unbuilt: missing.to_owned(),
            },
            Build::Built => BuildState::Built,
        }
    }
}

/// The lock-in of a decision or a requirement, its lock, and the price of a change now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LockShown {
    /// The kind of release that can undo it.
    pub lock_in: LockIn,
    /// Whether it is locked, and why, in words.
    pub locked: String,
    /// What a change to it costs now, in words.
    pub price: String,
    /// Where it is locked and changed since: the planned release its change goes in, in words.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub aim: Option<String>,
}

fn lock_shown(spec: &Spec, id: &ItemId, now: &Revision) -> Option<LockShown> {
    let (lock_in, held) = crate::model::lock::of(spec, id)?;
    let aim = crate::rel::changed(spec, id).then(|| match crate::rel::aim(spec, id, lock_in) {
        Some(v) => format!("its change goes in the planned release {v}"),
        None => "no planned release can carry its change".to_owned(),
    });
    Some(LockShown {
        lock_in,
        locked: text::lock(held, now),
        price: crate::model::lock::price(spec, id)?.to_string(),
        aim,
    })
}

/// Everything `show` prints of one item.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Shown {
    /// The id.
    pub id: ItemId,
    /// The old ids that led here, oldest first.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub moved_from: Vec<ItemId>,
    /// The kind.
    pub kind: ItemKind,
    /// The title.
    pub title: String,
    /// The status, in words.
    pub status: String,
    /// The revision now.
    pub revision: Revision,
    /// The statement, ruling, question, aim, description or meaning; empty for a decision shown
    /// blind.
    pub text: String,
    /// When the owner last saw it; `None` when they have not.
    pub last_seen: Option<Date>,
    /// Whether an agent changed it alone after the owner last saw it.
    pub changed_since: bool,
    /// The context, up to the level asked for (without the reviews, when blind).
    pub context: Context,
    /// The question of a decision or question item.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub question: String,
    /// Its options, with the shapes up to the level asked for.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub options: Options,
    /// The choice of a decision, unless shown blind.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub choice: Option<Choice>,
    /// Whether the choice was left out.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub blind: bool,
    /// The links from it.
    pub links: Vec<LinkOut>,
    /// The links to it.
    pub linked_from: Vec<LinkIn>,
    /// How far a requirement is built.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build: Option<BuildState>,
    /// The guards of a non-goal, with what enforces each.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub guards: Vec<GuardShown>,
    /// The lock-in of a decision or a requirement, whether it is locked, and what a change costs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lock: Option<LockShown>,
    /// What comes back, and when.
    pub watches: Vec<Watch>,
    /// Every write, oldest first.
    pub writes: Vec<WriteRecord>,
    /// The whole item as stored.
    pub item: serde_json::Value,
}

/// The main text of an item.
fn body(item: ItemRef<'_>) -> &str {
    match item {
        ItemRef::Need(i) => &i.statement,
        ItemRef::NonGoal(i) => &i.statement,
        ItemRef::Group(i) => &i.description,
        ItemRef::Dimension(i) => &i.meaning,
        ItemRef::Report(i) => &i.file,
        ItemRef::Requirement(i) => &i.statement,
        ItemRef::Decision(i) => &i.ruling,
        ItemRef::Question(i) => &i.question,
        ItemRef::Assumption(i) => &i.statement,
        ItemRef::Spike(i) => &i.aim,
        ItemRef::CheckIn(i) => match &i.of {
            CheckInOf::Understanding(u) => &u.asked,
            CheckInOf::Release(_) => &i.core.title,
        },
    }
}

fn json(id: &ItemId, item: ItemRef<'_>) -> Result<serde_json::Value, ShowError> {
    let v = match item {
        ItemRef::Need(i) => serde_json::to_value(i),
        ItemRef::NonGoal(i) => serde_json::to_value(i),
        ItemRef::Group(i) => serde_json::to_value(i),
        ItemRef::Dimension(i) => serde_json::to_value(i),
        ItemRef::Report(i) => serde_json::to_value(i),
        ItemRef::Requirement(i) => serde_json::to_value(i),
        ItemRef::Decision(i) => serde_json::to_value(i),
        ItemRef::Question(i) => serde_json::to_value(i),
        ItemRef::Assumption(i) => serde_json::to_value(i),
        ItemRef::Spike(i) => serde_json::to_value(i),
        ItemRef::CheckIn(i) => serde_json::to_value(i),
    };
    v.map_err(|source| ShowError::Json {
        id: id.clone(),
        source,
    })
}

/// Every link from an item with its role and pin.
pub fn out_links(item: ItemRef<'_>) -> Vec<(&'static str, ItemId, Option<Revision>)> {
    links_of(item)
        .into_iter()
        .map(|(role, target, pin)| (role.as_str(), target, pin))
        .collect()
}

/// An id with its item's title, as `show` writes ids in its texts.
fn titled(spec: &Spec) -> impl Fn(&ItemId) -> String + '_ {
    move |id| match spec.item(id) {
        Some(item) => format!("{id} ({})", item.core().title),
        None => id.to_string(),
    }
}

fn link_state(spec: &Spec, target: &ItemId, pinned: Option<&Revision>) -> LinkState {
    match spec.item(target) {
        None => LinkState::Missing,
        Some(t) if t.core().status.is_retired() => LinkState::Retired,
        Some(t) => match pinned {
            None => LinkState::Unpinned,
            Some(p) => {
                let now = t.revision();
                if now == *p {
                    LinkState::Current
                } else {
                    LinkState::Stale { now }
                }
            }
        },
    }
}

fn when(spec: &Spec, point: &Point, today: Date) -> When {
    let at = |d: Date| {
        if d <= today {
            When::Due { since: d }
        } else {
            When::Waiting { until: d }
        }
    };
    match point {
        Point::Date(d) => at(*d),
        Point::Event(Event::Named { name }) => match spec.file.events.get(name) {
            Some(e) => match e.fired {
                Some(f) => When::Due { since: f },
                None if e.backstop <= today => When::Due { since: e.backstop },
                None => When::Event {
                    event: text::point(point, &titled(spec)),
                    backstop: Some(e.backstop),
                },
            },
            None => When::Event {
                event: format!(
                    "{} (no such named event)",
                    text::point(point, &titled(spec))
                ),
                backstop: None,
            },
        },
        Point::Event(_) => When::Event {
            event: text::point(point, &titled(spec)),
            backstop: None,
        },
    }
}

fn watches(spec: &Spec, item: ItemRef<'_>, today: Date) -> Vec<Watch> {
    let mut points: Vec<(String, &Point)> = Vec::new();
    for d in &item.core().deferrals {
        points.push((
            format!("{} deferred: {}", text::act(d.act), d.reason),
            &d.until,
        ));
    }
    match item {
        ItemRef::Assumption(a) => points.push(("the grade".into(), &a.grade.review)),
        ItemRef::Report(r) => points.push(("the grade".into(), &r.grade.review)),
        ItemRef::Need(n) => {
            for (g, link) in &n.serves {
                points.push((
                    format!("the link to {}", titled(spec)(&ItemId::Group(*g))),
                    &link.grade.review,
                ));
            }
        }
        ItemRef::Decision(d) => {
            if let Some(ob) = &d.on_behalf {
                points.push((format!("taken on behalf of {}", ob.of), &ob.grade.review));
            }
        }
        ItemRef::Spike(s) => points.push(("the spike ends".into(), &s.ends)),
        _ => {}
    }
    points
        .into_iter()
        .map(|(what, p)| Watch {
            what,
            point: text::point(p, &titled(spec)),
            when: when(spec, p, today),
        })
        .collect()
}

/// The context to a level, without the reviews when blind.
fn context_to(context: &Context, depth: Depth) -> Context {
    let mut c = context.clone();
    for level in ContextLevel::ALL.into_iter().filter(|l| *l > depth.level) {
        c.level_mut(level).clear();
    }
    if depth.blind {
        c.reviews.clear();
    }
    c
}

/// Options with the shapes up to a level.
fn options_to(options: &Options, level: ContextLevel) -> Options {
    let mut o = options.clone();
    for option in o.values_mut() {
        option.shapes.retain(|s| s.level <= level);
    }
    o
}

/// The item as stored, cut to the depth asked for.
fn cut(
    mut v: serde_json::Value,
    context: &Context,
    options: &Options,
    blind: bool,
) -> serde_json::Value {
    let Some(map) = v.as_object_mut() else {
        return v;
    };
    match serde_json::to_value(context) {
        Ok(c) if !context.is_empty() => {
            map.insert("context".into(), c);
        }
        _ => {
            map.remove("context");
        }
    }
    if map.contains_key("options")
        && let Ok(o) = serde_json::to_value(options)
    {
        map.insert("options".into(), o);
    }
    if blind {
        for key in ["ruling", "chosen", "rejected", "on_behalf"] {
            map.remove(key);
        }
    }
    v
}

/// Gather what `show` prints of the item `id` names (following moves), as of `today`, to the
/// depth asked for.
///
/// # Errors
///
/// Fails as [`find`] does when the id names no item, and with `ShowError::Json` when the item
/// cannot be turned into JSON.
pub fn show(spec: &Spec, id: &ItemId, today: Date, depth: Depth) -> Result<Shown, ShowError> {
    let (id, item, moved_from) = find(spec, id)?;
    let links = out_links(item)
        .into_iter()
        .map(|(role, target, pinned)| LinkOut {
            role,
            title: spec.item(&target).map(|t| t.core().title.clone()),
            state: link_state(spec, &target, pinned.as_ref()),
            id: target,
            pinned,
        })
        .collect();
    let linked_from = Graph::of(spec)
        .linked_from(&id)
        .into_iter()
        .map(|(role, other)| LinkIn {
            role: role.as_str(),
            id: other.clone(),
            title: spec
                .item(other)
                .map(|o| o.core().title.clone())
                .unwrap_or_default(),
        })
        .collect();
    let core = item.core();
    // Only a decision has a choice to leave out.
    let blind = depth.blind && matches!(item, ItemRef::Decision(_));
    let depth = Depth { blind, ..depth };
    let (question, options, choice) = match item {
        ItemRef::Decision(d) => (
            d.question.clone(),
            options_to(&d.options, depth.level),
            (!blind).then(|| Choice {
                chosen: d.chosen.clone(),
                rejected: d.rejected.clone(),
            }),
        ),
        ItemRef::Question(q) => (
            q.question.clone(),
            options_to(&q.options, depth.level),
            None,
        ),
        _ => (String::new(), Options::new(), None),
    };
    let context = context_to(&core.context, depth);
    let seen = crate::review::context::seen(core);
    Ok(Shown {
        kind: id.kind(),
        title: core.title.clone(),
        status: text::status(&core.status, &titled(spec)),
        revision: item.revision(),
        text: match item {
            _ if blind => String::new(),
            // The asked, the answer and the outcome, one to a line under each other.
            ItemRef::CheckIn(c) => match &c.of {
                CheckInOf::Understanding(u) => format!(
                    "Asked: {}\n  Answered: {}\n  Outcome: {}",
                    u.asked, u.answered, u.outcome
                ),
                CheckInOf::Release(r) => release_review(r, c.covers.len()),
            },
            _ => body(item).to_owned(),
        },

        last_seen: seen.last,
        changed_since: seen.changed_since,
        item: cut(json(&id, item)?, &context, &options, blind),
        context,
        question,
        options,
        choice,
        blind,
        links,
        linked_from,
        build: match item {
            ItemRef::Requirement(r) => Some(build_of(r).into()),
            _ => None,
        },
        guards: match item {
            ItemRef::NonGoal(n) => n
                .guards
                .iter()
                .enumerate()
                .map(|(i, g)| GuardShown {
                    id: format!("{id}/g{}", i + 1),
                    text: g.text.as_str().to_owned(),
                    enforcers: g
                        .enforcer
                        .iter()
                        .map(|e| format!("{}: {}", e.class, e.selector))
                        .collect(),
                })
                .collect(),
            _ => Vec::new(),
        },
        lock: lock_shown(spec, &id, &item.revision()),
        watches: watches(spec, item, today),
        writes: core.writes.clone(),
        id,
        moved_from,
    })
}

/// Print a text indented under its heading, line by line.
fn under(line: &mut impl FnMut(String), heading: String, text: &str, indent: &str) {
    line(heading);
    for l in text.trim_end().lines() {
        if l.is_empty() {
            line(String::new());
        } else {
            line(format!("{indent}{l}"));
        }
    }
}

impl Shown {
    /// The context, the question and the options, for a terminal.
    fn context_text(&self, line: &mut impl FnMut(String)) {
        for (level, t) in self.context.levels(ContextLevel::Record) {
            under(
                line,
                format!("{}:", text::capitalized(level.as_str())),
                t,
                "  ",
            );
        }
        if !self.context.refs.is_empty() {
            let ids: Vec<String> = self
                .context
                .refs
                .iter()
                .map(|r| r.item.to_string())
                .collect();
            line(format!("Refers to: {}", ids.join(", ")));
        }
        for r in self.context.refs.iter() {
            if let Some(q) = &r.quote {
                line(format!("Quotes {}: \"{q}\"", r.item));
            }
        }
        if !self.question.is_empty() {
            line(format!("Question: {}", self.question));
        }
        if !self.options.is_empty() {
            line("Options:".into());
        }
        for (k, o) in &self.options {
            line(format!("  {k}: {}", o.summary));
            if !o.gain.is_empty() {
                line(format!("    gains: {}", o.gain));
            }
            if !o.cost.is_empty() {
                line(format!("    costs: {}", o.cost));
            }
            for shape in &o.shapes {
                let heading = format!("    shape ({}, {}):", shape.level, shape.lang);
                under(line, heading, &shape.text, "      ");
            }
        }
    }

    /// The item for a terminal.
    pub fn to_text(&self) -> String {
        let mut s = String::new();
        let mut line = |t: String| {
            s.push_str(&t);
            s.push('\n');
        };
        line(format!("{} {}", self.id, self.title));
        line(format!(
            "  {}, {}, revision {}",
            self.kind, self.status, self.revision
        ));
        if !self.moved_from.is_empty() {
            let old: Vec<String> = self.moved_from.iter().map(ToString::to_string).collect();
            line(format!("  moved from {}", old.join(", ")));
        }
        match (self.last_seen, self.changed_since) {
            (Some(d), true) => line(format!(
                "  last seen by the owner {d}; an agent changed it alone since"
            )),
            (Some(d), false) => line(format!("  last seen by the owner {d}")),
            (None, _) => line("  never seen by the owner".into()),
        }
        if let Some(l) = &self.lock {
            line(format!(
                "  lock-in {}; {}",
                text::lock_in(l.lock_in),
                l.locked
            ));
            line(format!("  a change: {}", l.price));
            if let Some(aim) = &l.aim {
                line(format!("  changed since its lock: {aim}"));
            }
        }
        // A decision the owner has not seen puts its answer after its options.
        let fold = self.kind == ItemKind::Decision && self.last_seen.is_none();
        if !fold && !self.text.is_empty() {
            line(String::new());
            line(format!("  {}", self.text));
        }
        line(String::new());
        self.context_text(&mut line);
        if self.blind {
            line("Choice: left out (shown blind)".into());
        } else if fold {
            line("The choice, which the owner has not seen yet:".into());
            line(format!("  {}", self.text));
        }
        if let Some(c) = &self.choice {
            line(format!(
                "Chosen: {}. Because: {}",
                c.chosen.key, c.chosen.because
            ));
            for (k, why) in &c.rejected {
                line(format!("Rejected: {k}. Because: {why}"));
            }
        }
        if !self.context.reviews.is_empty() {
            line("Reviews:".into());
        }
        for r in &self.context.reviews {
            let note = if r.note.is_empty() {
                String::new()
            } else {
                format!(": {}", r.note)
            };
            line(format!(
                "  {} by {}, {}{note}",
                r.date,
                r.by,
                r.outcome.as_str()
            ));
        }
        match &self.build {
            Some(BuildState::Planned) => line("Built: no, planned".into()),
            Some(BuildState::Partly { unbuilt }) => {
                line(format!("Built: in part; not built yet: {unbuilt}"));
            }
            Some(BuildState::Built) => line("Built: yes".into()),
            None => {}
        }
        if !self.guards.is_empty() {
            line("Guards:".into());
        }
        for g in &self.guards {
            line(format!("  {} {}", g.id, g.text));
            if g.enforcers.is_empty() {
                line("    enforced by nothing anchored".into());
            }
            for e in &g.enforcers {
                line(format!("    enforced by {e}"));
            }
        }
        line("Links:".into());
        if self.links.is_empty() {
            line("  none".into());
        }
        for l in &self.links {
            let title = match &l.title {
                Some(t) => format!(" {t}"),
                None => String::new(),
            };
            let state = match &l.state {
                LinkState::Current => "current".to_owned(),
                LinkState::Stale { now } => match &l.pinned {
                    Some(p) => format!("stale: pinned {p}, now {now}"),
                    None => format!("stale: now {now}"),
                },
                LinkState::Unpinned => "not pinned".to_owned(),
                LinkState::Retired => "retired".to_owned(),
                LinkState::Missing => "missing".to_owned(),
            };
            line(format!("  {} {}{title} ({state})", l.role, l.id));
        }
        line("Linked from:".into());
        if self.linked_from.is_empty() {
            line("  none".into());
        }
        for l in &self.linked_from {
            line(format!("  {} {} ({} this)", l.id, l.title, l.role));
        }
        line("Comes back:".into());
        if self.watches.is_empty() {
            line("  nothing".into());
        }
        for w in &self.watches {
            let state = match &w.when {
                When::Due { since } => format!("due since {since}"),
                When::Waiting { until } => format!("waiting until {until}"),
                When::Event {
                    event,
                    backstop: Some(b),
                } => format!("waiting {event}, at the latest {b}"),
                When::Event {
                    event,
                    backstop: None,
                } => format!("waiting {event}"),
            };
            line(format!("  {}: {state}", w.what));
        }
        line("Writes:".into());
        if self.writes.is_empty() {
            line("  none recorded".into());
        }
        for w in &self.writes {
            let why = w.why.as_ref().map(|y| format!(": {y}")).unwrap_or_default();
            line(format!(
                "  {} {} at {} by {}{why}",
                w.date,
                text::write_act(w.act),
                w.mode,
                text::author(&w.author)
            ));
        }
        s
    }
}

/// A release review in words: the release, and how many of the items it covers are answered.
fn release_review(r: &crate::model::kinds::ReleaseReview, covered: usize) -> String {
    let locked = r.verdicts.values().filter(|v| v.locked).count();
    format!(
        "Review of release {}: {} of {covered} items answered, {locked} locked",
        r.version,
        r.verdicts.len()
    )
}
