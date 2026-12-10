//@ aux: proc_macro2
//@ aux: quote
//@ aux: syn
//! A plain build: test code is still there before `cfg` stripping, and its quotes build sample
//! input, so bare names pass. The library code beside it is checked.
use quote::quote;
use syn::parse_quote;

pub fn generate() {
    let _ = quote! { impl Default for S {} }; // FIRE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_input() {
        let _ = parse_quote!(Result<_, _>);
        let _ = parse_quote!(Option<_>);
    }
}

#[cfg(all(test, feature = "x"))]
fn helper() {
    let _ = quote! { Vec::new() };
}

#[test]
fn bare_test() {
    let _ = parse_quote!(Vec<u8>);
}

pub fn after() {
    let _ = quote! { Some(1) }; // FIRE
}
