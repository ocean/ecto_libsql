// The fuzz targets link ecto_libsql, which pulls in rustler's `enif_*` references.
// On Linux those are left for the BEAM to supply, and a fuzz binary has no BEAM, so
// they stay unresolved. See ../build.rs for the full explanation.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("linux") {
        println!("cargo:rustc-link-arg-bins=-Wl,--unresolved-symbols=ignore-in-object-files");
    }
}
