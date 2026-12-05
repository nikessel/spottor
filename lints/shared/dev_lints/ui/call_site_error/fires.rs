//@ aux: proc_macro2
//@ aux: syn
//! `syn::Error::new` with a call-site span, however the constructor and the span are named.
extern crate proc_macro;

use proc_macro2::Span;
use syn::Error;

pub fn errors() -> Vec<Error> {
    vec![
        syn::Error::new(Span::call_site(), "expected a named field"), // FIRE
        Error::new(proc_macro2::Span::call_site(), "bad"), // FIRE
        Error::new(
            Span::call_site(), // FIRE
            format_args!("bad {}", 1),
        ),
    ]
}

pub fn converted() -> Vec<Error> {
    vec![
        Error::new(proc_macro::Span::call_site().into(), "bad"), // FIRE
        Error::new(Span::from(proc_macro::Span::call_site()), "bad"), // FIRE
    ]
}
