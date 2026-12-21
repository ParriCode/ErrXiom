//! Check the derive's diagnostics and the location of each invalid input.
#[test]
fn rejects_invalid_definitions() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
