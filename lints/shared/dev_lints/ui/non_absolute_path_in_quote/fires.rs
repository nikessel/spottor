//@ aux: proc_macro2
//@ aux: quote
//@ aux: syn
//! Standard-library roots outside the default `allowed_roots = ["::core"]`, and bare prelude
//! names as types, traits, bounds, constructors, patterns and derives.
use quote::{quote, quote_spanned};
use syn::parse_quote;

pub fn generate(name: u8, x: u8) {
    let _ = quote! {
        impl ::std::fmt::Display for #name {} // FIRE
        fn f() -> ::alloc::vec::Vec<u8> { todo!() } // FIRE
        fn g() -> std::string::String { todo!() } // FIRE
        fn h(_: impl core::fmt::Debug) {} // FIRE
        type A = <#name as ::std::ops::Deref>::Target; // FIRE
    };
    let _ = quote! {
        fn f() -> Result<(), ()> { // FIRE
            Ok(()) // FIRE
        }
        fn g(x: Option<u8>) -> u8 { // FIRE
            match x { Some(v) => v, None => 0 } // FIRE
        }
        impl Default for #name { fn default() -> Self { todo!() } } // FIRE
        fn h<T: Clone + Send>(t: T) {} // FIRE
        fn i() { let v = Vec::new(); let s = String::new(); } // FIRE
        struct S(PhantomData<u8>); // FIRE
        fn j() -> Box<dyn Fn()> { todo!() } // FIRE
    };
    let _ = quote! {
        #[derive(Debug)] // FIRE
        struct T;
    };
    let _ = quote! { #( impl From<#x> for #name {} )* }; // FIRE
    let _ = quote_spanned! { x => Err(#x) }; // FIRE
    let _ = parse_quote! { Iterator<Item = u8> }; // FIRE
    let _ = syn::parse_quote_spanned! { x => #x.into_iter().map(Into::into) }; // FIRE
}
