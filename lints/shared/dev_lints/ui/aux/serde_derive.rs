//@ proc-macro
//! Mock of `serde_derive`: `#[derive(Serialize, Deserialize)]` on a non-generic type emits an
//! empty impl of the mock trait and accepts `#[serde(..)]` helper attributes.
use proc_macro::{TokenStream, TokenTree};

/// The name of the struct, enum or union `item` declares.
fn type_name(item: TokenStream) -> String {
    let mut tokens = item.into_iter();
    while let Some(token) = tokens.next() {
        if let TokenTree::Ident(ident) = &token
            && matches!(ident.to_string().as_str(), "struct" | "enum" | "union")
            && let Some(TokenTree::Ident(name)) = tokens.next()
        {
            return name.to_string();
        }
    }
    panic!("no type declared")
}

#[proc_macro_derive(Serialize, attributes(serde))]
pub fn serialize(item: TokenStream) -> TokenStream {
    format!("impl ::serde::Serialize for {} {{}}", type_name(item))
        .parse()
        .unwrap()
}

#[proc_macro_derive(Deserialize, attributes(serde))]
pub fn deserialize(item: TokenStream) -> TokenStream {
    format!(
        "impl<'de> ::serde::Deserialize<'de> for {} {{}}",
        type_name(item)
    )
    .parse()
    .unwrap()
}
