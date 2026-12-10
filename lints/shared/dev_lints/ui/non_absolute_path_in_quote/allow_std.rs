//@ aux: proc_macro2
//@ aux: quote
//! With `allowed_roots = ["::core", "::alloc", "::std"]`: absolute std roots pass, a relative
//! root and a bare prelude name still fire.
use quote::quote;

pub fn generate() {
    let _ = quote! {
        fn f() -> ::std::string::String { ::alloc::string::String::new() }
        fn g() -> std::string::String { todo!() } // FIRE
        fn h() -> String { todo!() } // FIRE
    };
}
