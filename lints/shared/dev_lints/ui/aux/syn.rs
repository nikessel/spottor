//! Mock of `syn`: `Error` (defined in a private module and re-exported, as in syn), the `Ident`
//! re-export, and `parse_quote!`/`parse_quote_spanned!` swallowing their input. Needs
//! `//@ aux: proc_macro2` on an earlier line.
extern crate proc_macro2;

pub use proc_macro2::Ident;

mod error {
    use proc_macro2::Span;

    pub struct Error(Span);

    impl Error {
        pub fn new<T: core::fmt::Display>(span: Span, _message: T) -> Self {
            Error(span)
        }

        pub fn new_spanned<T, U: core::fmt::Display>(_tokens: T, _message: U) -> Self {
            Error(Span::call_site())
        }
    }
}

pub use error::Error;

#[macro_export]
macro_rules! parse_quote {
    ($($tt:tt)*) => {
        ()
    };
}

#[macro_export]
macro_rules! parse_quote_spanned {
    ($span:expr => $($tt:tt)*) => {{
        let _ = $span;
    }};
}
