//! Keep the deployment bundle in sync with the runtime loader.

#[test]
fn bundled_mi_libraries_match_the_loader() {
    let sdk = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../3rdparty/mi/arm/lib");
    let actual: std::collections::BTreeSet<_> = std::fs::read_dir(sdk)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    let bindings = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/mi");
    let expected = std::fs::read_dir(bindings)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter_map(|name| {
            let module = name.strip_suffix(".rs")?;
            (module != "mod").then(|| format!("lib{module}.so"))
        })
        .collect();
    assert_eq!(actual, expected);
}
