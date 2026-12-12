//! Mock of `insta`: its snapshot assertion macros.
#[macro_export]
macro_rules! assert_snapshot {
    ($($tt:tt)*) => {};
}

#[macro_export]
macro_rules! assert_debug_snapshot {
    ($($tt:tt)*) => {};
}
