//@ proc-macro
//! Mock of `rstest`: `#[rstest]`. It drops the function (with its `#[case]` attributes); the
//! lints read it before expansion.
use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn rstest(_args: TokenStream, _item: TokenStream) -> TokenStream {
    TokenStream::new()
}
