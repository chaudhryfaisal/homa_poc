use std::env;
use std::path::PathBuf;

fn main() {
    // Tell cargo to invalidate the built crate whenever the wrapper changes
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=HomaModule/homa.h");

    // The bindgen::Builder is the main entry point
    // to bindgen, and lets you build up options for
    // the resulting bindings.
    let bindings = bindgen::Builder::default()
        // The input header we would like to generate
        // bindings for.
        .header("wrapper.h")
        // Exclude types that conflict with libc
        .blocklist_type("sockaddr")
        .blocklist_type("socklen_t")
        .blocklist_type("sockaddr_in")
        .blocklist_type("in_addr")
        .blocklist_type("msghdr")
        .blocklist_type("iovec")
        // Allow certain constants and structs we need
        .allowlist_var("IPPROTO_HOMA")
        .allowlist_var("HOMA_MAX_MESSAGE_LENGTH")
        .allowlist_var("HOMA_MAX_BPAGES")
        .allowlist_var("HOMA_BPAGE_SIZE")
        .allowlist_var("SO_HOMA_RCVBUF")
        .allowlist_var("SO_HOMA_SERVER")
        .allowlist_type("homa_sendmsg_args")
        .allowlist_type("homa_recvmsg_args")
        .allowlist_type("homa_rcvbuf_args")
        .allowlist_type("homa_abort_args")
        // Tell cargo to invalidate the built crate whenever any of the
        // included header files changed.
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        // Finish the builder and generate the bindings.
        .generate()
        // Unwrap the Result and panic on failure.
        .expect("Unable to generate bindings");

    // Write the bindings to the $OUT_DIR/bindings.rs file.
    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");
}