//! The markdown pages: the index, a page per area, the needs, the decisions, the dictionary, the
//! trace table and the check-ins. Pure functions of the spec: no clock, no file system, everything sorted.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use super::text::{self, code, inline};
use crate::model::context::ContextLevel;
use crate::model::dictionary::{Dictionary, TermKind, TermStatus};
use crate::model::grade::Grade;
use crate::model::graph::{Graph, Role};
use crate::model::id::{AreaCode, ItemId};
use crate::model::kinds::{Answer, EnforcerAnchor, Options, Selector};
use crate::model::kinds::{
    Assumption, CheckIn, CheckInOf, Core, Decision, Dimension, Group, Item, LockIn, Need, NonGoal,
    Question, Report, Requirement, Spike,
};
use crate::model::lifecycle::Lifecycle;
use crate::model::link::Citations;
use crate::model::point::{Deferral, Point};
use crate::model::setup::Condition;
use crate::model::spec::{AreaEntry, Fate};
use crate::model::{ItemKind, ItemRef, Spec};
use crate::review::context::seen;

/// The note at the top of every view.
pub const NOTE: &str = "<!-- Rendered by `spottor render` from the spec. Do not edit; run `spottor render` instead. -->";

/// The page of the index.
pub const INDEX: &str = "index.md";
/// The page of the spec-wide items.
pub const NEEDS: &str = "needs.md";
/// The page of the decisions.
pub const DECISIONS: &str = "decisions.md";
/// The page of the dictionary.
pub const DICTIONARY: &str = "dictionary.md";
/// The page of the trace table.
pub const TRACE: &str = "trace.md";
/// The page of the check-ins.
pub const CHECK_INS: &str = "check-ins.md";
/// The page of the releases.
pub const RELEASES: &str = "releases.md";

/// The page of an area, relative to the views directory.
pub fn area_page(code: &AreaCode) -> PathBuf {
    PathBuf::from("areas").join(format!("{code}.md"))
}

/// The page an item is shown on in full, relative to the views directory.
pub fn home(id: &ItemId) -> PathBuf {
    match (id, id.area()) {
        (ItemId::CheckIn(_), _) => PathBuf::from(CHECK_INS),
        (_, Some(a)) => area_page(a),
        (_, None) => PathBuf::from(NEEDS),
    }
}

/// The anchor of an item on its page.
pub fn anchor(id: &ItemId) -> String {
    id.to_string().to_lowercase()
}

/// Every page, by path relative to the views directory.
pub fn render_all(spec: &Spec) -> BTreeMap<PathBuf, String> {
    let rev = Graph::of(spec);
    let mut out = BTreeMap::new();
    out.insert(PathBuf::from(INDEX), index(spec));
    out.insert(PathBuf::from(NEEDS), needs(spec, &rev));
    out.insert(PathBuf::from(DECISIONS), decisions(spec));
    out.insert(PathBuf::from(DICTIONARY), dictionary(spec));
    out.insert(PathBuf::from(TRACE), trace(spec));
    out.insert(PathBuf::from(CHECK_INS), check_ins(spec));
    out.insert(PathBuf::from(RELEASES), releases(spec));
    for (code, entry) in &spec.areas {
        out.insert(area_page(code), area(spec, code, entry, &rev));
    }
    out
}

/// A page being written: knows its depth below the views directory, for relative links.
struct Page<'a> {
    spec: &'a Spec,
    depth: usize,
    out: String,
}

impl<'a> Page<'a> {
    fn new(spec: &'a Spec, depth: usize, title: &str) -> Page<'a> {
        let mut p = Page {
            spec,
            depth,
            out: String::new(),
        };
        p.line(format!("# {}", inline(title)));
        p.blank();
        p.line(NOTE);
        p.blank();
        p
    }

    fn line(&mut self, s: impl AsRef<str>) {
        self.out.push_str(s.as_ref());
        self.out.push('\n');
    }

    fn blank(&mut self) {
        self.out.push('\n');
    }

    fn up(&self) -> String {
        "../".repeat(self.depth)
    }

    /// A link to a page of the views.
    fn page_link(&self, text: &str, page: &std::path::Path) -> String {
        format!("[{text}]({}{})", self.up(), slash(page))
    }

    /// The id as a link to where it is shown in full.
    fn link(&self, id: &ItemId) -> String {
        format!("[{id}]({}{}#{})", self.up(), slash(&home(id)), anchor(id))
    }

    /// The id with its item's title (or what became of it), linked.
    fn label(&self, id: &ItemId) -> String {
        match self.spec.item(id) {
            Some(item) => {
                let title = inline(&item.core().title);
                if item.core().status.is_retired() {
                    format!("{} {title} (retired)", self.link(id))
                } else {
                    format!("{} {title}", self.link(id))
                }
            }
            None => match self.spec.tombstones.get(id).map(|t| &t.fate) {
                Some(Fate::MovedTo(to)) => match self.spec.item(to) {
                    Some(item) => format!(
                        "{id} (moved to {} {})",
                        self.link(to),
                        inline(&item.core().title)
                    ),
                    None => format!("{id} (moved to {to}, missing)"),
                },
                Some(Fate::Erased) => format!("{id} (erased)"),
                None => format!("{id} (missing)"),
            },
        }
    }

    fn point(&self, point: &Point) -> String {
        text::point(point, &|i| self.label(i))
    }

    fn status(&self, l: &Lifecycle) -> String {
        text::status(l, &|i| self.label(i))
    }

    fn area_link(&self, code: &AreaCode) -> String {
        let link = self.page_link(code.as_str(), &area_page(code));
        match self.spec.areas.get(code) {
            Some(e) => format!("{link} {}", inline(&e.area.name)),
            None => format!("{code} (no such area)"),
        }
    }

    /// The heading of an item shown in full, with its anchor.
    fn item_heading(&mut self, level: &str, id: &ItemId, core: &Core) {
        self.line(format!(
            "{level} <a id=\"{}\"></a>{id} {}",
            anchor(id),
            inline(&core.title)
        ));
        self.blank();
    }

    fn quote(&mut self, s: &str) {
        self.line(format!("> {}", inline(s)));
        self.blank();
    }

    /// Status, deferrals and the last write: the shared lines of every item.
    fn core_facts(&mut self, core: &Core) {
        let status = self.status(&core.status);
        self.line(format!("- **Status:** {status}"));
        let seen = seen(core);
        let since = if seen.changed_since {
            "; an agent changed it alone since"
        } else {
            ""
        };
        match seen.last {
            Some(d) => self.line(format!("- **Last seen by the owner:** {d}{since}")),
            None => self.line("- **Last seen by the owner:** never"),
        }
        for d in &core.deferrals {
            let d = deferral(self, d);
            self.line(format!("- **Deferred:** {d}"));
        }
        if let Some(w) = core.writes.last() {
            self.line(format!(
                "- **Last write:** {} {} at {} by {}",
                w.date,
                text::write_act(w.act),
                w.mode,
                inline(&text::author(&w.author))
            ));
        }
    }

    /// Every level of an item's context, shallowest first, and the items it refers to.
    fn context(&mut self, core: &Core) {
        let c = &core.context;
        for (level, text) in c.levels(ContextLevel::Record) {
            self.blank();
            self.line(format!("**{}.**", text::capitalized(level.as_str())));
            self.blank();
            for l in text::block(text, "") {
                self.line(l);
            }
        }
        if !c.refs.is_empty() {
            self.gap();
            let refs = self.ids(c.refs.iter().map(|r| r.item.clone()));
            self.line(format!("- **Refers to:** {refs}"));
            for r in c.refs.iter().filter(|r| r.quote.is_some()) {
                let l = self.label(&r.item);
                let q = r.quote.as_deref().unwrap_or_default();
                self.line(format!("- **Quotes** {l}: \"{}\"", inline(q)));
            }
        }
    }

    /// A blank line, unless the page already ends with one.
    fn gap(&mut self) {
        if !self.out.ends_with("\n\n") {
            self.blank();
        }
    }

    /// The reviews a person gave an item.
    fn reviews(&mut self, core: &Core) {
        if !core.context.reviews.is_empty() {
            self.gap();
        }
        for r in &core.context.reviews {
            let note = if r.note.is_empty() {
                String::new()
            } else {
                format!(": {}", inline(&r.note))
            };
            self.line(format!(
                "- **Reviewed:** {} by {}, {}{note}",
                r.date,
                inline(&r.by),
                r.outcome.as_str()
            ));
        }
    }

    /// A decision's or question's options, each with what it gains and costs and how it looks.
    fn options(&mut self, question: &str, options: &Options) {
        if !question.is_empty() {
            self.blank();
            self.line(format!("**Question.** {}", inline(question)));
        }
        if options.is_empty() {
            return;
        }
        self.blank();
        for (k, o) in options {
            self.line(format!(
                "- **Option** {}: {}",
                code(k.as_str()),
                inline(&o.summary)
            ));
            if !o.gain.is_empty() {
                self.line(format!("  - **Gains:** {}", inline(&o.gain)));
            }
            if !o.cost.is_empty() {
                self.line(format!("  - **Costs:** {}", inline(&o.cost)));
            }
            for shape in &o.shapes {
                self.line(format!("  - **Shape** ({}):", shape.level));
                self.blank();
                let fenced = format!("```{}\n{}\n```", shape.lang, shape.text.trim_end());
                for l in text::block(&fenced, "    ") {
                    self.line(l);
                }
                self.blank();
            }
        }
    }

    fn ids(&self, ids: impl IntoIterator<Item = ItemId>) -> String {
        ids.into_iter()
            .map(|i| self.label(&i))
            .collect::<Vec<_>>()
            .join("; ")
    }

    fn citations(&mut self, name: &str, c: &Citations) {
        if c.is_empty() {
            return;
        }
        let items: Vec<ItemId> = c.items().map(|(i, _)| i).collect();
        if !items.is_empty() {
            self.line(format!("- **{name}:** {}", self.ids(items)));
        }
        if !c.terms.is_empty() {
            let terms: Vec<String> = c.terms.keys().map(|t| code(t.as_str())).collect();
            self.line(format!("- **Terms:** {}", terms.join(", ")));
        }
    }

    fn refined(&mut self, id: &ItemId, rev: &Graph) {
        let children = rev.linked_as(id, Role::Refines);
        if !children.is_empty() {
            let ids = children.into_iter().cloned();
            self.line(format!("- **Refined by:** {}", self.ids(ids)));
        }
    }

    fn finish(self) -> String {
        let mut s = self.out;
        while s.ends_with("\n\n") {
            s.pop();
        }
        s
    }
}

/// A path with forward slashes, as markdown links want.
fn slash(p: &std::path::Path) -> String {
    p.components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn deferral(p: &Page<'_>, d: &Deferral) -> String {
    format!(
        "{} until {}: {}",
        text::act(d.act),
        p.point(&d.until),
        inline(&d.reason)
    )
}

fn grade(p: &Page<'_>, g: &Grade) -> String {
    format!("{}, review {}", g.assessment, p.point(&g.review))
}

/// A selector, with the mode of its code when asked for and recorded.
fn selector(spec: &Spec, s: &Selector, mode: bool) -> String {
    match spec.code.get(s) {
        Some(r) if mode => format!("{} ({})", code(s.as_str()), inline(&r.mode.to_string())),
        _ => code(s.as_str()),
    }
}

/// Implementation anchors: each selector, with the mode of its code when asked for.
fn anchors(spec: &Spec, a: &[Selector], mode: bool) -> String {
    if a.is_empty() {
        return "none".to_owned();
    }
    a.iter()
        .map(|s| selector(spec, s, mode))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The implementation anchors of a requirement in the trace table, and what is not built yet.
fn implemented(spec: &Spec, r: &Requirement) -> String {
    let a = anchors(spec, &r.anchors.implementation, false);
    match &r.anchors.unbuilt {
        Some(missing) => format!("{a}; not built yet: {}", inline(missing)),
        None => a,
    }
}

/// Enforcer anchors: each selector with its class, and the mode of its code when asked for.
fn enforcer_anchors(spec: &Spec, a: &[EnforcerAnchor], mode: bool) -> String {
    if a.is_empty() {
        return "none".to_owned();
    }
    a.iter()
        .map(|x| format!("{}: {}", x.class, selector(spec, &x.selector, mode)))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The modes of the code a requirement names, each once.
fn code_modes(spec: &Spec, r: &Requirement) -> String {
    let modes: BTreeSet<String> = r
        .anchors
        .all()
        .filter_map(|(_, s)| spec.code.get(s))
        .map(|c| c.mode.to_string())
        .collect();
    if modes.is_empty() {
        return "none".to_owned();
    }
    modes
        .iter()
        .map(|m| inline(m))
        .collect::<Vec<_>>()
        .join(", ")
}

// ---------------------------------------------------------------------------------------------
// The index
// ---------------------------------------------------------------------------------------------

/// Something that comes back at a point: shown in the index, earliest first.
struct Watch {
    /// Dates first (by date), then events (by text).
    key: (u8, String),
    when: String,
    what: String,
    subject: String,
}

fn watch(p: &Page<'_>, point: &Point, what: String, subject: String) -> Watch {
    let key = match point {
        Point::Date(d) => (0, d.to_string()),
        Point::Event(_) => (1, text::point(point, &|i| i.to_string())),
    };
    Watch {
        key,
        when: p.point(point),
        what,
        subject,
    }
}

fn watches(p: &Page<'_>, spec: &Spec) -> Vec<Watch> {
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        let core = item.core();
        if core.status.is_retired() {
            continue;
        }
        let subject = p.label(&id);
        for d in &core.deferrals {
            out.push(watch(
                p,
                &d.until,
                format!("{} deferred: {}", text::act(d.act), inline(&d.reason)),
                subject.clone(),
            ));
        }
        match item {
            ItemRef::Assumption(a) => {
                out.push(watch(
                    p,
                    &a.grade.review,
                    "grade comes back".into(),
                    subject.clone(),
                ));
            }
            ItemRef::Report(r) => {
                out.push(watch(
                    p,
                    &r.grade.review,
                    "grade comes back".into(),
                    subject.clone(),
                ));
            }
            ItemRef::Need(n) => {
                for (g, link) in &n.serves {
                    out.push(watch(
                        p,
                        &link.grade.review,
                        format!("link to {} comes back", p.label(&ItemId::Group(*g))),
                        subject.clone(),
                    ));
                }
            }
            ItemRef::Decision(d) => {
                if let Some(ob) = &d.on_behalf {
                    out.push(watch(
                        p,
                        &ob.grade.review,
                        format!("taken on behalf of {}: comes back", inline(&ob.of)),
                        subject.clone(),
                    ));
                }
            }
            ItemRef::Spike(s) => {
                out.push(watch(p, &s.ends, "spike ends".into(), subject.clone()));
            }
            _ => {}
        }
    }
    for (code, entry) in &spec.areas {
        for d in &entry.area.deferrals {
            out.push(watch(
                p,
                &d.until,
                format!("{} deferred: {}", text::act(d.act), inline(&d.reason)),
                format!("area {}", p.area_link(code)),
            ));
        }
    }
    out.sort_by(|a, b| (&a.key, &a.subject, &a.what).cmp(&(&b.key, &b.subject, &b.what)));
    out
}

fn index(spec: &Spec) -> String {
    let mut p = Page::new(spec, 0, &format!("{}: index", spec.file.title));

    p.line("## Needs attention");
    p.blank();
    let mut behalf: Vec<(&crate::model::id::DecisionId, &Decision)> = spec
        .decisions
        .iter()
        .filter(|(_, d)| d.on_behalf.is_some() && !d.core.status.is_retired())
        .collect();
    behalf.sort_by_key(|(id, d)| {
        let a = d.on_behalf.as_ref().map(|o| o.grade.assessment);
        (
            a.map(|a| a.confidence()),
            a.and_then(|a| a.likelihood()),
            (*id).clone(),
        )
    });
    p.line("### Decisions taken for the owner, least sure first");
    p.blank();
    if behalf.is_empty() {
        p.line("None.");
    } else {
        p.line("| decision | for | grade | why |");
        p.line("|---|---|---|---|");
        for (id, d) in behalf {
            if let Some(ob) = &d.on_behalf {
                let row = format!(
                    "| {} | {} | {} | {} |",
                    p.label(&ItemId::Decision(id.clone())),
                    inline(&ob.of),
                    grade(&p, &ob.grade),
                    inline(&ob.why)
                );
                p.line(row);
            }
        }
    }
    p.blank();

    p.line("### Coming back, earliest first");
    p.blank();
    p.line("Each review point and deferral of an item in force. `spottor show ID` says whether it is due today.");
    p.blank();
    let w = watches(&p, spec);
    if w.is_empty() {
        p.line("None.");
    } else {
        p.line("| when | what | item |");
        p.line("|---|---|---|");
        for x in w {
            p.line(format!(
                "| {} | {} | {} |",
                inline(&x.when),
                x.what,
                x.subject
            ));
        }
    }
    p.blank();

    p.line("### Open questions");
    p.blank();
    let open: Vec<ItemId> = spec
        .questions
        .iter()
        .filter(|(_, q)| q.answer.is_none() && !q.core.status.is_retired())
        .map(|(id, _)| ItemId::Question(id.clone()))
        .collect();
    if open.is_empty() {
        p.line("None.");
    } else {
        for id in open {
            let l = p.label(&id);
            p.line(format!("- {l}"));
        }
    }
    p.blank();

    p.line("## Counts");
    p.blank();
    p.line("| kind | proposed | active | later | retired | total |");
    p.line("|---|---|---|---|---|---|");
    let mut counts: BTreeMap<ItemKind, [usize; 4]> = BTreeMap::new();
    for (id, item) in spec.items() {
        let [proposed, active, later, retired] = counts.entry(id.kind()).or_insert([0; 4]);
        let slot = match item.core().status {
            Lifecycle::Proposed { .. } => proposed,
            Lifecycle::Active { .. } => active,
            Lifecycle::Later { .. } => later,
            Lifecycle::Retired { .. } => retired,
        };
        *slot += 1;
    }
    for kind in ItemKind::ALL {
        let c = counts.get(&kind).copied().unwrap_or([0; 4]);
        p.line(format!(
            "| {kind} | {} | {} | {} | {} | {} |",
            c[0],
            c[1],
            c[2],
            c[3],
            c.iter().sum::<usize>()
        ));
    }
    p.line(format!("| term | | | | | {} |", term_count(spec)));
    p.blank();

    p.line("## Areas");
    p.blank();
    if spec.areas.is_empty() {
        p.line("None yet.");
    }
    for (code, entry) in &spec.areas {
        let reqs = spec
            .requirements
            .iter()
            .filter(|(id, r)| id.area() == code && !r.core.status.is_retired())
            .count();
        let decs = spec
            .decisions
            .iter()
            .filter(|(id, d)| id.area() == code && !d.core.status.is_retired())
            .count();
        let l = p.area_link(code);
        p.line(format!(
            "- {l}: {} (requirements: {reqs}, decisions: {decs})",
            inline(&entry.area.purpose)
        ));
    }
    p.blank();

    p.line("## Views");
    p.blank();
    for (name, page) in [
        ("Needs, groups, non-goals and dimensions", NEEDS),
        ("Decisions", DECISIONS),
        ("Dictionary", DICTIONARY),
        ("Trace table", TRACE),
        ("Check-ins", CHECK_INS),
        ("Releases", RELEASES),
    ] {
        let l = p.page_link(name, std::path::Path::new(page));
        p.line(format!("- {l}"));
    }
    p.finish()
}

fn term_count(spec: &Spec) -> usize {
    spec.dictionary.len()
        + spec
            .areas
            .values()
            .map(|e| e.dictionary.len())
            .sum::<usize>()
}

// ---------------------------------------------------------------------------------------------
// Spec-wide items
// ---------------------------------------------------------------------------------------------

fn needs(spec: &Spec, rev: &Graph) -> String {
    let mut p = Page::new(
        spec,
        0,
        &format!(
            "{}: needs, groups, non-goals and dimensions",
            spec.file.title
        ),
    );
    p.line("## User groups");
    p.blank();
    if spec.groups.is_empty() {
        p.line("None.");
        p.blank();
    }
    for (id, g) in &spec.groups {
        group(&mut p, &ItemId::Group(*id), g, rev);
    }
    p.line("## Needs");
    p.blank();
    if spec.needs.is_empty() {
        p.line("None.");
        p.blank();
    }
    for (id, n) in &spec.needs {
        need(&mut p, &ItemId::Need(*id), n, rev);
    }
    p.line("## Non-goals");
    p.blank();
    if spec.non_goals.is_empty() {
        p.line("None.");
        p.blank();
    }
    for (id, n) in &spec.non_goals {
        non_goal(&mut p, &ItemId::NonGoal(*id), n, rev);
    }
    p.line("## Dimensions");
    p.blank();
    if spec.dimensions.is_empty() {
        p.line("None.");
        p.blank();
    }
    for (id, d) in &spec.dimensions {
        dimension(&mut p, &ItemId::Dimension(*id), d);
    }
    let spec_reports: Vec<_> = spec
        .reports
        .iter()
        .filter(|(id, _)| id.area().is_none())
        .collect();
    if !spec_reports.is_empty() {
        p.line("## Reports");
        p.blank();
        for (id, r) in spec_reports {
            report(&mut p, &ItemId::Report(id.clone()), r, "../reports");
        }
    }
    p.finish()
}

fn group(p: &mut Page<'_>, id: &ItemId, g: &Group, rev: &Graph) {
    p.item_heading("###", id, &g.core);
    p.quote(&g.description);
    p.core_facts(&g.core);
    let needs = rev.linked_as(id, Role::Serves);
    if !needs.is_empty() {
        p.line(format!(
            "- **Needs:** {}",
            p.ids(needs.into_iter().cloned())
        ));
    }
    p.context(&g.core);
    p.reviews(&g.core);
    p.blank();
}

fn need(p: &mut Page<'_>, id: &ItemId, n: &Need, rev: &Graph) {
    p.item_heading("###", id, &n.core);
    p.quote(&n.statement);
    p.core_facts(&n.core);
    for (g, link) in &n.serves {
        let l = p.label(&ItemId::Group(*g));
        let g = grade(p, &link.grade);
        p.line(format!("- **Serves:** {l} ({g})"));
    }
    p.refined(id, rev);
    p.context(&n.core);
    p.reviews(&n.core);
    p.blank();
}

fn non_goal(p: &mut Page<'_>, id: &ItemId, n: &NonGoal, rev: &Graph) {
    p.item_heading("###", id, &n.core);
    p.quote(&n.statement);
    p.core_facts(&n.core);
    if !n.guards.is_empty() {
        p.line("- **Guards:**");
    }
    for (i, g) in n.guards.iter().enumerate() {
        let enforced = if g.enforcer.is_empty() {
            String::new()
        } else {
            format!(
                " Enforced by: {}.",
                enforcer_anchors(p.spec, &g.enforcer, true)
            )
        };
        p.line(format!(
            "  - **{id}/g{}:** {}{enforced}",
            i + 1,
            inline(g.text.as_str())
        ));
    }
    p.refined(id, rev);
    p.context(&n.core);
    p.reviews(&n.core);
    p.blank();
}

fn dimension(p: &mut Page<'_>, id: &ItemId, d: &Dimension) {
    p.item_heading("###", id, &d.core);
    p.quote(&d.meaning);
    p.core_facts(&d.core);
    p.line(format!("- **Kind:** {}", text::dimension_kind(d.kind)));
    if !d.degrees.is_empty() {
        let degrees: Vec<String> = d.degrees.iter().map(|x| inline(x)).collect();
        p.line(format!(
            "- **Degrees, mildest first:** {}",
            degrees.join("; ")
        ));
    }
    p.context(&d.core);
    p.reviews(&d.core);
    p.blank();
}

/// A report: `dir` is the report directory relative to the page.
fn report(p: &mut Page<'_>, id: &ItemId, r: &Report, dir: &str) {
    p.item_heading("###", id, &r.core);
    p.line(format!("[{}]({dir}/{})", inline(&r.file), inline(&r.file)));
    p.blank();
    p.core_facts(&r.core);
    let g = grade(p, &r.grade);
    p.line(format!("- **Grade:** {g}"));
    p.line(format!("- **Content reviewed at:** `{}`", r.content));
    p.context(&r.core);
    p.reviews(&r.core);
    p.blank();
}

// ---------------------------------------------------------------------------------------------
// Area pages
// ---------------------------------------------------------------------------------------------

fn area(spec: &Spec, code: &AreaCode, entry: &AreaEntry, rev: &Graph) -> String {
    let a = &entry.area;
    let mut p = Page::new(spec, 1, &format!("{code}: {}", a.name));
    p.line(inline(&a.purpose));
    p.blank();
    p.line(format!("- **Risk:** {}", text::risk(a.risk)));
    if !a.may_depend_on.is_empty() {
        let deps: Vec<String> = a.may_depend_on.iter().map(|d| p.area_link(d)).collect();
        p.line(format!("- **May depend on:** {}", deps.join(", ")));
    }
    let resolved = spec.file.autonomy.resolve(None, Some(&a.autonomy));
    p.line(format!(
        "- **Autonomy:** ceiling {}",
        resolved.ceiling.as_str()
    ));
    for d in &a.deferrals {
        let d = deferral(&p, d);
        p.line(format!("- **Deferred:** {d}"));
    }
    if entry.findings.is_some() {
        p.line(format!(
            "- **Findings:** [findings.md](../../areas/{code}/findings.md)"
        ));
    }
    p.blank();
    if !a.conditions.is_empty() {
        p.line("## Conditions");
        p.blank();
        p.line("| dimension | answer |");
        p.line("|---|---|");
        for (dim, c) in &a.conditions {
            let answer = match c {
                Condition::Applies => "applies".to_owned(),
                Condition::Excluded(r) => format!("excluded: {}", inline(&reason(spec, r))),
            };
            p.line(format!(
                "| {} | {answer} |",
                p.label(&ItemId::Dimension(*dim))
            ));
        }
        p.blank();
    }

    let mine = |id: &ItemId, core: &Core| id.area() == Some(code) && !core.status.is_retired();
    let reqs: Vec<_> = spec
        .requirements
        .iter()
        .map(|(id, r)| (ItemId::Requirement(id.clone()), r))
        .filter(|(id, r)| mine(id, &r.core))
        .collect();
    heading(&mut p, "Requirements", reqs.len());
    for (id, r) in reqs {
        requirement(&mut p, &id, r, rev);
    }
    let decs: Vec<_> = spec
        .decisions
        .iter()
        .map(|(id, d)| (ItemId::Decision(id.clone()), d))
        .filter(|(id, d)| mine(id, &d.core))
        .collect();
    heading(&mut p, "Decisions", decs.len());
    for (id, d) in decs {
        decision(&mut p, &id, d);
    }
    let qs: Vec<_> = spec
        .questions
        .iter()
        .map(|(id, q)| (ItemId::Question(id.clone()), q))
        .filter(|(id, q)| mine(id, &q.core))
        .collect();
    heading(&mut p, "Questions", qs.len());
    for (id, q) in qs {
        question(&mut p, &id, q);
    }
    let asms: Vec<_> = spec
        .assumptions
        .iter()
        .map(|(id, a)| (ItemId::Assumption(id.clone()), a))
        .filter(|(id, a)| mine(id, &a.core))
        .collect();
    heading(&mut p, "Assumptions", asms.len());
    for (id, a) in asms {
        assumption(&mut p, &id, a, rev);
    }
    let spikes: Vec<_> = spec
        .spikes
        .iter()
        .map(|(id, s)| (ItemId::Spike(id.clone()), s))
        .filter(|(id, s)| mine(id, &s.core))
        .collect();
    heading(&mut p, "Spikes", spikes.len());
    for (id, s) in spikes {
        spike(&mut p, &id, s);
    }
    let reports: Vec<_> = spec
        .reports
        .iter()
        .map(|(id, r)| (ItemId::Report(id.clone()), r))
        .filter(|(id, r)| mine(id, &r.core))
        .collect();
    heading(&mut p, "Reports", reports.len());
    let dir = format!("../../areas/{code}/reports");
    for (id, r) in reports {
        report(&mut p, &id, r, &dir);
    }

    let retired: Vec<(ItemId, &Core)> = spec
        .items()
        .filter(|(id, item)| id.area() == Some(code) && item.core().status.is_retired())
        .map(|(id, item)| (id, item.core()))
        .collect();
    heading(&mut p, "Retired", retired.len());
    for (id, core) in retired {
        p.line(format!(
            "- <a id=\"{}\"></a>{id} {}: {}",
            anchor(&id),
            inline(&core.title),
            p.status(&core.status)
        ));
    }
    p.finish()
}

/// A section heading, left out when the section is empty.
fn heading(p: &mut Page<'_>, name: &str, count: usize) {
    if count > 0 {
        p.line(format!("## {name}"));
        p.blank();
    }
}

fn reason(spec: &Spec, r: &crate::model::setup::Reason) -> String {
    match r {
        crate::model::setup::Reason::Text(t) => t.clone(),
        crate::model::setup::Reason::Shared(k) => match spec.file.reasons.get(k) {
            Some(t) => t.clone(),
            None => format!("@{} (no such shared reason)", k.as_str()),
        },
    }
}

fn requirement(p: &mut Page<'_>, id: &ItemId, r: &Requirement, rev: &Graph) {
    p.item_heading("###", id, &r.core);
    p.quote(&r.statement);
    p.core_facts(&r.core);
    p.line(format!(
        "- **Risk:** {}; **lock-in:** {}",
        text::risk(r.risk),
        text::lock_in(r.lock_in)
    ));
    p.line(format!(
        "- **Lock:** {}",
        inline(&text::lock(r.locked.as_ref(), &r.revision()))
    ));
    let enforcers: Vec<String> = r
        .enforcers
        .iter()
        .map(|e| {
            let class = text::enforcer_class(e);
            inline(&match (e.reason(), e.why_not_stronger()) {
                (Some(Ok(r)), _) => format!("{class} ({})", reason(p.spec, &r)),
                (_, Some(text)) => format!("{class} ({text})"),
                (_, None) => class.to_owned(),
            })
        })
        .collect();
    p.line(format!("- **Enforced by:** {}", enforcers.join("; ")));
    let first = p.label(&ItemId::from(r.parents.first.parent.clone()));
    p.line(format!("- **Refines:** {first}"));
    for later in &r.parents.later {
        let l = p.label(&ItemId::from(later.parent.clone()));
        p.line(format!(
            "- **Also refines:** {l}, because {}",
            inline(&later.reason)
        ));
    }
    p.refined(id, rev);
    p.citations("Cites", &r.cites);
    p.line(format!(
        "- **Implemented in:** {}",
        anchors(p.spec, &r.anchors.implementation, true)
    ));
    if let Some(missing) = &r.anchors.unbuilt {
        p.line(format!("- **Not built yet:** {}", inline(missing)));
    }
    p.line(format!(
        "- **Enforced in:** {}",
        enforcer_anchors(p.spec, &r.anchors.enforcer, true)
    ));
    p.context(&r.core);
    p.reviews(&r.core);
    p.blank();
}

/// A decision. While the owner has not seen it, its context, question and options come first and its
/// choice, reasons and reviews are folded after them, so a reader weighs the options before the
/// answer.
fn decision(p: &mut Page<'_>, id: &ItemId, d: &Decision) {
    p.item_heading("###", id, &d.core);
    let unseen = seen(&d.core).last.is_none();
    if !unseen {
        p.quote(&d.ruling);
    }
    p.core_facts(&d.core);
    p.line(format!("- **Lock-in:** {}", text::lock_in(d.lock_in)));
    p.line(format!(
        "- **Lock:** {}",
        inline(&text::lock(d.locked.as_ref(), &d.revision()))
    ));
    p.citations("Grounds", &d.grounds);
    if let Some(q) = &d.answers {
        let l = p.label(&ItemId::Question(q.clone()));
        p.line(format!("- **Answers:** {l}"));
    }
    p.context(&d.core);
    p.options(&d.question, &d.options);
    p.blank();
    if unseen {
        p.line("<details><summary>The choice, which the owner has not seen yet</summary>");
        p.blank();
        p.quote(&d.ruling);
    }
    let because = if d.chosen.because.is_empty() {
        String::new()
    } else {
        format!(" Because: {}", inline(&d.chosen.because))
    };
    p.line(format!(
        "- **Chosen:** {}.{because}",
        code(d.chosen.key.as_str())
    ));
    for (k, r) in &d.rejected {
        p.line(format!(
            "- **Rejected:** {}. Because: {}",
            code(k.as_str()),
            inline(r)
        ));
    }
    if let Some(ob) = &d.on_behalf {
        p.line(format!(
            "- **Taken on behalf of:** {} ({}): {}",
            inline(&ob.of),
            grade(p, &ob.grade),
            inline(&ob.why)
        ));
    }
    p.reviews(&d.core);
    if unseen {
        p.blank();
        p.line("</details>");
    }
    p.blank();
}

fn question(p: &mut Page<'_>, id: &ItemId, q: &Question) {
    p.item_heading("###", id, &q.core);
    p.quote(&q.question);
    p.core_facts(&q.core);
    p.context(&q.core);
    p.options("", &q.options);
    p.blank();
    match &q.answer {
        Some(Answer::Decision(d)) => {
            let l = p.label(&ItemId::Decision(d.clone()));
            p.line(format!("- **Answered by:** {l}"));
        }
        Some(Answer::Text(t)) => p.line(format!("- **Answer:** {}", inline(t))),
        None => p.line("- **Answer:** open"),
    }
    p.reviews(&q.core);
    p.blank();
}

fn assumption(p: &mut Page<'_>, id: &ItemId, a: &Assumption, rev: &Graph) {
    p.item_heading("###", id, &a.core);
    p.quote(&a.statement);
    p.core_facts(&a.core);
    let g = grade(p, &a.grade);
    p.line(format!("- **Grade:** {g}"));
    p.line(format!("- **Signpost:** {}", inline(&a.signpost)));
    p.line(format!("- **Verdict:** {}", text::verdict(&a.verdict)));
    let citers = rev.linkers(id);
    if !citers.is_empty() {
        p.line(format!(
            "- **Cited by:** {}",
            p.ids(citers.into_iter().cloned())
        ));
    }
    p.context(&a.core);
    p.reviews(&a.core);
    p.blank();
}

fn spike(p: &mut Page<'_>, id: &ItemId, s: &Spike) {
    p.item_heading("###", id, &s.core);
    p.quote(&s.aim);
    p.core_facts(&s.core);
    let ends = p.point(&s.ends);
    p.line(format!("- **Ends:** {ends}"));
    if let Some(r) = &s.report {
        let l = p.label(&ItemId::Report(r.clone()));
        p.line(format!("- **Report:** {l}"));
    }
    p.context(&s.core);
    p.reviews(&s.core);
    p.blank();
}

// ---------------------------------------------------------------------------------------------
// Check-ins
// ---------------------------------------------------------------------------------------------

fn check_ins(spec: &Spec) -> String {
    let mut p = Page::new(spec, 0, &format!("{}: check-ins", spec.file.title));
    p.line("What the owner understood of the items each check-in covers, at their revisions then. A covered item that changed since is marked stale.");
    p.blank();
    p.line("## Coverage");
    p.blank();
    match crate::auto::checkin::coverage(spec) {
        None => p.line("Check-ins are off."),
        Some((set, areas)) => {
            p.line(format!(
                "An area is due a check-in at {} items covered by none at their revision; due does `{}`.",
                set.due_after, set.due
            ));
            p.blank();
            if areas.is_empty() {
                p.line("No area is covered.");
            } else {
                p.line("| area | covered | uncovered items | due |");
                p.line("|---|---|---|---|");
                for a in areas {
                    let why = match (a.why.named, a.why.by_policy) {
                        (true, true) => "named, and by its policy",
                        (true, false) => "named",
                        _ => "by its policy",
                    };
                    let due = if a.due { "yes" } else { "no" };
                    let l = p.area_link(&a.area);
                    p.line(format!("| {l} | {why} | {} | {due} |", a.uncovered.len()));
                }
            }
        }
    }
    p.blank();
    p.line("## Check-ins");
    p.blank();
    if spec.check_ins.is_empty() {
        p.line("None.");
        p.blank();
    }
    for (id, c) in &spec.check_ins {
        check_in(&mut p, &ItemId::CheckIn(*id), c);
    }
    p.finish()
}

fn check_in(p: &mut Page<'_>, id: &ItemId, c: &CheckIn) {
    p.item_heading("###", id, &c.core);
    match &c.of {
        CheckInOf::Understanding(u) => {
            p.line(format!("- **Asked:** {}", inline(&u.asked)));
            p.line(format!("- **Answered:** {}", inline(&u.answered)));
            p.line(format!("- **Outcome:** {}", inline(&u.outcome)));
        }
        CheckInOf::Release(r) => {
            p.line(format!(
                "- **Release:** {}; {} of {} items answered",
                r.version,
                r.verdicts.len(),
                c.covers.len()
            ));
        }
    }
    p.core_facts(&c.core);
    let stale: BTreeSet<&ItemId> = c.stale(p.spec).collect();
    let verdicts = match &c.of {
        CheckInOf::Release(r) => Some(&r.verdicts),
        CheckInOf::Understanding(_) => None,
    };
    for covered in c.covers.keys() {
        let l = p.label(covered);
        let mark = if stale.contains(covered) {
            " (stale: changed since)"
        } else {
            ""
        };
        let answer = match verdicts.map(|v| v.get(covered)) {
            Some(Some(v)) => format!(": {}", text::release_verdict(v)),
            Some(None) => ": not answered yet".to_owned(),
            None => String::new(),
        };
        p.line(format!("- **Covers:** {l}{mark}{answer}"));
    }
    p.context(&c.core);
    p.reviews(&c.core);
    p.blank();
}

/// The releases done; each planned release with the changes to locked items aimed at it; the
/// changes to locked items that no planned release can carry; the reviews releases started.
fn releases(spec: &Spec) -> String {
    let mut p = Page::new(spec, 0, &format!("{}: releases", spec.file.title));
    p.line("The releases recorded, the planned ones with the changes to locked items each carries, and the changes that none can carry.");
    p.blank();
    let rel = &spec.file.releases;
    p.line("## Done");
    p.blank();
    if rel.done.is_empty() {
        p.line("None recorded.");
    } else {
        p.line("| version | date | base |");
        p.line("|---|---|---|");
        for r in &rel.done {
            let base = r
                .base
                .as_deref()
                .map_or("-".to_owned(), |b| code(b.get(..12).unwrap_or(b)));
            p.line(format!("| {} | {} | {base} |", r.version, r.date));
        }
    }
    p.blank();
    let changes = crate::rel::changes(spec);
    p.line("## Planned");
    p.blank();
    if rel.planned.is_empty() {
        p.line("None planned.");
        p.blank();
    }
    for v in &rel.planned {
        let kind = rel.kind_of(v).map_or("no next release", |k| k.as_str());
        p.line(format!("### {v} ({kind})"));
        p.blank();
        let carries: Vec<&str> = [LockIn::Patch, LockIn::Minor, LockIn::Major]
            .into_iter()
            .filter(|l| rel.kind_of(v).is_some_and(|k| k.carries(*l)))
            .map(text::lock_in)
            .collect();
        if !carries.is_empty() {
            p.line(format!(
                "It can carry changes to locked items rated {}.",
                carries.join(", ")
            ));
            p.blank();
        }
        let aimed: Vec<_> = changes
            .iter()
            .filter(|c| c.aim.as_ref() == Some(v))
            .collect();
        if aimed.is_empty() {
            p.line("No change to a locked item is aimed at it.");
        }
        for c in aimed {
            let l = p.label(&c.id);
            p.line(format!("- {l}: rated {}", text::lock_in(c.rating)));
        }
        p.blank();
    }
    p.line("## Changes no planned release can carry");
    p.blank();
    let unaimed: Vec<_> = changes.iter().filter(|c| c.aim.is_none()).collect();
    if unaimed.is_empty() {
        p.line("None.");
    }
    for c in unaimed {
        let l = p.label(&c.id);
        p.line(format!("- {l}: rated {}", text::lock_in(c.rating)));
    }
    p.blank();
    p.line("## Reviews");
    p.blank();
    let reviews: Vec<_> = spec
        .check_ins
        .iter()
        .filter_map(|(id, c)| match &c.of {
            CheckInOf::Release(r) => Some((ItemId::CheckIn(*id), r, c.covers.len())),
            CheckInOf::Understanding(_) => None,
        })
        .collect();
    if reviews.is_empty() {
        p.line("None started.");
    }
    for (id, r, n) in reviews {
        let l = p.label(&id);
        p.line(format!(
            "- {l}: release {}, {} of {n} items answered",
            r.version,
            r.verdicts.len()
        ));
    }
    p.finish()
}

// ---------------------------------------------------------------------------------------------
// Decisions, dictionary, trace
// ---------------------------------------------------------------------------------------------

fn decisions(spec: &Spec) -> String {
    let mut p = Page::new(spec, 0, &format!("{}: decisions", spec.file.title));
    if spec.decisions.is_empty() {
        p.line("None yet.");
        return p.finish();
    }
    let mut by_area: BTreeMap<&AreaCode, Vec<(&crate::model::id::DecisionId, &Decision)>> =
        BTreeMap::new();
    for (id, d) in &spec.decisions {
        by_area.entry(id.area()).or_default().push((id, d));
    }
    for (code, list) in by_area {
        let l = p.area_link(code);
        p.line(format!("## {l}"));
        p.blank();
        p.line("| decision | ruling | chosen | status | taken on behalf |");
        p.line("|---|---|---|---|---|");
        for (id, d) in list {
            let behalf = match &d.on_behalf {
                Some(ob) => format!("{} ({})", inline(&ob.of), ob.grade.assessment),
                None => String::new(),
            };
            let row = format!(
                "| {} | {} | {} | {} | {behalf} |",
                p.label(&ItemId::Decision(id.clone())),
                inline(&d.ruling),
                text::code(d.chosen.key.as_str()),
                text::state(&d.core.status),
            );
            p.line(row);
        }
        p.blank();
    }
    p.finish()
}

fn term_kind(k: &TermKind) -> String {
    match k {
        TermKind::Noun { plural: Some(pl) } => format!("noun (plural {})", inline(pl)),
        TermKind::Noun { plural: None } => "noun".to_owned(),
        TermKind::Verb {
            third,
            past,
            past_participle,
            gerund,
        } => format!(
            "verb ({}, {}, {}, {})",
            inline(third),
            inline(past),
            inline(past_participle),
            inline(gerund)
        ),
        TermKind::Adjective {
            comparative,
            superlative,
        } => {
            let forms: Vec<String> = [comparative, superlative]
                .into_iter()
                .flatten()
                .map(|f| inline(f))
                .collect();
            if forms.is_empty() {
                "adjective".to_owned()
            } else {
                format!("adjective ({})", forms.join(", "))
            }
        }
        TermKind::ProperNoun => "proper noun".to_owned(),
        TermKind::System => "system".to_owned(),
    }
}

fn terms(p: &mut Page<'_>, d: &Dictionary) {
    if d.is_empty() {
        p.line("None.");
        p.blank();
        return;
    }
    p.line("| term | kind | definition | status |");
    p.line("|---|---|---|---|");
    for (name, t) in d {
        let status = match &t.status {
            TermStatus::Approved => "approved".to_owned(),
            TermStatus::Deprecated { replacement } => {
                format!("deprecated: use {}", code(replacement.as_str()))
            }
        };
        p.line(format!(
            "| <a id=\"term-{}\"></a>{} | {} | {} | {status} |",
            name.as_str().replace(' ', "-"),
            code(name.as_str()),
            term_kind(&t.kind),
            inline(&t.definition)
        ));
    }
    p.blank();
}

fn dictionary(spec: &Spec) -> String {
    let mut p = Page::new(spec, 0, &format!("{}: dictionary", spec.file.title));
    p.line("## Spec terms");
    p.blank();
    terms(&mut p, &spec.dictionary);
    for (code, entry) in &spec.areas {
        if entry.dictionary.is_empty() {
            continue;
        }
        let l = p.area_link(code);
        p.line(format!("## Terms of {l}"));
        p.blank();
        terms(&mut p, &entry.dictionary);
    }
    p.finish()
}

/// The links of an item whose pinned revision is no longer its target's.
pub fn stale_links(spec: &Spec, item: ItemRef<'_>) -> Vec<ItemId> {
    item.links()
        .into_iter()
        .filter(|(target, pinned)| spec.item(target).is_some_and(|t| t.revision() != *pinned))
        .map(|(t, _)| t)
        .collect()
}

fn trace(spec: &Spec) -> String {
    let mut p = Page::new(spec, 0, &format!("{}: trace table", spec.file.title));
    p.line("Each requirement with its enforcers and anchors. A stale link is one whose target changed since the link was reviewed.");
    p.blank();
    if spec.requirements.is_empty() {
        p.line("None yet.");
        return p.finish();
    }
    p.line("| requirement | status | enforced by | implemented in | enforced in | code mode | stale links |");
    p.line("|---|---|---|---|---|---|---|");
    for (id, r) in &spec.requirements {
        if r.core.status.is_retired() {
            continue;
        }
        let iid = ItemId::Requirement(id.clone());
        let classes: Vec<&str> = r.enforcers.iter().map(text::enforcer_class).collect();
        let stale = stale_links(spec, ItemRef::Requirement(r));
        let stale = if stale.is_empty() {
            "none".to_owned()
        } else {
            p.ids(stale)
        };
        let row = format!(
            "| {} | {} | {} | {} | {} | {} | {stale} |",
            p.label(&iid),
            text::state(&r.core.status),
            classes.join(", "),
            implemented(spec, r),
            enforcer_anchors(spec, &r.anchors.enforcer, false),
            code_modes(spec, r),
        );
        p.line(row);
    }
    p.finish()
}
