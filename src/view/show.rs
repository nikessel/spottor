//! `show`: one item with its links both ways, its revision, its writes and what comes back when.

use jiff::civil::Date;
use serde::Serialize;

use super::text;
use crate::model::history::WriteRecord;
use crate::model::id::ItemId;
use crate::model::kinds::Answer;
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
    /// The statement, ruling, question, aim, description or meaning.
    pub text: String,
    /// The links from it.
    pub links: Vec<LinkOut>,
    /// The links to it.
    pub linked_from: Vec<LinkIn>,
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
    };
    v.map_err(|source| ShowError::Json {
        id: id.clone(),
        source,
    })
}

/// Every link from an item with its role and pin.
pub fn out_links(item: ItemRef<'_>) -> Vec<(&'static str, ItemId, Option<Revision>)> {
    let mut out = Vec::new();
    match item {
        ItemRef::Requirement(r) => {
            for (p, pin) in r.parents.pins() {
                out.push((
                    "refines",
                    ItemId::from(p.clone()),
                    Some(pin.revision.clone()),
                ));
            }
            for (id, pin) in r.cites.items() {
                out.push(("cites", id, Some(pin.revision.clone())));
            }
        }
        ItemRef::Decision(d) => {
            for (id, pin) in d.grounds.items() {
                out.push(("rests on", id, Some(pin.revision.clone())));
            }
            if let Some(q) = &d.answers {
                out.push(("answers", ItemId::Question(q.clone()), None));
            }
        }
        ItemRef::Need(n) => {
            for (g, link) in &n.serves {
                out.push(("serves", ItemId::Group(*g), Some(link.revision.clone())));
            }
        }
        ItemRef::Question(q) => {
            if let Some(Answer::Decision(d)) = &q.answer {
                out.push(("answered by", ItemId::Decision(d.clone()), None));
            }
        }
        ItemRef::Spike(s) => {
            if let Some(r) = &s.report {
                out.push(("reports in", ItemId::Report(r.clone()), None));
            }
        }
        ItemRef::NonGoal(_)
        | ItemRef::Group(_)
        | ItemRef::Dimension(_)
        | ItemRef::Report(_)
        | ItemRef::Assumption(_) => {}
    }
    out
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

/// Gather what `show` prints of the item `id` names (following moves), as of `today`.
pub fn show(spec: &Spec, id: &ItemId, today: Date) -> Result<Shown, ShowError> {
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
    let mut linked_from = Vec::new();
    for (other, o) in spec.items() {
        for (role, target, _) in out_links(o) {
            if target == id {
                linked_from.push(LinkIn {
                    role,
                    id: other.clone(),
                    title: o.core().title.clone(),
                });
            }
        }
    }
    let core = item.core();
    Ok(Shown {
        kind: id.kind(),
        title: core.title.clone(),
        status: text::status(&core.status, &titled(spec)),
        revision: item.revision(),
        text: body(item).to_owned(),
        links,
        linked_from,
        watches: watches(spec, item, today),
        writes: core.writes.clone(),
        item: json(&id, item)?,
        id,
        moved_from,
    })
}

impl Shown {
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
        line(String::new());
        line(format!("  {}", self.text));
        line(String::new());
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
            line(format!(
                "  {} {} at {} by {}",
                w.date,
                text::write_act(w.act),
                w.mode,
                text::author(&w.author)
            ));
        }
        s
    }
}
