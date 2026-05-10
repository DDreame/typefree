/// Build script for generating C headers with cbindgen.
///
/// The cbindgen dependency is optional — it only runs when the feature
/// is enabled or cbindgen is available.

fn main() {
    // Attempt to generate header with cbindgen if available
    #[cfg(feature = "cbindgen")]
    {
        let crate_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        let config = cbindgen::Config::default();

        if let Ok(bindings) = cbindgen::Builder::new()
            .with_crate(crate_dir)
            .with_config(config)
            .generate()
        {
            bindings.write_to_file("target/voice_input_core_ffi.h");
        }
    }

    println!("cargo:rerun-if-changed=src/lib.rs");
}
