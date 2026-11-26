fn main() {
    let crate_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();

    println!("cargo:rerun-if-changed=src");
    println!("cargo:rerun-if-changed=../engine/src");

    if std::env::var_os("CARGO_CFG_NYASYNTH_AU").is_none() {
        println!("cargo:warning=nyasynth_ffi built empty: RUSTFLAGS does not include --cfg nyasynth_au");
        return;
    }

    let config = cbindgen::Config {
        language: cbindgen::Language::C,
        cpp_compat: true,
        sys_includes: vec!["AudioToolbox/AudioToolbox.h".to_string()],
        parse: cbindgen::ParseConfig {
            parse_deps: true,
            include: Some(vec!["nyasynth_engine".to_string()]),
            extra_bindings: vec!["nyasynth_engine".to_string()],
            ..Default::default()
        },
        export: cbindgen::ExportConfig {
            include: vec!["ParamId".to_string()],
            exclude: vec![
                "Seconds".to_string(),
                "AURenderEvent".to_string(),
                "AURenderEventHeader".to_string(),
                "AUParameterEvent".to_string(),
                "AUMIDIEvent".to_string(),
            ],
            ..Default::default()
        },
        ..Default::default()
    };

    cbindgen::Builder::new()
        .with_crate(&crate_dir)
        .with_config(config)
        .generate()
        .expect("failed to generate nyasynth.h")
        .write_to_file(format!("{crate_dir}/include/nyasynth.h"));
}
