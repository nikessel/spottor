//! `bogus_allow_reason`: an `allow`/`expect` whose `reason` is a placeholder.
//!
//! A pre-expansion lint, so `cfg_attr(.., allow(..))` is read whatever its predicate.
use clippy_utils::diagnostics::span_lint_and_then;
use rustc_ast::{Attribute, MetaItem, MetaItemInner};
use rustc_lint::{EarlyContext, EarlyLintPass};
use rustc_span::sym;
use serde::Deserialize;
use std::sync::OnceLock;

/// Reasons that say nothing, compared after trimming, lowercasing and dropping surrounding
/// punctuation.
const PLACEHOLDERS: &[&str] = &[
    "todo",
    "fixme",
    "tbd",
    "n/a",
    "na",
    "none",
    "needed",
    "required",
    "necessary",
    "false positive",
    "allowed",
    "temporary",
    "temp",
    "hack",
    "ok",
    "fine",
    "intentional",
    "on purpose",
    "reason",
    "because",
];

/// Tool prefixes ignored when a reason is compared with a lint name.
const TOOL_PREFIXES: &[&str] = &["clippy::", "rustdoc::"];

/// Punctuation dropped around a reason before comparing it: `"TODO."`, `"todo:"`.
const SURROUNDING_PUNCTUATION: &[char] = &['.', '!', '?', ':', ';', ','];

dylint_linting::declare_pre_expansion_lint! {
    /// ### What it does
    /// Flags the `reason = R` of an `#[allow(..)]` or `#[expect(..)]` (outer or inner, also inside
    /// `cfg_attr(.., ..)` at any depth) when R:
    /// - is empty or whitespace;
    /// - trimmed, lowercased and stripped of surrounding `. ! ? : ; ,`, equals a placeholder:
    ///   `todo`, `fixme`, `tbd`, `n/a`, `na`, `none`, `needed`, `required`, `necessary`,
    ///   `false positive`, `allowed`, `temporary`, `temp`, `hack`, `ok`, `fine`, `intentional`,
    ///   `on purpose`, `reason`, `because`, or one of `extra_placeholders`;
    /// - names one of the attribute's own lints: equal ignoring case, a `clippy::` or `rustdoc::` prefix,
    ///   and `_`, `-` and spaces (`reason = "dead code"` on `allow(dead_code)`).
    ///
    /// A placeholder inside a longer reason is fine (`"the todo list is user data"`). An
    /// `allow` without a reason is not this lint's business.
    ///
    /// Configuration (`dylint.toml`):
    /// ```toml
    /// [bogus_allow_reason]
    /// # More placeholders, added to the list above.
    /// extra_placeholders = ["wip"]
    /// ```
    ///
    /// ### Why is this bad?
    /// The reason is what a reviewer reads to judge the exception; a placeholder passes the
    /// "reason required" rule while saying nothing.
    ///
    /// ### When an expect is acceptable
    /// Never: write the real reason instead.
    ///
    /// ### Example
    /// ```rust,ignore
    /// #[expect(dead_code, reason = "TODO")] // flagged
    /// fn a() {}
    ///
    /// #[expect(dead_code, reason = "called from the build script only")] // fine
    /// fn b() {}
    /// ```
    pub BOGUS_ALLOW_REASON,
    Deny,
    "an `allow`/`expect` reason that is a placeholder"
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Config {
    extra_placeholders: Vec<String>,
}

fn config() -> &'static Config {
    static CONFIG: OnceLock<Config> = OnceLock::new();
    CONFIG.get_or_init(|| dylint_linting::config_or_default::<Config>("bogus_allow_reason"))
}

fn normalize_reason(reason: &str) -> String {
    reason
        .trim()
        .trim_matches(SURROUNDING_PUNCTUATION)
        .trim()
        .to_lowercase()
}

/// A lint name or a reason with its tool prefix and `_`, `-` and spaces removed, lowercased.
fn normalize_name(name: &str) -> String {
    let name = name.trim();
    let name = TOOL_PREFIXES
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .unwrap_or(name);
    name.chars()
        .filter(|c| !matches!(c, '_' | '-' | ' '))
        .flat_map(char::to_lowercase)
        .collect()
}

/// Why `reason` is a placeholder for an attribute naming `lints`, if it is one.
fn bogus(reason: &str, lints: &[String]) -> Option<&'static str> {
    if reason.trim().is_empty() {
        return Some("this reason is empty");
    }
    let normalized = normalize_reason(reason);
    let extra = &config().extra_placeholders;
    if PLACEHOLDERS.contains(&normalized.as_str())
        || extra
            .iter()
            .any(|placeholder| normalize_reason(placeholder) == normalized)
    {
        return Some("this reason is a placeholder");
    }
    let name = normalize_name(&normalized);
    if lints.iter().any(|lint| normalize_name(lint) == name) {
        return Some("this reason only repeats the lint's name");
    }
    None
}

fn check_meta(cx: &EarlyContext<'_>, meta: &MetaItem) {
    let Some(items) = meta.meta_item_list() else {
        return;
    };
    if meta.has_name(sym::cfg_attr) {
        for inner in items.iter().skip(1).filter_map(MetaItemInner::meta_item) {
            check_meta(cx, inner);
        }
        return;
    }
    if !(meta.has_name(sym::allow) || meta.has_name(sym::expect)) {
        return;
    }
    let lints: Vec<String> = items
        .iter()
        .filter_map(MetaItemInner::meta_item)
        .filter(|item| item.is_word())
        .map(|item| {
            item.path
                .segments
                .iter()
                .map(|seg| seg.ident.as_str().to_owned())
                .collect::<Vec<_>>()
                .join("::")
        })
        .collect();
    for item in items.iter().filter_map(MetaItemInner::meta_item) {
        if !item.has_name(sym::reason) {
            continue;
        }
        let Some(reason) = item.value_str() else {
            continue;
        };
        if let Some(message) = bogus(reason.as_str(), &lints) {
            span_lint_and_then(cx, BOGUS_ALLOW_REASON, item.span, message, |diag| {
                diag.help("say why the lint does not apply here");
            });
        }
    }
}

impl EarlyLintPass for BogusAllowReason {
    fn check_attribute(&mut self, cx: &EarlyContext<'_>, attr: &Attribute) {
        if let Some(meta) = attr.meta() {
            check_meta(cx, &meta);
        }
    }
}
