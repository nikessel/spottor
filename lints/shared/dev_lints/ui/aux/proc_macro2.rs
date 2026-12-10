//! Mock of `proc_macro2`: the `Span` and `Ident` paths the lints match.
#[derive(Clone, Copy)]
pub struct Span(());

impl Span {
    pub fn call_site() -> Span {
        Span(())
    }

    pub fn mixed_site() -> Span {
        Span(())
    }
}

#[derive(Clone)]
pub struct Ident(Span);

impl Ident {
    pub fn new(_string: &str, span: Span) -> Ident {
        Ident(span)
    }

    pub fn span(&self) -> Span {
        self.0
    }
}

extern crate proc_macro;

impl From<proc_macro::Span> for Span {
    fn from(_span: proc_macro::Span) -> Span {
        Span(())
    }
}
