//! Mock of `quote`: `quote!` and `quote_spanned!` swallow their input; `format_ident!` keeps the
//! real macro's shape (a tt-muncher passing `span = ..` as `Option::Some::<Span>(..)`). Needs
//! `//@ aux: proc_macro2` on an earlier line.
extern crate proc_macro2;

#[macro_export]
macro_rules! quote {
    ($($tt:tt)*) => {
        ()
    };
}

#[macro_export]
macro_rules! quote_spanned {
    ($span:expr => $($tt:tt)*) => {{
        let _ = $span;
    }};
}

#[macro_export]
macro_rules! format_ident {
    ($fmt:expr) => {
        $crate::format_ident_impl!([::core::option::Option::None, $fmt])
    };
    ($fmt:expr, $($rest:tt)*) => {
        $crate::format_ident_impl!([::core::option::Option::None, $fmt] $($rest)*)
    };
}

#[doc(hidden)]
#[macro_export]
macro_rules! format_ident_impl {
    ([$span:expr, $($fmt:tt)*]) => {
        $crate::__private::mk_ident(&::std::format!($($fmt)*), $span)
    };
    ([$old:expr, $($fmt:tt)*] span = $span:expr) => {
        $crate::format_ident_impl!([$old, $($fmt)*] span = $span,)
    };
    ([$old:expr, $($fmt:tt)*] span = $span:expr, $($rest:tt)*) => {
        $crate::format_ident_impl!(
            [::core::option::Option::Some::<$crate::__private::Span>($span), $($fmt)*] $($rest)*
        )
    };
    ([$span:expr, $($fmt:tt)*] $arg:expr) => {
        $crate::format_ident_impl!([$span, $($fmt)*] $arg,)
    };
    ([$span:expr, $($fmt:tt)*] $arg:expr, $($rest:tt)*) => {
        $crate::format_ident_impl!([$span, $($fmt)*, $arg] $($rest)*)
    };
}

#[doc(hidden)]
pub mod __private {
    pub use proc_macro2::Span;

    pub fn mk_ident(id: &str, span: Option<Span>) -> proc_macro2::Ident {
        proc_macro2::Ident::new(id, span.unwrap_or_else(Span::call_site))
    }
}
