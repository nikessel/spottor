//@ aux: proc_macro2
//@ aux: quote
//@ aux: syn
//! Look-alikes: full paths from `::core`, later segments, fields and methods, `self`/`super`/
//! `crate`/`Self`, other crates' roots, declared names, interpolations, strings, lowercase names,
//! and paths outside any quote macro.
use quote::{quote, quote_spanned};
use syn::parse_quote;

pub fn generate(name: u8, x: u8, krate: u8, Result: u8) {
    let _ = quote! {
        impl ::core::fmt::Debug for #name {}
        fn f() -> ::core::result::Result<(), ()> { ::core::result::Result::Ok(#x) }
        fn g(x: ::core::option::Option<u8>) -> u8 { x.clone().unwrap_or_default() }
    };
    let _ = quote! {
        impl #name {
            fn new() -> Self { Self::new() }
            fn default() -> Self { Self::default() }
            fn ok(&self) -> u8 { self.ok }
        }
        struct S { ok: u8, some: u8 }
        fn h() { let _ = crate::Result::Ok; let _ = self::Vec; let _ = super::Option; }
        fn i() { let _ = ::serde::Serialize; let _ = #krate::Result::Ok(()); }
        fn j(x: u8) { let _ = x.into(); let _ = x.Default; }
        const MSG: &str = "Result Ok Some std::vec::Vec";
    };
    let _ = quote! {
        struct Vec;
        enum Option {}
        trait Iterator {}
        type String = u8;
        fn Some() {}
    };
    let _ = quote! { #Result #(#Result)* };
    let _ = quote! { <#name as ::core::default::Default>::default() };
    let _ = quote! { #x::Option };
    let _ = quote_spanned! { Option::Some(x) => ::core::option::Option::None };
    let _ = parse_quote! { ::core::iter::Iterator<Item = u8> };
    let _: Option<Vec<String>> = Some(std::vec::Vec::new());
}
