//@ aux: proc_macro2
//@ aux: quote
//@ aux: syn
//! Idents built with an explicit call-site span, through `Ident::new` (any way it is named) and
//! `format_ident!` (`span = ..` first, last, or alone).
extern crate proc_macro;

use proc_macro2::{Ident, Span};
use quote::format_ident;

pub fn idents(field: &Ident) -> Vec<Ident> {
    vec![
        Ident::new("__value", Span::call_site()), // FIRE
        proc_macro2::Ident::new("__value", proc_macro2::Span::call_site()), // FIRE
        syn::Ident::new("__value", Span::call_site()), // FIRE
        format_ident!("__{}", "value", span = Span::call_site()), // FIRE
        quote::format_ident!("__value", span = Span::call_site()), // FIRE
        format_ident!(
            "__{}_{}",
            "a",
            span = Span::call_site(), // FIRE
            "b",
        ),
        format_ident!("{}_inner", "f", span = proc_macro2::Span::call_site()), // FIRE
    ]
    .into_iter()
    .chain(Some(field.clone()))
    .collect()
}

pub fn proc_macro_ident() -> proc_macro::Ident {
    proc_macro::Ident::new("__value", proc_macro::Span::call_site()) // FIRE
}
