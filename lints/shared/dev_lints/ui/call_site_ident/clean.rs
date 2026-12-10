//@ aux: proc_macro2
//@ aux: quote
//@ aux: syn
//! Look-alikes: mixed-site and token spans, a span in a variable, `format_ident!` without
//! `span = ..`, `Span::call_site()` outside an ident constructor, and a visible name under an
//! expect.
use proc_macro2::{Ident, Span};
use quote::format_ident;

struct Other;

impl Other {
    fn new(_name: &str, _span: Span) -> Self {
        Other
    }
}

pub fn idents(field: &Ident) -> Vec<Ident> {
    let whole = Span::call_site();
    let _ = Other::new("x", Span::call_site());
    let _ = Some(Span::call_site());
    #[expect(call_site_ident, reason = "the builder type is named by the user")]
    let builder = format_ident!("{}Builder", "Foo", span = Span::call_site());
    vec![
        builder,
        Ident::new("__value", Span::mixed_site()),
        Ident::new("__value", field.span()),
        Ident::new("__value", whole),
        format_ident!("__value"),
        format_ident!("__{}", "value"),
        format_ident!("__{}", "value", span = Span::mixed_site()),
        format_ident!("__{}", "value", span = field.span()),
    ]
}
