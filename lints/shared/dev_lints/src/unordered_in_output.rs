//! `unordered_in_output`: a type written out with `Serialize` or `Display` holding a hash container.
use clippy_utils::diagnostics::span_lint_and_then;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_hir::{Attribute, FieldDef, Item, ItemKind, VariantData};
use rustc_lint::{LateContext, LateLintPass};
use rustc_middle::ty::{self, GenericArgKind, Ty};
use rustc_span::{Symbol, sym};

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Flags a field holding a `HashMap` or `HashSet` (directly or inside another type's generic
    /// arguments, as in `Vec<HashSet<_>>` or `Option<HashMap<_, _>>`) in a struct or enum of the
    /// crate that implements `serde::Serialize` (derived or written) or `std::fmt::Display`.
    ///
    /// For `Serialize` alone, a field marked `#[serde(skip)]`, `#[serde(skip_serializing)]`,
    /// `#[serde(serialize_with = ..)]` or `#[serde(with = ..)]` is left alone: it is not written,
    /// or its own function decides the order.
    ///
    /// ### Why is this bad?
    /// A hash container's iteration order changes from run to run, so the same value writes a
    /// different file or message each time: diffs are noisy, snapshots flap, and a checksum of
    /// the output means nothing.
    ///
    /// ### When an expect is acceptable
    /// Only where the `Display` implementation does not print the field or sorts it first (say
    /// which in the reason).
    ///
    /// ### Example
    /// ```rust,ignore
    /// #[derive(Serialize)]
    /// pub struct Report { counts: HashMap<String, u32> }
    /// ```
    /// Use instead: `BTreeMap`/`BTreeSet`, or a map that keeps insertion order.
    pub UNORDERED_IN_OUTPUT,
    Deny,
    "a type written out with `Serialize` or `Display` holds a `HashMap` or `HashSet`"
}

/// The crate and the name of the serde trait that writes a value out.
const SERIALIZE: (&str, &str) = ("serde", "Serialize");

/// The keys of `#[serde(..)]` on a field after which its order is no longer the container's.
const SERDE_FIELD_KEYS: [&str; 4] = ["skip", "skip_serializing", "serialize_with", "with"];

/// The output traits `adt` implements in this crate, by name.
fn output_traits(cx: &LateContext<'_>, adt: LocalDefId) -> Vec<&'static str> {
    let display = cx.tcx.get_diagnostic_item(sym::Display);
    let mut found = Vec::new();
    for (trait_id, impls) in cx.tcx.all_local_trait_impls(()) {
        let name = if Some(*trait_id) == display {
            "Display"
        } else if is_serialize(cx, *trait_id) {
            "Serialize"
        } else {
            continue;
        };
        let implements = impls.iter().any(|imp| {
            let self_ty = cx.tcx.type_of(*imp).instantiate_identity().skip_norm_wip();
            matches!(self_ty.kind(), ty::Adt(def, _) if def.did() == adt.to_def_id())
        });
        if implements && !found.contains(&name) {
            found.push(name);
        }
    }
    found.sort_unstable();
    found
}

fn is_serialize(cx: &LateContext<'_>, trait_id: DefId) -> bool {
    cx.tcx.crate_name(trait_id.krate).as_str() == SERIALIZE.0
        && cx.tcx.item_name(trait_id).as_str() == SERIALIZE.1
}

/// The hash container `ty` holds, if any.
fn hash_container<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>) -> Option<Symbol> {
    ty.walk().find_map(|arg| match arg.kind() {
        GenericArgKind::Type(inner) => match inner.kind() {
            ty::Adt(def, _) => [sym::HashMap, sym::HashSet]
                .into_iter()
                .find(|name| cx.tcx.is_diagnostic_item(*name, def.did())),
            _ => None,
        },
        _ => None,
    })
}

/// `true` when the field carries `#[serde(..)]` with a key that takes it out of the derived order.
fn serde_decides_order(cx: &LateContext<'_>, field: &FieldDef<'_>) -> bool {
    cx.tcx.hir_attrs(field.hir_id).iter().any(|attr| {
        let Attribute::Unparsed(item) = attr else {
            return false;
        };
        if item.path.segments.len() != 1 || item.path.segments[0].as_str() != "serde" {
            return false;
        }
        let Ok(text) = cx.tcx.sess.source_map().span_to_snippet(item.span) else {
            return false;
        };
        text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|word| SERDE_FIELD_KEYS.contains(&word))
    })
}

impl<'tcx> LateLintPass<'tcx> for UnorderedInOutput {
    fn check_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx Item<'tcx>) {
        if item.span.from_expansion() {
            return;
        }
        let variants: Vec<&VariantData<'_>> = match item.kind {
            ItemKind::Struct(_, _, ref data) | ItemKind::Union(_, _, ref data) => vec![data],
            ItemKind::Enum(_, _, ref def) => def.variants.iter().map(|v| &v.data).collect(),
            _ => return,
        };
        let traits = output_traits(cx, item.owner_id.def_id);
        if traits.is_empty() {
            return;
        }
        for field in variants.iter().flat_map(|data| data.fields()) {
            let field_ty = cx
                .tcx
                .type_of(field.def_id)
                .instantiate_identity()
                .skip_norm_wip();
            let Some(container) = hash_container(cx, field_ty) else {
                continue;
            };
            if traits == ["Serialize"] && serde_decides_order(cx, field) {
                continue;
            }
            let message = format!(
                "this type is written out by `{}`, but this field holds a `{container}`, whose order changes from run to run",
                traits.join("` and `")
            );
            span_lint_and_then(cx, UNORDERED_IN_OUTPUT, field.span, message, |diag| {
                diag.help("use `BTreeMap`/`BTreeSet` or a map that keeps insertion order");
            });
        }
    }
}
