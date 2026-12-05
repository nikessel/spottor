//! `deser_bypasses_constructor`: a derived `Deserialize` that skips the type's checking constructor.
use clippy_utils::diagnostics::span_lint_and_then;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_hir::{Attribute, Item, ItemKind};
use rustc_lint::{LateContext, LateLintPass};
use rustc_middle::ty::{self, AssocKind, Ty};
use rustc_span::{ExpnKind, MacroKind, Span, sym};

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Flags a struct or enum that derives `serde::Deserialize` while it has an inherent
    /// associated function without `self` returning `Result<Self, E>` (`E` not `Infallible`) or
    /// `Option<Self>` (a constructor that can refuse its input), unless the type carries
    /// `#[serde(try_from = "..")]` or `#[serde(from = "..")]`.
    ///
    /// A hand-written `Deserialize` impl is not flagged, nor are methods taking `self`, nor
    /// constructors returning `Self` (they refuse nothing).
    ///
    /// ### Why is this bad?
    /// The constructor is where the type's rules are checked; the derive fills the fields straight
    /// from the input, so any file or message can hold a value the constructor would refuse.
    ///
    /// ### When an expect is acceptable
    /// Only where the constructor checks nothing that the field types do not already guarantee
    /// (say what it does refuse, and why the input cannot hold it, in the reason).
    ///
    /// ### Example
    /// ```rust,ignore
    /// #[derive(Deserialize)]
    /// pub struct Port(u16);
    /// impl Port { pub fn new(n: u16) -> Result<Self, PortError> { .. } }
    /// ```
    /// Use instead: `#[serde(try_from = "u16")]` with `impl TryFrom<u16> for Port` calling `new`.
    pub DESER_BYPASSES_CONSTRUCTOR,
    Deny,
    "a derived `Deserialize` skips the type's checking constructor"
}

/// The crate and the name of serde's `Deserialize` trait.
const DESERIALIZE: (&str, &str) = ("serde", "Deserialize");

/// The keys of a container's `#[serde(..)]` that route deserializing through a conversion.
const SERDE_CONTAINER_KEYS: [&str; 2] = ["try_from", "from"];

fn is_deserialize(cx: &LateContext<'_>, trait_id: DefId) -> bool {
    cx.tcx.crate_name(trait_id.krate).as_str() == DESERIALIZE.0
        && cx.tcx.item_name(trait_id).as_str() == DESERIALIZE.1
}

/// `true` when `adt` has a `Deserialize` impl in this crate that a derive wrote.
fn derives_deserialize(cx: &LateContext<'_>, adt: LocalDefId) -> bool {
    cx.tcx
        .all_local_trait_impls(())
        .iter()
        .any(|(trait_id, impls)| {
            is_deserialize(cx, *trait_id)
                && impls.iter().any(|imp| {
                    let self_ty = cx.tcx.type_of(*imp).instantiate_identity().skip_norm_wip();
                    matches!(self_ty.kind(), ty::Adt(def, _) if def.did() == adt.to_def_id())
                        && matches!(
                            cx.tcx.def_span(*imp).ctxt().outer_expn_data().kind,
                            ExpnKind::Macro(MacroKind::Derive, _)
                        )
                })
        })
}

/// `true` when the item carries `#[serde(try_from = ..)]` or `#[serde(from = ..)]`.
fn deserializes_through_conversion(cx: &LateContext<'_>, item: &Item<'_>) -> bool {
    cx.tcx.hir_attrs(item.hir_id()).iter().any(|attr| {
        let Attribute::Unparsed(attr) = attr else {
            return false;
        };
        if attr.path.segments.len() != 1 || attr.path.segments[0].as_str() != "serde" {
            return false;
        }
        let Ok(text) = cx.tcx.sess.source_map().span_to_snippet(attr.span) else {
            return false;
        };
        text.split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .any(|word| SERDE_CONTAINER_KEYS.contains(&word))
    })
}

/// `true` when `ty` is an error type no value has (`!`, `Infallible`).
fn is_uninhabited_error<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>) -> bool {
    match ty.kind() {
        ty::Never => true,
        ty::Adt(def, _) => {
            cx.tcx.crate_name(def.did().krate).as_str() == "core"
                && cx.tcx.item_name(def.did()).as_str() == "Infallible"
        }
        _ => false,
    }
}

/// `true` when `ty` is `Result<Self, E>` (`E` not `Infallible`) or `Option<Self>` for `adt`.
fn may_refuse<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>, adt: DefId) -> bool {
    let ty::Adt(outer, args) = ty.kind() else {
        return false;
    };
    let wraps = if cx.tcx.is_diagnostic_item(sym::Result, outer.did()) {
        !is_uninhabited_error(cx, args.type_at(1))
    } else {
        cx.tcx.is_diagnostic_item(sym::Option, outer.did())
    };
    wraps && matches!(args.type_at(0).kind(), ty::Adt(inner, _) if inner.did() == adt)
}

/// The span of an inherent associated function of `adt` without `self` that may refuse its input.
fn checking_constructor(cx: &LateContext<'_>, adt: DefId) -> Option<Span> {
    cx.tcx.inherent_impls(adt).iter().find_map(|imp| {
        cx.tcx
            .associated_items(*imp)
            .in_definition_order()
            .filter(|assoc| {
                matches!(
                    assoc.kind,
                    AssocKind::Fn {
                        has_self: false,
                        ..
                    }
                )
            })
            .find(|assoc| {
                let output = cx
                    .tcx
                    .fn_sig(assoc.def_id)
                    .instantiate_identity()
                    .skip_binder()
                    .output();
                may_refuse(cx, output, adt)
            })
            .map(|assoc| cx.tcx.def_span(assoc.def_id))
    })
}

impl<'tcx> LateLintPass<'tcx> for DeserBypassesConstructor {
    fn check_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx Item<'tcx>) {
        if item.span.from_expansion()
            || !matches!(item.kind, ItemKind::Struct(..) | ItemKind::Enum(..))
        {
            return;
        }
        let adt = item.owner_id.def_id;
        if !derives_deserialize(cx, adt) || deserializes_through_conversion(cx, item) {
            return;
        }
        let Some(constructor) = checking_constructor(cx, adt.to_def_id()) else {
            return;
        };
        let Some(ident) = item.kind.ident() else {
            return;
        };
        span_lint_and_then(
            cx,
            DESER_BYPASSES_CONSTRUCTOR,
            ident.span,
            "this type derives `Deserialize`, which fills its fields without the constructor that can refuse them",
            |diag| {
                diag.span_note(constructor, "the constructor that checks its input");
                diag.help("add `#[serde(try_from = \"..\")]` and a `TryFrom` impl that calls the constructor");
            },
        );
    }
}
