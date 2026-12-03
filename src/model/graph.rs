//! The graph of items and their links, held with petgraph and built from the items each time a
//! spec is read. Nodes are added in the order the spec lists its items, and edges in the order
//! each item holds its links, so every walk lists in the same order on every run.

use std::collections::BTreeMap;

use petgraph::Direction;
use petgraph::algo::tarjan_scc;
use petgraph::graph::{DiGraph, EdgeIndex, NodeIndex};
use petgraph::visit::{EdgeFiltered, EdgeRef};

use super::Spec;
use super::id::{ItemId, RequirementId};
use super::kinds::Answer;
use super::revision::Revision;
use super::spec::ItemRef;

/// What a link means, read from the item that holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    /// A requirement refines a parent.
    Refines,
    /// A requirement cites a ground.
    Cites,
    /// A decision rests on a ground.
    RestsOn,
    /// A decision answers a question.
    Answers,
    /// A question is answered by a decision.
    AnsweredBy,
    /// A need serves a group.
    Serves,
    /// A spike reports in a report.
    ReportsIn,
    /// A check-in covers an item, at a revision (not a citation: it never makes the check-in due).
    Covers,
}

impl Role {
    /// The words `show` writes for it.
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Refines => "refines",
            Role::Cites => "cites",
            Role::RestsOn => "rests on",
            Role::Answers => "answers",
            Role::AnsweredBy => "answered by",
            Role::Serves => "serves",
            Role::ReportsIn => "reports in",
            Role::Covers => "covers",
        }
    }
}

/// Every link an item holds, in the order it holds them, with the revision each pins.
pub fn links_of(item: ItemRef<'_>) -> Vec<(Role, ItemId, Option<Revision>)> {
    let mut out = Vec::new();
    match item {
        ItemRef::Requirement(r) => {
            for (p, pin) in r.parents.pins() {
                out.push((
                    Role::Refines,
                    ItemId::from(p.clone()),
                    Some(pin.revision.clone()),
                ));
            }
            for (id, pin) in r.cites.items() {
                out.push((Role::Cites, id, Some(pin.revision.clone())));
            }
        }
        ItemRef::Decision(d) => {
            for (id, pin) in d.grounds.items() {
                out.push((Role::RestsOn, id, Some(pin.revision.clone())));
            }
            if let Some(q) = &d.answers {
                out.push((Role::Answers, ItemId::Question(q.clone()), None));
            }
        }
        ItemRef::Need(n) => {
            for (g, link) in &n.serves {
                out.push((Role::Serves, ItemId::Group(*g), Some(link.revision.clone())));
            }
        }
        ItemRef::Question(q) => {
            if let Some(Answer::Decision(d)) = &q.answer {
                out.push((Role::AnsweredBy, ItemId::Decision(d.clone()), None));
            }
        }
        ItemRef::Spike(s) => {
            if let Some(r) = &s.report {
                out.push((Role::ReportsIn, ItemId::Report(r.clone()), None));
            }
        }
        ItemRef::CheckIn(c) => {
            for (id, at) in &c.covers {
                out.push((Role::Covers, id.clone(), Some(at.clone())));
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

/// The items of a spec as nodes and their links as edges. A link to an id no item holds gets a
/// node of its own, so it can still be read backwards.
#[derive(Debug, Default)]
pub struct Graph {
    graph: DiGraph<ItemId, Role>,
    at: BTreeMap<ItemId, NodeIndex>,
}

impl Graph {
    /// Build the graph of every item and link of the spec.
    pub fn of(spec: &Spec) -> Graph {
        let mut g = Graph::default();
        for (id, _) in spec.items() {
            g.node(id);
        }
        for (id, item) in spec.items() {
            let from = g.node(id);
            for (role, target, _) in links_of(item) {
                let to = g.node(target);
                g.graph.add_edge(from, to, role);
            }
        }
        g
    }

    fn node(&mut self, id: ItemId) -> NodeIndex {
        if let Some(&n) = self.at.get(&id) {
            return n;
        }
        let n = self.graph.add_node(id.clone());
        self.at.insert(id, n);
        n
    }

    /// The links to an item: what each means and the item that holds it, in the order the spec
    /// lists those items.
    pub fn linked_from(&self, id: &ItemId) -> Vec<(Role, &ItemId)> {
        let Some(&n) = self.at.get(id) else {
            return Vec::new();
        };
        let mut edges: Vec<(EdgeIndex, Role, &ItemId)> = self
            .graph
            .edges_directed(n, Direction::Incoming)
            .map(|e| (e.id(), *e.weight(), &self.graph[e.source()]))
            .collect();
        // petgraph lists the newest edge first; the order of insertion is the spec's.
        edges.sort_by_key(|(e, _, _)| *e);
        edges.into_iter().map(|(_, r, from)| (r, from)).collect()
    }

    /// The items that link to an item in one role, each once, in id order.
    pub fn linked_as(&self, id: &ItemId, role: Role) -> Vec<&ItemId> {
        self.sources(id, |r| r == role)
    }

    /// The items that link to an item in any role, each once, in id order.
    pub fn linkers(&self, id: &ItemId) -> Vec<&ItemId> {
        self.sources(id, |_| true)
    }

    fn sources(&self, id: &ItemId, keep: impl Fn(Role) -> bool) -> Vec<&ItemId> {
        let mut out: Vec<&ItemId> = self
            .linked_from(id)
            .into_iter()
            .filter(|(r, _)| keep(*r))
            .map(|(_, from)| from)
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// The cycles of parent links among requirements: each as its members in id order, a
    /// requirement that names itself as parent included.
    pub fn parent_cycles(&self) -> Vec<Vec<&RequirementId>> {
        let parents = EdgeFiltered::from_fn(&self.graph, |e| *e.weight() == Role::Refines);
        let mut out = Vec::new();
        for scc in tarjan_scc(&parents) {
            let looped = scc.len() > 1
                || scc.first().is_some_and(|&n| {
                    self.graph
                        .edges_connecting(n, n)
                        .any(|e| *e.weight() == Role::Refines)
                });
            if !looped {
                continue;
            }
            let mut members: Vec<&RequirementId> = scc
                .iter()
                .filter_map(|&n| match &self.graph[n] {
                    ItemId::Requirement(r) => Some(r),
                    _ => None,
                })
                .collect();
            members.sort();
            out.push(members);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(s: &str) -> ItemId {
        ItemId::Requirement(s.parse().expect("a requirement id"))
    }

    fn graph(edges: &[(&str, Role, &str)]) -> Graph {
        let mut g = Graph::default();
        for (from, role, to) in edges {
            let f = g.node(req(from));
            let t = g.node(req(to));
            g.graph.add_edge(f, t, *role);
        }
        g
    }

    #[test]
    fn the_links_to_an_item_read_in_the_order_they_were_added() {
        let g = graph(&[
            ("A-R003", Role::Refines, "A-R001"),
            ("A-R002", Role::Cites, "A-R001"),
            ("A-R002", Role::Refines, "A-R001"),
        ]);
        let from: Vec<(Role, String)> = g
            .linked_from(&req("A-R001"))
            .into_iter()
            .map(|(r, id)| (r, id.to_string()))
            .collect();
        assert_eq!(
            from,
            [
                (Role::Refines, "A-R003".to_owned()),
                (Role::Cites, "A-R002".to_owned()),
                (Role::Refines, "A-R002".to_owned()),
            ]
        );
        let refined: Vec<String> = g
            .linked_as(&req("A-R001"), Role::Refines)
            .into_iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(refined, ["A-R002", "A-R003"]);
        assert_eq!(g.linkers(&req("A-R001")).len(), 2);
        assert!(g.linked_from(&req("A-R009")).is_empty());
    }

    #[test]
    fn only_parent_links_make_a_cycle() {
        let g = graph(&[
            ("A-R001", Role::Refines, "A-R002"),
            ("A-R002", Role::Cites, "A-R001"),
            ("A-R003", Role::Refines, "A-R004"),
            ("A-R004", Role::Refines, "A-R003"),
            ("A-R005", Role::Refines, "A-R005"),
            ("A-R006", Role::Cites, "A-R006"),
        ]);
        let mut cycles: Vec<Vec<String>> = g
            .parent_cycles()
            .into_iter()
            .map(|c| c.into_iter().map(ToString::to_string).collect())
            .collect();
        cycles.sort();
        assert_eq!(cycles, [vec!["A-R003", "A-R004"], vec!["A-R005"]]);
    }
}
