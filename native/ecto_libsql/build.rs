// rustler 0.39 declares the `enif_*` functions as plain extern symbols on Linux
// (rusterlium/rustler#764) and leaves them for the BEAM to supply when it loads the
// NIF. A test executable has no BEAM, so the linker rejects them as undefined. The
// Rust tests never call into the BEAM, so they may leave those symbols unresolved.
// Cargo has no link-arg instruction scoped to unit tests, so this applies to every
// Linux target; for the cdylib it changes nothing, as a shared library already
// links with undefined symbols.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-link-arg=-Wl,--unresolved-symbols=ignore-in-object-files");
    }
}
