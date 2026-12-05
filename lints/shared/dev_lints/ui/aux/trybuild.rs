//! Mock of `trybuild`: `TestCases` and its two checks.
pub struct TestCases;

impl TestCases {
    pub fn new() -> Self {
        TestCases
    }

    pub fn compile_fail(&self, _path: &str) {}

    pub fn pass(&self, _path: &str) {}
}
