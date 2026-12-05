//@ rustc-flags: --test
//@ aux: proc_macro2
//@ aux: quote
//@ aux: syn
//! A test build: quotes there build sample input or expected output, so bare names pass.
use quote::quote;
use syn::parse_quote;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_input() {
        let _ = parse_quote!(Vec<u8>);
        let _ = parse_quote!(Option<T>);
        let _ = quote! { impl Default for S { fn default() -> Self { Self(Vec::new()) } } };
        let _ = quote! { ::std::vec::Vec::new() };
    }
}
