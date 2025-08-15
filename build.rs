use std::env;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=homa-sys/wrapper.h");
    println!("cargo:rerun-if-changed=homa-sys/wrapper.cpp");

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());

    // Check if wrapper files exist
    if !PathBuf::from("homa-sys/wrapper.h").exists() {
        panic!("Wrapper files not found. Please run 'make wrappers' first.");
    }

    // For this demonstration, we'll create a minimal stub implementation
    // that doesn't require the full Homa C++ library
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++11")
        .file("homa-sys/wrapper.cpp")
        .include("homa-sys")
        .flag("-fPIC");

    // Add debug flags in debug mode
    if env::var("PROFILE").unwrap() == "debug" {
        build.flag("-g").flag("-O0");
    } else {
        build.flag("-O2");
    }

    // For demo purposes, we'll compile without the full Homa library
    // In a real implementation, you would link against the actual Homa library
    build.compile("homa_wrapper");

    // Link against system libraries
    println!("cargo:rustc-link-lib=pthread");
    println!("cargo:rustc-link-lib=stdc++");

    // Generate bindings
    let bindings = bindgen::Builder::default()
        .header("homa-sys/wrapper.h")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks))
        .generate()
        .expect("Unable to generate bindings");

    bindings
        .write_to_file(out_dir.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}