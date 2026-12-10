//! `lossy_as_conversion`: clippy's `as_conversions` narrowed to casts that can lose information.
//!
//! Upstream: rust-clippy `clippy_lints/src/as_conversions.rs` (MIT OR Apache-2.0), as vendored at
//! rust-lang/rust `77cf889bc178ddb44d6a1c78e5a820b5abb31d8d` `src/tools/clippy`, by way of
//! lumi-docs' open-source lints (see NOTICE).
//!
//! Exempt, because they cannot lose information: pure coercions, `dyn` targets, same-signedness
//! widening on every supported pointer width, and fieldless `#[repr(int)]` enums to a wide-enough
//! integer.
use clippy_utils::diagnostics::span_lint_and_then;
use clippy_utils::is_from_proc_macro;
use clippy_utils::ty::ty_from_hir_ty;
use rustc_abi::IntegerType;
use rustc_hir::{self as hir, Expr, ExprKind};
use rustc_lint::{LateContext, LateLintPass, LintContext};
use rustc_middle::ty::{self, IntTy, TyKind, UintTy};
use rustc_span::sym;

dylint_linting::declare_late_lint! {
    /// ### What it does
    /// Flags an `as` cast that can lose information: narrowing, sign changes, float/int casts.
    ///
    /// ### Why is this bad?
    /// `as` truncates and saturates silently; `From`/`TryFrom` make the loss explicit.
    pub LOSSY_AS_CONVERSION,
    Deny,
    "an `as` conversion that can silently lose information"
}

fn target_contains_dyn<'tcx>(cx: &LateContext<'tcx>, expr: &Expr<'tcx>) -> bool {
    let hir::ExprKind::Cast(_, target_hir_ty) = &expr.kind else {
        return false;
    };
    let target_ty = ty_from_hir_ty(cx, target_hir_ty);
    ty_contains_dyn(cx, target_ty)
}

fn ty_contains_dyn<'tcx>(cx: &LateContext<'tcx>, ty: rustc_middle::ty::Ty<'tcx>) -> bool {
    match ty.kind() {
        TyKind::Dynamic(..) => true,
        TyKind::Ref(_, inner, _) => ty_contains_dyn(cx, *inner),
        TyKind::RawPtr(inner, _) => ty_contains_dyn(cx, *inner),
        TyKind::Adt(adt, args) => {
            let did = adt.did();
            let is_smart_ptr = cx.tcx.is_diagnostic_item(sym::Arc, did)
                || cx.tcx.is_diagnostic_item(sym::Rc, did)
                || cx.tcx.lang_items().owned_box() == Some(did);
            is_smart_ptr && args.types().next().is_some_and(|t| ty_contains_dyn(cx, t))
        }
        _ => false,
    }
}

/// Returns `true` when the `as` cast in `expr` is a pure coercion — unsizing
/// (`b"" as &[u8]`, `&[T;N] as &[T]`), reborrows, and fn-item-to-fn-pointer
/// reification. These carry no risk. Note: rustc records coercion casts by the
/// HirId of the *inner* (source) expression, not the cast expression itself.
fn is_coercion_cast(cx: &LateContext<'_>, expr: &Expr<'_>) -> bool {
    if let ExprKind::Cast(inner, _) = expr.kind {
        cx.typeck_results().is_coercion_cast(inner.hir_id)
    } else {
        false
    }
}

/// Returns `true` when `src_ty` is a fieldless `#[repr(intN)]` enum and
/// `tgt_ty` is an integer of the same signedness whose minimum bit width (over
/// all supported platforms) is at least the maximum bit width of the repr.
/// Casting such an enum to its repr integer (or wider) is always lossless.
fn is_safe_repr_enum_to_int<'tcx>(src_ty: ty::Ty<'tcx>, tgt_ty: ty::Ty<'tcx>) -> bool {
    let TyKind::Adt(adt, _) = src_ty.kind() else {
        return false;
    };
    if !adt.is_enum() {
        return false;
    }
    if !adt.variants().iter().all(|v| v.fields.is_empty()) {
        return false;
    }
    let Some(int_repr) = adt.repr().int else {
        return false;
    };

    // Maximum bit width of the repr over all supported platforms (32-bit and 64-bit).
    let repr_max_bits: u64 = match int_repr {
        IntegerType::Fixed(int, _) => int.size().bits(),
        // #[repr(usize)] / #[repr(isize)]: at most 64 bits on supported platforms.
        IntegerType::Pointer(_) => 64,
    };

    // Target must be int/uint; check signedness first.
    let tgt_signed = matches!(tgt_ty.kind(), TyKind::Int(_));
    let is_tgt_int = tgt_signed || matches!(tgt_ty.kind(), TyKind::Uint(_));
    if !is_tgt_int || int_repr.is_signed() != tgt_signed {
        return false;
    }

    // Minimum bit width of the target over all supported platforms.
    let tgt_min_bits: u64 = match tgt_ty.kind() {
        // isize/usize: at least 32 bits on supported platforms.
        TyKind::Int(IntTy::Isize) | TyKind::Uint(UintTy::Usize) => 32,
        TyKind::Int(i) => i.bit_width().unwrap_or(0),
        TyKind::Uint(u) => u.bit_width().unwrap_or(0),
        _ => return false,
    };

    repr_max_bits <= tgt_min_bits
}

/// Returns `true` when `as` casts `src_ty → tgt_ty` are guaranteed lossless
/// because `tgt_ty` is strictly wider than `src_ty` on every supported platform.
///
/// Supported platforms: `target_pointer_width ∈ {32, 64}`, so
/// `usize`/`isize` are treated as having a range of `[32, 64]` bits.
/// Same-signedness widening only; no float targets.
fn is_safe_numeric_widening(src_ty: ty::Ty<'_>, tgt_ty: ty::Ty<'_>) -> bool {
    // (min_bits, max_bits) across supported platforms.
    fn int_bounds(ty: ty::Ty<'_>) -> Option<(u64, u64)> {
        match ty.kind() {
            TyKind::Int(IntTy::I8) | TyKind::Uint(UintTy::U8) => Some((8, 8)),
            TyKind::Int(IntTy::I16) | TyKind::Uint(UintTy::U16) => Some((16, 16)),
            TyKind::Int(IntTy::I32) | TyKind::Uint(UintTy::U32) => Some((32, 32)),
            TyKind::Int(IntTy::I64) | TyKind::Uint(UintTy::U64) => Some((64, 64)),
            TyKind::Int(IntTy::I128) | TyKind::Uint(UintTy::U128) => Some((128, 128)),
            TyKind::Int(IntTy::Isize) | TyKind::Uint(UintTy::Usize) => Some((32, 64)),
            _ => None,
        }
    }

    let Some((_, src_max)) = int_bounds(src_ty) else {
        return false;
    };
    let Some((tgt_min, _)) = int_bounds(tgt_ty) else {
        return false;
    };

    // Same signedness only (cross-signedness casts can change value representation).
    let src_signed = matches!(src_ty.kind(), TyKind::Int(_));
    let tgt_signed = matches!(tgt_ty.kind(), TyKind::Int(_));
    if src_signed != tgt_signed {
        return false;
    }

    // Safe iff on every supported platform the source fits in the target.
    src_max <= tgt_min
}

impl<'tcx> LateLintPass<'tcx> for LossyAsConversion {
    fn check_expr(&mut self, cx: &LateContext<'tcx>, expr: &'tcx Expr<'_>) {
        let ExprKind::Cast(inner, _) = expr.kind else {
            return;
        };
        if expr.span.in_external_macro(cx.sess().source_map())
            || is_from_proc_macro(cx, expr)
            || target_contains_dyn(cx, expr)
        {
            return;
        }
        let src_ty = cx.typeck_results().expr_ty(inner);
        let tgt_ty = cx.typeck_results().expr_ty(expr);
        if is_coercion_cast(cx, expr)
            || is_safe_repr_enum_to_int(src_ty, tgt_ty)
            || is_safe_numeric_widening(src_ty, tgt_ty)
        {
            return;
        }
        span_lint_and_then(
            cx,
            LOSSY_AS_CONVERSION,
            expr.span,
            "using a potentially lossy silent `as` conversion",
            |diag| {
                diag.help("use `From`/`TryFrom` so the loss is handled");
            },
        );
    }
}
