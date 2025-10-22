use std::{env, path::PathBuf};

fn main() {
    // Locate physics source; default to ../physics relative to workspace
    let workspace_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap())
        .parent()
        .unwrap()
        .to_path_buf();
    let default_physics = workspace_dir.parent().unwrap().join("physics");
    let physics_dir = env::var("APE_PHYSICS_DIR").map(PathBuf::from).unwrap_or(default_physics);

    // Build with CMake
    let mut cfg = cmake::Config::new(&physics_dir);
    cfg.define("APE_BUILD_TESTS", "OFF")
        .define("APE_BUILD_SHARED", "ON")
        .define("APE_C_ABI_SHARED", "ON")
        .define("APE_ENABLE_WARNINGS", "ON")
        .profile("Release");
    let dst = cfg.build();

    // Link ape_c and headers
    let out_lib = dst.join("lib");
    println!("cargo:rustc-link-search=native={}", out_lib.display());
    println!("cargo:rustc-link-lib=dylib=ape_c");

    // Generate bindings
    let header = physics_dir.join("include").join("ape").join("ape_c.h");
    let bindings = bindgen::Builder::default()
        .header(header.to_string_lossy())
        .allowlist_function("ape_.*")
        .allowlist_type("ape_.*")
        .clang_arg(format!("-I{}", physics_dir.join("include").display()))
        .generate()
        .expect("bindgen");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap()).join("bindings.rs");
    bindings
        .write_to_file(&out_path)
        .expect("write bindings");
    println!("cargo:rerun-if-changed={}", header.display());
}
