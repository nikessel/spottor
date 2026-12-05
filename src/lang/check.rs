//! The check pass: every text of every item, of the setup and of the dictionaries, at the
//! strictness its field sets; and the terms each item records against the terms it uses.

use std::path::Path;

use super::lexicon::{Lexicon, Lexicons, Scope, resolve, scope_of};
use super::terms::{recorded_text, stale_terms, used_in};
use super::text::{Finding, Limits, TextKind, analyse};
use super::vocab;
use crate::diag::{Code, Ctx, Diagnostic, Subject};
use crate::model::dictionary::{Dictionary, TermStatus, Vocabulary};
use crate::model::id::ItemId;
use crate::model::kinds::{Core, Enforcer};
use crate::model::point::Act;
use crate::model::setup::{Condition, CoreAnswer, Reason};
use crate::model::{ItemRef, Spec};
use crate::store::layout::{area_path, item_path};

/// One text of an item: its field, how strictly it is read, and the text.
pub type Text<'s> = (&'static str, TextKind, &'s str);

fn core_texts(core: &Core) -> Vec<Text<'_>> {
    let mut out = vec![("title", TextKind::Prose, core.title.as_str())];
    out.extend(
        core.context
            .levels(crate::model::context::ContextLevel::Record)
            .map(|(_, t)| ("context", TextKind::Prose, t)),
    );

    out.extend(
        core.deferrals
            .iter()
            .map(|d| ("deferrals", TextKind::Prose, d.reason.as_str())),
    );
    out.extend(
        core.allow
            .iter()
            .map(|(_, r)| ("allow", TextKind::Prose, r)),
    );
    out
}

/// The texts of options: what each is, gains and costs (its shapes are code, and are not read).
fn option_texts<'s>(options: &'s crate::model::kinds::Options, out: &mut Vec<Text<'s>>) {
    for o in options.values() {
        for t in [&o.summary, &o.gain, &o.cost] {
            if !t.is_empty() {
                out.push(("options", TextKind::Prose, t.as_str()));
            }
        }
    }
}

/// Every text an item holds, with its field and strictness.
pub fn item_texts(item: ItemRef<'_>) -> Vec<Text<'_>> {
    let mut out = core_texts(item.core());
    match item {
        ItemRef::Need(n) => out.push(("statement", TextKind::Need, &n.statement)),
        ItemRef::NonGoal(n) => out.push(("statement", TextKind::Statement, &n.statement)),
        ItemRef::Group(g) => out.push(("description", TextKind::Prose, &g.description)),
        ItemRef::Dimension(d) => {
            out.push(("meaning", TextKind::Ruling, &d.meaning));
            out.extend(
                d.degrees
                    .iter()
                    .map(|x| ("degrees", TextKind::Prose, x.as_str())),
            );
        }
        ItemRef::Report(_) => {}
        ItemRef::Requirement(r) => {
            out.push(("statement", TextKind::Requirement, &r.statement));
            // A shared reason (`@key`) is linted once, where `spec.json` holds its text.
            out.extend(r.enforcers.iter().filter_map(|e| match e {
                Enforcer::Construction => None,
                Enforcer::Analysis { why_not_stronger }
                | Enforcer::Test { why_not_stronger }
                | Enforcer::Inspection { why_not_stronger } => {
                    (!why_not_stronger.starts_with('@')).then_some((
                        "enforcers",
                        TextKind::Prose,
                        why_not_stronger.as_str(),
                    ))
                }
            }));
        }
        ItemRef::Decision(d) => {
            if !d.question.is_empty() {
                out.push(("question", TextKind::Ruling, &d.question));
            }
            option_texts(&d.options, &mut out);
            out.push(("ruling", TextKind::Ruling, &d.ruling));
            out.push(("chosen", TextKind::Ruling, &d.chosen.because));
            out.extend(
                d.rejected
                    .values()
                    .map(|r| ("rejected", TextKind::Ruling, r.as_str())),
            );
            if let Some(b) = &d.on_behalf {
                out.push(("on_behalf", TextKind::Prose, &b.why));
            }
        }
        ItemRef::Question(q) => {
            out.push(("question", TextKind::Ruling, &q.question));
            option_texts(&q.options, &mut out);
            if let Some(crate::model::kinds::Answer::Text(t)) = &q.answer {
                out.push(("answer", TextKind::Prose, t));
            }
        }
        ItemRef::Assumption(a) => {
            out.push(("statement", TextKind::Statement, &a.statement));
            out.push(("signpost", TextKind::Ruling, &a.signpost));
        }
        ItemRef::Spike(s) => out.push(("aim", TextKind::Ruling, &s.aim)),
        // What the owner was asked and said is a record of a conversation: prose.
        ItemRef::CheckIn(c) => match &c.of {
            crate::model::kinds::CheckInOf::Understanding(u) => out.extend([
                ("asked", TextKind::Prose, u.asked.as_str()),
                ("answered", TextKind::Prose, u.answered.as_str()),
                ("outcome", TextKind::Prose, u.outcome.as_str()),
            ]),
            crate::model::kinds::CheckInOf::Release(_) => {}
        },
    }
    out
}

/// The limits of the spec's texts.
pub fn limits(spec: &Spec) -> Limits {
    Limits {
        // A u32 always fits a usize on the targets spottor builds for (32 and 64 bits).
        word_limit: spec.file.settings.word_limit as usize,
    }
}

fn diagnostic(f: Finding, field: &str, subject: Subject, path: &Path) -> Diagnostic {
    let mut d = Diagnostic::new(f.code, subject, format!("{field}: {}", f.message)).at(path);
    d.help = f.help;
    d
}

/// The registered pass: read the vocabulary the configuration names, then check. A vocabulary
/// that does not read holds back only the words it would have known: every other check runs.
pub fn check(spec: &Spec, ctx: &Ctx<'_>) -> Vec<Diagnostic> {
    match vocab::load(ctx.config) {
        Ok(v) => check_with(spec, ctx.spec_dir, v.as_ref()),
        Err(e) => {
            let mut out = vec![
                Diagnostic::new(Code::VocabularyUnreadable, Subject::Spec, e.to_string()).help(
                    "fix the file, or the `[spec] vocabulary` path in spottor.toml; unknown words are not reported until then",
                ),
            ];
            out.extend(
                check_with(spec, ctx.spec_dir, None)
                    .into_iter()
                    .filter(|d| d.code != Code::UnknownWord),
            );
            out
        }
    }
}

/// Check a spec against its language, with the vocabulary given.
pub fn check_with(
    spec: &Spec,
    spec_dir: &Path,
    vocabulary: Option<&Vocabulary>,
) -> Vec<Diagnostic> {
    let lexicons = Lexicons::new(spec, vocabulary);
    let limits = limits(spec);
    let mut out = Vec::new();
    for (id, item) in spec.items() {
        let lexicon = lexicons.of(id.area());
        let path = spec_dir.join(item_path(&id));
        for (field, kind, text) in item_texts(item) {
            for f in analyse(lexicon, limits, text, kind).findings {
                out.push(diagnostic(f, field, Subject::Item(id.clone()), &path));
            }
        }
        out.extend(term_records(spec, lexicon, &id, item, &path));
    }
    out.extend(setup_texts(spec, &lexicons, limits, spec_dir));
    out.extend(dictionary(
        spec,
        &spec.dictionary,
        Scope::Spec,
        lexicons.of(None),
        limits,
        spec_dir,
    ));
    for (code, entry) in &spec.areas {
        out.extend(dictionary(
            spec,
            &entry.dictionary,
            Scope::Area(code),
            lexicons.of(Some(code)),
            limits,
            spec_dir,
        ));
    }
    out
}

/// L013 and L009: a term used and not recorded; a term recorded at a revision it no longer has.
/// Neither is reported on a retired item.
fn term_records(
    spec: &Spec,
    lexicon: &Lexicon<'_>,
    id: &ItemId,
    item: ItemRef<'_>,
    path: &Path,
) -> Vec<Diagnostic> {
    // A retired item is in force no more and takes no review, so no term makes it due.
    if item.core().status.is_retired() {
        return Vec::new();
    }
    let (Some(text), Some(pins)) = (recorded_text(item), item.terms()) else {
        return Vec::new();
    };
    let subject = || Subject::Item(id.clone());
    let mut out: Vec<Diagnostic> = used_in(lexicon, text)
        .into_keys()
        .filter(|name| !pins.contains_key(name))
        .map(|name| {
            Diagnostic::new(
                Code::UnrecordedTerm,
                subject(),
                format!("uses the term `{name}` and does not record its revision"),
            )
            .at(path)
            .help(format!(
                "review {id} to record the revision of each term it uses"
            ))
        })
        .collect();
    for stale in stale_terms(spec, id) {
        let message = match &stale.now {
            Some(now) => format!(
                "the term `{}` has a new definition (revision {now}, recorded {}): the item is due for review",
                stale.name, stale.recorded
            ),
            None => format!(
                "the term `{}` it recorded is defined nowhere it reads any more: the item is due for review",
                stale.name
            ),
        };
        out.push(
            Diagnostic::new(Code::TermRedefined, subject(), message)
                .at(path)
                .help(format!(
                    "read {id} against the new definition, then review it"
                ))
                .about(Act::Review),
        );
    }
    out
}

fn reason_text(r: &Reason) -> Option<&str> {
    match r {
        Reason::Text(t) => Some(t),
        Reason::Shared(_) => None,
    }
}

/// The prose of `spec.json` and of each `area.json`.
fn setup_texts(
    spec: &Spec,
    lexicons: &Lexicons<'_>,
    limits: Limits,
    spec_dir: &Path,
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    let spec_file = spec_dir.join("spec.json");
    let mut texts: Vec<(&str, &str)> = spec
        .file
        .reasons
        .values()
        .map(|r| ("reasons", r.as_str()))
        .collect();
    texts.extend(spec.file.dimensions.values().filter_map(|a| match a {
        CoreAnswer::Excluded(r) => reason_text(r).map(|t| ("dimensions", t)),
        CoreAnswer::Included(_) => None,
    }));
    for (field, text) in texts {
        for f in analyse(lexicons.of(None), limits, text, TextKind::Prose).findings {
            out.push(diagnostic(f, field, Subject::Spec, &spec_file));
        }
    }
    for (code, entry) in &spec.areas {
        let file = spec_dir.join(area_path(code)).join("area.json");
        let a = &entry.area;
        let mut texts = vec![("name", a.name.as_str()), ("purpose", a.purpose.as_str())];
        texts.extend(a.conditions.values().filter_map(|c| match c {
            Condition::Excluded(r) => reason_text(r).map(|t| ("conditions", t)),
            Condition::Applies => None,
        }));
        texts.extend(a.deferrals.iter().map(|d| ("deferrals", d.reason.as_str())));
        for (field, text) in texts {
            for f in analyse(lexicons.of(Some(code)), limits, text, TextKind::Prose).findings {
                out.push(diagnostic(f, field, Subject::Area(code.clone()), &file));
            }
        }
    }
    out
}

/// Each definition, its words read in the dictionary's own scope; each replacement known there.
fn dictionary(
    spec: &Spec,
    dictionary: &Dictionary,
    scope: Scope<'_>,
    lexicon: &Lexicon<'_>,
    limits: Limits,
    spec_dir: &Path,
) -> Vec<Diagnostic> {
    let (subject, file) = match scope {
        Scope::Spec => (Subject::Spec, spec_dir.join("dictionary.json")),
        Scope::Area(code) => (
            Subject::Area(code.clone()),
            spec_dir.join(area_path(code)).join("dictionary.json"),
        ),
    };
    let mut out = Vec::new();
    for (name, term) in dictionary {
        let field = format!("term `{name}`");
        for f in analyse(lexicon, limits, &term.definition, TextKind::Definition).findings {
            out.push(diagnostic(f, &field, subject.clone(), &file));
        }
        if let TermStatus::Deprecated { replacement } = &term.status
            && resolve(spec, scope, replacement).is_none()
        {
            out.push(
                Diagnostic::new(
                    Code::UnknownReplacement,
                    subject.clone(),
                    format!("{field} is deprecated for `{replacement}`, which no dictionary here defines"),
                )
                .at(&file)
                .help(format!("define `{replacement}` first, or name a term that exists")),
            );
        }
    }
    out
}

/// The scope an item is read in, for callers outside this module.
pub fn item_scope(id: &ItemId) -> Scope<'_> {
    scope_of(id.area())
}
