//! The checks of the context of each item: the parts its kind needs, the words of each level, the
//! items its references name, and the quotes they hold to a report.

use std::collections::BTreeMap;
use std::fs;

use super::context::{ContextLevel, word_count};
use super::id::{ItemId, ReportId};
use super::kinds::{Options, Question};
use super::{ItemRef, Spec};
use crate::diag::{Code, Ctx, Diagnostic, Registry, Subject};
use crate::store::layout;

/// Register the passes.
pub fn register(r: &mut Registry) {
    r.register("missing-context", missing_context);
    r.register("context-length", context_length);
    r.register("context-refs", context_refs);
}

fn at(ctx: &Ctx<'_>, id: &ItemId) -> std::path::PathBuf {
    ctx.spec_dir.join(layout::item_path(id))
}

/// A list in prose: `a`, `a and b`, `a, b and c`.
fn listed(parts: &[String]) -> String {
    match parts {
        [] => String::new(),
        [one] => one.clone(),
        [init @ .., last] => format!("{} and {last}", init.join(", ")),
    }
}

/// What the options of a decision or a question lack: two at least, each with a gain and a cost.
fn option_parts(options: &Options, out: &mut Vec<String>) {
    if options.len() < 2 {
        out.push("two options at least".to_owned());
    }
    for (key, o) in options {
        let lacks: Vec<&str> = [
            ("a summary", o.summary.trim().is_empty()),
            ("a gain", o.gain.trim().is_empty()),
            ("a cost", o.cost.trim().is_empty()),
        ]
        .into_iter()
        .filter(|(_, empty)| *empty)
        .map(|(what, _)| what)
        .collect();
        if !lacks.is_empty() {
            let lacks: Vec<String> = lacks.into_iter().map(str::to_owned).collect();
            out.push(format!("{} for option `{key}`", listed(&lacks)));
        }
    }
}

fn question_parts(q: &Question, out: &mut Vec<String>) {
    if q.question.trim().is_empty() {
        out.push("the question".to_owned());
    }
    option_parts(&q.options, out);
}

/// The parts of the context an item lacks, in the order a writer adds them. With `full` (a
/// decision under a risk policy that asks for it), every level of the context counts.
pub fn missing_parts(item: ItemRef<'_>, full: bool) -> Vec<String> {
    let mut out = Vec::new();
    // A check-in holds its own account of what was asked and said: no context is asked of it.
    if matches!(item, ItemRef::CheckIn(_)) {
        return out;
    }

    let c = &item.core().context;
    if c.summary.trim().is_empty() {
        out.push("a summary".to_owned());
    }
    if full {
        for (level, text) in [
            ("an overview", &c.overview),
            ("a detail", &c.detail),
            ("a record", &c.record),
        ] {
            if text.trim().is_empty() {
                out.push(level.to_owned());
            }
        }
    }
    match item {
        ItemRef::Decision(d) => {
            if d.question.trim().is_empty() {
                out.push("the question".to_owned());
            }
            option_parts(&d.options, &mut out);
            let chosen = &d.chosen.key;
            if !d.options.is_empty() && !d.options.contains_key(chosen) {
                out.push(format!("the chosen option `{chosen}` among the options"));
            }
            if d.chosen.because.trim().is_empty() {
                out.push(format!("why `{chosen}` was chosen"));
            }
            for key in d.options.keys().filter(|k| *k != chosen) {
                match d.rejected.get(key) {
                    Some(why) if !why.trim().is_empty() => {}
                    _ => out.push(format!("why option `{key}` was rejected")),
                }
            }
            for key in d.rejected.keys().filter(|k| !d.options.contains_key(*k)) {
                out.push(format!(
                    "option `{key}`, which it rejects, among the options"
                ));
            }
        }
        ItemRef::Question(q) => question_parts(q, &mut out),
        _ => {}
    }
    out
}

/// Each live item holds the context its kind needs; a decision under a risk policy that asks
/// for full context, every level of it.
fn missing_context(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        if item.core().status.is_retired() {
            continue;
        }
        let full = matches!(id, ItemId::Decision(_))
            && super::policy::reaching(spec, &id).evidence.full_context;
        let parts = missing_parts(item, full);
        if parts.is_empty() {
            continue;
        }
        let only_summary = parts.len() == 1 && item.core().context.summary.trim().is_empty();
        let help = if only_summary {
            format!(
                "write it with `spottor context {id} --summary TEXT`, or `--file PATH` for every level"
            )
        } else if full {
            format!(
                "its risk policy asks for every level: write them with `spottor context {id} --file PATH`, and the question and options with `spottor options {id} --file PATH`"
            )
        } else {
            format!(
                "write the summary with `spottor context {id}`, and the question and options with `spottor options {id} --file PATH`"
            )
        };
        out.push(
            Diagnostic::new(
                Code::MissingContext,
                Subject::Item(id.clone()),
                format!("{id} lacks part of its context: {}", listed(&parts)),
            )
            .at(at(ctx, &id))
            .help(help),
        );
    }
    out
}

/// Each level of a context holds no more words than its maximum, and no fewer than its minimum.
fn context_length(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        if item.core().status.is_retired() {
            continue;
        }
        for (level, text) in item.core().context.levels(ContextLevel::Record) {
            let words = word_count(text);
            let bounds = ctx.config.context.bounds(id.kind(), level);
            let problem = match (bounds.min, bounds.max) {
                (_, Some(max)) if words > max => Some(format!("more than its maximum of {max}")),
                (Some(min), _) if words < min => Some(format!("fewer than its minimum of {min}")),
                _ => None,
            };
            if let Some(problem) = problem {
                out.push(
                    Diagnostic::new(
                        Code::ContextLength,
                        Subject::Item(id.clone()),
                        format!("the {level} of {id} holds {words} words, {problem}"),
                    )
                    .at(at(ctx, &id))
                    .help(format!(
                        "a level that needs more words is a sign that the item does too much: split it, or move the rest to a deeper level; `[context]` sets the bounds for {}s",
                        id.kind()
                    )),
                );
            }
        }
    }
    out
}

/// Runs of whitespace as one space, so a quote holds across line breaks.
fn squeeze(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The markdown of a report, read from beside its sidecar.
fn report_text(spec: &Spec, ctx: &Ctx<'_>, id: &ReportId) -> Option<String> {
    let report = spec.reports.get(id)?;
    let sidecar = layout::item_path(&ItemId::Report(id.clone()));
    let path = ctx
        .repo
        .root
        .join(ctx.spec_dir)
        .join(sidecar.parent()?)
        .join(&report.file);
    fs::read_to_string(path).ok()
}

/// Each reference names an item, and each quote still appears in the report it names.
fn context_refs(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let mut reports: BTreeMap<ReportId, Option<String>> = BTreeMap::new();
    for (id, item) in spec.items() {
        for r in &item.core().context.refs {
            let target = &r.item;
            if spec.item(target).is_none() {
                if spec.unreadable.contains(target) {
                    continue; // reported as the file that does not read
                }
                let help = match spec.tombstones.get(target) {
                    Some(t) => format!(
                        "{target} no longer names an item ({:?}); refer to what replaced it",
                        t.fate
                    ),
                    None => format!("remove it with `spottor context {id} --unref {target}`"),
                };
                out.push(
                    Diagnostic::new(
                        Code::ContextRefUnknown,
                        Subject::Item(id.clone()),
                        format!("the context of {id} refers to {target}, which does not exist"),
                    )
                    .at(at(ctx, &id))
                    .help(help),
                );
                continue;
            }
            let Some(quote) = &r.quote else { continue };
            if item.core().status.is_retired() {
                continue;
            }
            let problem = match target {
                ItemId::Report(rid) => {
                    let text = reports
                        .entry(rid.clone())
                        .or_insert_with(|| report_text(spec, ctx, rid));
                    match text {
                        Some(t) if squeeze(t).contains(&squeeze(quote)) => None,
                        Some(_) => Some(format!("{target} no longer says it")),
                        None => Some(format!("the markdown of {target} does not read")),
                    }
                }
                _ => Some(format!(
                    "{target} is a {}, and only a report is quoted",
                    target.kind()
                )),
            };
            if let Some(problem) = problem {
                out.push(
                    Diagnostic::new(
                        Code::QuoteNotFound,
                        Subject::Item(id.clone()),
                        format!("the context of {id} quotes {target}, but {problem}: \"{quote}\""),
                    )
                    .at(at(ctx, &id))
                    .help(format!(
                        "copy the sentence from the report as it reads now, or drop the quote with `spottor context {id} --ref {target}`"
                    )),
                );
            }
        }
    }
    out
}
