fn set_spec_env() {
    let manifest = env!("CARGO_MANIFEST_DIR");
    let spec = std::path::Path::new(manifest).join("openapi-spec.json");
    std::env::set_var("OPENAPI_SPEC_PATH", spec.to_str().unwrap());
}

#[test]
fn compile_pass() {
    set_spec_env();
    let t = trybuild::TestCases::new();
    t.pass("tests/compile_pass/basic_get.rs");
}

#[test]
fn compile_fail() {
    {
        set_spec_env();
        let t = trybuild::TestCases::new();
        t.compile_fail("tests/compile_fail/unknown_path.rs");
        t.compile_fail("tests/compile_fail/wrong_method.rs");
        t.compile_fail("tests/compile_fail/missing_param.rs");
        t.compile_fail("tests/compile_fail/extra_param.rs");
    }

    std::env::remove_var("OPENAPI_SPEC_PATH");
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/compile_fail/generate_types_missing_spec.rs");
}
