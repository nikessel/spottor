//@ proc-macro
//! Mock of `test-case`: `#[test_case(..)]`. It drops the function; the lints read it before
//! expansion.
use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn test_case(_args: TokenStream, _item: TokenStream) -> TokenStream {
    TokenStream::new()
}
