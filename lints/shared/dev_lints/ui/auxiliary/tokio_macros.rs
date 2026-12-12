//@ proc-macro
//! Mock of `tokio-macros`: `#[tokio::test]`. It drops the function; the lints read it before
//! expansion.
use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn test(_args: TokenStream, _item: TokenStream) -> TokenStream {
    TokenStream::new()
}
