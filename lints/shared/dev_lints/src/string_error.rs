//! `string_error`: an error that is only a `String`.
use std::sync::OnceLock;

use clippy_utils::diagnostics::span_lint_and_then;
use clippy_utils::ty::implements_trait;
use rustc_hir::def_id::{LOCAL_CRATE, LocalDefId};
use rustc_hir::{
    FnDecl, FnRetTy, ImplItem, ImplItemKind, Item, ItemKind, LangItem, Node, TraitItem,
    TraitItemKind,
};
use rustc_lint::{LateContext, LateLintPass};
use rustc_middle::ty::print::with_no_trimmed_paths;
use rustc_middle::ty::{self, Ty};
use rustc_span::{Symbol, sym};
use serde::Deserialize;

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Flags two shapes of an error that is only text:
    /// - a function or method whose signature returns `Result<_, String>` (an alias included);
    ///   trait-impl methods are left to the trait's own declaration, and closures are not checked;
    /// - a variant of an exported enum that implements `std::error::Error`, where the variant's
    ///   only field is a `String` (`Parse(String)`, `Parse { message: String }`).
    ///
    /// Configuration, in `dylint.toml`:
    /// ```toml
    /// [string_error]
    /// # Functions whose `String` error a library outside the repo demands, by path from the
    /// # crate name (`my_crate::module::function`, `my_crate::Type::method`), e.g. a value parser
    /// # handed to a CLI library. Default empty.
    /// exempt_fns = ["my_crate::cli::parse_port"]
    /// ```
    ///
    /// ### Why is this bad?
    /// A caller can only print a `String`: it cannot match on what went wrong, recover from one
    /// case and not another, or keep the source error. The text also tends to drift from case to
    /// case, so a test can only compare messages.
    ///
    /// ### When an expect is acceptable
    /// Only where a library outside the repo dictates the `String` error type and the function
    /// cannot be named in `exempt_fns` (say which library in the reason).
    ///
    /// ### Example
    /// ```rust,ignore
    /// pub fn parse_port(text: &str) -> Result<u16, String> { .. }
    /// ```
    /// Use instead: an error enum with one variant per case, its payload the values the case needs.
    pub STRING_ERROR,
    Deny,
    "an error that is only a `String`"
}

#[derive(Default, Deserialize)]
#[serde(default)]
struct Config {
    exempt_fns: Vec<String>,
}

fn config() -> &'static Config {
    static CONFIG: OnceLock<Config> = OnceLock::new();
    CONFIG.get_or_init(|| dylint_linting::config_or_default::<Config>("string_error"))
}

fn is_string<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>) -> bool {
    matches!(ty.kind(), ty::Adt(adt, _) if cx.tcx.is_lang_item(adt.did(), LangItem::String))
}

/// The error type of `ty` when it is a `Result`.
fn result_error<'tcx>(cx: &LateContext<'tcx>, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
    match ty.kind() {
        ty::Adt(adt, args) if cx.tcx.is_diagnostic_item(sym::Result, adt.did()) => {
            Some(args.type_at(1))
        }
        _ => None,
    }
}

fn check_signature(cx: &LateContext<'_>, def_id: LocalDefId, decl: &FnDecl<'_>) {
    let FnRetTy::Return(hir_ty) = decl.output else {
        return;
    };
    if hir_ty.span.from_expansion() {
        return;
    }
    let output = cx
        .tcx
        .fn_sig(def_id)
        .instantiate_identity()
        .skip_binder()
        .output();
    if !result_error(cx, output).is_some_and(|err| is_string(cx, err)) {
        return;
    }
    let path = format!(
        "{}::{}",
        cx.tcx.crate_name(LOCAL_CRATE),
        with_no_trimmed_paths!(cx.tcx.def_path_str(def_id.to_def_id()))
    );
    if config().exempt_fns.contains(&path) {
        return;
    }
    span_lint_and_then(
        cx,
        STRING_ERROR,
        hir_ty.span,
        "this function's error is only a `String`",
        |diag| {
            diag.help("return an error type a caller can match on; if a library dictates the `String`, add the function to `exempt_fns`");
        },
    );
}

fn is_trait_impl_method(cx: &LateContext<'_>, item: &ImplItem<'_>) -> bool {
    let parent = cx.tcx.hir_get_parent_item(item.hir_id());
    matches!(
        cx.tcx.hir_node_by_def_id(parent.def_id),
        Node::Item(Item { kind: ItemKind::Impl(imp), .. }) if imp.of_trait.is_some()
    )
}

impl<'tcx> LateLintPass<'tcx> for StringError {
    fn check_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx Item<'tcx>) {
        if item.span.from_expansion() {
            return;
        }
        match item.kind {
            ItemKind::Fn { sig, .. } => check_signature(cx, item.owner_id.def_id, sig.decl),
            ItemKind::Enum(_, _, ref def) => {
                let def_id = item.owner_id.def_id;
                if !cx.effective_visibilities.is_exported(def_id) {
                    return;
                }
                let Some(error_trait) = cx.tcx.get_diagnostic_item(Symbol::intern("Error")) else {
                    return;
                };
                let ty = cx
                    .tcx
                    .type_of(def_id)
                    .instantiate_identity()
                    .skip_norm_wip();
                if !implements_trait(cx, ty, error_trait, &[]) {
                    return;
                }
                for variant in def.variants {
                    let [field] = variant.data.fields() else {
                        continue;
                    };
                    if is_string(
                        cx,
                        cx.tcx
                            .type_of(field.def_id)
                            .instantiate_identity()
                            .skip_norm_wip(),
                    ) {
                        span_lint_and_then(
                            cx,
                            STRING_ERROR,
                            variant.span,
                            "this error variant's only payload is a `String`",
                            |diag| {
                                diag.help("carry the values the case needs (or the source error) so a caller can act on them");
                            },
                        );
                    }
                }
            }
            _ => {}
        }
    }

    fn check_impl_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx ImplItem<'tcx>) {
        if let ImplItemKind::Fn(sig, _) = item.kind
            && !item.span.from_expansion()
            && !is_trait_impl_method(cx, item)
        {
            check_signature(cx, item.owner_id.def_id, sig.decl);
        }
    }

    fn check_trait_item(&mut self, cx: &LateContext<'tcx>, item: &'tcx TraitItem<'tcx>) {
        if let TraitItemKind::Fn(sig, _) = item.kind
            && !item.span.from_expansion()
        {
            check_signature(cx, item.owner_id.def_id, sig.decl);
        }
    }
}
