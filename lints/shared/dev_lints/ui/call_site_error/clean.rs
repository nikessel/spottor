//@ aux: proc_macro2
//@ aux: syn
//! Look-alikes: spans from tokens, `new_spanned`, a variable, a mixed-site span, and other
//! types' `new(Span::call_site(), ..)`.
use proc_macro2::{Ident, Span};
use syn::Error;

struct Other;

impl Other {
    fn new(_span: Span, _message: &str) -> Self {
        Other
    }
}

pub fn errors(token: &Ident) -> Vec<Error> {
    let span = token.span();
    let whole = Span::call_site();
    let _ = Other::new(Span::call_site(), "not syn's error");
    vec![
        Error::new(token.span(), "bad"),
        Error::new_spanned(token, "bad"),
        Error::new(span, "bad"),
        Error::new(whole, "bad"),
        Error::new(Span::mixed_site(), "bad"),
    ]
}
