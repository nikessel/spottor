//@ aux: proc_macro2
//@ aux: quote
//@ aux: syn
//! Look-alikes: `unsafe` in a string, a doc string, a raw ident, an interpolation, the span
//! expression of a `_spanned` form, and outside any quote macro.
use quote::{quote, quote_spanned};
use syn::parse_quote;

macro_rules! other {
    ($($tt:tt)*) => {
        ()
    };
}

unsafe fn span() -> u8 {
    0
}

pub fn generate(unsafe_kw: u8, r#unsafe: u8) {
    let _ = quote! { const MSG: &str = "unsafe"; };
    let _ = quote! { #[doc = "never unsafe"] fn f() {} };
    let _ = quote! { let r#unsafe = 1; };
    let _ = quote! { #unsafe_kw fn f() {} };
    let _ = quote! { #(#unsafe_kw)* };
    let _ = quote_spanned! { r#unsafe => fn f() {} };
    // SAFETY: `span` has no preconditions; the span expression is the caller's code.
    let _ = quote_spanned! { unsafe { span() } => fn f() {} };
    let _ = parse_quote! { fn safe() {} };
    let _ = other! { unsafe };
    // SAFETY: not generated code; another lint's business.
    let _ = unsafe { core::mem::zeroed::<u8>() };
}
