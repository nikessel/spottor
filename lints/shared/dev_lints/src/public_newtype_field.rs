//! `public_newtype_field`: a newtype over a string or number whose field is `pub`.
use clippy_utils::diagnostics::span_lint_and_then;
use rustc_hir::{Item, ItemKind, LangItem};
use rustc_lint::{LateContext, LateLintPass};
use rustc_middle::ty::{self, Ty};

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Flags the `pub` field of an exported struct whose only field is a `String`, a `&str`, an
    /// integer or a float, tuple (`pub struct Port(pub u16)`) or named (`pub struct Name { pub
    /// text: String }`). Fields with a restricted visibility (`pub(crate)`) are not flagged.
    ///
    /// ### Why is this bad?
    /// The newtype exists to say that its value is more than any string or number: a checked
    /// name, a port in range, an amount in one unit. A public field lets any code build or change
    /// the value without going through the type, so that guarantee holds nowhere.
    ///
    /// ### When an expect is acceptable
    /// Only where the type names a unit or a role and every value of the inner type is valid for
    /// it (say so in the reason).
    ///
    /// ### Example
    /// ```rust,ignore
    /// pub struct Port(pub u16);
    /// ```
    /// Use instead: a private field, a constructor that checks the value, and a getter.
    pub PUBLIC_NEWTYPE_FIELD,
    Deny,
    "a newtype over a string or number whose field is `pub`"
}

/// `true` for `String`, `&str`, integers and floats.
fn is_plain_value<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>) -> bool {
    match ty.kind() {
        ty::Int(_) | ty::Uint(_) | ty::Float(_) => true,
        ty::Ref(_, inner, _) => inner.is_str(),
        ty::Adt(def, _) => cx.tcx.is_lang_item(def.did(), LangItem::String),
        _ => false,
    }
}

impl<'tcx> LateLintPass<'tcx> for PublicNewtypeField {
    fn check_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx Item<'tcx>) {
        if item.span.from_expansion() {
            return;
        }
        let ItemKind::Struct(_, _, ref data) = item.kind else {
            return;
        };
        let [field] = data.fields() else {
            return;
        };
        if !cx.effective_visibilities.is_exported(item.owner_id.def_id)
            || !cx.tcx.visibility(field.def_id).is_public()
        {
            return;
        }
        let field_ty = cx
            .tcx
            .type_of(field.def_id)
            .instantiate_identity()
            .skip_norm_wip();
        if !is_plain_value(cx, field_ty) {
            return;
        }
        span_lint_and_then(
            cx,
            PUBLIC_NEWTYPE_FIELD,
            field.span,
            "this newtype's only field is `pub`, so any code can build or change it without the type",
            |diag| {
                diag.help("make the field private and add a constructor that checks the value, and a getter");
            },
        );
    }
}
