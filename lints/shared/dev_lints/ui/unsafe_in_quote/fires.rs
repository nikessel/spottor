//@ aux: proc_macro2
//@ aux: quote
//@ aux: syn
//! Literal `unsafe` in every quote-family macro, at any depth of the generated code.
use quote::{quote, quote_spanned};
use syn::parse_quote;

pub fn generate(x: u8) {
    let _ = quote! { unsafe { ::core::mem::transmute(#x) } }; // FIRE
    let _ = quote::quote! {
        unsafe impl ::core::marker::Send for #x {} // FIRE
    };
    let _ = quote_spanned! { x =>
        fn f() { #( unsafe { #x } )* } // FIRE
    };
    let _ = parse_quote! { pub unsafe fn f() {} }; // FIRE
    let _ = syn::parse_quote_spanned! { x => unsafe extern "C" fn f() {} }; // FIRE
}
