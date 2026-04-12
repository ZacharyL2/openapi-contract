#[test]
fn trybuild_tests() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let spec = std::path::Path::new(manifest).join("openapi-spec.json");
    // SAFETY: single-threaded test; env var needed for trybuild subprocess
    unsafe { std::env::set_var("OPENAPI_SPEC_PATH", spec.to_str().unwrap()) };

    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/basic_get.rs");
    t.compile_fail("tests/compile_fail/unknown_path.rs");
    t.compile_fail("tests/compile_fail/wrong_method.rs");
    t.compile_fail("tests/compile_fail/missing_param.rs");
    t.compile_fail("tests/compile_fail/extra_param.rs");
    drop(t);

    // SAFETY: single-threaded test; must unset so missing_spec test fails as expected
    unsafe { std::env::remove_var("OPENAPI_SPEC_PATH") };
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/compile_fail/generate_types_missing_spec.rs");
}
